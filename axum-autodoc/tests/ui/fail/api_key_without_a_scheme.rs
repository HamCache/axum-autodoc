use axum_autodoc::{ApiKeyAuth, ApiKeyLocation};

struct Partner;

impl ApiKeyAuth for Partner {
    type State = ();
    const NAME: &'static str = "x-api-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(_key: &str, _state: &()) -> axum::response::Result<Option<Self>> {
        Ok(None)
    }
}

fn main() {}
