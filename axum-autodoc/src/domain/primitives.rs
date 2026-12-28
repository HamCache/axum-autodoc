use super::errors::UnknownOpenApiVersion;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// An HTTP method an operation can be documented under.
///
/// `Connect` is not a fixed `OpenAPI` field: it is written under `additionalOperations` in a 3.2 document and left out of older ones.
///
/// ```
/// use axum_autodoc::Method;
///
/// assert_eq!(Method::parse("PATCH"), Some(Method::Patch));
/// assert_eq!(Method::Patch.as_str(), "patch");
/// assert_eq!(Method::ALL.len(), 9);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Method {
    /// `GET`.
    Get,
    /// `PUT`.
    Put,
    /// `POST`.
    Post,
    /// `DELETE`.
    Delete,
    /// `OPTIONS`.
    Options,
    /// `HEAD`.
    Head,
    /// `PATCH`.
    Patch,
    /// `TRACE`.
    Trace,
    /// `CONNECT`.
    Connect,
}

impl Method {
    /// Every method, in declaration order.
    pub const ALL: [Method; 9] = [
        Method::Get,
        Method::Put,
        Method::Post,
        Method::Delete,
        Method::Options,
        Method::Head,
        Method::Patch,
        Method::Trace,
        Method::Connect,
    ];

    /// The method's lower-case name, which is its key in an `OpenAPI` path item: `"get"`, `"post"`, and so on.
    ///
    /// ```
    /// use axum_autodoc::Method;
    ///
    /// assert_eq!(Method::Get.as_str(), "get");
    /// assert_eq!(Method::Connect.as_str(), "connect");
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "get",
            Method::Put => "put",
            Method::Post => "post",
            Method::Delete => "delete",
            Method::Options => "options",
            Method::Head => "head",
            Method::Patch => "patch",
            Method::Trace => "trace",
            Method::Connect => "connect",
        }
    }

    /// Reads a method from its name, ignoring case. Returns `None` for a name that is not one of the nine.
    ///
    /// ```
    /// use axum_autodoc::Method;
    ///
    /// assert_eq!(Method::parse("Delete"), Some(Method::Delete));
    /// assert_eq!(Method::parse("fetch"), None);
    /// ```
    pub fn parse(name: &str) -> Option<Method> {
        Method::ALL
            .into_iter()
            .find(|m| m.as_str().eq_ignore_ascii_case(name))
    }

    /// Whether the method conventionally carries a request body: `true` for `Post`, `Put`, `Patch` and `Delete`.
    #[deprecated(since = "0.3.1", note = "has no replacement; removed in 0.4.0")]
    pub fn accepts_body(self) -> bool {
        match self {
            Method::Post | Method::Put | Method::Patch | Method::Delete => true,
            Method::Get | Method::Options | Method::Head | Method::Trace | Method::Connect => false,
        }
    }
}

/// The `OpenAPI` version a document is written as, set with [`OpenApi::spec_version`](crate::OpenApi::spec_version).
///
/// Read one from text, such as an environment variable, with `parse`. A third number is accepted and dropped: `3.1.1` reads as `V3_1`, which is written as `3.1.0`.
///
/// ```
/// use axum_autodoc::OpenApiVersion;
///
/// assert_eq!("3.1".parse(), Ok(OpenApiVersion::V3_1));
/// assert_eq!("3.1.1".parse(), Ok(OpenApiVersion::V3_1));
/// assert_eq!(OpenApiVersion::V3_1.to_string(), "3.1.0");
/// assert!("2.0".parse::<OpenApiVersion>().is_err());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OpenApiVersion {
    /// `OpenAPI` 3.0, written as `3.0.3`.
    V3_0,
    /// `OpenAPI` 3.1, written as `3.1.0`.
    V3_1,
    /// `OpenAPI` 3.2, written as `3.2.0`. The default.
    #[default]
    V3_2,
}

impl OpenApiVersion {
    /// The version number written to the document's `openapi` field.
    ///
    /// ```
    /// use axum_autodoc::OpenApiVersion;
    ///
    /// assert_eq!(OpenApiVersion::default().as_str(), "3.2.0");
    /// assert_eq!(OpenApiVersion::V3_0.as_str(), "3.0.3");
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            OpenApiVersion::V3_0 => "3.0.3",
            OpenApiVersion::V3_1 => "3.1.0",
            OpenApiVersion::V3_2 => "3.2.0",
        }
    }
}

impl fmt::Display for OpenApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for OpenApiVersion {
    type Err = UnknownOpenApiVersion;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unknown = || UnknownOpenApiVersion(text.to_string());
        let mut numbers = text.splitn(3, '.');
        let version = match (numbers.next(), numbers.next()) {
            (Some("3"), Some("0")) => OpenApiVersion::V3_0,
            (Some("3"), Some("1")) => OpenApiVersion::V3_1,
            (Some("3"), Some("2")) => OpenApiVersion::V3_2,
            _ => return Err(unknown()),
        };
        let is_number =
            |patch: &str| !patch.is_empty() && patch.bytes().all(|b| b.is_ascii_digit());
        if numbers.next().is_none_or(is_number) {
            Ok(version)
        } else {
            Err(unknown())
        }
    }
}

/// Where a parameter is read from in the request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ParameterLocation {
    /// A segment of the URL path.
    Path,
    /// The query string.
    Query,
    /// A request header.
    Header,
    /// A cookie.
    Cookie,
}

/// A way to authenticate, declared once under `components.securitySchemes` and named by security requirements.
///
/// Register one with `OpenApi::security_scheme` and name it on a route with `Detail::security`:
///
/// ```
/// use axum_autodoc::openapi::ParameterLocation;
/// use axum_autodoc::{ApiRouter, OpenApi, SecurityScheme};
///
/// let config = OpenApi::new()
///     .security_scheme("bearerAuth", SecurityScheme::bearer_jwt())
///     .security_scheme(
///         "apiKey",
///         SecurityScheme::ApiKey {
///             name: "X-Api-Key".to_string(),
///             location: ParameterLocation::Header,
///         },
///     );
///
/// # #[cfg(not(autodoc_disabled))]
/// # {
/// let document = ApiRouter::<()>::new().openapi(config).document();
/// let schemes = &document.components.security_schemes;
/// assert_eq!(schemes["bearerAuth"], SecurityScheme::bearer_jwt());
/// assert!(matches!(&schemes["apiKey"], SecurityScheme::ApiKey { name, .. } if name == "X-Api-Key"));
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
#[non_exhaustive]
#[expect(
    clippy::large_enum_variant,
    reason = "a document declares a handful of schemes once, so boxing the flows buys nothing"
)]
pub enum SecurityScheme {
    /// An HTTP authentication scheme, such as `bearer` or `basic`.
    Http {
        /// The scheme name as the `Authorization` header writes it, such as `bearer` or `basic`.
        scheme: String,
        /// A hint of the token format, such as `JWT`, for a bearer scheme.
        #[serde(rename = "bearerFormat", skip_serializing_if = "Option::is_none")]
        bearer_format: Option<String>,
    },
    /// A key sent in a header, the query string or a cookie.
    ApiKey {
        /// The name of the header, query parameter or cookie.
        name: String,
        /// Where the key is sent.
        #[serde(rename = "in")]
        location: ParameterLocation,
    },
    /// OAuth 2.0, with the flows it offers.
    #[serde(rename = "oauth2")]
    OAuth2 {
        /// The flows the scheme offers.
        flows: OAuthFlows,
        /// A description of the scheme.
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        /// Marks the scheme as deprecated. Written only in a 3.2 document.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        deprecated: bool,
        /// The URL of the authorization server's metadata document. Written only in a 3.2 document.
        #[serde(rename = "oauth2MetadataUrl", skip_serializing_if = "Option::is_none")]
        oauth2_metadata_url: Option<String>,
    },
    /// `OpenID` Connect discovery.
    OpenIdConnect {
        /// The `OpenID` Connect discovery URL, written as `openIdConnectUrl`.
        #[serde(rename = "openIdConnectUrl")]
        url: String,
        /// A description of the scheme.
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    /// Mutual TLS: the client authenticates with a certificate. Written only in a 3.1 or later document.
    #[serde(rename = "mutualTLS")]
    MutualTls {
        /// A description of the scheme.
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
}

/// The OAuth 2.0 flows a scheme offers. Leave a flow `None` to not offer it.
///
/// ```
/// use axum_autodoc::openapi::{OAuthFlow, OAuthFlows};
/// use axum_autodoc::{ApiRouter, OpenApi, SecurityScheme};
/// use std::collections::BTreeMap;
///
/// let flows = OAuthFlows {
///     client_credentials: Some(OAuthFlow {
///         token_url: Some("https://auth.example.com/token".to_string()),
///         scopes: BTreeMap::from([("read".to_string(), "Read users".to_string())]),
///         ..OAuthFlow::default()
///     }),
///     ..OAuthFlows::default()
/// };
/// let scheme = SecurityScheme::OAuth2 {
///     flows,
///     description: None,
///     deprecated: false,
///     oauth2_metadata_url: None,
/// };
/// let config = OpenApi::new().security_scheme("oauth", scheme);
///
/// # #[cfg(not(autodoc_disabled))]
/// # {
/// let document = ApiRouter::<()>::new().openapi(config).document();
/// let SecurityScheme::OAuth2 { flows, .. } = &document.components.security_schemes["oauth"]
/// else {
///     panic!("the oauth scheme is an OAuth2 scheme");
/// };
/// let flow = flows.client_credentials.as_ref().expect("the client credentials flow");
/// assert_eq!(flow.token_url.as_deref(), Some("https://auth.example.com/token"));
/// assert!(flows.implicit.is_none());
/// # }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthFlows {
    /// The implicit flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implicit: Option<OAuthFlow>,
    /// The resource owner password flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<OAuthFlow>,
    /// The client credentials flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_credentials: Option<OAuthFlow>,
    /// The authorization code flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_code: Option<OAuthFlow>,
    /// The device authorization flow. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_authorization: Option<OAuthFlow>,
}

/// One OAuth 2.0 flow: its URLs and scopes.
///
/// ```
/// use axum_autodoc::openapi::OAuthFlow;
/// use std::collections::BTreeMap;
///
/// let flow = OAuthFlow {
///     authorization_url: Some("https://auth.example.com/authorize".to_string()),
///     token_url: Some("https://auth.example.com/token".to_string()),
///     scopes: BTreeMap::from([("read".to_string(), "Read users".to_string())]),
///     ..OAuthFlow::default()
/// };
/// assert_eq!(flow.scopes["read"], "Read users");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthFlow {
    /// The authorization endpoint, for the implicit and authorization code flows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization_url: Option<String>,
    /// The device authorization endpoint, for the device authorization flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_authorization_url: Option<String>,
    /// The token endpoint, for every flow but the implicit one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_url: Option<String>,
    /// The endpoint that refreshes a token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_url: Option<String>,
    /// The scopes the flow offers, each with a short description.
    pub scopes: BTreeMap<String, String>,
}

impl SecurityScheme {
    /// The bearer scheme `Auth` declares: HTTP `bearer` with the format `JWT`.
    ///
    /// ```
    /// use axum_autodoc::SecurityScheme;
    ///
    /// let scheme = SecurityScheme::bearer_jwt();
    /// assert!(matches!(
    ///     scheme,
    ///     SecurityScheme::Http { ref scheme, bearer_format: Some(ref format) }
    ///         if scheme == "bearer" && format == "JWT"
    /// ));
    /// ```
    pub fn bearer_jwt() -> Self {
        Self::Http {
            scheme: "bearer".to_string(),
            bearer_format: Some("JWT".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_methods_case_insensitively() {
        assert_eq!(Method::parse("GET"), Some(Method::Get));
        assert_eq!(Method::parse("nope"), None);
    }

    #[test]
    fn reads_a_version_with_or_without_its_third_number() {
        for (text, version) in [
            ("3.0", OpenApiVersion::V3_0),
            ("3.0.3", OpenApiVersion::V3_0),
            ("3.0.4", OpenApiVersion::V3_0),
            ("3.1", OpenApiVersion::V3_1),
            ("3.1.1", OpenApiVersion::V3_1),
            ("3.2", OpenApiVersion::V3_2),
            ("3.2.10", OpenApiVersion::V3_2),
        ] {
            assert_eq!(text.parse(), Ok(version), "{text}");
        }
    }

    #[test]
    fn rejects_a_version_it_does_not_write() {
        for text in [
            "",
            "3",
            "3.",
            "3.3",
            "3.10",
            "2.0",
            "4.0.0",
            "3.1.",
            "3.1.x",
            "3.1.0.0",
            "3.1.0-rc1",
            "+3.1",
            "03.1",
            " 3.1",
            "banana",
        ] {
            assert_eq!(
                text.parse::<OpenApiVersion>(),
                Err(UnknownOpenApiVersion(text.to_string())),
                "{text}"
            );
        }
    }

    #[test]
    fn reads_back_the_number_it_writes() {
        for version in [
            OpenApiVersion::V3_0,
            OpenApiVersion::V3_1,
            OpenApiVersion::V3_2,
        ] {
            assert_eq!(version.to_string().parse(), Ok(version));
        }
    }
}
