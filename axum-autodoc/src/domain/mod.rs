mod errors;
mod ports;
mod primitives;
mod route_path;

#[cfg(not(autodoc_disabled))]
mod config;
#[cfg(not(autodoc_disabled))]
mod document;
#[cfg(not(autodoc_disabled))]
mod endpoint;
#[cfg(not(autodoc_disabled))]
mod json;
#[cfg(not(autodoc_disabled))]
mod operation_id;

pub use errors::{
    InvalidToken, Issue, MalformedRequest, MissingCredentials, PayloadTooLarge,
    UnknownOpenApiVersion, UnsupportedMediaType, ValidationError,
};
pub use primitives::{
    Method, OAuthFlow, OAuthFlows, OpenApiVersion, ParameterLocation, SecurityScheme,
};
pub use route_path::RoutePath;

#[cfg(all(test, not(autodoc_disabled)))]
pub use config::Exclusion;
#[cfg(not(autodoc_disabled))]
pub use config::{DocumentConfig, PathPattern};
#[cfg(not(autodoc_disabled))]
pub use document::{
    Components, Contact, Document, Example, ExternalDocs, Info, License, MediaType, Operation,
    Parameter, PathItem, RequestBody, Response, ResponseHeader, SecurityRequirement, Server, Tag,
    component_name,
};
#[cfg(not(autodoc_disabled))]
pub use endpoint::{Endpoint, EndpointMeta, ResponseMeta};
#[cfg(not(autodoc_disabled))]
pub use errors::{ArtifactWriteError, SerializeError};
#[cfg(not(autodoc_disabled))]
pub use json::Json;
#[cfg(not(autodoc_disabled))]
pub use operation_id::{OperationId, webhook_summary};
#[cfg(not(autodoc_disabled))]
pub use ports::{ArtifactWriter, ClientRenderer, SpecSerializer};
pub use ports::{DocsPage, DocsRenderer};
