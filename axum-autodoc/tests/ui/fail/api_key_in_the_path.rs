use axum_autodoc::{ApiKeyAuth, ApiKeyLocation};

struct Partner;

impl ApiKeyAuth for Partner {
    type State = ();
    const SCHEME: &'static str = "partnerKey";
    const NAME: &'static str = "key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Path;

    async fn verify(_key: &str, _state: &()) -> axum::response::Result<Option<Self>> {
        Ok(None)
    }
}

fn main() {}
