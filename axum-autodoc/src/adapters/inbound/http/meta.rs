use super::config::Detail;
use crate::adapters::outbound::Schemas;
use crate::domain::{EndpointMeta, ResponseMeta};
use std::collections::HashMap;
use std::sync::OnceLock;

#[doc(hidden)]
#[derive(Debug)]
pub struct RouteMeta {
    pub handler: fn() -> &'static str,
    pub summary: Option<&'static str>,
    pub description: Option<&'static str>,
    pub tags: &'static [&'static str],
    pub operation_id: Option<&'static str>,
    pub deprecated: bool,
    pub hidden: bool,
    pub responses: &'static [(u16, &'static str)],
    pub detail: Option<fn() -> Detail>,
}

inventory::collect!(RouteMeta);

impl RouteMeta {
    fn to_endpoint_meta(&self, schemas: &mut Schemas) -> EndpointMeta {
        let mut meta = EndpointMeta {
            summary: self.summary.map(str::to_string),
            description: self.description.map(str::to_string),
            tags: self.tags.iter().map(|t| (*t).to_string()).collect(),
            operation_id: self.operation_id.map(str::to_string),
            deprecated: self.deprecated,
            hidden: self.hidden,
            responses: self
                .responses
                .iter()
                .map(|(status, description)| ResponseMeta {
                    description: Some((*description).to_string()),
                    ..ResponseMeta::new(*status)
                })
                .collect(),
            ..EndpointMeta::default()
        };
        if let Some(detail) = self.detail {
            meta.merge(detail().resolve(schemas));
        }
        meta
    }
}

#[doc(hidden)]
pub fn example_value(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap_or(serde_json::Value::Null)
}

#[doc(hidden)]
pub fn scope_key(marker: &str, handler: &str) -> String {
    let mut segments: Vec<&str> = marker.split("::").collect();
    segments.pop();
    if segments
        .last()
        .is_some_and(|segment| *segment == "_" || segment.starts_with("{{"))
    {
        segments.pop();
    }
    segments.push(handler);
    segments.join("::")
}

fn strip_generics(path: &str) -> Option<String> {
    if !path.contains('<') {
        return None;
    }
    let mut depth = 0usize;
    let mut out = String::with_capacity(path.len());
    let mut previous = ' ';
    for ch in path.chars() {
        match ch {
            '<' => depth += 1,
            '>' if previous != '-' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
        previous = ch;
    }
    Some(out)
}

pub(crate) fn lookup(handler: &str, schemas: &mut Schemas) -> Option<EndpointMeta> {
    static INDEX: OnceLock<HashMap<&'static str, &'static RouteMeta>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        inventory::iter::<RouteMeta>
            .into_iter()
            .map(|meta| ((meta.handler)(), meta))
            .collect()
    });
    index
        .get(handler)
        .or_else(|| {
            let base = strip_generics(handler)?;
            index.get(base.as_str())
        })
        .map(|meta| meta.to_endpoint_meta(schemas))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_key_follows_the_enclosing_function() {
        assert_eq!(
            scope_key("app::outer::_::__axum_autodoc_handler", "greet"),
            "app::outer::greet"
        );
        assert_eq!(
            scope_key("app::users::_::__axum_autodoc_handler", "list"),
            "app::users::list"
        );
    }

    #[test]
    fn strip_generics_keeps_the_path_around_a_fn_pointer_argument() {
        assert_eq!(
            strip_generics("app::run::<fn() -> u8>").as_deref(),
            Some("app::run::")
        );
        assert_eq!(
            strip_generics("app::run::<Box<dyn Fn() -> u8>>::inner").as_deref(),
            Some("app::run::::inner")
        );
    }
}
