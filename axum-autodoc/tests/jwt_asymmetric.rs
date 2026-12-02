#![cfg(feature = "jwt")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use common::{PinDocument, send};
use jsonwebtoken::Algorithm;
use serde::{Deserialize, Serialize};

const RSA_PRIVATE: &[u8] = include_bytes!("keys/rsa-test-private.pem");
const RSA_PUBLIC: &[u8] = include_bytes!("keys/rsa-test-public.pem");
const RSA_OTHER_PRIVATE: &[u8] = include_bytes!("keys/rsa-other-test-private.pem");
const RSA_OTHER_PUBLIC: &[u8] = include_bytes!("keys/rsa-other-test-public.pem");
const EC_PRIVATE: &[u8] = include_bytes!("keys/ec-test-private.pem");
const EC_PUBLIC: &[u8] = include_bytes!("keys/ec-test-public.pem");
const EC384_PRIVATE: &[u8] = include_bytes!("keys/ec384-test-private.pem");
const EC384_PUBLIC: &[u8] = include_bytes!("keys/ec384-test-public.pem");
const EC_OTHER_PRIVATE: &[u8] = include_bytes!("keys/ec-other-test-private.pem");
const EC_OTHER_PUBLIC: &[u8] = include_bytes!("keys/ec-other-test-public.pem");
const ED_PRIVATE: &[u8] = include_bytes!("keys/ed-test-private.pem");
const ED_PUBLIC: &[u8] = include_bytes!("keys/ed-test-public.pem");
const ED_OTHER_PRIVATE: &[u8] = include_bytes!("keys/ed-other-test-private.pem");
const ED_OTHER_PUBLIC: &[u8] = include_bytes!("keys/ed-other-test-public.pem");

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

fn claims() -> Claims {
    Claims {
        sub: "ann".into(),
        exp: 4_102_444_800,
    }
}

async fn call(keys: JwtKeys, token: &str) -> common::Reply {
    let app = ApiRouter::new()
        .get("/me", me)
        .pinned()
        .finish(AppState { jwt: keys });
    let request = Request::get("/me")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    send(&app, request).await
}

async fn accepted(signer: &JwtKeys, verifier: JwtKeys) {
    let token = signer.sign(&claims()).unwrap();
    let reply = call(verifier, &token).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), "ann");
}

#[tokio::test]
async fn rsa_family_round_trips() {
    for algorithm in [
        Algorithm::RS256,
        Algorithm::RS384,
        Algorithm::RS512,
        Algorithm::PS256,
        Algorithm::PS384,
        Algorithm::PS512,
    ] {
        let keys = JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, algorithm).unwrap();
        accepted(&keys, keys.clone()).await;
    }
}

#[tokio::test]
async fn ec_family_round_trips() {
    let keys = JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::ES256).unwrap();
    accepted(&keys, keys.clone()).await;
}

#[tokio::test]
async fn ed_family_round_trips() {
    let keys = JwtKeys::ed_pem(ED_PRIVATE, ED_PUBLIC).unwrap();
    accepted(&keys, keys.clone()).await;
}

#[tokio::test]
async fn token_from_another_key_is_unauthorized() {
    let cases = [
        (
            JwtKeys::rsa_pem(RSA_OTHER_PRIVATE, RSA_OTHER_PUBLIC, Algorithm::RS256).unwrap(),
            JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::RS256).unwrap(),
        ),
        (
            JwtKeys::ec_pem(EC_OTHER_PRIVATE, EC_OTHER_PUBLIC, Algorithm::ES256).unwrap(),
            JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::ES256).unwrap(),
        ),
        (
            JwtKeys::ed_pem(ED_OTHER_PRIVATE, ED_OTHER_PUBLIC).unwrap(),
            JwtKeys::ed_pem(ED_PRIVATE, ED_PUBLIC).unwrap(),
        ),
    ];
    for (signer, verifier) in cases {
        let token = signer.sign(&claims()).unwrap();
        assert_eq!(
            call(verifier, &token).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
}

#[tokio::test]
async fn token_with_another_algorithm_is_unauthorized() {
    let signer = JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::RS384).unwrap();
    let verifier = JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::RS256).unwrap();
    let token = signer.sign(&claims()).unwrap();
    assert_eq!(
        call(verifier, &token).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[test]
fn constructors_refuse_algorithms_outside_their_family() {
    assert!(JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::ES256).is_err());
    assert!(JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::HS256).is_err());
    assert!(JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::EdDSA).is_err());
    assert!(JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::RS256).is_err());
    assert!(JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::EdDSA).is_err());
    assert!(JwtKeys::rsa_verifier_pem(RSA_PUBLIC, Algorithm::ES256).is_err());
    assert!(JwtKeys::ec_verifier_pem(EC_PUBLIC, Algorithm::PS256).is_err());
}

#[test]
fn constructors_refuse_key_material_of_another_kind() {
    assert!(JwtKeys::rsa_pem(b"not a key", RSA_PUBLIC, Algorithm::RS256).is_err());
    assert!(JwtKeys::rsa_pem(RSA_PRIVATE, b"not a key", Algorithm::RS256).is_err());
    assert!(JwtKeys::ed_verifier_pem(b"not a key").is_err());
}

#[tokio::test]
async fn verifier_only_keys_verify_tokens_from_the_issuer() {
    let rsa = JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::PS256).unwrap();
    accepted(
        &rsa,
        JwtKeys::rsa_verifier_pem(RSA_PUBLIC, Algorithm::PS256).unwrap(),
    )
    .await;
    let ec = JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::ES256).unwrap();
    accepted(
        &ec,
        JwtKeys::ec_verifier_pem(EC_PUBLIC, Algorithm::ES256).unwrap(),
    )
    .await;
    let ed = JwtKeys::ed_pem(ED_PRIVATE, ED_PUBLIC).unwrap();
    accepted(&ed, JwtKeys::ed_verifier_pem(ED_PUBLIC).unwrap()).await;
}

#[test]
fn verifier_only_keys_refuse_to_sign() {
    for keys in [
        JwtKeys::rsa_verifier_pem(RSA_PUBLIC, Algorithm::RS256).unwrap(),
        JwtKeys::ec_verifier_pem(EC_PUBLIC, Algorithm::ES256).unwrap(),
        JwtKeys::ed_verifier_pem(ED_PUBLIC).unwrap(),
    ] {
        let error = keys.sign(&claims()).unwrap_err();
        assert!(error.to_string().starts_with("cannot sign token"));
    }
}

#[tokio::test]
async fn verifier_only_keys_keep_configured_validation() {
    let signer = JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::RS256).unwrap();
    let verifier = JwtKeys::rsa_verifier_pem(RSA_PUBLIC, Algorithm::RS256)
        .unwrap()
        .with_validation(|v| v.set_required_spec_claims(&["exp", "iss"]));
    let token = signer.sign(&claims()).unwrap();
    assert_eq!(
        call(verifier, &token).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[test]
fn debug_prints_no_key_material() {
    let keys = [
        JwtKeys::rsa_pem(RSA_PRIVATE, RSA_PUBLIC, Algorithm::RS256).unwrap(),
        JwtKeys::rsa_verifier_pem(RSA_PUBLIC, Algorithm::RS256).unwrap(),
        JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::ES256).unwrap(),
        JwtKeys::ed_pem(ED_PRIVATE, ED_PUBLIC).unwrap(),
    ];
    let pems = [
        RSA_PRIVATE,
        RSA_PUBLIC,
        EC_PRIVATE,
        EC_PUBLIC,
        ED_PRIVATE,
        ED_PUBLIC,
    ];
    for key in keys {
        let printed = format!("{key:?}");
        assert!(printed.contains("JwtKeys"));
        assert!(!printed.contains("PRIVATE"));
        assert!(!printed.contains("PUBLIC"));
        for pem in pems {
            let body: String = String::from_utf8_lossy(pem)
                .lines()
                .filter(|line| !line.starts_with("-----"))
                .collect();
            assert!(!printed.contains(&body[..24]));
        }
    }
}

#[test]
fn ec_keys_must_match_the_algorithm_curve() {
    assert!(JwtKeys::ec_verifier_pem(EC_PUBLIC, Algorithm::ES384).is_err());
    assert!(JwtKeys::ec_verifier_pem(EC384_PUBLIC, Algorithm::ES256).is_err());
    assert!(JwtKeys::ec_pem(EC_PRIVATE, EC_PUBLIC, Algorithm::ES384).is_err());
    assert!(JwtKeys::ec_pem(EC384_PRIVATE, EC384_PUBLIC, Algorithm::ES256).is_err());
}

#[test]
fn ec_keys_of_the_right_curve_round_trip() {
    let signer = JwtKeys::ec_pem(EC384_PRIVATE, EC384_PUBLIC, Algorithm::ES384).unwrap();
    let verifier = JwtKeys::ec_verifier_pem(EC384_PUBLIC, Algorithm::ES384).unwrap();
    let token = signer.sign(&claims()).unwrap();
    assert!(token.starts_with("ey"));
    assert!(verifier.sign(&claims()).is_err());
}

#[test]
fn constructors_refuse_a_private_key_that_does_not_match_the_public_one() {
    assert!(JwtKeys::rsa_pem(RSA_PRIVATE, RSA_OTHER_PUBLIC, Algorithm::RS256).is_err());
    assert!(JwtKeys::ec_pem(EC_PRIVATE, EC_OTHER_PUBLIC, Algorithm::ES256).is_err());
    assert!(JwtKeys::ed_pem(ED_PRIVATE, ED_OTHER_PUBLIC).is_err());
}

#[test]
fn errors_name_the_cause() {
    let sign = JwtKeys::ec_verifier_pem(EC_PUBLIC, Algorithm::ES256)
        .unwrap()
        .sign(&claims())
        .unwrap_err()
        .to_string();
    assert_eq!(
        sign,
        "cannot sign token: this key set is verify-only and has no private key"
    );
    let parse = JwtKeys::ed_verifier_pem(b"not a key")
        .unwrap_err()
        .to_string();
    assert!(parse.starts_with("invalid JWT key: "), "{parse}");
}
