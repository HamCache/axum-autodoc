use crate::domain::{Json, component_name};
use std::fmt::Write;

const RESERVED: &[&str] = &[
    "Ok",
    "Err",
    "Outcome",
    "RequestHeaders",
    "ClientConfig",
    "SendOptions",
    "Client",
    "Fetcher",
    "HeaderSource",
    "RequestHook",
    "ResponseHook",
    "HttpError",
    "Plain",
    "Input",
    "Data",
    "ErrorOf",
    "Reviver",
    "Revivers",
    "Primitive",
    "Revised",
    "Resolved",
    "reviveDate",
    "reviveObject",
    "reviveRecord",
    "reviveArray",
    "reviveTuple",
    "reviveAll",
    "reviveVariants",
    "reviveOwnObject",
    "reviveOwnVariants",
    "Variant",
    "resolveBaseUrl",
    "createClient",
    "createSender",
    "callable",
    "openSocket",
    "segment",
    "isRecord",
    "scalar",
    "asList",
    "mergeHeaders",
    "Response",
    "RequestInit",
    "Headers",
    "URLSearchParams",
    "Record",
    "Promise",
    "Blob",
    "FormData",
    "AsyncIterable",
    "AsyncGenerator",
    "ReadableStream",
    "Uint8Array",
    "TextDecoder",
    "WebSocket",
    "CloseEvent",
    "Event",
    "Socket",
    "SocketOptions",
    "SocketEvents",
    "EventMode",
    "ArrayBuffer",
    "ArrayBufferView",
    "BodyInit",
    "Partial",
    "Array",
    "String",
    "Number",
    "Boolean",
    "Object",
    "Function",
    "Date",
    "Error",
    "JSON",
    "Map",
    "Set",
    "any",
    "unknown",
    "never",
    "object",
    "string",
    "number",
    "boolean",
    "symbol",
    "bigint",
    "undefined",
    "null",
    "void",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "new",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "var",
    "while",
    "with",
];

pub fn type_name(raw: &str) -> String {
    let mut name = String::with_capacity(raw.len());
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            name.push(c);
        } else {
            let _ = write!(name, "_{:X}", u32::from(c));
        }
    }
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    if RESERVED.contains(&name.as_str()) {
        name.push('_');
    }
    name
}

pub fn property_key(name: &str) -> String {
    let identifier = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if identifier {
        name.to_string()
    } else {
        string_literal(name)
    }
}

pub fn literal_key(name: &str) -> String {
    if name == "__proto__" {
        "[\"__proto__\"]".to_string()
    } else {
        property_key(name)
    }
}

const INHERITED_NAMES: &[&str] = &[
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

pub fn is_inherited_name(name: &str) -> bool {
    INHERITED_NAMES.contains(&name)
}

pub fn string_literal(text: &str) -> String {
    serde_json::Value::String(text.to_string()).to_string()
}

pub fn doc_comment(pad: &str, text: Option<&str>, deprecated: bool) -> String {
    let mut lines: Vec<String> = text
        .map(|t| {
            t.trim()
                .lines()
                .map(|l| l.trim_end().replace("*/", "*\\/"))
                .collect()
        })
        .unwrap_or_default();
    if deprecated {
        lines.push("@deprecated".to_string());
    }
    match lines.as_slice() {
        [] => String::new(),
        [single] => format!("{pad}/** {single} */\n"),
        many => {
            let mut out = format!("{pad}/**\n");
            for line in many {
                if line.is_empty() {
                    let _ = writeln!(out, "{pad} *");
                } else {
                    let _ = writeln!(out, "{pad} * {line}");
                }
            }
            let _ = writeln!(out, "{pad} */");
            out
        }
    }
}

pub fn schema_doc(schema: &Json, pad: &str) -> String {
    doc_comment(
        pad,
        schema.get("description").and_then(Json::as_str),
        schema
            .get("deprecated")
            .and_then(Json::as_bool)
            .unwrap_or(false),
    )
}

pub fn render(schema: &Json, indent: usize) -> String {
    match schema {
        Json::Bool(false) => "never".to_string(),
        Json::Object(_) => render_object_schema(schema, indent),
        Json::Bool(true)
        | Json::Null
        | Json::Int(_)
        | Json::UInt(_)
        | Json::Float(_)
        | Json::String(_)
        | Json::Array(_) => "unknown".to_string(),
    }
}

fn render_object_schema(schema: &Json, indent: usize) -> String {
    if let Some(reference) = schema.get("$ref").and_then(Json::as_str) {
        return component_name(reference).map_or_else(|| "unknown".to_string(), |n| type_name(&n));
    }
    if let Some(value) = schema.get("const") {
        return literal(value);
    }
    if let Some(values) = schema.get("enum").and_then(Json::as_array) {
        return union(values.iter().map(literal).collect());
    }
    let own = schema
        .get("properties")
        .map(|_| render_object(schema, indent));
    for key in ["oneOf", "anyOf"] {
        if let Some(variants) = schema.get(key).and_then(Json::as_array) {
            let variants = union(variants.iter().map(|v| render(v, indent)).collect());
            return match &own {
                Some(own) => format!("{own} & ({variants})"),
                None => variants,
            };
        }
    }
    if let Some(parts) = schema.get("allOf").and_then(Json::as_array) {
        let parts: Vec<_> = own
            .into_iter()
            .chain(parts.iter().map(|p| wrap(&render(p, indent))))
            .collect();
        return parts.join(" & ");
    }
    let types = schema.type_names();
    if types.is_empty() {
        return if schema.get("properties").is_some() {
            render_object(schema, indent)
        } else {
            "unknown".to_string()
        };
    }
    union(
        types
            .into_iter()
            .map(|t| render_primitive(t, schema, indent))
            .collect(),
    )
}

fn render_primitive(type_name: &str, schema: &Json, indent: usize) -> String {
    match type_name {
        "string" if schema.get("format").and_then(Json::as_str) == Some("binary") => {
            "Blob".to_string()
        }
        "string" if is_date_format(schema) => "Date".to_string(),
        "string" => "string".to_string(),
        "integer" | "number" => "number".to_string(),
        "boolean" => "boolean".to_string(),
        "null" => "null".to_string(),
        "array" => render_array(schema, indent),
        "object" => render_object(schema, indent),
        _ => "unknown".to_string(),
    }
}

pub fn is_date_format(schema: &Json) -> bool {
    matches!(
        schema.get("format").and_then(Json::as_str),
        Some("date-time" | "date")
    )
}

fn render_array(schema: &Json, indent: usize) -> String {
    if let Some(prefix) = schema.get("prefixItems").and_then(Json::as_array) {
        let items: Vec<_> = prefix.iter().map(|p| render(p, indent)).collect();
        return format!("[{}]", items.join(", "));
    }
    let item = schema
        .get("items")
        .map_or_else(|| "unknown".to_string(), |i| render(i, indent));
    format!("{}[]", wrap(&item))
}

fn render_object(schema: &Json, indent: usize) -> String {
    let properties = schema.get("properties").and_then(Json::as_object);
    let additional = schema
        .get("additionalProperties")
        .filter(|a| !matches!(a, Json::Bool(false)));
    match (properties, additional) {
        (Some(props), _) if !props.is_empty() => {
            let required = schema.required_names();
            let pad = "  ".repeat(indent + 1);
            let mut out = String::from("{\n");
            for (name, prop) in props {
                let optional = if required.contains(&name.as_str()) {
                    ""
                } else {
                    "?"
                };
                out.push_str(&schema_doc(prop, &pad));
                let _ = writeln!(
                    out,
                    "{pad}{}{optional}: {};",
                    property_key(name),
                    render(prop, indent + 1)
                );
            }
            out.push_str(&"  ".repeat(indent));
            out.push('}');
            out
        }
        (_, Some(value)) => format!("Record<string, {}>", render(value, indent)),
        _ => "Record<string, unknown>".to_string(),
    }
}

fn literal(value: &Json) -> String {
    match value {
        Json::Null => "null".to_string(),
        Json::Bool(b) => b.to_string(),
        Json::Int(n) => n.to_string(),
        Json::UInt(n) => n.to_string(),
        Json::Float(n) => n.to_string(),
        Json::String(s) => string_literal(s),
        Json::Array(_) | Json::Object(_) => "unknown".to_string(),
    }
}

fn union(mut parts: Vec<String>) -> String {
    parts.dedup();
    match parts.len() {
        0 => "never".to_string(),
        1 => parts.remove(0),
        _ => parts
            .iter()
            .map(|p| wrap_function(p))
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

fn wrap(text: &str) -> String {
    if text.contains(' ') && !text.starts_with('{') {
        format!("({text})")
    } else {
        text.to_string()
    }
}

fn wrap_function(text: &str) -> String {
    if text.contains("=>") {
        format!("({text})")
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::to_domain_json;
    use serde_json::json;

    fn ts(value: serde_json::Value) -> String {
        render(&to_domain_json(value), 0)
    }

    #[test]
    fn renders_primitives_and_nullables() {
        assert_eq!(ts(json!({"type": "string"})), "string");
        assert_eq!(ts(json!({"type": ["integer", "null"]})), "number | null");
        assert_eq!(ts(json!(true)), "unknown");
    }

    #[test]
    fn renders_refs_enums_and_unions() {
        assert_eq!(ts(json!({"$ref": "#/components/schemas/User"})), "User");
        assert_eq!(ts(json!({"enum": ["a", "b"]})), r#""a" | "b""#);
        assert_eq!(ts(json!({"const": 1})), "1");
        assert_eq!(
            ts(json!({"oneOf": [{"type": "string"}, {"type": "null"}]})),
            "string | null"
        );
    }

    #[test]
    fn renders_binary_strings_as_blobs() {
        assert_eq!(
            ts(
                json!({"type": "string", "format": "binary", "contentMediaType": "application/octet-stream"})
            ),
            "Blob"
        );
        assert_eq!(
            ts(json!({"type": "array", "items": {"type": "string", "format": "binary"}})),
            "Blob[]"
        );
        assert_eq!(ts(json!({"type": "string", "format": "uuid"})), "string");
    }

    #[test]
    fn reserves_runtime_type_names() {
        assert_eq!(type_name("Socket"), "Socket_");
        assert_eq!(type_name("FormData"), "FormData_");
    }

    #[test]
    fn renders_arrays_and_tuples() {
        assert_eq!(
            ts(json!({"type": "array", "items": {"type": ["string", "null"]}})),
            "(string | null)[]"
        );
        assert_eq!(
            ts(json!({"type": "array", "prefixItems": [{"type": "string"}, {"type": "integer"}]})),
            "[string, number]"
        );
    }

    #[test]
    fn renders_objects_and_records() {
        let object = ts(json!({
            "type": "object",
            "properties": {"id": {"type": "integer"}, "nick-name": {"type": "string"}},
            "required": ["id"]
        }));
        assert_eq!(object, "{\n  id: number;\n  \"nick-name\"?: string;\n}");
        assert_eq!(
            ts(json!({"type": "object", "additionalProperties": {"type": "boolean"}})),
            "Record<string, boolean>"
        );
    }

    #[test]
    fn renders_property_docs() {
        let object = ts(json!({
            "type": "object",
            "properties": {"id": {"type": "integer", "description": "Primary key", "deprecated": true}},
            "required": ["id"]
        }));
        assert_eq!(
            object,
            "{\n  /**\n   * Primary key\n   * @deprecated\n   */\n  id: number;\n}"
        );
        assert_eq!(doc_comment("", Some("a */ b"), false), "/** a *\\/ b */\n");
    }

    #[test]
    fn sanitizes_type_names() {
        assert_eq!(type_name("Page_for_User"), "Page_for_User");
        assert_eq!(type_name("Vec<u8>"), "Vec_3Cu8_3E");
        assert_ne!(type_name("Vec<u8>"), type_name("Vec_u8_"));
        assert_eq!(type_name("Client"), "Client_");
        assert_eq!(type_name("Response"), "Response_");
        assert_eq!(type_name("1st"), "_1st");
    }
}
