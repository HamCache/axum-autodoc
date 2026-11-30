use super::types::{doc_comment, property_key, render, string_literal};
use crate::domain::{Document, Json, Method, Operation, ParameterLocation};
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Default)]
struct Node<'a> {
    statics: BTreeMap<&'a str, Node<'a>>,
    param: Option<(&'a str, Box<Node<'a>>)>,
    methods: BTreeMap<Method, (String, &'a Operation)>,
}

impl<'a> Node<'a> {
    fn insert(&mut self, path: &'a str, method: Method, operation: &'a Operation) {
        let mut node = self;
        let mut canonical = String::new();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            canonical.push('/');
            node = if segment.contains('{') {
                let (shared, child) = node.param.get_or_insert_with(|| (segment, Box::default()));
                canonical.push_str(shared);
                child
            } else {
                canonical.push_str(segment);
                node.statics.entry(segment).or_default()
            };
        }
        if canonical.is_empty() {
            canonical.push('/');
        }
        node.methods.insert(method, (canonical, operation));
    }
}

pub fn render_client(document: &Document) -> String {
    let mut root = Node::default();
    for (path, method, operation) in document.operations() {
        root.insert(path, method, operation);
    }
    let mut out = String::from(
        "export const createClient = (baseUrl: string, config: ClientConfig = {}) => {\n  const send = createSender(baseUrl, config);\n  return ",
    );
    out.push_str(&render_node(&root, 1, 0));
    out.push_str(";\n};\n\nexport type Client = ReturnType<typeof createClient>;\n");
    out
}

fn render_node(node: &Node<'_>, indent: usize, depth: usize) -> String {
    let members = render_members(node, indent, depth);
    match &node.param {
        None => members,
        Some((segment, child)) => {
            let names = segment_params(segment);
            let fields: Vec<String> = names
                .iter()
                .map(|n| format!("{}: {}", property_key(n), param_type(child, n)))
                .collect();
            let arg = format!("p{depth}");
            let body = render_node(child, indent, depth + 1);
            let call = format!("({arg}: {{ {} }}) => ({body})", fields.join("; "));
            if node.statics.is_empty() && node.methods.is_empty() {
                call
            } else {
                format!("callable({call}, {members})")
            }
        }
    }
}

fn render_members(node: &Node<'_>, indent: usize, depth: usize) -> String {
    let pad = "  ".repeat(indent + 1);
    let mut out = String::from("{\n");
    for (method, (path, operation)) in &node.methods {
        out.push_str(&operation_doc(operation, &pad));
        let _ = writeln!(
            out,
            "{pad}{}: {},",
            method.as_str(),
            render_method(*method, path, operation, indent + 1)
        );
    }
    for (segment, child) in &node.statics {
        let key = if Method::parse(segment).is_some() {
            format!("${segment}")
        } else {
            (*segment).to_string()
        };
        let _ = writeln!(
            out,
            "{pad}{}: {},",
            property_key(&key),
            render_node(child, indent + 1, depth)
        );
    }
    out.push_str(&"  ".repeat(indent));
    out.push('}');
    out
}

fn operation_doc(operation: &Operation, pad: &str) -> String {
    let text = match (&operation.summary, &operation.description) {
        (Some(summary), Some(description)) => Some(format!("{summary}\n\n{description}")),
        (Some(text), None) | (None, Some(text)) => Some(text.clone()),
        (None, None) => None,
    };
    doc_comment(pad, text.as_deref(), operation.deprecated)
}

fn body_type(content_type: &str, schema: &Json, indent: usize) -> String {
    match content_type {
        "application/octet-stream" => "Blob | ArrayBuffer | string".to_string(),
        _ => render(schema, indent),
    }
}

fn render_method(method: Method, path: &str, operation: &Operation, indent: usize) -> String {
    let mut args = Vec::new();
    let mut content_type = "undefined".to_string();
    let body = operation.request_body.as_ref().map(|rb| {
        let media = rb.content.iter().next();
        let body = media.map_or_else(
            || "unknown".to_string(),
            |(kind, media)| body_type(kind, &media.schema, indent),
        );
        if let Some((kind, _)) = media {
            content_type = string_literal(kind);
        }
        let optional = if rb.required { "" } else { "?" };
        args.push(format!("body{optional}: {body}"));
        "body"
    });
    let (options_type, options_required) = options_type(operation, indent);
    let optional = if options_required { "" } else { "?" };
    args.push(format!("options{optional}: {options_type}"));
    format!(
        "({}) =>\n{}send<{}>({}, {}, {}, {content_type}, options)",
        args.join(", "),
        "  ".repeat(indent + 1),
        result_type(operation, indent + 1),
        string_literal(&method.as_str().to_uppercase()),
        path_expression(path),
        body.unwrap_or("undefined"),
    )
}

fn options_type(operation: &Operation, indent: usize) -> (String, bool) {
    let fields = |location: ParameterLocation, as_string: bool| -> (Vec<String>, bool) {
        let params: Vec<_> = operation
            .parameters
            .iter()
            .filter(|p| p.location == location)
            .collect();
        let required = params.iter().any(|p| p.required);
        let rendered = params
            .iter()
            .map(|p| {
                let optional = if p.required { "" } else { "?" };
                let value = if as_string {
                    "string".to_string()
                } else {
                    render(&p.schema, indent)
                };
                format!("{}{optional}: {value}", property_key(&p.name))
            })
            .collect();
        (rendered, required)
    };
    let (query, query_required) = fields(ParameterLocation::Query, false);
    let (headers, headers_required) = fields(ParameterLocation::Header, true);
    let mut members = Vec::new();
    if !query.is_empty() {
        let optional = if query_required { "" } else { "?" };
        members.push(format!("query{optional}: {{ {} }}", query.join("; ")));
    }
    if headers.is_empty() {
        members.push("headers?: RequestHeaders".to_string());
    } else {
        let optional = if headers_required { "" } else { "?" };
        members.push(format!(
            "headers{optional}: RequestHeaders & {{ {} }}",
            headers.join("; ")
        ));
    }
    (
        format!("{{ {} }}", members.join("; ")),
        query_required || headers_required,
    )
}

fn result_type(operation: &Operation, indent: usize) -> String {
    let variants: Vec<String> = operation
        .responses
        .iter()
        .map(|(status, response)| {
            let value = response
                .schema()
                .map_or_else(|| "null".to_string(), |s| render(s, indent));
            let kind = if (200..300).contains(status) {
                "Ok"
            } else {
                "Err"
            };
            format!("{kind}<{status}, {value}>")
        })
        .collect();
    if variants.is_empty() {
        "Ok<number, unknown>".to_string()
    } else {
        variants.join(" | ")
    }
}

fn path_expression(path: &str) -> String {
    let mut level = 0;
    let mut out = String::from("`");
    for segment in path.split('/').filter(|s| !s.is_empty()) {
        out.push('/');
        if segment.contains('{') {
            let mut rest = segment;
            while let Some(start) = rest.find('{') {
                out.push_str(&escape_template(&rest[..start]));
                let after = &rest[start + 1..];
                let end = after.find('}').unwrap_or(after.len());
                let name = &after[..end];
                let _ = write!(out, "${{segment(p{level}[{}])}}", string_literal(name));
                rest = after.get(end + 1..).unwrap_or("");
            }
            out.push_str(&escape_template(rest));
            level += 1;
        } else {
            out.push_str(&escape_template(segment));
        }
    }
    if out == "`" {
        out.push('/');
    }
    out.push('`');
    out
}

fn escape_template(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "\\${")
}

fn segment_params(segment: &str) -> Vec<&str> {
    segment
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect()
}

fn param_type(node: &Node<'_>, name: &str) -> String {
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        for (_, operation) in current.methods.values() {
            let found = operation
                .parameters
                .iter()
                .find(|p| p.location == ParameterLocation::Path && p.name == name);
            if let Some(parameter) = found {
                return render(&parameter.schema, 0);
            }
        }
        stack.extend(current.statics.values());
        if let Some((_, child)) = &current.param {
            stack.push(child);
        }
    }
    "string | number".to_string()
}
