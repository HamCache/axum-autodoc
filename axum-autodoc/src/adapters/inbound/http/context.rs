use crate::adapters::outbound::Schemas;
use crate::domain::{Json, Method, Operation, Parameter, Response, RoutePath, SecurityScheme};
use axum::http::StatusCode;
use schemars::JsonSchema;
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct DocContext<'a> {
    method: Method,
    path: &'a RoutePath,
    schemas: &'a mut Schemas,
    operation: Operation,
    security_schemes: BTreeMap<String, SecurityScheme>,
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

    pub fn method(&self) -> Method {
        self.method
    }

    pub fn path_params(&self) -> &[String] {
        self.path.params()
    }

    pub fn operation(&mut self) -> &mut Operation {
        &mut self.operation
    }

    pub fn input_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.input::<T>()
    }

    pub fn output_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.output::<T>()
    }

    pub fn inline_input_schema<T: JsonSchema + ?Sized>(&mut self) -> Json {
        self.schemas.inline_input::<T>()
    }

    pub fn body<T: JsonSchema + ?Sized>(&mut self, content_type: &str) {
        let schema = self.input_schema::<T>();
        self.operation.set_request_body(content_type, schema, true);
    }

    pub fn raw_body(&mut self, content_type: &str, schema: Json) {
        self.operation.set_request_body(content_type, schema, true);
    }

    pub fn response(&mut self, status: u16, description: &str) {
        let description = describe_status(status, description);
        self.operation
            .add_response(status, Response::empty(&description));
    }

    pub fn content_response<T: JsonSchema + ?Sized>(&mut self, status: u16, content_type: &str) {
        let schema = self.output_schema::<T>();
        self.raw_response(status, content_type, schema);
    }

    pub fn json_response<T: JsonSchema + ?Sized>(&mut self, status: u16, description: &str) {
        let schema = self.output_schema::<T>();
        let description = describe_status(status, description);
        self.operation.add_response(
            status,
            Response::with_content(&description, "application/json", schema),
        );
    }

    pub fn error_responses<T: JsonSchema + ?Sized>(&mut self, responses: &[(u16, &str)]) {
        for (status, description) in responses {
            self.json_response::<T>(*status, description);
        }
    }

    pub fn raw_response(&mut self, status: u16, content_type: &str, schema: Json) {
        let description = describe_status(status, "");
        self.operation.add_response(
            status,
            Response::with_content(&description, content_type, schema),
        );
    }

    pub fn path_params_from<T: JsonSchema + ?Sized>(&mut self) {
        let inline = self.inline_input_schema::<T>();
        let names = self.path.params().to_vec();
        if let Some(properties) = inline.get("properties").and_then(Json::as_object) {
            for name in &names {
                let schema = properties
                    .get(name)
                    .or_else(|| inline.get("additionalProperties"))
                    .cloned()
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
        let schema = self.input_schema::<T>();
        for name in &names {
            self.operation
                .add_parameter(Parameter::path(name, schema.clone()));
        }
    }

    pub fn query_params_from<T: JsonSchema + ?Sized>(&mut self) {
        let inline = self.inline_input_schema::<T>();
        let required = inline.required_names();
        if let Some(properties) = inline.get("properties").and_then(Json::as_object) {
            for (name, schema) in properties {
                let is_required = required.contains(&name.as_str());
                self.operation
                    .add_parameter(Parameter::query(name, schema.clone(), is_required));
            }
        }
    }

    pub fn security_scheme(&mut self, name: &str, scheme: SecurityScheme) {
        self.security_schemes
            .entry(name.to_string())
            .or_insert(scheme);
        self.operation.require_security(name);
    }
}

fn describe_status(status: u16, description: &str) -> String {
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
