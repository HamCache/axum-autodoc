// Run: `JWT_PRIVATE_KEY=axum-autodoc/tests/keys/rsa-test-private.pem JWT_PUBLIC_KEY=axum-autodoc/tests/keys/rsa-test-public.pem cargo run -p axum-autodoc --example jwt_keys --features jwt,test-client`; it issues and verifies a token, serving nothing
use axum::Json;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum_autodoc::error::InvalidJwtSecret;
use axum_autodoc::jsonwebtoken::Algorithm;
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[derive(Clone)]
struct AppState {
    jwt: JwtKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}

async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

fn issuer_keys(private_pem: &[u8], public_pem: &[u8]) -> Result<JwtKeys, InvalidJwtSecret> {
    JwtKeys::rsa_pem(private_pem, public_pem, Algorithm::RS256)
}

fn verifier_keys(public_pem: &[u8]) -> Result<JwtKeys, InvalidJwtSecret> {
    JwtKeys::rsa_verifier_pem(public_pem, Algorithm::RS256)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let private_pem = std::fs::read(std::env::var("JWT_PRIVATE_KEY")?)?;
    let public_pem = std::fs::read(std::env::var("JWT_PUBLIC_KEY")?)?;

    let exp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + 3600;
    let token = issuer_keys(&private_pem, &public_pem)?.sign(&Claims {
        sub: "ann".to_string(),
        exp,
    })?;

    let app = ApiRouter::new().get("/me", me).test_client(AppState {
        jwt: verifier_keys(&public_pem)?,
    });
    let reply = app.get("/me").bearer(&token).send().await;
    assert_eq!(reply.status(), StatusCode::OK);
    println!("{}", reply.json::<String>());
    Ok(())
}
