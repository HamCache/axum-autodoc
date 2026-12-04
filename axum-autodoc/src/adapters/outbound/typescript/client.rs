use super::types::{
    doc_comment, is_date_format, literal_key, property_key, render, string_literal, type_name,
};
use crate::domain::{
    Document, Json, MediaType, Method, Operation, ParameterLocation, Response, component_name,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

struct Dates<'a> {
    schemas: &'a BTreeMap<String, Json>,
    dated: BTreeSet<String>,
}

impl<'a> Dates<'a> {
    fn new(schemas: &'a BTreeMap<String, Json>) -> Self {
        let mut dates = Self {
            schemas,
            dated: BTreeSet::new(),
        };
        loop {
            let found: Vec<String> = schemas
                .iter()
                .filter(|(name, schema)| {
                    !dates.dated.contains(*name) && dates.reviver(schema).is_some()
                })
                .map(|(name, _)| name.clone())
                .collect();
            if found.is_empty() {
                return dates;
            }
            dates.dated.extend(found);
        }
    }

    fn reviver(&self, schema: &Json) -> Option<String> {
        if !matches!(schema, Json::Object(_)) {
            return None;
        }
        let target = schema
            .get("$ref")
            .and_then(Json::as_str)
            .and_then(component_name)
            .filter(|name| self.dated.contains(name))
            .map(|name| format!("revive_{}", type_name(&name)));
        combine(target.into_iter().chain(self.inline_reviver(schema)))
    }

    fn inline_reviver(&self, schema: &Json) -> Option<String> {
        if schema.get("const").is_some() || schema.get("enum").is_some() {
            return None;
        }
        let own = schema
            .get("properties")
            .and_then(|_| self.object_reviver(schema));
        let mut parts: Vec<String> = own.into_iter().collect();
        for key in ["oneOf", "anyOf"] {
            if let Some(variants) = schema.get(key).and_then(Json::as_array) {
                parts.extend(self.variants_reviver(variants));
            }
        }
        if let Some(allof) = schema.get("allOf").and_then(Json::as_array) {
            parts.extend(allof.iter().filter_map(|p| self.reviver(p)));
        }
        if schema.get("oneOf").is_some()
            || schema.get("anyOf").is_some()
            || schema.get("allOf").is_some()
        {
            return combine(parts.into_iter());
        }
        let own = parts.pop();
        let types = schema.type_names();
        if types.is_empty() {
            return own;
        }
        combine(types.into_iter().filter_map(|kind| match kind {
            "string" if is_date_format(schema) => Some("reviveDate".to_string()),
            "array" => self.array_reviver(schema),
            "object" => self.object_reviver(schema),
            _ => None,
        }))
    }

    fn layers<'s>(&'s self, schema: &'s Json) -> Vec<&'s Json> {
        let mut layers = vec![schema];
        for _ in 0..8 {
            let Some(target) = layers
                .last()
                .and_then(|layer| layer.get("$ref"))
                .and_then(Json::as_str)
                .and_then(component_name)
                .and_then(|name| self.schemas.get(&name))
            else {
                break;
            };
            layers.push(target);
        }
        layers
    }

    fn is_object_variant(&self, schema: &Json) -> bool {
        self.layers(schema).into_iter().any(|layer| {
            layer.get("properties").is_some()
                || layer.get("additionalProperties").is_some()
                || layer.type_names().contains(&"object")
        })
    }

    fn scalar_types(&self, schema: &Json) -> BTreeSet<&'static str> {
        let mut types = BTreeSet::new();
        for layer in self.layers(schema) {
            types.extend(layer.type_names().into_iter().map(json_type));
            types.extend(literal_values(layer).map(value_type));
        }
        types
    }

    fn string_literals(&self, schema: &Json) -> Option<Vec<String>> {
        let layers = self.layers(schema);
        let literal = layers
            .iter()
            .any(|layer| layer.get("const").is_some() || layer.get("enum").is_some());
        literal.then(|| {
            layers
                .iter()
                .copied()
                .flat_map(literal_values)
                .filter_map(|value| match value {
                    Json::String(text) => Some(string_literal(text)),
                    _ => None,
                })
                .collect()
        })
    }

    fn variants_reviver(&self, variants: &[Json]) -> Option<String> {
        let revivers: Vec<Option<String>> = variants.iter().map(|v| self.reviver(v)).collect();
        if revivers.iter().all(Option::is_none) {
            return None;
        }
        let mut entries = Vec::new();
        let mut fields: Vec<BTreeMap<String, String>> = Vec::new();
        let mut scalars: Vec<Scalar> = Vec::new();
        for (variant, revive) in variants.iter().zip(revivers) {
            if !self.is_object_variant(variant) {
                scalars.push(Scalar {
                    types: self.scalar_types(variant),
                    revive,
                    literals: self.string_literals(variant),
                });
                continue;
            }
            let layers = self.layers(variant);
            let consts: Vec<String> = layers
                .iter()
                .filter_map(|layer| layer.get("properties").and_then(Json::as_object))
                .flatten()
                .filter_map(|(name, prop)| {
                    constant(prop).map(|value| format!("{}: {value}", literal_key(name)))
                })
                .collect();
            let keys: Vec<String> = layers
                .iter()
                .filter_map(|layer| layer.get("required").and_then(Json::as_array))
                .flatten()
                .filter_map(Json::as_str)
                .map(string_literal)
                .collect();
            entries.push(format!(
                "{{ consts: {{ {} }}, keys: [{}], revive: {} }}",
                consts.join(", "),
                keys.join(", "),
                revive.as_deref().unwrap_or("undefined")
            ));
            fields.push(
                layers
                    .iter()
                    .flat_map(|layer| self.field_revivers(layer))
                    .collect(),
            );
        }
        let shared = shared_fields(&fields);
        let others = combine(
            scalars
                .iter()
                .filter(|scalar| !shadowed(&scalar.types, &scalars))
                .filter_map(|scalar| scalar.revive.clone()),
        );
        let others = others.map(|revive| {
            let literals: Vec<String> = scalars
                .iter()
                .filter_map(|scalar| scalar.literals.as_ref())
                .flatten()
                .cloned()
                .collect();
            if literals.is_empty() {
                revive
            } else {
                format!(
                    "(value: unknown) => [{}].some((literal) => literal === value) ? value : ({revive})(value)",
                    literals.join(", ")
                )
            }
        });
        if entries.is_empty() {
            return others;
        }
        Some(format!(
            "reviveVariants([{}], {}, {})",
            entries.join(", "),
            shared.unwrap_or_else(|| "undefined".to_string()),
            others.unwrap_or_else(|| "undefined".to_string())
        ))
    }

    fn field_revivers(&self, schema: &Json) -> BTreeMap<String, String> {
        schema
            .get("properties")
            .and_then(Json::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(name, prop)| self.reviver(prop).map(|revive| (name.clone(), revive)))
            .collect()
    }

    fn object_reviver(&self, schema: &Json) -> Option<String> {
        let properties = schema.get("properties").and_then(Json::as_object);
        let additional = schema
            .get("additionalProperties")
            .filter(|a| !matches!(a, Json::Bool(false)));
        match (properties, additional) {
            (Some(props), _) if !props.is_empty() => {
                let fields: Vec<String> = props
                    .iter()
                    .filter_map(|(name, prop)| {
                        self.reviver(prop)
                            .map(|revive| format!("{}: {revive}", literal_key(name)))
                    })
                    .collect();
                if fields.is_empty() {
                    None
                } else {
                    Some(format!("reviveObject({{ {} }})", fields.join(", ")))
                }
            }
            (_, Some(value)) => self
                .reviver(value)
                .map(|revive| format!("reviveRecord({revive})")),
            _ => None,
        }
    }

    fn array_reviver(&self, schema: &Json) -> Option<String> {
        if let Some(prefix) = schema.get("prefixItems").and_then(Json::as_array) {
            let items: Vec<Option<String>> = prefix.iter().map(|p| self.reviver(p)).collect();
            if items.iter().all(Option::is_none) {
                return None;
            }
            let items: Vec<String> = items
                .into_iter()
                .map(|item| item.unwrap_or_else(|| "undefined".to_string()))
                .collect();
            return Some(format!("reviveTuple([{}])", items.join(", ")));
        }
        schema
            .get("items")
            .and_then(|item| self.reviver(item))
            .map(|revive| format!("reviveArray({revive})"))
    }

    fn request_type(&self, schema: &Json, indent: usize) -> String {
        let rendered = render(schema, indent);
        if self.reviver(schema).is_some() {
            format!("Input<{rendered}>")
        } else {
            rendered
        }
    }

    fn component_revivers(&self, body: &str) -> String {
        let pending: Vec<(String, String)> = self
            .dated
            .iter()
            .filter_map(|name| {
                let revive = self.schemas.get(name).and_then(|s| self.reviver(s))?;
                Some((type_name(name), revive))
            })
            .collect();
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (index, (name, _)) in pending.iter().enumerate() {
            by_name.entry(name.as_str()).or_default().push(index);
        }
        let mut reached: HashSet<String> = HashSet::new();
        let mut queue: Vec<String> = Vec::new();
        revive_identifiers(body, &mut reached, &mut queue);
        let mut emitted: HashSet<&str> = HashSet::new();
        while let Some(name) = queue.pop() {
            let Some((key, indexes)) = by_name.get_key_value(name.as_str()) else {
                continue;
            };
            if !emitted.insert(key) {
                continue;
            }
            for index in indexes {
                revive_identifiers(&pending[*index].1, &mut reached, &mut queue);
            }
        }
        let mut first: HashMap<&str, &str> = HashMap::new();
        for (name, revive) in &pending {
            if emitted.contains(name.as_str()) {
                first.entry(name.as_str()).or_insert(revive.as_str());
            }
        }
        let mut out = String::new();
        for (name, revive) in self
            .dated
            .iter()
            .map(|name| type_name(name))
            .filter_map(|name| {
                let revive = *first.get(name.as_str())?;
                Some((name, revive))
            })
        {
            let _ = writeln!(
                out,
                "const revive_{name}: Reviver = (value) => {revive}(value);"
            );
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out
    }

    fn revivers(&self, operation: &Operation) -> Option<String> {
        let entries: Vec<String> = operation
            .responses
            .iter()
            .filter_map(|(status, response)| {
                let schema = match event_stream(response) {
                    Some(media) if (200..300).contains(status) => media.item_schema.clone(),
                    _ => media_schema(response),
                }?;
                let key = if *status == Operation::DEFAULT_STATUS {
                    "default".to_string()
                } else {
                    status.to_string()
                };
                self.reviver(&schema)
                    .map(|revive| format!("{key}: {revive}"))
            })
            .collect();
        if entries.is_empty() {
            None
        } else {
            Some(format!("{{ {} }}", entries.join(", ")))
        }
    }
}

fn media_schema(response: &Response) -> Option<Json> {
    let mut schemas: Vec<&Json> = Vec::new();
    for media in response.content.values() {
        if !schemas.contains(&&media.schema) {
            schemas.push(&media.schema);
        }
    }
    match schemas.as_slice() {
        [] => None,
        [only] => Some((*only).clone()),
        many => Some(Json::object([(
            "anyOf",
            Json::Array(many.iter().map(|schema| (*schema).clone()).collect()),
        )])),
    }
}

fn revive_identifiers(text: &str, reached: &mut HashSet<String>, queue: &mut Vec<String>) {
    const MARK: &str = "revive_";
    for (at, _) in text.match_indices(MARK) {
        let rest = &text[at + MARK.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
            .unwrap_or(rest.len());
        let name = &rest[..end];
        if !reached.contains(name) {
            reached.insert(name.to_string());
            queue.push(name.to_string());
        }
    }
}

fn constant(schema: &Json) -> Option<String> {
    let value = schema.get("const").or_else(|| {
        schema
            .get("enum")
            .and_then(Json::as_array)
            .filter(|values| values.len() == 1)
            .and_then(|values| values.first())
    })?;
    match value {
        Json::String(text) => Some(string_literal(text)),
        Json::Bool(flag) => Some(flag.to_string()),
        Json::Int(number) => Some(number.to_string()),
        Json::UInt(number) => Some(number.to_string()),
        _ => None,
    }
}

fn literal_values(layer: &Json) -> impl Iterator<Item = &Json> {
    layer.get("const").into_iter().chain(
        layer
            .get("enum")
            .and_then(Json::as_array)
            .into_iter()
            .flatten(),
    )
}

fn json_type(name: &str) -> &'static str {
    match name {
        "integer" | "number" => "number",
        "string" => "string",
        "boolean" => "boolean",
        "array" => "array",
        "null" => "null",
        _ => "object",
    }
}

fn value_type(value: &Json) -> &'static str {
    match value {
        Json::String(_) => "string",
        Json::Bool(_) => "boolean",
        Json::Null => "null",
        Json::Array(_) => "array",
        Json::Object(_) => "object",
        _ => "number",
    }
}

struct Scalar {
    types: BTreeSet<&'static str>,
    revive: Option<String>,
    literals: Option<Vec<String>>,
}

fn shadowed(types: &BTreeSet<&str>, scalars: &[Scalar]) -> bool {
    scalars.iter().any(|other| {
        other.revive.is_none()
            && other.literals.is_none()
            && (types.is_empty() || other.types.is_empty() || !types.is_disjoint(&other.types))
    })
}

fn shared_fields(variants: &[BTreeMap<String, String>]) -> Option<String> {
    let (first, rest) = variants.split_first()?;
    let shared: Vec<String> = first
        .iter()
        .filter(|(name, revive)| rest.iter().all(|other| other.get(*name) == Some(*revive)))
        .map(|(name, revive)| format!("{}: {revive}", literal_key(name)))
        .collect();
    if shared.is_empty() {
        None
    } else {
        Some(format!("reviveObject({{ {} }})", shared.join(", ")))
    }
}

fn combine(parts: impl Iterator<Item = String>) -> Option<String> {
    let mut unique: Vec<String> = Vec::new();
    for part in parts {
        if !unique.contains(&part) {
            unique.push(part);
        }
    }
    match unique.len() {
        0 => None,
        1 => unique.pop(),
        _ => Some(format!("reviveAll([{}])", unique.join(", "))),
    }
}

fn is_fetchable(method: Method) -> bool {
    !matches!(method, Method::Connect | Method::Trace)
}

pub fn render_client(document: &Document) -> String {
    let mut root = Node::default();
    for (path, method, operation) in document.operations() {
        if !is_fetchable(method) {
            continue;
        }
        root.insert(path, method, operation);
    }
    let dates = Dates::new(&document.components.schemas);
    let mut body = String::from(
        "export const createClient = <Parse extends boolean = true>(host: string, config: ClientConfig<Parse> = {}) => {\n  const baseUrl = resolveBaseUrl(host);\n  const send = createSender<Parse>(baseUrl, config);\n  return ",
    );
    body.push_str(&render_node(&root, 1, 0, &dates));
    body.push_str(";\n};\n\nexport type Client = ReturnType<typeof createClient>;\n");
    let mut out = dates.component_revivers(&body);
    out.push_str(&body);
    out
}

fn render_node(node: &Node<'_>, indent: usize, depth: usize, dates: &Dates<'_>) -> String {
    let members = render_members(node, indent, depth, dates);
    match &node.param {
        None => members,
        Some((segment, child)) => {
            let names = segment_params(segment);
            let fields: Vec<String> = names
                .iter()
                .map(|n| format!("{}: {}", property_key(n), param_type(child, n, dates)))
                .collect();
            let arg = format!("p{depth}");
            let body = render_node(child, indent, depth + 1, dates);
            let call = format!("({arg}: {{ {} }}) => ({body})", fields.join("; "));
            if node.statics.is_empty() && node.methods.is_empty() {
                call
            } else {
                format!("callable({call}, {members})")
            }
        }
    }
}

fn render_members(node: &Node<'_>, indent: usize, depth: usize, dates: &Dates<'_>) -> String {
    let pad = "  ".repeat(indent + 1);
    let mut out = String::from("{\n");
    for (method, (path, operation)) in &node.methods {
        out.push_str(&operation_doc(operation, &pad));
        let (key, rendered) = match websocket_types(operation, indent + 1) {
            Some((send, receive)) => (
                "subscribe",
                render_subscribe(path, operation, &send, &receive, indent + 1, dates),
            ),
            None => (
                method.as_str(),
                render_method(*method, path, operation, indent + 1, dates),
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
            literal_key(&key),
            render_node(child, indent + 1, depth, dates)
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

fn body_type(content_type: &str, schema: &Json, indent: usize, dates: &Dates<'_>) -> String {
    match content_type {
        "application/octet-stream" => "Blob | ArrayBuffer | string".to_string(),
        _ => dates.request_type(schema, indent),
    }
}

fn render_method(
    method: Method,
    path: &str,
    operation: &Operation,
    indent: usize,
    dates: &Dates<'_>,
) -> String {
    let mut args = Vec::new();
    let mut content_type = "undefined".to_string();
    let body = operation.request_body.as_ref().map(|rb| {
        let media = rb.content.iter().next();
        let body = media.map_or_else(
            || "unknown".to_string(),
            |(kind, media)| body_type(kind, &media.schema, indent, dates),
        );
        if let Some((kind, _)) = media {
            content_type = string_literal(kind);
        }
        let optional = if rb.required { "" } else { "?" };
        args.push(format!("body{optional}: {body}"));
        "body"
    });
    let (options_type, options_required) = options_type(operation, indent, true, dates);
    let optional = if options_required { "" } else { "?" };
    args.push(format!("options{optional}: {options_type}"));
    let revivers = dates.revivers(operation);
    let events = match (event_mode(operation), &revivers) {
        (Some(mode), _) => format!(", {}", string_literal(mode)),
        (None, Some(_)) => ", undefined".to_string(),
        (None, None) => String::new(),
    };
    let revivers = revivers.map_or_else(String::new, |r| format!(", {r}"));
    format!(
        "({}) =>\n{}send<{}>({}, {}, {}, {content_type}, options{events}{revivers})",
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
    dates: &Dates<'_>,
) -> String {
    let (options_type, options_required) = options_type(operation, indent, false, dates);
    let optional = if options_required { "" } else { "?" };
    let reviver = operation
        .extensions
        .get(WEBSOCKET_EXTENSION)
        .and_then(|socket| socket.get("receive"))
        .and_then(|schema| dates.reviver(schema));
    let (receive, reviver) = match reviver {
        Some(revive) => (
            format!("[Parse] extends [false] ? Plain<{receive}> : {receive}"),
            format!(", config.parseDate === false ? undefined : {revive}"),
        ),
        None => (receive.to_string(), String::new()),
    };
    format!(
        "(options{optional}: {options_type}) =>\n{}openSocket<{send}, {receive}>(baseUrl, {}, options{reviver})",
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

fn options_type(
    operation: &Operation,
    indent: usize,
    with_headers: bool,
    dates: &Dates<'_>,
) -> (String, bool) {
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
                    dates.request_type(&p.schema, indent)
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
    if with_headers {
        members.push("fetch?: RequestInit".to_string());
    }
    (
        format!("{{ {} }}", members.join("; ")),
        query_required || headers_required,
    )
}

fn media_union(response: &Response, indent: usize) -> String {
    let mut types: Vec<String> = Vec::new();
    for media in response.content.values() {
        let rendered = render(&media.schema, indent);
        if !types.contains(&rendered) {
            types.push(rendered);
        }
    }
    if types.is_empty() {
        "null".to_string()
    } else {
        types.join(" | ")
    }
}

fn result_type(operation: &Operation, indent: usize) -> String {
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
            _ => media_union(response, indent),
        };
        let kind = if (200..300).contains(status) {
            "Ok"
        } else {
            "Err"
        };
        variants.push(format!("{kind}<{status}, {value}>"));
    }
    if let Some(response) = operation.responses.get(&Operation::DEFAULT_STATUS) {
        let value = media_union(response, indent);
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

fn param_type(node: &Node<'_>, name: &str, dates: &Dates<'_>) -> String {
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        for (_, operation) in current.methods.values() {
            let found = operation
                .parameters
                .iter()
                .find(|p| p.location == ParameterLocation::Path && p.name == name);
            if let Some(parameter) = found {
                return dates.request_type(&parameter.schema, 0);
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
            ts.contains("options?: { headers?: RequestHeaders; fetch?: RequestInit }"),
            "{ts}"
        );
    }

    #[test]
    fn date_fields_get_revivers_and_request_inputs() {
        let timestamp = Json::object([
            ("type", Json::string("string")),
            ("format", Json::string("date-time")),
        ]);
        let reference = |name: &str| {
            Json::object([("$ref", Json::string(format!("#/components/schemas/{name}")))])
        };
        let object = |fields: Vec<(&str, Json)>| {
            Json::object([
                ("type", Json::string("object")),
                ("properties", Json::object(fields)),
            ])
        };
        let mut doc = Document::new(Info::default());
        doc.components
            .schemas
            .insert("Plain".into(), object(vec![("n", string())]));
        doc.components
            .schemas
            .insert("Stamp".into(), object(vec![("at", timestamp.clone())]));
        doc.components.schemas.insert(
            "Node".into(),
            object(vec![
                ("stamp", reference("Stamp")),
                ("next", reference("Node")),
                ("plain", reference("Plain")),
            ]),
        );
        let mut op = Operation::default();
        op.set_request_body("application/json", reference("Node"), true);
        op.add_response(
            200,
            Response::with_content("ok", "application/json", reference("Node")),
        );
        op.add_response(
            404,
            Response::with_content("no", "application/json", reference("Plain")),
        );
        doc.paths
            .entry("/nodes".into())
            .or_default()
            .insert(Method::Post, op);
        let ts = TypeScriptRenderer.render(&doc);
        assert!(
            ts.contains(
                "const revive_Stamp: Reviver = (value) => reviveObject({ at: reviveDate })(value);"
            ),
            "{ts}"
        );
        assert!(
            ts.contains("reviveObject({ next: revive_Node, stamp: revive_Stamp })"),
            "{ts}"
        );
        assert!(!ts.contains("revive_Plain"), "{ts}");
        assert!(ts.contains("body: Input<Node>"), "{ts}");
        assert!(
            ts.contains("options, undefined, { 200: revive_Node })"),
            "{ts}"
        );
    }

    fn timestamp() -> Json {
        Json::object([
            ("type", Json::string("string")),
            ("format", Json::string("date-time")),
        ])
    }

    fn reference(name: &str) -> Json {
        Json::object([("$ref", Json::string(format!("#/components/schemas/{name}")))])
    }

    fn object(fields: Vec<(&str, Json)>) -> Json {
        Json::object([
            ("type", Json::string("object")),
            ("properties", Json::object(fields)),
        ])
    }

    fn post_returning(doc: &mut Document, path: &str, schema: Json) {
        let mut op = Operation::default();
        op.add_response(
            200,
            Response::with_content("ok", "application/json", schema),
        );
        doc.paths
            .entry(path.into())
            .or_default()
            .insert(Method::Get, op);
    }

    #[test]
    fn reviver_reached_only_through_another_reviver_is_emitted_in_name_order() {
        let mut doc = Document::new(Info::default());
        doc.components
            .schemas
            .insert("Stamp".into(), object(vec![("at", timestamp())]));
        doc.components
            .schemas
            .insert("Outer".into(), object(vec![("stamp", reference("Stamp"))]));
        doc.components
            .schemas
            .insert("Unused".into(), object(vec![("at", timestamp())]));
        post_returning(&mut doc, "/o", reference("Outer"));
        let ts = TypeScriptRenderer.render(&doc);
        let outer = ts.find("const revive_Outer: Reviver").expect("outer");
        let stamp = ts.find("const revive_Stamp: Reviver").expect("stamp");
        assert!(outer < stamp, "{ts}");
        assert!(!ts.contains("const revive_Unused"), "{ts}");
    }

    #[test]
    fn long_reviver_chains_and_many_routes_render_in_linear_time() {
        let chain = 300;
        let routes = 500;
        let unreached = 500;
        let mut doc = Document::new(Info::default());
        for i in (0..chain).rev() {
            let fields = if i + 1 == chain {
                vec![("at", timestamp())]
            } else {
                vec![("next", reference(&format!("Chain{:04}", i + 1)))]
            };
            doc.components
                .schemas
                .insert(format!("Chain{i:04}"), object(fields));
        }
        for i in 0..unreached {
            doc.components
                .schemas
                .insert(format!("Aside{i:04}"), object(vec![("at", timestamp())]));
        }
        for i in 0..routes {
            doc.components
                .schemas
                .insert(format!("Item{i:04}"), object(vec![("at", timestamp())]));
            post_returning(
                &mut doc,
                &format!("/items{i}"),
                reference(&format!("Item{i:04}")),
            );
        }
        post_returning(&mut doc, "/chain", reference("Chain0000"));
        let started = std::time::Instant::now();
        let ts = TypeScriptRenderer.render(&doc);
        let elapsed = started.elapsed();
        assert_eq!(
            ts.matches("const revive_").count(),
            chain + routes,
            "{elapsed:?}"
        );
        assert!(elapsed.as_secs() < 5, "{elapsed:?}");
    }

    #[test]
    fn proto_property_is_a_computed_key_in_revivers_and_route_segments() {
        let mut doc = Document::new(Info::default());
        doc.components.schemas.insert(
            "Holder".into(),
            object(vec![("__proto__", timestamp()), ("at", timestamp())]),
        );
        post_returning(&mut doc, "/__proto__", reference("Holder"));
        let ts = TypeScriptRenderer.render(&doc);
        assert!(
            ts.contains("reviveObject({ [\"__proto__\"]: reviveDate, at: reviveDate })"),
            "{ts}"
        );
        assert!(ts.contains("[\"__proto__\"]: {"), "{ts}");
        assert!(
            !ts.contains("{ __proto__:") && !ts.contains(" __proto__: {"),
            "{ts}"
        );
    }
}
