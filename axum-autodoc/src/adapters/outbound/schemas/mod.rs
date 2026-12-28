mod merge;
mod union;

pub use union::Composition;

use crate::domain::Json;
use merge::{encode_ref_name, merge};
use schemars::JsonSchema;
use schemars::generate::{SchemaGenerator, SchemaSettings};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

const INPUT_PATH: &str = "/x-autodoc-input";
const OUTPUT_PATH: &str = "/x-autodoc-output";
const COMPONENTS_PREFIX: &str = "#/components/schemas/";

pub struct Schemas {
    input: SchemaGenerator,
    output: SchemaGenerator,
}

impl std::fmt::Debug for Schemas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Schemas")
            .field("input", &self.input.definitions().len())
            .field("output", &self.output.definitions().len())
            .finish()
    }
}

impl Default for Schemas {
    fn default() -> Self {
        Self::new()
    }
}

fn generator(settings: SchemaSettings, path: &str) -> SchemaGenerator {
    settings
        .with(|s| {
            s.definitions_path = path.to_string().into();
            s.meta_schema = None;
        })
        .into_generator()
}

fn reconfigured(
    current: &SchemaGenerator,
    path: &str,
    contract: fn(SchemaSettings) -> SchemaSettings,
    configure: &dyn Fn(&mut SchemaSettings),
) -> SchemaGenerator {
    let mut settings = current.settings().clone();
    configure(&mut settings);
    generator(contract(settings), path)
}

impl Schemas {
    pub fn configure(&mut self, configure: &dyn Fn(&mut SchemaSettings)) {
        self.input = reconfigured(
            &self.input,
            INPUT_PATH,
            SchemaSettings::for_deserialize,
            configure,
        );
        self.output = reconfigured(
            &self.output,
            OUTPUT_PATH,
            SchemaSettings::for_serialize,
            configure,
        );
    }

    pub fn is_empty(&self) -> bool {
        self.input.definitions().is_empty() && self.output.definitions().is_empty()
    }

    pub fn fresh(&self) -> Self {
        Self {
            input: generator(self.input.settings().clone(), INPUT_PATH),
            output: generator(self.output.settings().clone(), OUTPUT_PATH),
        }
    }

    pub fn new() -> Self {
        Self {
            input: generator(SchemaSettings::draft2020_12().for_deserialize(), INPUT_PATH),
            output: generator(SchemaSettings::draft2020_12().for_serialize(), OUTPUT_PATH),
        }
    }

    pub fn input<T: JsonSchema + ?Sized>(&mut self) -> Json {
        to_domain_json(self.input.subschema_for::<T>().to_value())
    }

    pub fn output<T: JsonSchema + ?Sized>(&mut self) -> Json {
        to_domain_json(self.output.subschema_for::<T>().to_value())
    }

    pub fn inline_input<T: JsonSchema + ?Sized>(&mut self) -> Json {
        to_domain_json(T::json_schema(&mut self.input).to_value())
    }

    pub fn input_definition(&self, reference: &str) -> Option<Json> {
        let encoded = reference
            .strip_prefix('#')?
            .strip_prefix(INPUT_PATH)?
            .strip_prefix('/')?;
        self.input
            .definitions()
            .iter()
            .find(|(name, _)| encode_ref_name(name) == encoded)
            .map(|(_, schema)| to_domain_json(schema.clone()))
    }

    pub fn registry(&self) -> SchemaRegistry {
        let collect = |generator: &SchemaGenerator| -> BTreeMap<String, Json> {
            generator
                .clone()
                .take_definitions(true)
                .into_iter()
                .map(|(name, schema)| (name, to_domain_json(schema)))
                .collect()
        };
        merge(collect(&self.input), collect(&self.output))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchemaRegistry {
    components: BTreeMap<String, Json>,
    input_names: BTreeMap<String, String>,
    output_names: BTreeMap<String, String>,
    input_index: HashMap<String, String>,
    output_index: HashMap<String, String>,
}

pub(super) fn index_of(names: &BTreeMap<String, String>) -> HashMap<String, String> {
    let mut index = HashMap::with_capacity(names.len());
    for (raw, target) in names {
        index
            .entry(encode_ref_name(raw))
            .or_insert_with(|| format!("{COMPONENTS_PREFIX}{}", encode_ref_name(target)));
    }
    index
}

impl SchemaRegistry {
    pub(super) fn new(
        components: BTreeMap<String, Json>,
        input_names: BTreeMap<String, String>,
        output_names: BTreeMap<String, String>,
    ) -> Self {
        Self {
            components,
            input_index: index_of(&input_names),
            output_index: index_of(&output_names),
            input_names,
            output_names,
        }
    }

    pub(super) fn take_components(&mut self) -> BTreeMap<String, Json> {
        std::mem::take(&mut self.components)
    }

    #[cfg(test)]
    pub fn components(&self) -> &BTreeMap<String, Json> {
        &self.components
    }

    pub fn rewrite(&self, schema: &mut Json) {
        schema.rewrite_refs(&|reference| self.resolve(reference));
    }

    fn resolve(&self, reference: &str) -> Option<String> {
        let lookup = |prefix: &str, index: &HashMap<String, String>| {
            let encoded = reference
                .strip_prefix('#')?
                .strip_prefix(prefix)?
                .strip_prefix('/')?;
            index.get(encoded).cloned()
        };
        lookup(INPUT_PATH, &self.input_index).or_else(|| lookup(OUTPUT_PATH, &self.output_index))
    }
}

pub fn to_domain_json(value: Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(b),
        Value::Number(n) => n
            .as_i64()
            .map(Json::Int)
            .or_else(|| n.as_u64().map(Json::UInt))
            .or_else(|| n.as_f64().map(Json::Float))
            .unwrap_or(Json::Null),
        Value::String(s) => Json::String(s),
        Value::Array(items) => Json::Array(items.into_iter().map(to_domain_json).collect()),
        Value::Object(map) => Json::Object(
            map.into_iter()
                .map(|(k, v)| (k, to_domain_json(v)))
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Pet {
        name: String,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Profile {
        nickname: Option<String>,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Account {
        profile: Profile,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct ATop {
        mid: BMid,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct BMid {
        leaf: CLeaf,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    struct CLeaf {
        note: Option<String>,
    }

    fn resolved(registry: &SchemaRegistry, mut schema: Json) -> Json {
        registry.rewrite(&mut schema);
        schema
    }

    #[test]
    fn identical_schemas_share_one_component() {
        let mut schemas = Schemas::new();
        let input = schemas.input::<Vec<Pet>>();
        let output = schemas.output::<Pet>();
        let registry = schemas.registry();
        assert_eq!(
            registry.components().keys().collect::<Vec<_>>(),
            vec!["Pet"]
        );
        assert_eq!(
            resolved(&registry, input)
                .get("items")
                .and_then(|i| i.get("$ref")),
            Some(&Json::string("#/components/schemas/Pet"))
        );
        assert_eq!(
            resolved(&registry, output).get("$ref"),
            Some(&Json::string("#/components/schemas/Pet"))
        );
    }

    #[test]
    fn output_options_are_required_and_nullable() {
        let mut schemas = Schemas::new();
        schemas.input::<Profile>();
        schemas.output::<Profile>();
        let registry = schemas.registry();
        let output = &registry.components()["Profile"];
        let input = &registry.components()["ProfileInput"];
        assert_eq!(output.required_names(), vec!["nickname"]);
        assert_eq!(input.required_names(), Vec::<&str>::new());
    }

    #[test]
    fn parents_of_differing_schemas_are_split_too() {
        let mut schemas = Schemas::new();
        let input = schemas.input::<Account>();
        let output = schemas.output::<Account>();
        let registry = schemas.registry();
        let names: Vec<_> = registry.components().keys().cloned().collect();
        assert_eq!(
            names,
            vec!["Account", "AccountInput", "Profile", "ProfileInput"]
        );
        assert_eq!(
            resolved(&registry, input).get("$ref"),
            Some(&Json::string("#/components/schemas/AccountInput"))
        );
        assert_eq!(
            resolved(&registry, output).get("$ref"),
            Some(&Json::string("#/components/schemas/Account"))
        );
        let account_input = &registry.components()["AccountInput"];
        assert_eq!(
            account_input.refs(),
            vec!["#/components/schemas/ProfileInput"]
        );
    }

    fn json(value: Value) -> Json {
        to_domain_json(value)
    }

    #[test]
    fn index_maps_encoded_names_to_encoded_component_refs() {
        let names = BTreeMap::from([
            ("a/b".to_string(), "a/bInput".to_string()),
            ("Vec<u8>".to_string(), "Vec<u8>".to_string()),
        ]);
        assert_eq!(
            index_of(&names),
            HashMap::from([
                (
                    "a~1b".to_string(),
                    "#/components/schemas/a~1bInput".to_string()
                ),
                (
                    "Vec%3Cu8%3E".to_string(),
                    "#/components/schemas/Vec%3Cu8%3E".to_string()
                ),
            ])
        );
    }

    #[test]
    fn names_with_close_encodings_resolve_to_their_own_targets() {
        let input = BTreeMap::from([
            (
                "a/b".to_string(),
                json(serde_json::json!({"type": "string"})),
            ),
            (
                "a~1b".to_string(),
                json(serde_json::json!({"type": "string"})),
            ),
            (
                "a%2Fb".to_string(),
                json(serde_json::json!({"type": "string"})),
            ),
        ]);
        let output = BTreeMap::from([
            (
                "a/b".to_string(),
                json(serde_json::json!({"type": "integer"})),
            ),
            (
                "a~1b".to_string(),
                json(serde_json::json!({"type": "integer"})),
            ),
            (
                "a%2Fb".to_string(),
                json(serde_json::json!({"type": "integer"})),
            ),
        ]);
        let registry = merge(input, output);
        let target = |path: &str| {
            let mut schema = json(serde_json::json!({"$ref": path}));
            registry.rewrite(&mut schema);
            schema
                .get("$ref")
                .and_then(Json::as_str)
                .map(str::to_string)
        };
        assert_eq!(
            target("#/x-autodoc-input/a~1b").as_deref(),
            Some("#/components/schemas/a~1bInput")
        );
        assert_eq!(
            target("#/x-autodoc-input/a~01b").as_deref(),
            Some("#/components/schemas/a~01bInput")
        );
        assert_eq!(
            target("#/x-autodoc-input/a%252Fb").as_deref(),
            Some("#/components/schemas/a%252FbInput")
        );
        assert_eq!(
            target("#/x-autodoc-output/a~01b").as_deref(),
            Some("#/components/schemas/a~01b")
        );
        assert_eq!(
            target("#/x-autodoc-input/missing").as_deref(),
            Some("#/x-autodoc-input/missing")
        );
    }

    #[test]
    fn taking_components_leaves_the_names_resolving() {
        let mut schemas = Schemas::new();
        let input = schemas.input::<Pet>();
        let mut registry = schemas.registry();
        let taken = registry.take_components();
        assert_eq!(taken.keys().collect::<Vec<_>>(), vec!["Pet"]);
        assert!(registry.components().is_empty());
        assert_eq!(
            resolved(&registry, input).get("$ref"),
            Some(&Json::string("#/components/schemas/Pet"))
        );
    }

    #[test]
    fn a_differing_leaf_splits_every_ancestor_however_the_names_sort() {
        let mut schemas = Schemas::new();
        schemas.input::<ATop>();
        schemas.output::<ATop>();
        let registry = schemas.registry();
        let names: Vec<_> = registry.components().keys().cloned().collect();
        assert_eq!(
            names,
            vec![
                "ATop",
                "ATopInput",
                "BMid",
                "BMidInput",
                "CLeaf",
                "CLeafInput"
            ]
        );
    }

    #[test]
    fn inline_returns_object_schema() {
        let mut schemas = Schemas::new();
        assert!(schemas.inline_input::<Pet>().get("properties").is_some());
    }

    #[test]
    fn converts_numbers() {
        let value = serde_json::json!([1, -1, 1.5, u64::MAX]);
        assert_eq!(
            to_domain_json(value),
            Json::Array(vec![
                Json::Int(1),
                Json::Int(-1),
                Json::Float(1.5),
                Json::UInt(u64::MAX)
            ])
        );
    }
}
