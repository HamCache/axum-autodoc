use super::dto::{
    AvatarResponse, ChatIn, ChatOut, Claims, ClientInfo, CreateUserRequest, ListUsersQuery,
    NewAvatar, Session, SessionResponse, TokenRequest, TokenResponse, UserEvent, UserPath,
    UserResponse,
};
use super::errors::IssueTokenError;
use super::state::AppState;
use crate::application::{
    CreateUser, CreateUserError, DeleteUserError, FindUserError, ListUsersError,
};
use crate::domain::{Page, UserId};
use axum::Json;
use axum::extract::State;
use axum::response::NoContent;
use axum::response::sse::KeepAlive;
use axum_autodoc::error::SocketError;
use axum_autodoc::{
    Auth, Body, Cookies, Created, EventStream, Headers, Params, Query, Socket, SocketConnection,
    SocketUpgrade, Status, Upload, api,
};
use futures_util::stream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast::error::RecvError;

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
    let user = UserResponse::from(user);
    let _ = state.events.send(UserEvent::Created { user: user.clone() });
    Ok(Created(user))
}

#[api(summary = "Delete a user")]
pub async fn delete_user(
    State(state): State<AppState>,
    Auth(_claims): Auth<Claims>,
    Params(path): Params<UserPath>,
) -> Result<NoContent, DeleteUserError> {
    state.users.delete_user(UserId(path.id)).await?;
    let _ = state.events.send(UserEvent::Deleted { id: path.id });
    Ok(NoContent)
}

#[api(
    summary = "Upload an avatar",
    description = "A multipart form with the image and an optional caption."
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    Params(path): Params<UserPath>,
    Upload(form): Upload<NewAvatar>,
) -> Result<Status<201, Json<AvatarResponse>>, FindUserError> {
    state.users.find_user(UserId(path.id)).await?;
    Ok(Status(Json(AvatarResponse {
        bytes: form.image.bytes.len(),
        content_type: form.image.content_type,
        caption: form.caption,
    })))
}

#[api(
    summary = "Follow user changes",
    description = "One event for every user created or deleted while the stream is open."
)]
pub async fn user_events(State(state): State<AppState>) -> EventStream<UserEvent> {
    let receiver = state.events.subscribe();
    let events = stream::unfold(receiver, |mut receiver| async move {
        match receiver.recv().await {
            Ok(event) => Some((event, receiver)),
            Err(RecvError::Lagged(_) | RecvError::Closed) => None,
        }
    });
    EventStream::new(events).keep_alive(KeepAlive::default())
}

#[api(
    summary = "Chat",
    description = "Every chat message is answered with its number and the same text; a frame that is not a chat message is skipped."
)]
pub async fn chat(socket: Socket<ChatIn, ChatOut>) -> SocketUpgrade {
    socket.on_upgrade(converse)
}

async fn converse(mut connection: SocketConnection<ChatIn, ChatOut>) {
    let mut number = 0;
    loop {
        let message = match connection.recv().await {
            Some(Ok(message)) => message,
            Some(Err(SocketError::Decode(_))) => continue,
            Some(Err(_)) | None => break,
        };
        number += 1;
        let reply = ChatOut {
            number,
            text: message.text,
        };
        if connection.send(&reply).await.is_err() {
            break;
        }
    }
}

#[api(
    summary = "Read the session",
    description = "The session comes from the `sid` and `theme` cookies, the caller from two headers."
)]
pub async fn session(
    Headers(client): Headers<ClientInfo>,
    Cookies(session): Cookies<Session>,
) -> Json<SessionResponse> {
    Json(SessionResponse {
        sid: session.sid,
        theme: session.theme.unwrap_or(0),
        request_id: client.request_id,
        retries: client.retries.unwrap_or(0),
    })
}
