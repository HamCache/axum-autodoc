use super::types::{doc_comment, property_key, render, string_literal};
use crate::domain::{Document, Json, MediaType, Method, Operation, ParameterLocation, Response};
use std::collections::BTreeMap;
use std::fmt::Write;

const WEBSOCKET_EXTENSION: &str = "x-autodoc-websocket";
const EVENT_STREAM: &str = "text/event-stream";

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
        let (key, rendered) = match websocket_types(operation, indent + 1) {
            Some((send, receive)) => (
                "subscribe",
                render_subscribe(path, operation, &send, &receive, indent + 1),
            ),
            None => (
                method.as_str(),
                render_method(*method, path, operation, indent + 1),
            ),
        };
        let _ = writeln!(out, "{pad}{key}: {rendered},");
    }
    for (segment, child) in &node.statics {
        let key = if Method::parse(segment).is_some() || *segment == "subscribe" {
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
    let cookies: Vec<_> = operation
        .parameters
        .iter()
        .filter(|p| p.location == ParameterLocation::Cookie)
        .map(|p| {
            if p.required {
                format!("{} (required)", p.name)
            } else {
                p.name.clone()
            }
        })
        .collect();
    let text = if cookies.is_empty() {
        text
    } else {
        let line = format!(
            "Cookies, managed by the browser and not sent by the client: {}",
            cookies.join(", ")
        );
        Some(text.map_or_else(|| line.clone(), |text| format!("{text}\n\n{line}")))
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
    let (options_type, options_required) = options_type(operation, indent, true);
    let optional = if options_required { "" } else { "?" };
    args.push(format!("options{optional}: {options_type}"));
    let events = match event_mode(operation) {
        Some(mode) => format!(", {}", string_literal(mode)),
        None => String::new(),
    };
    format!(
        "({}) =>\n{}send<{}>({}, {}, {}, {content_type}, options{events})",
        args.join(", "),
        "  ".repeat(indent + 1),
        result_type(operation, indent + 1),
        string_literal(&method.as_str().to_uppercase()),
        path_expression(path),
        body.unwrap_or("undefined"),
    )
}

fn websocket_types(operation: &Operation, indent: usize) -> Option<(String, String)> {
    let socket = operation.extensions.get(WEBSOCKET_EXTENSION)?;
    let side = |key: &str| {
        socket
            .get(key)
            .map_or_else(|| "unknown".to_string(), |s| render(s, indent))
    };
    Some((side("send"), side("receive")))
}

fn render_subscribe(
    path: &str,
    operation: &Operation,
    send: &str,
    receive: &str,
    indent: usize,
) -> String {
    let (options_type, options_required) = options_type(operation, indent, false);
    let optional = if options_required { "" } else { "?" };
    format!(
        "(options{optional}: {options_type}) =>\n{}openSocket<{send}, {receive}>(baseUrl, {}, options)",
        "  ".repeat(indent + 1),
        path_expression(path),
    )
}

fn event_stream(response: &Response) -> Option<&MediaType> {
    response.content.get(EVENT_STREAM)
}

fn event_mode(operation: &Operation) -> Option<&'static str> {
    operation
        .responses
        .iter()
        .filter(|(status, _)| (200..300).contains(*status))
        .find_map(|(_, response)| event_stream(response))
        .map(|media| {
            if media.item_schema.is_some() {
                "json"
            } else {
                "text"
            }
        })
}

fn options_type(operation: &Operation, indent: usize, with_headers: bool) -> (String, bool) {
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
    let (headers, headers_required) = if with_headers {
        fields(ParameterLocation::Header, true)
    } else {
        (Vec::new(), false)
    };
    let mut members = Vec::new();
    if !query.is_empty() {
        let optional = if query_required { "" } else { "?" };
        members.push(format!("query{optional}: {{ {} }}", query.join("; ")));
    }
    if !with_headers {
        if query.is_empty() {
            members.push("query?: never".to_string());
        }
    } else if headers.is_empty() {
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
    let plain = |response: &Response| {
        response
            .schema()
            .map_or_else(|| "null".to_string(), |s| render(s, indent))
    };
    let mut variants = Vec::new();
    for (status, response) in &operation.responses {
        if *status == Operation::DEFAULT_STATUS {
            continue;
        }
        let value = match event_stream(response) {
            Some(media) if (200..300).contains(status) => {
                let item = media
                    .item_schema
                    .as_ref()
                    .map_or_else(|| "string".to_string(), |s| render(s, indent));
                format!("AsyncIterable<{item}>")
            }
            _ => plain(response),
        };
        let kind = if (200..300).contains(status) {
            "Ok"
        } else {
            "Err"
        };
        variants.push(format!("{kind}<{status}, {value}>"));
    }
    if let Some(response) = operation.responses.get(&Operation::DEFAULT_STATUS) {
        let value = plain(response);
        variants.push(format!("Ok<number, {value}>"));
        variants.push(format!("Err<number, {value}>"));
    }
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

#[cfg(test)]
mod tests {
    use super::super::TypeScriptRenderer;
    use crate::domain::{
        ClientRenderer, Document, Info, Json, MediaType, Method, Operation, Parameter, Response,
    };

    fn string() -> Json {
        Json::object([("type", Json::string("string"))])
    }

    fn render(path: &str, method: Method, operation: Operation) -> String {
        let mut doc = Document::new(Info::default());
        doc.paths
            .entry(path.into())
            .or_default()
            .insert(method, operation);
        TypeScriptRenderer.render(&doc)
    }

    #[test]
    fn default_response_adds_ok_and_err_variants() {
        let mut only = Operation::default();
        only.add_response(
            Operation::DEFAULT_STATUS,
            Response::with_content("any", "application/json", string()),
        );
        let ts = render("/a", Method::Get, only);
        assert!(ts.contains("send<Ok<number, string> | Err<number, string>>(\"GET\""));

        let mut mixed = Operation::default();
        mixed.add_response(
            Operation::DEFAULT_STATUS,
            Response::with_content("any", "application/json", string()),
        );
        mixed.add_response(
            200,
            Response::with_content("ok", "application/json", string()),
        );
        mixed.add_response(404, Response::empty("missing"));
        let ts = render("/a", Method::Get, mixed);
        assert!(ts.contains(
            "send<Ok<200, string> | Err<404, null> | Ok<number, string> | Err<number, string>>"
        ));
    }

    #[test]
    fn bare_default_response_has_null_data() {
        let mut op = Operation::default();
        op.add_response(Operation::DEFAULT_STATUS, Response::empty("any"));
        let ts = render("/a", Method::Get, op);
        assert!(ts.contains("send<Ok<number, null> | Err<number, null>>"));
    }

    #[test]
    fn multipart_body_renders_blobs() {
        let binary = Json::object([
            ("type", Json::string("string")),
            ("format", Json::string("binary")),
        ]);
        let schema = Json::object([
            ("type", Json::string("object")),
            (
                "properties",
                Json::object([
                    ("avatar", binary.clone()),
                    (
                        "extras",
                        Json::object([("type", Json::string("array")), ("items", binary)]),
                    ),
                    ("name", string()),
                ]),
            ),
            (
                "required",
                Json::Array(vec![Json::string("avatar"), Json::string("name")]),
            ),
        ]);
        let mut op = Operation::default();
        op.set_request_body("multipart/form-data", schema, true);
        op.add_response(204, Response::empty("done"));
        let ts = render("/up", Method::Post, op);
        assert!(ts.contains("avatar: Blob;"), "{ts}");
        assert!(ts.contains("extras?: Blob[];"), "{ts}");
        assert!(ts.contains("\"multipart/form-data\", options)"), "{ts}");
    }

    #[test]
    fn event_stream_response_is_an_async_iterable_of_items() {
        let item = Json::object([("type", Json::string("integer"))]);
        let mut typed = Operation::default();
        let mut response = Response::empty("events");
        response.content.insert(
            "text/event-stream".into(),
            MediaType::new(string()).with_item_schema(item),
        );
        typed.add_response(200, response);
        typed.add_response(
            401,
            Response::with_content("no", "application/json", string()),
        );
        let ts = render("/ev", Method::Get, typed);
        assert!(
            ts.contains("send<Ok<200, AsyncIterable<number>> | Err<401, string>>(\"GET\", `/ev`, undefined, undefined, options, \"json\")"),
            "{ts}"
        );

        let mut plain = Operation::default();
        let mut response = Response::empty("events");
        response
            .content
            .insert("text/event-stream".into(), MediaType::new(string()));
        plain.add_response(200, response);
        let ts = render("/ev", Method::Get, plain);
        assert!(ts.contains("send<Ok<200, AsyncIterable<string>>>"), "{ts}");
        assert!(ts.contains("options, \"text\")"), "{ts}");
    }

    #[test]
    fn websocket_operation_renders_subscribe() {
        let mut op = Operation::default();
        op.add_parameter(Parameter::query("room", string(), true));
        op.add_response(101, Response::empty("Switching Protocols"));
        op.set_extension(
            "x-autodoc-websocket",
            Json::object([
                ("send", Json::object([("type", Json::string("string"))])),
                ("receive", Json::object(Vec::<(String, Json)>::new())),
            ]),
        );
        let ts = render("/chat", Method::Get, op);
        assert!(
            ts.contains("subscribe: (options: { query: { room: string } }) =>"),
            "{ts}"
        );
        assert!(
            ts.contains("openSocket<string, unknown>(baseUrl, `/chat`, options)"),
            "{ts}"
        );
        assert!(!ts.contains("get: ("), "{ts}");
    }

    #[test]
    fn cookie_parameters_are_documented_not_sent() {
        let mut op = Operation::default();
        op.add_parameter(Parameter::cookie("session", string(), true));
        op.add_response(204, Response::empty("done"));
        let ts = render("/me", Method::Get, op);
        assert!(ts.contains("session"), "{ts}");
        assert!(ts.contains("Cookies"), "{ts}");
        assert!(!ts.contains("cookie:"), "{ts}");
        assert!(
            ts.contains("options?: { headers?: RequestHeaders }"),
            "{ts}"
        );
    }
}
