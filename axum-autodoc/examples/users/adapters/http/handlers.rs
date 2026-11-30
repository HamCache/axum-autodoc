use super::dto::{
    Claims, CreateUserRequest, ListUsersQuery, TokenRequest, TokenResponse, UserPath, UserResponse,
};
use super::errors::IssueTokenError;
use super::state::AppState;
use crate::application::{
    CreateUser, CreateUserError, DeleteUserError, FindUserError, ListUsersError,
};
use crate::domain::{Page, UserId};
use axum::extract::State;
use axum::Json;
use axum_autodoc::{api, Auth, Body, Created, NoContent, Params, Query};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[api(hide)]
pub async fn health() -> &'static str {
    "ok"
}

#[api(
    tag = "Auth",
    summary = "Issue a demo access token",
    description = "Any non-empty name is accepted. The token is valid for one hour."
)]
pub async fn issue_token(
    State(state): State<AppState>,
    Body(body): Body<TokenRequest>,
) -> Result<Json<TokenResponse>, IssueTokenError> {
    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
        + 3600;
    let token = state.jwt.sign(&Claims {
        sub: body.name,
        exp,
    })?;
    Ok(Json(TokenResponse { token }))
}

#[api(summary = "List users")]
pub async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> Result<Json<Vec<UserResponse>>, ListUsersError> {
    let users = state
        .users
        .list_users(Page::new(query.page, query.size))
        .await?;
    Ok(Json(users.into_iter().map(UserResponse::from).collect()))
}

#[api(summary = "Find a user by id")]
pub async fn find_user(
    State(state): State<AppState>,
    Params(path): Params<UserPath>,
) -> Result<Json<UserResponse>, FindUserError> {
    let user = state.users.find_user(UserId(path.id)).await?;
    Ok(Json(user.into()))
}

#[api(
    summary = "Create a user",
    description = "The email must not be used by another user."
)]
pub async fn create_user(
    State(state): State<AppState>,
    Body(body): Body<CreateUserRequest>,
) -> Result<Created<UserResponse>, CreateUserError> {
    let user = state
        .users
        .create_user(CreateUser {
            name: body.name,
            email: body.email,
        })
        .await?;
    Ok(Created(user.into()))
}

#[api(summary = "Delete a user")]
pub async fn delete_user(
    State(state): State<AppState>,
    Auth(_claims): Auth<Claims>,
    Params(path): Params<UserPath>,
) -> Result<NoContent, DeleteUserError> {
    state.users.delete_user(UserId(path.id)).await?;
    Ok(NoContent)
}
