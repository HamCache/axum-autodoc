use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Float(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn object<K: Into<String>>(entries: impl IntoIterator<Item = (K, Json)>) -> Self {
        Self::Object(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn type_names(&self) -> Vec<&str> {
        match self.get("type") {
            Some(Self::String(t)) => vec![t.as_str()],
            Some(Self::Array(ts)) => ts.iter().filter_map(Json::as_str).collect(),
            _ => Vec::new(),
        }
    }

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

    pub fn required_names(&self) -> Vec<&str> {
        self.get("required")
            .and_then(Json::as_array)
            .map(|names| names.iter().filter_map(Json::as_str).collect())
            .unwrap_or_default()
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
