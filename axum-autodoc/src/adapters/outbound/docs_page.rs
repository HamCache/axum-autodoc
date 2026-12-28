use crate::domain::{DocsPage, DocsRenderer};
use serde_json::{Map, Value};
use std::fmt::Write;

pub const SCALAR_VERSION: &str = "1.79.0";
pub const SWAGGER_VERSION: &str = "5.35.0";

const SCALAR_THEME: &str = include_str!("scalar-theme.css");
const SCALAR_SRI: &str = "sha384-L1JnNDE1YhW1+DtFBec/sNUonpzUXyLvYkF21NCjmni3yu/untPXTfk5aDHn3a+h";
const SWAGGER_CSS_SRI: &str =
    "sha384-WlYgdmXYOOBWL5apwjDEZwN+U3HmXSSu5R6V5aGxEcf7z+KuRNwBhoxKVN1i3D5I";
const SWAGGER_JS_SRI: &str =
    "sha384-gjRm0bEPMeTmMh5jT2cHccIwCUZSTd8YC+j0d0sXw0MdGEfScduGpSyF3ZSSLkX9";

/// Renders the docs page with Scalar's API reference, loaded from a CDN.
///
/// This is the default provider. Build it with `ScalarRenderer::default()` and the methods below, then hand it to `OpenApi` as the docs renderer.
///
/// ```
/// use axum_autodoc::{OpenApi, Provider, ScalarRenderer};
///
/// let scalar = ScalarRenderer::default()
///     .version("1.80.0")
///     .config("theme", "purple")
///     .config("hideDownloadButton", true);
///
/// let config = OpenApi::new().provider(Provider::Scalar(scalar));
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScalarRenderer {
    /// The `@scalar/api-reference` version the default CDN URL names.
    pub version: String,
    /// The full URL of the Scalar script, replacing the default CDN URL.
    pub cdn: Option<String>,
    /// Scalar configuration passed to `Scalar.createApiReference`. With neither `theme` nor `customCss` set, the page adds a soft light and dark palette. The page sets `url` (or `content` when the document is embedded) itself, over any value here.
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
    /// Sets the `@scalar/api-reference` version the default CDN URL names. Has no effect once `cdn` is set.
    ///
    /// ```
    /// use axum_autodoc::ScalarRenderer;
    ///
    /// let scalar = ScalarRenderer::default().version("1.80.0");
    /// assert_eq!(scalar.version, "1.80.0");
    /// ```
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    /// Loads the Scalar script from the full URL `url` instead of the default CDN.
    ///
    /// ```
    /// use axum_autodoc::ScalarRenderer;
    ///
    /// let scalar = ScalarRenderer::default().cdn("https://assets.example.com/scalar.js");
    /// assert_eq!(scalar.cdn.as_deref(), Some("https://assets.example.com/scalar.js"));
    /// ```
    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    /// Sets one Scalar configuration key, replacing an earlier value for the same key.
    ///
    /// ```
    /// use axum_autodoc::ScalarRenderer;
    ///
    /// let scalar = ScalarRenderer::default()
    ///     .config("theme", "purple")
    ///     .config("theme", "moon");
    /// assert_eq!(scalar.configuration["theme"], "moon");
    /// ```
    #[must_use]
    pub fn config(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.configuration.insert(key.to_string(), value.into());
        self
    }
}

impl DocsRenderer for ScalarRenderer {
    fn render(&self, page: &DocsPage) -> String {
        let pinned = self.cdn.is_none() && self.version == SCALAR_VERSION;
        let script = self.cdn.clone().unwrap_or_else(|| {
            format!(
                "https://cdn.jsdelivr.net/npm/@scalar/api-reference@{}/dist/browser/standalone.js",
                self.version
            )
        });
        let attributes = if pinned {
            format!(" integrity=\"{SCALAR_SRI}\" crossorigin=\"anonymous\"")
        } else {
            String::new()
        };
        let mut configuration = self.configuration.clone();
        if !configuration.contains_key("theme") && !configuration.contains_key("customCss") {
            configuration.insert("theme".into(), Value::String("none".into()));
            configuration.insert("customCss".into(), Value::String(SCALAR_THEME.into()));
        }
        match embedded(page) {
            Some(spec) => configuration.insert("content".into(), spec),
            None => configuration.insert("url".into(), Value::String(page.spec_href.clone())),
        };
        let body = format!(
            "<div id=\"app\"></div>\n<script src=\"{}\"{attributes}></script>\n<script>Scalar.createApiReference('#app', {})</script>",
            escape_html(&script),
            script_json(&Value::Object(configuration)),
        );
        layout(&page.title, "", &body)
    }
}

/// Renders the docs page with Swagger UI, loaded from a CDN.
///
/// Build it with `SwaggerRenderer::default()` and the methods below, then hand it to `OpenApi` as the docs renderer.
///
/// ```
/// use axum_autodoc::{OpenApi, Provider, SwaggerRenderer};
///
/// let swagger = SwaggerRenderer::default()
///     .option("docExpansion", "none")
///     .theme("/assets/swagger-theme.css")
///     .dark_theme("/assets/swagger-dark.css");
///
/// let config = OpenApi::new().provider(Provider::SwaggerUi(swagger));
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SwaggerRenderer {
    /// The `swagger-ui-dist` version the default CDN URL names.
    pub version: String,
    /// A base URL replacing the default `swagger-ui-dist` location; the page loads `swagger-ui.css` and `swagger-ui-bundle.js` from it.
    pub cdn: Option<String>,
    /// Swagger UI options passed to `SwaggerUIBundle`. The page sets `url` (or `spec` when the document is embedded) and `dom_id` itself, over any value here.
    pub options: Map<String, Value>,
    /// A stylesheet URL added after the Swagger UI stylesheet.
    pub theme: Option<String>,
    /// A stylesheet URL added after the Swagger UI stylesheet for browsers that prefer a dark color scheme.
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
    /// Sets the `swagger-ui-dist` version the default CDN URL names. Has no effect once `cdn` is set.
    ///
    /// ```
    /// use axum_autodoc::SwaggerRenderer;
    ///
    /// let swagger = SwaggerRenderer::default().version("5.30.0");
    /// assert_eq!(swagger.version, "5.30.0");
    /// ```
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    /// Loads `swagger-ui.css` and `swagger-ui-bundle.js` from the base URL `url` instead of the default CDN.
    ///
    /// ```
    /// use axum_autodoc::SwaggerRenderer;
    ///
    /// let swagger = SwaggerRenderer::default().cdn("https://assets.example.com/swagger-ui");
    /// assert_eq!(swagger.cdn.as_deref(), Some("https://assets.example.com/swagger-ui"));
    /// ```
    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    /// Sets one Swagger UI option, replacing an earlier value for the same key.
    ///
    /// ```
    /// use axum_autodoc::SwaggerRenderer;
    ///
    /// let swagger = SwaggerRenderer::default()
    ///     .option("docExpansion", "list")
    ///     .option("docExpansion", "none");
    /// assert_eq!(swagger.options["docExpansion"], "none");
    /// ```
    #[must_use]
    pub fn option(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.options.insert(key.to_string(), value.into());
        self
    }

    /// Adds a stylesheet that restyles the page.
    ///
    /// ```
    /// use axum_autodoc::SwaggerRenderer;
    ///
    /// let swagger = SwaggerRenderer::default().theme("/assets/swagger-theme.css");
    /// assert_eq!(swagger.theme.as_deref(), Some("/assets/swagger-theme.css"));
    /// ```
    #[must_use]
    pub fn theme(mut self, stylesheet: &str) -> Self {
        self.theme = Some(stylesheet.to_string());
        self
    }

    /// Adds a stylesheet that applies when the browser prefers a dark color scheme.
    ///
    /// ```
    /// use axum_autodoc::SwaggerRenderer;
    ///
    /// let swagger = SwaggerRenderer::default()
    ///     .theme("/assets/swagger-theme.css")
    ///     .dark_theme("/assets/swagger-dark.css");
    /// assert_eq!(swagger.dark_theme.as_deref(), Some("/assets/swagger-dark.css"));
    /// ```
    #[must_use]
    pub fn dark_theme(mut self, stylesheet: &str) -> Self {
        self.dark_theme = Some(stylesheet.to_string());
        self
    }
}

impl DocsRenderer for SwaggerRenderer {
    fn render(&self, page: &DocsPage) -> String {
        let pinned = self.cdn.is_none() && self.version == SWAGGER_VERSION;
        let base = self
            .cdn
            .clone()
            .unwrap_or_else(|| format!("https://unpkg.com/swagger-ui-dist@{}", self.version));
        let base = escape_html(base.trim_end_matches('/'));
        let mut options = self.options.clone();
        match embedded(page) {
            Some(spec) => options.insert("spec".into(), spec),
            None => options.insert("url".into(), Value::String(page.spec_href.clone())),
        };
        options.insert("dom_id".into(), Value::String("#swagger-ui".into()));
        let (css_attributes, js_attributes) = if pinned {
            (
                format!(" integrity=\"{SWAGGER_CSS_SRI}\" crossorigin=\"anonymous\""),
                format!(" integrity=\"{SWAGGER_JS_SRI}\" crossorigin=\"anonymous\""),
            )
        } else {
            (String::new(), " crossorigin".to_string())
        };
        let mut head =
            format!("<link rel=\"stylesheet\" href=\"{base}/swagger-ui.css\"{css_attributes} />");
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
            "<div id=\"swagger-ui\"></div>\n<script src=\"{base}/swagger-ui-bundle.js\"{js_attributes}></script>\n<script>window.onload = () => {{ window.ui = SwaggerUIBundle({}) }}</script>",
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
            spec_href: "openapi/json".into(),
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
        assert!(html.contains(r#""url":"openapi/json""#));
        assert!(html.contains("<title>Pets &lt;API&gt;</title>"));
    }

    #[test]
    fn swagger_points_to_spec() {
        let html = SwaggerRenderer::default().render(&page());
        assert!(html.contains("swagger-ui-dist@5.35.0/swagger-ui-bundle.js"));
        assert!(html.contains(r#""url":"openapi/json""#));
    }

    const SCALAR_SRI: &str =
        "sha384-L1JnNDE1YhW1+DtFBec/sNUonpzUXyLvYkF21NCjmni3yu/untPXTfk5aDHn3a+h";
    const SWAGGER_CSS_SRI: &str =
        "sha384-WlYgdmXYOOBWL5apwjDEZwN+U3HmXSSu5R6V5aGxEcf7z+KuRNwBhoxKVN1i3D5I";
    const SWAGGER_JS_SRI: &str =
        "sha384-gjRm0bEPMeTmMh5jT2cHccIwCUZSTd8YC+j0d0sXw0MdGEfScduGpSyF3ZSSLkX9";

    #[test]
    fn default_scalar_script_carries_integrity() {
        let html = ScalarRenderer::default().render(&page());
        assert!(html.contains(&format!(
            r#"standalone.js" integrity="{SCALAR_SRI}" crossorigin="anonymous"></script>"#
        )));
    }

    #[test]
    fn default_swagger_assets_carry_integrity() {
        let html = SwaggerRenderer::default().render(&page());
        assert!(html.contains(&format!(
            r#"swagger-ui.css" integrity="{SWAGGER_CSS_SRI}" crossorigin="anonymous" />"#
        )));
        assert!(html.contains(&format!(
            r#"swagger-ui-bundle.js" integrity="{SWAGGER_JS_SRI}" crossorigin="anonymous"></script>"#
        )));
    }

    #[test]
    fn custom_cdn_or_version_carries_no_integrity() {
        let scalars = [
            ScalarRenderer::default().cdn("https://assets.example.com/scalar.js"),
            ScalarRenderer::default().version("1.80.0"),
        ];
        for scalar in scalars {
            assert!(!scalar.render(&page()).contains("integrity"));
        }
        let swaggers = [
            SwaggerRenderer::default().cdn("https://assets.example.com/swagger-ui"),
            SwaggerRenderer::default().version("5.30.0"),
        ];
        for swagger in swaggers {
            let html = swagger.render(&page());
            assert!(!html.contains("integrity"));
            assert!(!html.contains(r#"swagger-ui.css" crossorigin"#));
        }
    }

    #[test]
    fn custom_swagger_bundle_keeps_its_bare_crossorigin() {
        let html = SwaggerRenderer::default().version("5.30.0").render(&page());
        assert!(html.contains(r#"swagger-ui-bundle.js" crossorigin></script>"#));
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
