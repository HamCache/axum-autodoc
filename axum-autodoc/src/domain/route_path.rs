#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePath {
    raw: String,
    template: String,
    params: Vec<String>,
}

impl RoutePath {
    pub fn parse(raw: &str) -> Self {
        let mut params = Vec::new();
        let template = raw
            .split('/')
            .map(
                |segment| match segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                    Some(name) => {
                        let name = name.trim_start_matches('*');
                        params.push(name.to_string());
                        format!("{{{name}}}")
                    }
                    None => segment.to_string(),
                },
            )
            .collect::<Vec<_>>()
            .join("/");
        Self {
            raw: raw.to_string(),
            template,
            params,
        }
    }

    pub fn nested(prefix: &str, path: &str) -> Self {
        let prefix = prefix.trim_end_matches('/');
        let path = path.trim_start_matches('/');
        let joined = match (prefix.is_empty(), path.is_empty()) {
            (true, true) => "/".to_string(),
            (false, true) => prefix.to_string(),
            (_, false) => format!("{prefix}/{path}"),
        };
        Self::parse(&joined)
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    #[cfg_attr(autodoc_disabled, allow(dead_code))]
    pub fn template(&self) -> &str {
        &self.template
    }

    #[cfg_attr(autodoc_disabled, allow(dead_code))]
    pub fn params(&self) -> &[String] {
        &self.params
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_params_and_template() {
        let path = RoutePath::parse("/users/{id}/files/{*rest}");
        assert_eq!(path.params(), ["id", "rest"]);
        assert_eq!(path.template(), "/users/{id}/files/{rest}");
        assert_eq!(path.raw(), "/users/{id}/files/{*rest}");
    }

    #[test]
    fn nests_under_prefix() {
        assert_eq!(RoutePath::nested("/users", "/").raw(), "/users");
        assert_eq!(RoutePath::nested("/users/", "/{id}").raw(), "/users/{id}");
        assert_eq!(RoutePath::nested("", "/").raw(), "/");
        assert_eq!(RoutePath::nested("", "/health").raw(), "/health");
    }
}
