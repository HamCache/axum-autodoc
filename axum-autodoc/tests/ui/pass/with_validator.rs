use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema, validator::Validate)]
struct NewUser {
    #[validate(length(min = 1))]
    name: String,
}

mod named {
    use super::NewUser;
    use axum_autodoc::{ApiRouter, with_validator};
    use validator::Validate;

    async fn create(with_validator::Body(user): with_validator::Body<NewUser>) -> String {
        user.name
    }

    pub fn app() -> axum::Router {
        let user = NewUser { name: "Ann".to_string() };
        assert!(user.validate().is_ok());
        ApiRouter::new().post("/users", create).finish(())
    }
}

mod everything {
    use super::NewUser;
    use axum_autodoc::with_validator::Body;
    use axum_autodoc::*;
    use validator::Validate;

    async fn create(Body(user): Body<NewUser>) -> String {
        user.name
    }

    pub fn app() -> axum::Router {
        let user = NewUser { name: "Ann".to_string() };
        assert!(user.validate().is_ok());
        ApiRouter::new().post("/users", create).finish(())
    }
}

fn main() {
    let _ = (named::app(), everything::app());
}
