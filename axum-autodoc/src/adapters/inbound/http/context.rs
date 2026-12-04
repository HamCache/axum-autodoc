use crate::adapters::outbound::Schemas;
use crate::domain::{
    Json, Method, Operation, Parameter, Response, RoutePath, SecurityRequirement, SecurityScheme,
};
use axum::http::StatusCode;
use schemars::JsonSchema;
use std::collections::BTreeMap;

/// What every `describe` receives: through it an input, output or typed error adds bodies,
/// parameters, responses and security requirements to the operation of its route.
///
/// Schemas added through it are registered in the router's registry, so a named type becomes a
/// `$ref` to `#/components/schemas`.
///
/// ```
/// use axum::extract::FromRequestParts;
/// use axum::http::request::Parts;
/// use axum_autodoc::{ApiRouter, DocContext, DocInput};
/// use schemars::JsonSchema;
/// use std::convert::Infallible;
///
/// #[derive(JsonSchema)]
/// struct UserPath {
///     id: u32,
/// }
///
/// #[derive(JsonSchema)]
/// struct Rename {
///     name: String,
/// }
///
/// #[derive(JsonSchema)]
/// struct ApiError {
///     message: String,
/// }
///
/// struct RenameUser;
///
/// impl<S: Send + Sync> FromRequestParts<S> for RenameUser {
///     type Rejection = Infallible;
///
///     async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
///         Ok(Self)
///     }
/// }
///
/// impl DocInput for RenameUser {
///     fn describe(cx: &mut DocContext<'_>) {
///         cx.path_params_from::<UserPath>();
///         cx.body::<Rename>("application/json");
///         cx.json_response::<ApiError>(404, "No such user");
///     }
/// }
///
/// async fn rename(_input: RenameUser) {}
///
/// let document = ApiRouter::<()>::new().put("/users/{id}", rename).document();
/// let (_, _, operation) = document.operations().next().unwrap();
/// assert_eq!(operation.parameters[0].name, "id");
/// assert!(operation.request_body.is_some());
/// assert!(operation.responses.contains_key(&404));
/// ```
#[derive(Debug)]
pub struct DocContext<'a> {
    method: Method,
    path: &'a RoutePath,
    schemas: &'a mut Schemas,
    operation: Operation,
    security_schemes: BTreeMap<String, SecurityScheme>,
}

#[derive(Debug, Default)]
pub(crate) struct SecurityPart {
    alternatives: Vec<SecurityRequirement>,
}

impl<'a> DocContext<'a> {
    pub(crate) fn new(method: Method, path: &'a RoutePath, schemas: &'a mut Schemas) -> Self {
        Self {
            method,
            path,
            schemas,
            operation: Operation::default(),
            security_schemes: BTreeMap::new(),
        }
    }

    pub(crate) fn finish(self) -> (Operation, BTreeMap<String, SecurityScheme>) {
        (self.operation, self.security_schemes)
    }

    pub(crate) fn isolate_security(&mut self, describe: impl FnOnce(&mut Self)) -> SecurityPart {
        let saved = self.operation.security.take();
        describe(self);
        let alternatives = std::mem::replace(&mut self.operation.security, saved)
            .filter(|security| !security.is_empty())
            .unwrap_or_else(|| vec![SecurityRequirement::new()]);
        SecurityPart { alternatives }
    }

    pub(crate) fn add_alternative_security(
        &mut self,
        alternatives: impl IntoIterator<Item = SecurityPart>,
    ) {
        let alternatives: Vec<SecurityRequirement> = alternatives
            .into_iter()
            .flat_map(|part| {
                if part.alternatives.is_empty() {
                    vec![SecurityRequirement::new()]
                } else {
                    part.alternatives
                }
            })
            .collect();
        self.operation.require_one_of(&alternatives);
    }

    /// The method of the operation being described.
    pub fn method(&self) -> Method {
        self.method
    }

    /// The names of the path parameters in the route, in order: `["id"]` for `/users/{id}`.
    pub fn path_params(&self) -> &[String] {
        self.path.params()
    }

    /// The operation itself, for what the other methods do not cover.
    ///
    /// The disabled build leaves this method out; the [compile-time switch guide](https://axum-autodoc.hamcache.work/guide/compile-time-switch) lists what it removes.
    ///
    /// ```
    /// use axum::extract::FromRequestParts;
    /// use axum::http::request::Parts;
    /// use axum_autodoc::{ApiRouter, DocContext, DocInput};
    /// use std::convert::Infallible;
    ///
    /// struct Legacy;
    ///
    /// impl<S: Send + Sync> FromRequestParts<S> for Legacy {
    ///     type Rejection = Infallible;
    ///
    ///     async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
    ///         Ok(Self)
    ///     }
    /// }
    ///
    /// impl DocInput for Legacy {
    ///     fn describe(cx: &mut DocContext<'_>) {
    ///         let operation = cx.operation();
    ///         operation.deprecated = true;
    ///         operation.summary = Some("Kept for old clients".to_string());
    ///     }
    /// }
    ///
    /// async fn old(_input: Legacy) {}
    ///
    /// let document = ApiRouter::<()>::new().get("/old", old).document();
    /// let (_, _, operation) = document.operations().next().unwrap();
    /// assert!(operation.deprecated);
    /// assert_eq!(operation.summary.as_deref(), Some("Kept for old clients"));
    /// ```
    pub fn operation(&mut self) -> &mut Operation {
        &mut self.operation
    }

    /// `T`'s request schema, registered as a component when `T` is a named type.
    pub fn input_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.input::<T>()
    }

    /// `T`'s response schema, registered as a component when `T` is a named type.
    pub fn output_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.output::<T>()
    }

    /// `T`'s request schema written inline, with no `$ref` at its top.
    pub fn inline_input_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.inline_input::<T>()
    }

    /// Documents a required request body of `content_type` with `T`'s request schema.
    pub fn body<T: JsonSchema + ?Sized>(&mut self, content_type: &str) {
        let schema = self.input_schema::<T>();
        self.operation.set_request_body(content_type, schema, true);
    }

    /// Documents a required request body of `content_type` with `schema`.
    ///
    /// The disabled build has no `openapi::Json` to build `schema` from; the [compile-time switch guide](https://axum-autodoc.hamcache.work/guide/compile-time-switch) lists what it removes.
    ///
    /// ```
    /// use axum::extract::FromRequestParts;
    /// use axum::http::request::Parts;
    /// use axum_autodoc::openapi::Json;
    /// use axum_autodoc::{ApiRouter, DocContext, DocInput};
    /// use std::convert::Infallible;
    ///
    /// fn binary() -> Json {
    ///     Json::object([("type", Json::string("string")), ("format", Json::string("binary"))])
    /// }
    ///
    /// struct Avatar;
    ///
    /// impl<S: Send + Sync> FromRequestParts<S> for Avatar {
    ///     type Rejection = Infallible;
    ///
    ///     async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
    ///         Ok(Self)
    ///     }
    /// }
    ///
    /// impl DocInput for Avatar {
    ///     fn describe(cx: &mut DocContext<'_>) {
    ///         cx.raw_body("image/png", binary());
    ///     }
    /// }
    ///
    /// async fn upload(_input: Avatar) {}
    ///
    /// let document = ApiRouter::<()>::new().put("/avatar", upload).document();
    /// let (_, _, operation) = document.operations().next().unwrap();
    /// let body = operation.request_body.as_ref().unwrap();
    /// assert!(body.required);
    /// assert_eq!(body.content["image/png"].schema, binary());
    /// ```
    pub fn raw_body(&mut self, content_type: &str, schema: Json) {
        self.operation.set_request_body(content_type, schema, true);
    }

    /// Documents a response for `status` with no content; an empty `description` becomes the
    /// status's reason phrase.
    pub fn response(&mut self, status: u16, description: &str) {
        let description = describe_status(status, description);
        self.operation
            .add_response(status, Response::empty(&description));
    }

    /// Documents a response for `status` whose `content_type` body has `T`'s response schema.
    pub fn content_response<T: JsonSchema + ?Sized>(&mut self, status: u16, content_type: &str) {
        let schema = self.output_schema::<T>();
        self.raw_response(status, content_type, schema);
    }

    /// Documents an `application/json` response for `status` with `T`'s response schema; an empty
    /// `description` becomes the status's reason phrase.
    pub fn json_response<T: JsonSchema + ?Sized>(&mut self, status: u16, description: &str) {
        let schema = self.output_schema::<T>();
        let description = describe_status(status, description);
        self.operation.add_response(
            status,
            Response::with_content(&description, "application/json", schema),
        );
    }

    /// Documents one `application/json` response with `T`'s schema for each `(status,
    /// description)`.
    pub fn error_responses<T: JsonSchema + ?Sized>(&mut self, responses: &[(u16, &str)]) {
        for (status, description) in responses {
            self.json_response::<T>(*status, description);
        }
    }

    /// Documents a response for `status` whose `content_type` body has `schema`.
    ///
    /// The disabled build has no `openapi::Json` to build `schema` from; the [compile-time switch guide](https://axum-autodoc.hamcache.work/guide/compile-time-switch) lists what it removes.
    ///
    /// ```
    /// use axum::response::{IntoResponse, Response};
    /// use axum_autodoc::openapi::Json;
    /// use axum_autodoc::{ApiRouter, DocContext, DocOutput};
    ///
    /// struct Csv;
    ///
    /// impl IntoResponse for Csv {
    ///     fn into_response(self) -> Response {
    ///         ([("content-type", "text/csv")], "id,name\n1,Ann\n").into_response()
    ///     }
    /// }
    ///
    /// impl DocOutput for Csv {
    ///     fn describe(cx: &mut DocContext<'_>) {
    ///         cx.raw_response(200, "text/csv", Json::object([("type", Json::string("string"))]));
    ///     }
    /// }
    ///
    /// async fn export() -> Csv {
    ///     Csv
    /// }
    ///
    /// let document = ApiRouter::<()>::new().get("/export", export).document();
    /// let (_, _, operation) = document.operations().next().unwrap();
    /// let schema = &operation.responses[&200].content["text/csv"].schema;
    /// assert_eq!(schema.get("type").and_then(Json::as_str), Some("string"));
    /// ```
    pub fn raw_response(&mut self, status: u16, content_type: &str, schema: Json) {
        let description = describe_status(status, "");
        self.operation.add_response(
            status,
            Response::with_content(&description, content_type, schema),
        );
    }

    /// Documents the route's path parameters from `T`: the fields of a struct, the items of a
    /// tuple, the values of a map, or `T` itself for every parameter.
    pub fn path_params_from<T: JsonSchema + ?Sized>(&mut self) {
        let inline = self.inline_input_schema::<T>();
        self.path_params_of(&inline, Schemas::input::<T>);
    }

    fn path_params_of(&mut self, inline: &Json, whole: fn(&mut Schemas) -> Json) {
        let names = self.path.params().to_vec();
        let fields = self.input_fields(inline);
        if !fields.is_empty() || inline.get("properties").is_some() {
            for name in &names {
                let schema = fields
                    .get(name)
                    .map(|field| field.schema.clone())
                    .or_else(|| inline.get("additionalProperties").cloned())
                    .unwrap_or_else(string_schema);
                self.operation.add_parameter(Parameter::path(name, schema));
            }
            return;
        }
        if let Some(items) = inline.get("prefixItems").and_then(Json::as_array) {
            for (name, schema) in names.iter().zip(items) {
                self.operation
                    .add_parameter(Parameter::path(name, schema.clone()));
            }
            return;
        }
        if let Some(values) = inline.get("additionalProperties") {
            for name in &names {
                self.operation
                    .add_parameter(Parameter::path(name, values.clone()));
            }
            return;
        }
        let schema = whole(self.schemas);
        for name in &names {
            self.operation
                .add_parameter(Parameter::path(name, schema.clone()));
        }
    }

    /// Documents one query parameter per field of `T`, required when the field is.
    pub fn query_params_from<T: JsonSchema + ?Sized>(&mut self) {
        let inline = self.inline_input_schema::<T>();
        self.query_params_of(&inline);
    }

    fn query_params_of(&mut self, inline: &Json) {
        for (name, field) in self.input_fields(inline) {
            self.operation
                .add_parameter(Parameter::query(&name, field.schema, field.required));
        }
    }

    fn input_fields(&self, schema: &Json) -> BTreeMap<String, Field> {
        collect_fields(
            &|reference| self.schemas.input_definition(reference),
            schema,
            0,
        )
    }

    /// Registers the security scheme `scheme` under `name`, unless one is already registered
    /// there, and requires it for this operation.
    pub fn security_scheme(&mut self, name: &str, scheme: SecurityScheme) {
        self.security_schemes
            .entry(name.to_string())
            .or_insert(scheme);
        self.operation.require_security(name);
    }

    /// Requires the security scheme registered under `name` for this operation.
    pub fn require_security(&mut self, name: &str) {
        self.operation.require_security(name);
    }
}

pub(crate) fn describe_alone<R>(
    schemas: &mut Schemas,
    describe: impl FnOnce(&mut DocContext<'_>) -> R,
) -> (R, Operation) {
    let path = RoutePath::parse("/");
    let mut cx = DocContext::new(Method::Get, &path, schemas);
    let described = describe(&mut cx);
    (described, cx.operation)
}

const MAX_FIELD_DEPTH: usize = 16;

struct Field {
    schema: Json,
    required: bool,
}

fn collect_fields(
    resolve: &dyn Fn(&str) -> Option<Json>,
    schema: &Json,
    depth: usize,
) -> BTreeMap<String, Field> {
    let mut fields = BTreeMap::new();
    if depth >= MAX_FIELD_DEPTH {
        return fields;
    }
    if let Some(target) = schema.get("$ref").and_then(Json::as_str).and_then(resolve) {
        fields = collect_fields(resolve, &target, depth + 1);
    }
    if let Some(properties) = schema.get("properties").and_then(Json::as_object) {
        let required = schema.required_names();
        for (name, property) in properties {
            merge_required(
                &mut fields,
                name,
                property,
                required.contains(&name.as_str()),
            );
        }
    }
    for name in schema.required_names() {
        if let Some(field) = fields.get_mut(name) {
            field.required = true;
        }
    }
    if let Some(members) = schema.get("allOf").and_then(Json::as_array) {
        for member in members {
            for (name, field) in collect_fields(resolve, member, depth + 1) {
                merge_required(&mut fields, &name, &field.schema, field.required);
            }
        }
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(members) = schema.get(key).and_then(Json::as_array) {
            merge_alternatives(&mut fields, members, resolve, depth);
        }
    }
    fields
}

fn merge_required(fields: &mut BTreeMap<String, Field>, name: &str, schema: &Json, required: bool) {
    match fields.get_mut(name) {
        Some(field) => field.required |= required,
        None => {
            fields.insert(
                name.to_string(),
                Field {
                    schema: schema.clone(),
                    required,
                },
            );
        }
    }
}

fn merge_alternatives(
    fields: &mut BTreeMap<String, Field>,
    members: &[Json],
    resolve: &dyn Fn(&str) -> Option<Json>,
    depth: usize,
) {
    let alternatives: Vec<BTreeMap<String, Field>> = members
        .iter()
        .map(|member| collect_fields(resolve, member, depth + 1))
        .collect();
    let mut names: Vec<&String> = alternatives.iter().flat_map(BTreeMap::keys).collect();
    names.sort();
    names.dedup();
    for name in names {
        let present: Vec<&Field> = alternatives.iter().filter_map(|a| a.get(name)).collect();
        let required = present.len() == alternatives.len() && present.iter().all(|f| f.required);
        let schema = join_schemas(present.iter().map(|field| &field.schema));
        merge_required(fields, name, &schema, required);
    }
}

fn join_schemas<'a>(schemas: impl Iterator<Item = &'a Json>) -> Json {
    let mut distinct: Vec<&Json> = Vec::new();
    for schema in schemas {
        if !distinct.contains(&schema) {
            distinct.push(schema);
        }
    }
    if let [only] = distinct.as_slice() {
        return (*only).clone();
    }
    let constants: Option<Vec<Json>> = distinct
        .iter()
        .map(|schema| schema.get("const").cloned())
        .collect();
    if let Some(values) = constants {
        let strings = values.iter().all(|value| value.as_str().is_some());
        let mut joined = vec![("enum", Json::Array(values))];
        if strings {
            joined.push(("type", Json::string("string")));
        }
        return Json::object(joined);
    }
    Json::object([(
        "anyOf",
        Json::Array(distinct.into_iter().cloned().collect()),
    )])
}

pub(crate) fn describe_status(status: u16, description: &str) -> String {
    if !description.is_empty() {
        return description.to_string();
    }
    StatusCode::from_u16(status)
        .ok()
        .and_then(|s| s.canonical_reason())
        .unwrap_or("Response")
        .to_string()
}

fn string_schema() -> Json {
    Json::object([("type", Json::string("string"))])
}

#[cfg(all(test, not(autodoc_disabled)))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Pair {
        a: u32,
        b: Option<String>,
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    enum Kind {
        One,
        Two,
    }

    fn params_of(
        path: &str,
        schemas: &mut Schemas,
        describe: impl FnOnce(&mut DocContext<'_>),
    ) -> serde_json::Value {
        let path = RoutePath::parse(path);
        let mut cx = DocContext::new(Method::Get, &path, schemas);
        describe(&mut cx);
        let (operation, _) = cx.finish();
        serde_json::to_value(&operation.parameters).unwrap()
    }

    #[test]
    fn path_params_from_a_struct_takes_each_field_schema() {
        let mut schemas = Schemas::new();
        let params = params_of("/{a}/{c}", &mut schemas, |cx| {
            cx.path_params_from::<Pair>();
        });

        assert_eq!(
            params,
            json!([
                {"name": "a", "in": "path", "required": true, "schema": {"type": "integer", "format": "uint32", "minimum": 0}},
                {"name": "c", "in": "path", "required": true, "schema": {"type": "string"}},
            ])
        );
        assert!(schemas.is_empty());
    }

    #[test]
    fn path_params_from_a_tuple_takes_the_items_in_order() {
        let mut schemas = Schemas::new();
        let params = params_of("/{x}/{y}", &mut schemas, |cx| {
            cx.path_params_from::<(u32, String)>();
        });

        assert_eq!(
            params,
            json!([
                {"name": "x", "in": "path", "required": true, "schema": {"type": "integer", "format": "uint32", "minimum": 0}},
                {"name": "y", "in": "path", "required": true, "schema": {"type": "string"}},
            ])
        );
        assert!(schemas.is_empty());
    }

    #[test]
    fn path_params_from_a_map_gives_every_parameter_the_value_schema() {
        let mut schemas = Schemas::new();
        let params = params_of("/{x}/{y}", &mut schemas, |cx| {
            cx.path_params_from::<BTreeMap<String, bool>>();
        });

        assert_eq!(
            params,
            json!([
                {"name": "x", "in": "path", "required": true, "schema": {"type": "boolean"}},
                {"name": "y", "in": "path", "required": true, "schema": {"type": "boolean"}},
            ])
        );
        assert!(schemas.is_empty());
    }

    #[test]
    fn path_params_from_a_scalar_names_it_once_and_registers_it_only_then() {
        let mut schemas = Schemas::new();
        let params = params_of("/{x}/{y}", &mut schemas, |cx| {
            cx.path_params_from::<Kind>();
        });

        assert_eq!(
            params,
            json!([
                {"name": "x", "in": "path", "required": true, "schema": {"$ref": "#/x-autodoc-input/Kind"}},
                {"name": "y", "in": "path", "required": true, "schema": {"$ref": "#/x-autodoc-input/Kind"}},
            ])
        );
        assert!(!schemas.is_empty());
    }

    #[test]
    fn path_params_from_a_struct_registers_no_component() {
        let mut schemas = Schemas::new();
        params_of("/{a}", &mut schemas, |cx| {
            cx.path_params_from::<Pair>();
        });

        assert!(schemas.is_empty());
    }

    #[test]
    fn query_params_from_a_struct_marks_the_required_fields() {
        let mut schemas = Schemas::new();
        let params = params_of("/", &mut schemas, |cx| {
            cx.query_params_from::<Pair>();
        });

        assert_eq!(params[0]["name"], "a");
        assert_eq!(params[0]["in"], "query");
        assert_eq!(params[0]["required"], true);
        assert_eq!(params[1]["name"], "b");
        assert_eq!(params[1]["required"], false);
        assert_eq!(params.as_array().unwrap().len(), 2);
        assert!(schemas.is_empty());
    }
}
