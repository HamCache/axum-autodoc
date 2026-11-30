use crate::domain::{Document, SerializeError, SpecSerializer};

#[derive(Debug, Clone, Copy, Default)]
pub struct JsonSpecSerializer;

impl SpecSerializer for JsonSpecSerializer {
    fn serialize(&self, document: &Document) -> Result<String, SerializeError> {
        ::serde_json::to_string_pretty(document).map_err(|e| SerializeError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Info;

    #[test]
    fn writes_openapi_json() {
        let json = JsonSpecSerializer.serialize(&Document::new(Info::default()));
        let value: ::serde_json::Value = ::serde_json::from_str(&json.unwrap()).unwrap();
        assert_eq!(value["openapi"], "3.2.0");
        assert_eq!(value["info"]["title"], "API");
    }
}
