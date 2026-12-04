use crate::domain::{Method, SecurityScheme};
use std::convert::Infallible;
use std::marker::PhantomData;

/// The disabled build's `DocContext`: no value of it can exist, so no `describe` runs. Its
/// methods keep their signatures, so your own `DocInput`, `DocOutput` and `DocError`
/// implementations still compile, except that `operation()` is absent and the `openapi` document
/// types (`openapi::Json` among them) do not exist, so code naming them does not compile.
/// `raw_body` and `raw_response` are generic over their schema argument and accept any value.
#[derive(Debug)]
pub struct DocContext<'a> {
    never: Infallible,
    lifetime: PhantomData<&'a mut ()>,
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl DocContext<'_> {
    /// The method of the operation being described.
    pub fn method(&self) -> Method {
        match self.never {}
    }

    /// The names of the path parameters in the route, in order.
    pub fn path_params(&self) -> &[String] {
        match self.never {}
    }

    /// Documents a required request body of `content_type` with `T`'s request schema.
    pub fn body<T: ?Sized>(&mut self, _content_type: &str) {}

    /// Documents a required request body of `content_type` with `schema`.
    pub fn raw_body<J>(&mut self, _content_type: &str, _schema: J) {}

    /// Documents a response for `status` with no content.
    pub fn response(&mut self, _status: u16, _description: &str) {}

    /// Documents a response for `status` whose `content_type` body has `T`'s response schema.
    pub fn content_response<T: ?Sized>(&mut self, _status: u16, _content_type: &str) {}

    /// Documents an `application/json` response for `status` with `T`'s response schema.
    pub fn json_response<T: ?Sized>(&mut self, _status: u16, _description: &str) {}

    /// Documents one `application/json` response with `T`'s schema for each `(status,
    /// description)`.
    pub fn error_responses<T: ?Sized>(&mut self, _responses: &[(u16, &str)]) {}

    /// Documents a response for `status` whose `content_type` body has `schema`.
    pub fn raw_response<J>(&mut self, _status: u16, _content_type: &str, _schema: J) {}

    /// Documents the route's path parameters from `T`.
    pub fn path_params_from<T: ?Sized>(&mut self) {}

    /// Documents one query parameter per field of `T`.
    pub fn query_params_from<T: ?Sized>(&mut self) {}

    /// Registers the security scheme `scheme` under `name` and requires it for this operation.
    pub fn security_scheme(&mut self, _name: &str, _scheme: SecurityScheme) {}

    /// Requires the security scheme registered under `name` for this operation.
    pub fn require_security(&mut self, _name: &str) {}

    /// `T`'s request schema; nothing in the disabled build.
    pub fn input_schema<T: ?Sized>(&mut self) {}

    /// `T`'s response schema; nothing in the disabled build.
    pub fn output_schema<T: ?Sized>(&mut self) {}

    /// `T`'s request schema written inline; nothing in the disabled build.
    pub fn inline_input_schema<T: ?Sized>(&mut self) {}
}

/// A handler argument that describes itself to the document; in the disabled build it describes
/// nothing.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be documented as a request input",
    label = "this argument has no request documentation",
    note = "a handler argument is documented when it implements `DocInput`; axum extractors such as `Path`, `Query`, `Json` and `State` already do",
    note = "for your own extractor, implement `DocInput` for it, or wrap it in one of the documented extractors",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocInput {
    /// Adds this input's parameters, body, responses and security requirements to the operation.
    fn describe(_cx: &mut DocContext<'_>) {}
}

/// A handler return type that describes its responses; in the disabled build it describes nothing.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be documented as a response",
    label = "this return type has no response documentation",
    note = "a handler's return type is documented when it implements `DocOutput`; `Json<T>`, `StatusCode`, `String`, `Html<T>` and tuples of them already do",
    note = "for your own response type, document it by implementing `DocOutput` for it, or by returning it wrapped in `Documented`; with the `macros` feature, `#[api(response(.., body = ..))]` documents it",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocOutput {
    /// Adds this output's responses to the operation.
    fn describe(_cx: &mut DocContext<'_>) {}
}

/// A typed error that lists its statuses once in `responses()`; in the disabled build nothing
/// reads them.
pub trait DocError {
    /// The statuses this error answers with, each with its description.
    fn responses() -> Vec<(u16, &'static str)>;

    /// Adds this error's responses to the operation.
    fn describe(_cx: &mut DocContext<'_>) {}
}

/// A handler a documented route accepts; in the disabled build every handler is one.
#[diagnostic::on_unimplemented(
    message = "this handler cannot be documented",
    label = "every argument and the return type of a documented handler must be documented",
    note = "one argument or the return type of this handler is not documented, and the compiler cannot say which; check each argument for `DocInput` and the return type for `DocOutput`",
    note = "document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocHandler<Args> {}

impl<F, Args> DocHandler<Args> for F {}
