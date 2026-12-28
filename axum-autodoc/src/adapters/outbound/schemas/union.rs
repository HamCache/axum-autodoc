use super::merge::encode_ref_name;
use super::{COMPONENTS_PREFIX, SchemaRegistry, Schemas};
use crate::domain::{Endpoint, EndpointMeta, Json, component_name};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Default)]
pub struct Composition {
    pub endpoints: Vec<Endpoint>,
    pub components: BTreeMap<String, Json>,
    pub pinned: BTreeSet<String>,
    minted: BTreeMap<String, String>,
    namespaces: Vec<Namespace>,
}

#[derive(Debug, Clone)]
struct Namespace {
    registry: SchemaRegistry,
    mapping: BTreeMap<String, String>,
}

impl Composition {
    pub fn localize(&self, part: usize, meta: &mut EndpointMeta) {
        let Some(namespace) = self.namespaces.get(part) else {
            return;
        };
        meta.for_each_schema_mut(|schema| {
            namespace.registry.rewrite(schema);
            schema.rewrite_refs(&|reference| renamed(&namespace.mapping, reference));
        });
    }
}

impl Schemas {
    pub fn compose<'a>(
        parts: impl IntoIterator<Item = (&'a Schemas, &'a [Endpoint], &'a [Json])>,
    ) -> Composition {
        let mut composition = Composition::default();
        for (schemas, endpoints, models) in parts {
            let mut registry = schemas.registry();
            let components = registry.take_components();
            let mut endpoints = endpoints.to_vec();
            for endpoint in &mut endpoints {
                endpoint
                    .operation
                    .for_each_schema_mut(|schema| registry.rewrite(schema));
                endpoint
                    .meta
                    .for_each_schema_mut(|schema| registry.rewrite(schema));
            }
            let pinned: Vec<String> = models
                .iter()
                .filter_map(|model| {
                    let mut model = model.clone();
                    registry.rewrite(&mut model);
                    model
                        .get("$ref")
                        .and_then(Json::as_str)
                        .and_then(component_name)
                })
                .collect();
            let mapping = absorb(&mut composition, components, endpoints, &pinned);
            composition.namespaces.push(Namespace { registry, mapping });
        }
        composition
    }
}

fn absorb(
    composition: &mut Composition,
    components: BTreeMap<String, Json>,
    mut endpoints: Vec<Endpoint>,
    pinned: &[String],
) -> BTreeMap<String, String> {
    let mapping = resolve(&components, &composition.components, &composition.minted);
    let rename = |reference: &str| renamed(&mapping, reference);
    for endpoint in &mut endpoints {
        endpoint
            .operation
            .for_each_schema_mut(|schema| schema.rewrite_refs(&rename));
        endpoint
            .meta
            .for_each_schema_mut(|schema| schema.rewrite_refs(&rename));
    }
    for (name, mut schema) in components {
        schema.rewrite_refs(&rename);
        let target = mapping.get(&name).cloned().unwrap_or_else(|| name.clone());
        if target != name && !composition.components.contains_key(&target) {
            composition.minted.insert(target.clone(), name);
        }
        composition.components.entry(target).or_insert(schema);
    }
    composition.pinned.extend(
        pinned
            .iter()
            .map(|name| mapping.get(name).cloned().unwrap_or_else(|| name.clone())),
    );
    composition.endpoints.extend(endpoints);
    mapping
}

fn renamed(mapping: &BTreeMap<String, String>, reference: &str) -> Option<String> {
    let name = component_name(reference)?;
    let target = mapping.get(&name).filter(|target| **target != name)?;
    Some(format!("{COMPONENTS_PREFIX}{}", encode_ref_name(target)))
}

fn resolve(
    group: &BTreeMap<String, Json>,
    united: &BTreeMap<String, Json>,
    minted: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut mapping: BTreeMap<String, String> = group
        .keys()
        .map(|name| (name.clone(), name.clone()))
        .collect();
    let mut claims: HashMap<String, usize> = group.keys().map(|name| (name.clone(), 1)).collect();
    for _ in 0..=group.len() + 1 {
        let mut changed = false;
        for (name, schema) in group {
            let moves = schema
                .refs()
                .into_iter()
                .any(|reference| renamed(&mapping, reference).is_some());
            let rewritten = if moves {
                let mut copy = schema.clone();
                copy.rewrite_refs(&|reference| renamed(&mapping, reference));
                Cow::Owned(copy)
            } else {
                Cow::Borrowed(schema)
            };
            let target = pick(name, &rewritten, &mapping, &claims, united, minted);
            if mapping.get(name) != Some(&target) {
                if let Some(previous) = mapping.insert(name.clone(), target.clone())
                    && let Some(count) = claims.get_mut(&previous)
                {
                    *count -= 1;
                }
                *claims.entry(target).or_default() += 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    mapping
}

fn pick(
    name: &str,
    rewritten: &Json,
    mapping: &BTreeMap<String, String>,
    claims: &HashMap<String, usize>,
    united: &BTreeMap<String, Json>,
    minted: &BTreeMap<String, String>,
) -> String {
    let current = mapping.get(name).map_or(name, String::as_str);
    let as_named = |candidate: &str| -> Cow<'_, Json> {
        if candidate == current {
            return Cow::Borrowed(rewritten);
        }
        let mut schema = rewritten.clone();
        schema.rewrite_refs(&|reference| {
            (component_name(reference)? == current)
                .then(|| format!("{COMPONENTS_PREFIX}{}", encode_ref_name(candidate)))
        });
        Cow::Owned(schema)
    };
    let identical = std::iter::once(name)
        .chain(
            minted
                .iter()
                .filter(|(_, origin)| origin.as_str() == name)
                .map(|(minted, _)| minted.as_str()),
        )
        .find(|existing| {
            united
                .get(*existing)
                .is_some_and(|schema| *schema == *as_named(existing))
        });
    if let Some(existing) = identical {
        return existing.to_string();
    }
    let own_claim = |candidate: &str| usize::from(current == candidate);
    let candidates = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name}{n}")));
    for candidate in candidates {
        let claimed = claims.get(&candidate).copied().unwrap_or(0) > own_claim(&candidate);
        if !united.contains_key(&candidate) && !claimed {
            return candidate;
        }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod first {
        use schemars::JsonSchema;

        #[derive(JsonSchema)]
        #[allow(dead_code)]
        pub struct Pet {
            pub name: String,
        }
    }

    mod second {
        use schemars::JsonSchema;

        #[derive(JsonSchema)]
        #[allow(dead_code)]
        pub struct Pet {
            pub id: u32,
        }
    }

    mod third {
        use schemars::JsonSchema;

        #[derive(JsonSchema)]
        #[allow(dead_code)]
        pub struct Pet {
            pub tag: bool,
        }
    }

    fn string_schema() -> Json {
        crate::adapters::outbound::schemas::to_domain_json(serde_json::json!({"type": "string"}))
    }

    fn property(schema: &Json, name: &str) -> bool {
        schema.get("properties").and_then(|p| p.get(name)).is_some()
    }

    fn integer_schema() -> Json {
        crate::adapters::outbound::schemas::to_domain_json(serde_json::json!({"type": "integer"}))
    }

    #[test]
    fn colliding_names_take_the_next_free_suffix_in_visit_order() {
        let mut one = Schemas::new();
        one.output::<first::Pet>();
        let mut two = Schemas::new();
        two.output::<second::Pet>();
        let mut three = Schemas::new();
        three.output::<third::Pet>();
        let none: &[Endpoint] = &[];
        let models: &[Json] = &[];
        let composition = Schemas::compose([
            (&one, none, models),
            (&two, none, models),
            (&three, none, models),
        ]);
        let names: Vec<_> = composition.components.keys().cloned().collect();
        assert_eq!(names, vec!["Pet", "Pet2", "Pet3"]);
        assert!(property(&composition.components["Pet2"], "id"));
        assert!(property(&composition.components["Pet3"], "tag"));
    }

    #[test]
    fn a_name_claimed_by_another_in_the_group_is_skipped() {
        let group = BTreeMap::from([
            ("A".to_string(), string_schema()),
            ("A2".to_string(), string_schema()),
        ]);
        let united = BTreeMap::from([("A".to_string(), integer_schema())]);
        let mapping = resolve(&group, &united, &BTreeMap::new());
        assert_eq!(mapping["A"], "A3");
        assert_eq!(mapping["A2"], "A2");
    }

    #[test]
    fn an_identical_united_schema_is_reused() {
        let group = BTreeMap::from([("A".to_string(), string_schema())]);
        let united = BTreeMap::from([("A".to_string(), string_schema())]);
        let mapping = resolve(&group, &united, &BTreeMap::new());
        assert_eq!(mapping["A"], "A");
    }
}
