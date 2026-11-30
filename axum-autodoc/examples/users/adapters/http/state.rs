use super::dto::UserEvent;
use crate::application::UserService;
use axum::extract::FromRef;
use axum_autodoc::JwtKeys;
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct AppState {
    pub users: UserService,
    pub jwt: JwtKeys,
    pub events: broadcast::Sender<UserEvent>,
}

impl AppState {
    pub fn new(users: UserService, jwt: JwtKeys) -> Self {
        let (events, _) = broadcast::channel(64);
        Self { users, jwt, events }
    }
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}
