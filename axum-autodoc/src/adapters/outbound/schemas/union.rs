use super::merge::encode_ref_name;
use super::{SchemaRegistry, Schemas, COMPONENTS_PREFIX};
use crate::domain::{component_name, Endpoint, EndpointMeta, Json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct Composition {
    pub endpoints: Vec<Endpoint>,
    pub components: BTreeMap<String, Json>,
    pub pinned: BTreeSet<String>,
    minted: BTreeMap<String, String>,
    namespaces: Vec<Namespace>,
}

#[derive(Debug)]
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
            let registry = schemas.registry();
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
            let mapping = absorb(
                &mut composition,
                registry.clone().into_components(),
                endpoints,
                &pinned,
            );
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
    for _ in 0..=group.len() + 1 {
        let mut changed = false;
        for (name, schema) in group {
            let mut rewritten = schema.clone();
            rewritten.rewrite_refs(&|reference| renamed(&mapping, reference));
            let target = pick(name, &rewritten, &mapping, united, minted);
            if mapping.get(name) != Some(&target) {
                mapping.insert(name.clone(), target);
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
    united: &BTreeMap<String, Json>,
    minted: &BTreeMap<String, String>,
) -> String {
    let current = mapping.get(name).map_or(name, String::as_str);
    let as_named = |candidate: &str| -> Json {
        let mut schema = rewritten.clone();
        if candidate != current {
            schema.rewrite_refs(&|reference| {
                (component_name(reference)? == current)
                    .then(|| format!("{COMPONENTS_PREFIX}{}", encode_ref_name(candidate)))
            });
        }
        schema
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
                .is_some_and(|schema| *schema == as_named(existing))
        });
    if let Some(existing) = identical {
        return existing.to_string();
    }
    let candidates = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name}{n}")));
    for candidate in candidates {
        let claimed = mapping
            .iter()
            .any(|(other, target)| other != name && *target == candidate);
        if !united.contains_key(&candidate) && !claimed {
            return candidate;
        }
    }
    name.to_string()
}
