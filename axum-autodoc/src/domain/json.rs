use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A JSON value, the form schemas and examples take in a `Document`.
///
/// Keys of an `Object` stay sorted, so a document serializes the same way every time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// An integer that fits in `i64`.
    Int(i64),
    /// A non-negative integer too large for `i64`.
    UInt(u64),
    /// A number with a fraction or exponent.
    Float(f64),
    /// A string.
    String(String),
    /// An array.
    Array(Vec<Json>),
    /// An object, keys sorted.
    Object(BTreeMap<String, Json>),
}

impl Json {
    /// Builds an `Object` from key and value pairs.
    pub fn object<K: Into<String>>(entries: impl IntoIterator<Item = (K, Json)>) -> Self {
        Self::Object(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// Builds a `String` value.
    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    /// The member `key` of an `Object`; `None` for any other value or a missing key.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(map) => map.get(key),
            _ => None,
        }
    }

    /// The text of a `String` value; `None` for any other value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// The items of an `Array` value; `None` for any other value.
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The members of an `Object` value; `None` for any other value.
    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The value of a `Bool`; `None` for any other value.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The names in a schema's `type`, whether it is one string or an array of strings. Empty when `type` is missing.
    pub fn type_names(&self) -> Vec<&str> {
        match self.get("type") {
            Some(Self::String(t)) => vec![t.as_str()],
            Some(Self::Array(ts)) => ts.iter().filter_map(Json::as_str).collect(),
            _ => Vec::new(),
        }
    }

    /// Rewrites every `$ref` in the value, walking arrays and objects. `rewrite` receives the reference and returns its replacement, or `None` to keep it.
    pub fn rewrite_refs(&mut self, rewrite: &dyn Fn(&str) -> Option<String>) {
        match self {
            Self::Object(map) => {
                for (key, value) in map.iter_mut() {
                    match (key.as_str(), value) {
                        ("$ref", Self::String(reference)) => {
                            if let Some(updated) = rewrite(reference) {
                                *reference = updated;
                            }
                        }
                        (_, value) => value.rewrite_refs(rewrite),
                    }
                }
            }
            Self::Array(items) => {
                for item in items {
                    item.rewrite_refs(rewrite);
                }
            }
            Self::Null
            | Self::Bool(_)
            | Self::Int(_)
            | Self::UInt(_)
            | Self::Float(_)
            | Self::String(_) => {}
        }
    }

    /// Every `$ref` target in the value, in walk order.
    pub fn refs(&self) -> Vec<&str> {
        let mut found = Vec::new();
        self.collect_refs(&mut found);
        found
    }

    fn collect_refs<'a>(&'a self, found: &mut Vec<&'a str>) {
        match self {
            Self::Object(map) => {
                for (key, value) in map {
                    match (key.as_str(), value) {
                        ("$ref", Self::String(reference)) => found.push(reference),
                        (_, value) => value.collect_refs(found),
                    }
                }
            }
            Self::Array(items) => {
                for item in items {
                    item.collect_refs(found);
                }
            }
            Self::Null
            | Self::Bool(_)
            | Self::Int(_)
            | Self::UInt(_)
            | Self::Float(_)
            | Self::String(_) => {}
        }
    }

    /// The names in a schema's `required` array; empty when it is missing.
    pub fn required_names(&self) -> Vec<&str> {
        self.get("required")
            .and_then(Json::as_array)
            .map(|names| names.iter().filter_map(Json::as_str).collect())
            .unwrap_or_default()
    }
}

const OPENAPI_3_0_DROPPED: [&str; 22] = [
    "$schema",
    "$id",
    "$anchor",
    "$dynamicRef",
    "$dynamicAnchor",
    "$vocabulary",
    "$comment",
    "$defs",
    "definitions",
    "prefixItems",
    "contains",
    "minContains",
    "maxContains",
    "patternProperties",
    "propertyNames",
    "unevaluatedProperties",
    "unevaluatedItems",
    "dependentRequired",
    "dependentSchemas",
    "dependencies",
    "contentSchema",
    "contentMediaType",
];

const OPENAPI_3_0_CONDITIONALS: [&str; 3] = ["if", "then", "else"];

const OCTET_STREAM: &str = "application/octet-stream";

fn is_null_schema(schema: &Json) -> bool {
    schema
        .as_object()
        .is_some_and(|map| map.len() == 1 && schema.type_names() == ["null"])
}

fn number(value: &Json) -> Option<f64> {
    match value {
        #[expect(clippy::cast_precision_loss, reason = "bounds are compared as doubles")]
        Json::Int(n) => Some(*n as f64),
        #[expect(clippy::cast_precision_loss, reason = "bounds are compared as doubles")]
        Json::UInt(n) => Some(*n as f64),
        Json::Float(n) => Some(*n),
        _ => None,
    }
}

fn downgrade_bound(
    map: &mut BTreeMap<String, Json>,
    inclusive: &str,
    exclusive: &str,
    upper: bool,
) {
    let Some(bound) = map.get(exclusive).filter(|v| number(v).is_some()).cloned() else {
        return;
    };
    let limit = number(&bound).unwrap_or_default();
    let kept = map
        .get(inclusive)
        .and_then(number)
        .is_some_and(|own| if upper { own < limit } else { own > limit });
    if kept {
        map.remove(exclusive);
    } else {
        map.insert(inclusive.to_string(), bound);
        map.insert(exclusive.to_string(), Json::Bool(true));
    }
}

fn downgrade_type(map: &mut BTreeMap<String, Json>) {
    let Some(declared) = map.remove("type") else {
        return;
    };
    let names: Vec<String> = match &declared {
        Json::String(name) => vec![name.clone()],
        Json::Array(items) => items
            .iter()
            .filter_map(Json::as_str)
            .map(String::from)
            .collect(),
        _ => {
            map.insert("type".to_string(), declared);
            return;
        }
    };
    let nullable = names.iter().any(|name| name == "null");
    let mut others: Vec<String> = Vec::new();
    for name in names.into_iter().filter(|name| name != "null") {
        if !others.contains(&name) {
            others.push(name);
        }
    }
    if nullable {
        map.insert("nullable".to_string(), Json::Bool(true));
    }
    match others.as_slice() {
        [] => {
            map.entry("enum".to_string())
                .or_insert_with(|| Json::Array(vec![Json::Null]));
        }
        [single] => {
            map.insert("type".to_string(), Json::string(single.as_str()));
        }
        _ => {
            if nullable {
                map.remove("nullable");
            }
            let branches = others
                .iter()
                .map(|name| {
                    let mut branch = vec![("type", Json::string(name.as_str()))];
                    if nullable {
                        branch.push(("nullable", Json::Bool(true)));
                    }
                    Json::object(branch)
                })
                .collect();
            let union = Json::object([("anyOf", Json::Array(branches))]);
            if map.contains_key("anyOf") {
                match map
                    .entry("allOf".to_string())
                    .or_insert_with(|| Json::Array(Vec::new()))
                {
                    Json::Array(all) => all.push(union),
                    other => *other = Json::Array(vec![union]),
                }
            } else if let Json::Object(inner) = union {
                map.extend(inner);
            }
        }
    }
}

fn downgrade_null_branches(map: &mut BTreeMap<String, Json>) {
    for keyword in ["anyOf", "oneOf"] {
        let Some(Json::Array(branches)) = map.get_mut(keyword) else {
            continue;
        };
        let before = branches.len();
        branches.retain(|branch| !is_null_schema(branch));
        if branches.len() == before {
            continue;
        }
        let emptied = branches.is_empty();
        map.insert("nullable".to_string(), Json::Bool(true));
        if emptied {
            map.remove(keyword);
            map.entry("enum".to_string())
                .or_insert_with(|| Json::Array(vec![Json::Null]));
        }
    }
}

fn downgrade_content(map: &mut BTreeMap<String, Json>) {
    let encoding = map.remove("contentEncoding");
    let media = map.get("contentMediaType").and_then(Json::as_str);
    let format = match (encoding.as_ref().and_then(Json::as_str), media) {
        (Some("base64"), _) => Some("byte"),
        (None, Some(OCTET_STREAM)) => Some("binary"),
        _ => None,
    };
    if let Some(format) = format {
        map.entry("format".to_string())
            .or_insert_with(|| Json::string(format));
    }
}

impl Json {
    pub(crate) fn downgraded_to_openapi_3_0(&self) -> Json {
        match self {
            Self::Bool(true) => Self::Object(BTreeMap::new()),
            Self::Bool(false) => Self::object([("not", Self::Object(BTreeMap::new()))]),
            Self::Object(map) => Self::Object(downgrade_object(map)),
            other => other.clone(),
        }
    }
}

fn downgrade_object(source: &BTreeMap<String, Json>) -> BTreeMap<String, Json> {
    let mut map = source.clone();
    for keyword in OPENAPI_3_0_CONDITIONALS {
        map.remove(keyword);
    }
    downgrade_content(&mut map);
    for keyword in OPENAPI_3_0_DROPPED {
        map.remove(keyword);
    }
    downgrade_null_branches(&mut map);
    downgrade_children(&mut map);
    if let Some(constant) = map.remove("const") {
        map.insert("enum".to_string(), Json::Array(vec![constant]));
    }
    if let Some(Json::Array(examples)) = map.remove("examples")
        && let Some(first) = examples.into_iter().next()
    {
        map.entry("example".to_string()).or_insert(first);
    }
    downgrade_bound(&mut map, "minimum", "exclusiveMinimum", false);
    downgrade_bound(&mut map, "maximum", "exclusiveMaximum", true);
    downgrade_type(&mut map);
    if map.get("type").and_then(Json::as_str) == Some("array") {
        map.entry("items".to_string())
            .or_insert_with(|| Json::Object(BTreeMap::new()));
    }
    if map.len() > 1
        && let Some(reference) = map.remove("$ref")
    {
        let target = Json::object([("$ref", reference)]);
        match map
            .entry("allOf".to_string())
            .or_insert_with(|| Json::Array(Vec::new()))
        {
            Json::Array(all) => all.insert(0, target),
            other => *other = Json::Array(vec![target]),
        }
    }
    map
}

fn downgrade_children(map: &mut BTreeMap<String, Json>) {
    if let Some(Json::Object(properties)) = map.get_mut("properties") {
        for value in properties.values_mut() {
            *value = value.downgraded_to_openapi_3_0();
        }
    }
    if let Some(value) = map.get_mut("additionalProperties")
        && matches!(value, Json::Object(_))
    {
        *value = value.downgraded_to_openapi_3_0();
    }
    if matches!(map.get("items"), Some(Json::Array(_))) {
        map.remove("items");
    }
    for keyword in ["items", "not"] {
        if let Some(value) = map.get_mut(keyword) {
            *value = value.downgraded_to_openapi_3_0();
        }
    }
    for keyword in ["allOf", "anyOf", "oneOf"] {
        if let Some(Json::Array(branches)) = map.get_mut(keyword) {
            for branch in branches {
                *branch = branch.downgraded_to_openapi_3_0();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_single_and_multiple_types() {
        let single = Json::object([("type", Json::string("string"))]);
        let multiple = Json::object([(
            "type",
            Json::Array(vec![Json::string("integer"), Json::string("null")]),
        )]);
        assert_eq!(single.type_names(), vec!["string"]);
        assert_eq!(multiple.type_names(), vec!["integer", "null"]);
    }

    #[test]
    fn rewrites_and_collects_nested_refs() {
        let mut schema = Json::object([(
            "items",
            Json::Array(vec![Json::object([("$ref", Json::string("#/a/User"))])]),
        )]);
        schema.rewrite_refs(&|r| r.strip_prefix("#/a/").map(|n| format!("#/b/{n}")));
        assert_eq!(schema.refs(), vec!["#/b/User"]);
    }

    #[test]
    fn reads_required_names() {
        let schema = Json::object([("required", Json::Array(vec![Json::string("id")]))]);
        assert_eq!(schema.required_names(), vec!["id"]);
        assert_eq!(Json::Null.required_names(), Vec::<&str>::new());
    }
}
