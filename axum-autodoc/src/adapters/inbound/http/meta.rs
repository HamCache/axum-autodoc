use crate::domain::EndpointMeta;
use std::collections::HashMap;
use std::sync::OnceLock;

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
}

inventory::collect!(RouteMeta);

impl RouteMeta {
    fn to_endpoint_meta(&self) -> EndpointMeta {
        EndpointMeta {
            summary: self.summary.map(str::to_string),
            description: self.description.map(str::to_string),
            tags: self.tags.iter().map(|t| (*t).to_string()).collect(),
            operation_id: self.operation_id.map(str::to_string),
            deprecated: self.deprecated,
            hidden: self.hidden,
            security: Vec::new(),
            responses: self
                .responses
                .iter()
                .map(|(status, description)| (*status, (*description).to_string()))
                .collect(),
        }
    }
}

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

pub(crate) fn lookup(handler: &str) -> Option<EndpointMeta> {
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
            let (base, _) = handler.split_once('<')?;
            index.get(base)
        })
        .map(|meta| meta.to_endpoint_meta())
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
}
