use super::{COMPONENTS_PREFIX, INPUT_PATH, OUTPUT_PATH, SchemaRegistry};
use crate::domain::Json;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub fn encode_ref_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        match byte {
            b'~' => out.push_str("~0"),
            b'/' => out.push_str("~1"),
            b'!' | b'$' | b'&'..=b';' | b'=' | b'?'..=b'Z' | b'_' | b'a'..=b'z' => {
                out.push(char::from(byte));
            }
            other => {
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

fn neutral(schema: &Json, names: &BTreeMap<String, String>, path: &str) -> Json {
    let mut copy = schema.clone();
    copy.rewrite_refs(&|reference| {
        let encoded = reference
            .strip_prefix('#')?
            .strip_prefix(path)?
            .strip_prefix('/')?;
        names
            .get(encoded)
            .map(|raw| format!("{COMPONENTS_PREFIX}{}", encode_ref_name(raw)))
    });
    copy
}

fn referenced(schema: &Json) -> BTreeSet<String> {
    schema
        .refs()
        .into_iter()
        .filter_map(|r| r.strip_prefix(COMPONENTS_PREFIX))
        .map(str::to_string)
        .collect()
}

fn unique(base: &str, taken: &BTreeSet<String>) -> String {
    let first = format!("{base}Input");
    if !taken.contains(&first) {
        return first;
    }
    (2..=taken.len() + 2)
        .map(|n| format!("{base}Input{n}"))
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or(first)
}

pub fn merge(input: BTreeMap<String, Json>, output: BTreeMap<String, Json>) -> SchemaRegistry {
    let encoded = |defs: &BTreeMap<String, Json>| -> BTreeMap<String, String> {
        defs.keys()
            .map(|raw| (encode_ref_name(raw), raw.clone()))
            .collect()
    };
    let input_encoded = encoded(&input);
    let output_encoded = encoded(&output);
    let neutral_input: BTreeMap<_, _> = input
        .iter()
        .map(|(name, schema)| (name.clone(), neutral(schema, &input_encoded, INPUT_PATH)))
        .collect();
    let neutral_output: BTreeMap<_, _> = output
        .iter()
        .map(|(name, schema)| (name.clone(), neutral(schema, &output_encoded, OUTPUT_PATH)))
        .collect();

    let shared: BTreeSet<String> = input
        .keys()
        .filter(|name| output.contains_key(*name))
        .cloned()
        .collect();
    let mut differing: BTreeSet<String> = shared
        .iter()
        .filter(|name| neutral_input.get(*name) != neutral_output.get(*name))
        .cloned()
        .collect();
    let mut differing_encoded: BTreeSet<String> =
        differing.iter().map(|name| encode_ref_name(name)).collect();
    loop {
        let before = differing.len();
        for name in &shared {
            let touches = [neutral_input.get(name), neutral_output.get(name)]
                .into_iter()
                .flatten()
                .flat_map(referenced)
                .any(|target| differing_encoded.contains(&target));
            if touches {
                differing_encoded.insert(encode_ref_name(name));
                differing.insert(name.clone());
            }
        }
        if differing.len() == before {
            break;
        }
    }

    let mut taken: BTreeSet<String> = input.keys().chain(output.keys()).cloned().collect();
    let output_names: BTreeMap<String, String> =
        output.keys().map(|n| (n.clone(), n.clone())).collect();
    let mut input_names = BTreeMap::new();
    for name in input.keys() {
        let target = if differing.contains(name) {
            let renamed = unique(name, &taken);
            taken.insert(renamed.clone());
            renamed
        } else {
            name.clone()
        };
        input_names.insert(name.clone(), target);
    }

    let mut registry = SchemaRegistry::new(BTreeMap::new(), input_names, output_names);
    for (name, schema) in output {
        let mut schema = schema;
        registry.rewrite(&mut schema);
        registry.components.insert(name, schema);
    }
    for (name, schema) in input {
        let mut schema = schema;
        registry.rewrite(&mut schema);
        if let Some(target) = registry.input_names.get(&name).cloned() {
            registry.components.entry(target).or_insert(schema);
        }
    }
    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_like_json_pointer_fragments() {
        assert_eq!(encode_ref_name("Page_for_User"), "Page_for_User");
        assert_eq!(encode_ref_name("a/b~c"), "a~1b~0c");
        assert_eq!(encode_ref_name("Vec<u8>"), "Vec%3Cu8%3E");
    }

    #[test]
    fn encoding_keeps_tricky_names_apart() {
        let names = [
            "a/b", "a~1b", "a~01b", "a%2Fb", "a%252Fb", "a b", "a%20b", "a~", "a%7E",
        ];
        let encoded: BTreeSet<String> = names.iter().map(|n| encode_ref_name(n)).collect();
        assert_eq!(encoded.len(), names.len());
    }

    #[test]
    fn avoids_existing_input_names() {
        let taken = BTreeSet::from(["UserInput".to_string()]);
        assert_eq!(unique("User", &taken), "UserInput2");
    }
}
