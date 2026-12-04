use axum::Json;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_autodoc::ApiRouter;
use std::convert::Infallible;

struct Tenant;

impl<S: Send + Sync> FromRequestParts<S> for Tenant {
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Tenant)
    }
}

async fn list(_tenant: Tenant) -> Json<u32> {
    Json(1)
}

fn main() {
    let _ = ApiRouter::<()>::new().get("/items", list);
}
