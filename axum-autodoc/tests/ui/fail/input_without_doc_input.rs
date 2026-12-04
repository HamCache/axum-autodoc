use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_autodoc::DocInput;
use std::convert::Infallible;

struct Tenant;

impl<S: Send + Sync> FromRequestParts<S> for Tenant {
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Tenant)
    }
}

fn input<T: DocInput>() {}

fn main() {
    input::<Tenant>();
}
