#[cfg(feature = "macros")]
use super::docs::DocContext;
use super::docs::DocOutput;
use axum::response::{IntoResponse, Response};
use std::fmt;
use std::marker::PhantomData;

pub struct Documented<R, D> {
    response: R,
    documented_by: PhantomData<fn() -> D>,
}

impl<R, D> Documented<R, D> {
    pub fn new(response: R) -> Self {
        Self {
            response,
            documented_by: PhantomData,
        }
    }

    #[deprecated(since = "0.3.1", note = "has no replacement; removed in 0.4.0")]
    pub fn into_inner(self) -> R {
        self.response
    }
}

impl<R: fmt::Debug, D> fmt::Debug for Documented<R, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Documented").field(&self.response).finish()
    }
}

impl<R: IntoResponse, D> IntoResponse for Documented<R, D> {
    fn into_response(self) -> Response {
        self.response.into_response()
    }
}

impl<R, D: DocOutput> DocOutput for Documented<R, D> {}

#[cfg(feature = "macros")]
pub fn describe_response<T: DocOutput>(_cx: &mut DocContext<'_>, _status: u16, _description: &str) {
}
