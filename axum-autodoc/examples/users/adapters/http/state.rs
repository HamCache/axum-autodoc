use crate::application::UserService;
use axum::extract::FromRef;
use axum_autodoc::JwtKeys;

#[derive(Debug, Clone)]
pub struct AppState {
    pub users: UserService,
    pub jwt: JwtKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}
