use super::context::DocContext;
use super::output::DocOutput;
#[cfg(feature = "macros")]
use super::status::describe_moved;
use axum::response::{IntoResponse, Response};
use std::fmt;
use std::marker::PhantomData;

/// A response `R` documented as `D` documents: the way in for a response whose type cannot
/// describe itself, such as axum's `Response` or your own `IntoResponse` part.
///
/// It answers exactly what `R` answers; `D` is used only for the document.
///
/// ```
/// use axum::Json;
/// use axum::response::{IntoResponse, Response};
/// use axum_autodoc::{ApiRouter, Documented};
///
/// async fn legacy() -> Documented<Response, Json<Vec<String>>> {
///     Documented::new(Json(vec!["Ann".to_string()]).into_response())
/// }
///
/// let document = ApiRouter::<()>::new().get("/names", legacy).document();
/// let (_, _, operation) = document.operations().next().unwrap();
/// assert!(operation.responses[&200].content.contains_key("application/json"));
/// ```
pub struct Documented<R, D> {
    response: R,
    documented_by: PhantomData<fn() -> D>,
}

impl<R, D> Documented<R, D> {
    /// Wraps `response`, which is sent unchanged.
    pub fn new(response: R) -> Self {
        Self {
            response,
            documented_by: PhantomData,
        }
    }

    /// Returns the wrapped response.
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

impl<R, D: DocOutput> DocOutput for Documented<R, D> {
    fn describe(cx: &mut DocContext<'_>) {
        D::describe(cx);
    }
}

#[doc(hidden)]
#[cfg(feature = "macros")]
pub fn describe_response<T: DocOutput>(cx: &mut DocContext<'_>, status: u16, description: &str) {
    describe_moved::<T>(cx, status);
    if let Some(response) = cx.operation().responses.get_mut(&status)
        && !description.is_empty()
    {
        response.description = description.to_string();
    }
}
