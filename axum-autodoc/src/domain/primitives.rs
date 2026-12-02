use serde::Serialize;
use std::collections::BTreeMap;

/// An HTTP method an operation can be documented under.
///
/// `Connect` is not a fixed `OpenAPI` field: it is written under `additionalOperations` in a 3.2 document and left out of older ones.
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
}
