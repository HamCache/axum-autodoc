use crate::domain::Method;
use axum::handler::Handler;
use axum::routing::{self, MethodRouter};

pub fn method_router<H, T, S>(method: Method, handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    match method {
        Method::Get => routing::get(handler),
        Method::Post => routing::post(handler),
        Method::Put => routing::put(handler),
        Method::Patch => routing::patch(handler),
        Method::Delete => routing::delete(handler),
        Method::Head => routing::head(handler),
        Method::Options => routing::options(handler),
        Method::Trace => routing::trace(handler),
    }
}
