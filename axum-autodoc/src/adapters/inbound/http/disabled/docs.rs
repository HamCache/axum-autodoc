use crate::domain::{Method, SecurityScheme};
use std::convert::Infallible;
use std::marker::PhantomData;

#[derive(Debug)]
pub struct DocContext<'a> {
    never: Infallible,
    lifetime: PhantomData<&'a mut ()>,
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl DocContext<'_> {
    pub fn method(&self) -> Method {
        match self.never {}
    }

    pub fn path_params(&self) -> &[String] {
        match self.never {}
    }

    pub fn body<T: ?Sized>(&mut self, _content_type: &str) {}

    pub fn raw_body<J>(&mut self, _content_type: &str, _schema: J) {}

    pub fn response(&mut self, _status: u16, _description: &str) {}

    pub fn content_response<T: ?Sized>(&mut self, _status: u16, _content_type: &str) {}

    pub fn json_response<T: ?Sized>(&mut self, _status: u16, _description: &str) {}

    pub fn error_responses<T: ?Sized>(&mut self, _responses: &[(u16, &str)]) {}

    pub fn raw_response<J>(&mut self, _status: u16, _content_type: &str, _schema: J) {}

    pub fn path_params_from<T: ?Sized>(&mut self) {}

    pub fn query_params_from<T: ?Sized>(&mut self) {}

    pub fn security_scheme(&mut self, _name: &str, _scheme: SecurityScheme) {}

    pub fn require_security(&mut self, _name: &str) {}

    pub fn input_schema<T: ?Sized>(&mut self) {}

    pub fn output_schema<T: ?Sized>(&mut self) {}

    pub fn inline_input_schema<T: ?Sized>(&mut self) {}
}

pub trait DocInput {
    fn describe(_cx: &mut DocContext<'_>) {}
}

pub trait DocOutput {
    fn describe(_cx: &mut DocContext<'_>) {}
}

pub trait DocError {
    fn responses() -> Vec<(u16, &'static str)>;

    fn describe(_cx: &mut DocContext<'_>) {}
}

pub trait DocHandler<Args> {}

impl<F, Args> DocHandler<Args> for F {}
