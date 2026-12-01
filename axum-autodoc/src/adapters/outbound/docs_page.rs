use crate::domain::{DocsPage, DocsRenderer};
use serde_json::{Map, Value};
use std::fmt::Write;

pub const SCALAR_VERSION: &str = "1.79.0";
pub const SWAGGER_VERSION: &str = "5.35.0";

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScalarRenderer {
    pub version: String,
    pub cdn: Option<String>,
    pub configuration: Map<String, Value>,
}

impl Default for ScalarRenderer {
    fn default() -> Self {
        Self {
            version: SCALAR_VERSION.to_string(),
            cdn: None,
            configuration: Map::new(),
        }
    }
}

impl ScalarRenderer {
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn config(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.configuration.insert(key.to_string(), value.into());
        self
    }
}

impl DocsRenderer for ScalarRenderer {
    fn render(&self, page: &DocsPage) -> String {
        let script = self.cdn.clone().unwrap_or_else(|| {
            format!(
                "https://cdn.jsdelivr.net/npm/@scalar/api-reference@{}/dist/browser/standalone.js",
                self.version
            )
        });
        let mut configuration = self.configuration.clone();
        match embedded(page) {
            Some(spec) => configuration.insert("content".into(), spec),
            None => configuration.insert("url".into(), Value::String(page.spec_url.clone())),
        };
        let body = format!(
            "<div id=\"app\"></div>\n<script src=\"{}\"></script>\n<script>Scalar.createApiReference('#app', {})</script>",
            escape_html(&script),
            script_json(&Value::Object(configuration)),
        );
        layout(&page.title, "", &body)
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SwaggerRenderer {
    pub version: String,
    pub cdn: Option<String>,
    pub options: Map<String, Value>,
    pub theme: Option<String>,
    pub dark_theme: Option<String>,
}

impl Default for SwaggerRenderer {
    fn default() -> Self {
        Self {
            version: SWAGGER_VERSION.to_string(),
            cdn: None,
            options: Map::new(),
            theme: None,
            dark_theme: None,
        }
    }
}

impl SwaggerRenderer {
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn option(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.options.insert(key.to_string(), value.into());
        self
    }

    #[must_use]
    pub fn theme(mut self, stylesheet: &str) -> Self {
        self.theme = Some(stylesheet.to_string());
        self
    }

    #[must_use]
    pub fn dark_theme(mut self, stylesheet: &str) -> Self {
        self.dark_theme = Some(stylesheet.to_string());
        self
    }
}

impl DocsRenderer for SwaggerRenderer {
    fn render(&self, page: &DocsPage) -> String {
        let base = self
            .cdn
            .clone()
            .unwrap_or_else(|| format!("https://unpkg.com/swagger-ui-dist@{}", self.version));
        let base = escape_html(base.trim_end_matches('/'));
        let mut options = self.options.clone();
        match embedded(page) {
            Some(spec) => options.insert("spec".into(), spec),
            None => options.insert("url".into(), Value::String(page.spec_url.clone())),
        };
        options.insert("dom_id".into(), Value::String("#swagger-ui".into()));
        let mut head = format!("<link rel=\"stylesheet\" href=\"{base}/swagger-ui.css\" />");
        if let Some(theme) = &self.theme {
            let _ = write!(
                head,
                "\n<link rel=\"stylesheet\" href=\"{}\" />",
                escape_html(theme)
            );
        }
        if let Some(theme) = &self.dark_theme {
            let _ = write!(
                head,
                "\n<link rel=\"stylesheet\" media=\"(prefers-color-scheme: dark)\" href=\"{}\" />",
                escape_html(theme)
            );
        }
        let body = format!(
            "<div id=\"swagger-ui\"></div>\n<script src=\"{base}/swagger-ui-bundle.js\" crossorigin></script>\n<script>window.onload = () => {{ window.ui = SwaggerUIBundle({}) }}</script>",
            script_json(&Value::Object(options)),
        );
        layout(&page.title, &head, &body)
    }
}

fn embedded(page: &DocsPage) -> Option<Value> {
    page.embedded_spec
        .as_deref()
        .and_then(|spec| serde_json::from_str(spec).ok())
}

fn layout(title: &str, head: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html>\n<head>\n<title>{}</title>\n<meta charset=\"utf-8\" />\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n{head}\n</head>\n<body>\n{body}\n</body>\n</html>\n",
        escape_html(title)
    )
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn script_json(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> DocsPage {
        DocsPage {
            title: "Pets <API>".into(),
            spec_url: "/openapi/json".into(),
            embedded_spec: None,
        }
    }

    #[test]
    fn embeds_spec_when_given() {
        let page = DocsPage {
            embedded_spec: Some(r#"{"openapi":"3.2.0"}"#.into()),
            ..page()
        };
        let scalar = ScalarRenderer::default().render(&page);
        assert!(scalar.contains(r#""content":{"openapi":"3.2.0"}"#));
        assert!(!scalar.contains(r#""url""#));
        let swagger = SwaggerRenderer::default().render(&page);
        assert!(swagger.contains(r#""spec":{"openapi":"3.2.0"}"#));
    }

    #[test]
    fn swagger_supports_light_and_dark_themes() {
        let renderer = SwaggerRenderer {
            theme: Some("/light.css".into()),
            dark_theme: Some("/dark.css".into()),
            ..SwaggerRenderer::default()
        };
        let html = renderer.render(&page());
        assert!(html.contains(r#"href="/light.css""#));
        assert!(html.contains(r#"media="(prefers-color-scheme: dark)" href="/dark.css""#));
    }

    #[test]
    fn scalar_points_to_spec() {
        let html = ScalarRenderer::default().render(&page());
        assert!(html.contains("@scalar/api-reference@1.79.0/dist/browser/standalone.js"));
        assert!(html.contains(r#""url":"/openapi/json""#));
        assert!(html.contains("<title>Pets &lt;API&gt;</title>"));
    }

    #[test]
    fn swagger_points_to_spec() {
        let html = SwaggerRenderer::default().render(&page());
        assert!(html.contains("swagger-ui-dist@5.35.0/swagger-ui-bundle.js"));
        assert!(html.contains(r#""url":"/openapi/json""#));
    }

    #[test]
    fn escapes_script_breakouts() {
        let mut renderer = ScalarRenderer::default();
        renderer
            .configuration
            .insert("x".into(), Value::String("</script>".into()));
        assert!(!renderer.render(&page()).contains("</script>\"}"));
    }
}
