#![cfg(feature = "jwt")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum_autodoc::error::{InvalidJwks, SignTokenError};
use axum_autodoc::jsonwebtoken::jwk::{Jwk, JwkSet};
use axum_autodoc::jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use common::send;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, RwLock};

#[derive(Deserialize)]
struct Claims {
    sub: String,
}

#[derive(Clone)]
struct AppState {
    jwt: Arc<RwLock<JwtKeys>>,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.read().unwrap().clone()
    }
}

async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

fn app(state: AppState) -> axum::Router {
    ApiRouter::new().get("/me", me).finish(state)
}

async fn ask(app: &axum::Router, token: &str) -> common::Reply {
    let request = Request::get("/me")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    send(app, request).await
}

async fn status(keys: &JwtKeys, token: &str) -> StatusCode {
    let jwt = Arc::new(RwLock::new(keys.clone()));
    ask(&app(AppState { jwt }), token).await.status
}

fn rsa() -> EncodingKey {
    EncodingKey::from_rsa_pem(include_bytes!("keys/rsa-test-private.pem")).unwrap()
}

fn other_rsa() -> EncodingKey {
    EncodingKey::from_rsa_pem(include_bytes!("keys/rsa-other-test-private.pem")).unwrap()
}

fn ec256() -> EncodingKey {
    EncodingKey::from_ec_pem(include_bytes!("keys/ec-test-private.pem")).unwrap()
}

fn ec384() -> EncodingKey {
    EncodingKey::from_ec_pem(include_bytes!("keys/ec384-test-private.pem")).unwrap()
}

fn ed25519() -> EncodingKey {
    EncodingKey::from_ed_pem(include_bytes!("keys/ed-test-private.pem")).unwrap()
}

fn jwk(key: &EncodingKey, algorithm: Algorithm, changes: Value) -> Value {
    let mut jwk = serde_json::to_value(Jwk::from_encoding_key(key, algorithm).unwrap()).unwrap();
    let members = jwk.as_object_mut().unwrap();
    members.remove("alg");
    if let Value::Object(changes) = changes {
        members.extend(changes);
    }
    jwk
}

fn set(keys: &[Value]) -> JwkSet {
    serde_json::from_value(json!({ "keys": keys })).unwrap()
}

fn token_with(
    key: &EncodingKey,
    algorithm: Algorithm,
    kid: Option<&str>,
    claims: &Value,
) -> String {
    let mut header = Header::new(algorithm);
    header.kid = kid.map(str::to_string);
    encode(&header, claims, key).unwrap()
}

fn token(key: &EncodingKey, algorithm: Algorithm, kid: Option<&str>) -> String {
    let claims = json!({ "sub": "ann", "exp": 4_102_444_800_u64 });
    token_with(key, algorithm, kid, &claims)
}

const OK: StatusCode = StatusCode::OK;
const REFUSED: StatusCode = StatusCode::UNAUTHORIZED;

fn two_keys() -> JwtKeys {
    JwtKeys::from_jwks(&set(&[
        jwk(
            &rsa(),
            Algorithm::RS256,
            json!({ "kid": "one", "alg": "RS256", "use": "sig" }),
        ),
        jwk(
            &other_rsa(),
            Algorithm::RS256,
            json!({ "kid": "two", "alg": "RS256" }),
        ),
    ]))
    .unwrap()
}

#[tokio::test]
async fn the_kid_of_the_token_chooses_the_key() {
    let keys = two_keys();

    assert_eq!(
        status(&keys, &token(&rsa(), Algorithm::RS256, Some("one"))).await,
        OK
    );
    assert_eq!(
        status(&keys, &token(&other_rsa(), Algorithm::RS256, Some("two"))).await,
        OK
    );
    assert_eq!(
        status(&keys, &token(&rsa(), Algorithm::RS256, Some("two"))).await,
        REFUSED
    );
}

#[tokio::test]
async fn a_kid_the_set_does_not_have_is_refused_like_any_bad_token() {
    let jwt = Arc::new(RwLock::new(two_keys()));
    let reply = ask(
        &app(AppState { jwt }),
        &token(&rsa(), Algorithm::RS256, Some("three")),
    )
    .await;

    assert_eq!(reply.status, REFUSED);
    assert_eq!(
        reply.json(),
        json!({ "error": "unauthorized", "issues": [{ "path": "", "message": "invalid token" }] })
    );
}

#[tokio::test]
async fn a_kid_the_set_does_not_have_is_refused_when_one_key_is_left_too() {
    let keys = JwtKeys::from_jwks(&set(&[jwk(
        &rsa(),
        Algorithm::RS256,
        json!({ "kid": "one" }),
    )]));

    let token = token(&rsa(), Algorithm::RS256, Some("three"));
    assert_eq!(status(&keys.unwrap(), &token).await, REFUSED);
}

#[tokio::test]
async fn a_token_without_a_kid_passes_only_when_the_set_has_one_key() {
    let one = JwtKeys::from_jwks(&set(&[jwk(
        &rsa(),
        Algorithm::RS256,
        json!({ "kid": "one" }),
    )]));
    let token = token(&rsa(), Algorithm::RS256, None);

    assert_eq!(status(&one.unwrap(), &token).await, OK);
    assert_eq!(status(&two_keys(), &token).await, REFUSED);
}

#[tokio::test]
async fn a_key_without_a_kid_serves_only_alone_and_only_tokens_without_one() {
    let nameless = jwk(&rsa(), Algorithm::RS256, json!({}));
    let named = jwk(&other_rsa(), Algorithm::RS256, json!({ "kid": "two" }));
    let alone = JwtKeys::from_jwks(&set(std::slice::from_ref(&nameless))).unwrap();
    let beside = JwtKeys::from_jwks(&set(&[nameless, named])).unwrap();

    let without = token(&rsa(), Algorithm::RS256, None);
    assert_eq!(status(&alone, &without).await, OK);
    assert_eq!(
        status(&alone, &token(&rsa(), Algorithm::RS256, Some("one"))).await,
        REFUSED
    );
    assert_eq!(status(&beside, &without).await, REFUSED);
    assert_eq!(
        status(&beside, &token(&other_rsa(), Algorithm::RS256, Some("two"))).await,
        OK
    );
}

#[tokio::test]
async fn the_algorithm_comes_from_the_key() {
    let named = |alg: &str| {
        let key = jwk(
            &rsa(),
            Algorithm::RS256,
            json!({ "kid": "one", "alg": alg }),
        );
        JwtKeys::from_jwks(&set(&[key])).unwrap()
    };
    let with = |algorithm| token(&rsa(), algorithm, Some("one"));

    assert_eq!(status(&named("RS512"), &with(Algorithm::RS512)).await, OK);
    assert_eq!(
        status(&named("RS512"), &with(Algorithm::RS256)).await,
        REFUSED
    );
    assert_eq!(status(&named("PS256"), &with(Algorithm::PS256)).await, OK);
    assert_eq!(
        status(&named("PS256"), &with(Algorithm::RS256)).await,
        REFUSED
    );
}

#[tokio::test]
async fn a_public_key_used_as_an_hmac_secret_is_refused() {
    let public = include_bytes!("keys/rsa-test-public.pem");
    let forged = EncodingKey::from_secret(public).unwrap();
    let keys = two_keys();

    for kid in ["one", "two"] {
        let token = token(&forged, Algorithm::HS256, Some(kid));
        assert_eq!(status(&keys, &token).await, REFUSED);
    }
}

#[tokio::test]
async fn a_key_without_an_alg_gets_the_narrowest_one_of_its_type() {
    for (key, right, wrong) in [
        (rsa(), Algorithm::RS256, Some(Algorithm::RS384)),
        (rsa(), Algorithm::RS256, Some(Algorithm::PS256)),
        (ec256(), Algorithm::ES256, None),
        (ec384(), Algorithm::ES384, None),
        (ed25519(), Algorithm::EdDSA, None),
    ] {
        let keys = JwtKeys::from_jwks(&set(&[jwk(&key, right, json!({ "kid": "k" }))])).unwrap();
        assert_eq!(
            status(&keys, &token(&key, right, Some("k"))).await,
            OK,
            "{right:?}"
        );
        if let Some(wrong) = wrong {
            assert_eq!(
                status(&keys, &token(&key, wrong, Some("k"))).await,
                REFUSED,
                "{wrong:?}"
            );
        }
    }
}

fn unusable_keys() -> Vec<(&'static str, Value)> {
    let rsa_with = |changes| jwk(&rsa(), Algorithm::RS256, changes);
    let ec_with = |changes| jwk(&ec256(), Algorithm::ES256, changes);
    let edwards_with = |changes| jwk(&ed25519(), Algorithm::EdDSA, changes);
    vec![
        (
            "a secret",
            json!({ "kty": "oct", "k": "c2VjcmV0", "alg": "HS256" }),
        ),
        ("a key for encryption", rsa_with(json!({ "use": "enc" }))),
        ("a key for another use", rsa_with(json!({ "use": "tls" }))),
        (
            "key_ops without verify",
            rsa_with(json!({ "key_ops": ["encrypt"] })),
        ),
        ("RSA with an HMAC alg", rsa_with(json!({ "alg": "HS256" }))),
        (
            "RSA with an encryption alg",
            rsa_with(json!({ "alg": "RSA-OAEP" })),
        ),
        ("RSA with an unknown alg", rsa_with(json!({ "alg": "RS1" }))),
        ("RSA with an EC alg", rsa_with(json!({ "alg": "ES256" }))),
        (
            "EC with the alg of another curve",
            ec_with(json!({ "alg": "ES384" })),
        ),
        (
            "an EC curve without support",
            ec_with(json!({ "crv": "P-521" })),
        ),
        (
            "an EC curve nobody knows",
            ec_with(json!({ "crv": "secp256k1" })),
        ),
        (
            "an EC key on the wrong curve",
            ec_with(json!({ "crv": "P-384" })),
        ),
        (
            "an Edwards key that names an EC curve",
            edwards_with(json!({ "crv": "P-256" })),
        ),
        ("X25519", edwards_with(json!({ "crv": "X25519" }))),
        (
            "Ed25519 with an RSA alg",
            edwards_with(json!({ "alg": "RS256" })),
        ),
        (
            "an Ed25519 key that is cut",
            edwards_with(json!({ "x": "11qY" })),
        ),
        ("text that is not base64", rsa_with(json!({ "n": "***" }))),
        (
            "an RSA key of 1032 bits",
            rsa_with(json!({ "n": "_".repeat(172) })),
        ),
        (
            "an RSA key of 1032 bits behind zeros",
            rsa_with(json!({ "n": "A".repeat(172) + &"_".repeat(172) })),
        ),
        (
            "an RSA key of 8208 bits",
            rsa_with(json!({ "n": "_".repeat(1368) })),
        ),
        (
            "an even RSA modulus",
            rsa_with(json!({ "n": "_".repeat(343) + "-" })),
        ),
        ("an RSA exponent of 1", rsa_with(json!({ "e": "AQ" }))),
        ("an even RSA exponent", rsa_with(json!({ "e": "AQAC" }))),
        (
            "an RSA key without an exponent",
            rsa_with(json!({ "e": "" })),
        ),
        ("a long RSA exponent", rsa_with(json!({ "e": "AQAAAAAB" }))),
        ("an RSA key without a modulus", rsa_with(json!({ "n": "" }))),
        (
            "a point that is not on the curve",
            ec_with(json!({ "x": "A".repeat(43), "y": "A".repeat(43) })),
        ),
        ("a missing member", json!({ "kty": "RSA", "e": "AQAB" })),
        (
            "an unknown type",
            json!({ "kty": "AKP", "alg": "ML-DSA-44", "pub": "AA" }),
        ),
    ]
}

#[tokio::test]
async fn a_key_that_cannot_check_a_signature_is_skipped() {
    let usable = jwk(&other_rsa(), Algorithm::RS256, json!({}));
    let token = token(&other_rsa(), Algorithm::RS256, None);

    for (what, key) in unusable_keys() {
        let alone = JwtKeys::from_jwks(&set(std::slice::from_ref(&key)));
        assert_eq!(alone.unwrap_err(), InvalidJwks::NoUsableKey, "{what}");

        let beside = JwtKeys::from_jwks(&set(&[key, usable.clone()])).unwrap();
        assert_eq!(status(&beside, &token).await, OK, "{what}");
    }
}

const WEAK_ED25519: [(&str, &str); 14] = [
    ("of zeros", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
    (
        "of zeros, negative",
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIA",
    ),
    (
        "that is the neutral point",
        "AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    ),
    (
        "that is the neutral point, negative",
        "AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIA",
    ),
    ("of order 8", "JuiVj8KyJ7BFw_SJ8u-Y8NXfrAXTxjM5sTgCiG1T_AU"),
    (
        "of order 8, negative",
        "JuiVj8KyJ7BFw_SJ8u-Y8NXfrAXTxjM5sTgCiG1T_IU",
    ),
    (
        "of order 8, the other one",
        "xxdqcD1N2E-6PAt2DRBnDyogU_osOczGTsf9d5KsA3o",
    ),
    (
        "of order 8, the other one, negative",
        "xxdqcD1N2E-6PAt2DRBnDyogU_osOczGTsf9d5KsA_o",
    ),
    ("of order 2", "7P_______________________________________38"),
    (
        "of order 2, negative",
        "7P________________________________________8",
    ),
    (
        "of zeros, not reduced",
        "7f_______________________________________38",
    ),
    (
        "of zeros, not reduced, negative",
        "7f________________________________________8",
    ),
    (
        "that is the neutral point, not reduced",
        "7v_______________________________________38",
    ),
    (
        "that is the neutral point, not reduced, negative",
        "7v________________________________________8",
    ),
];

#[tokio::test]
async fn an_ed25519_key_anyone_can_sign_for_is_skipped() {
    let header = "eyJ0eXAiOiJKV1QiLCJhbGciOiJFZERTQSJ9";
    let claims = "eyJzdWIiOiJhbm4iLCJleHAiOjQxMDI0NDQ4MDB9";
    let forged = format!("{header}.{claims}.AQ{}", "A".repeat(84));
    let weak = |x: &str| json!({ "kty": "OKP", "crv": "Ed25519", "x": x });
    if let Ok(keys) = JwtKeys::from_jwks(&set(&[weak(WEAK_ED25519[2].1)])) {
        assert_eq!(status(&keys, &forged).await, REFUSED, "a forged token");
    }
    for (what, x) in WEAK_ED25519 {
        let error = JwtKeys::from_jwks(&set(&[weak(x)])).unwrap_err();
        assert_eq!(error, InvalidJwks::NoUsableKey, "an Ed25519 key {what}");
    }
}

#[tokio::test]
async fn a_later_rule_can_switch_the_audience_check_off() {
    let first = two_keys().with_validation(|rules| rules.set_audience(&["user-api"]));
    let bare = token(&rsa(), Algorithm::RS256, Some("one"));
    assert_eq!(status(&first, &bare).await, REFUSED);

    let off = first
        .clone()
        .with_validation(|rules| rules.validate_aud = false);
    assert_eq!(status(&off, &bare).await, OK);
    let cleared = first.with_validation(|rules| rules.aud = None);
    assert_eq!(status(&cleared, &bare).await, OK);
}

#[test]
fn key_ops_with_verify_are_kept() {
    let key = jwk(&rsa(), Algorithm::RS256, json!({ "key_ops": ["verify"] }));
    assert!(JwtKeys::from_jwks(&set(&[key])).is_ok());
}

#[test]
fn a_set_that_can_check_no_token_is_an_error() {
    let nameless = jwk(&rsa(), Algorithm::RS256, json!({}));
    for keys in [vec![], vec![nameless.clone(), nameless]] {
        let error = JwtKeys::from_jwks(&set(&keys)).unwrap_err();
        assert_eq!(error, InvalidJwks::NoUsableKey);
        assert_eq!(
            error.to_string(),
            "the JWKS has no key a token can be checked with"
        );
    }
}

#[test]
fn a_kid_used_twice_is_an_error_only_among_usable_keys() {
    let first = jwk(&rsa(), Algorithm::RS256, json!({ "kid": "one" }));
    let second = jwk(&other_rsa(), Algorithm::RS256, json!({ "kid": "one" }));
    let encryption = jwk(
        &other_rsa(),
        Algorithm::RS256,
        json!({ "kid": "one", "use": "enc" }),
    );

    let error = JwtKeys::from_jwks(&set(&[first.clone(), second])).unwrap_err();
    assert_eq!(error, InvalidJwks::DuplicateKeyId("one".to_string()));
    assert_eq!(
        error.to_string(),
        r#"the JWKS has two keys with the kid "one""#
    );
    assert!(JwtKeys::from_jwks(&set(&[first, encryption])).is_ok());
}

#[test]
fn a_key_set_cannot_sign() {
    let signed = two_keys().sign(&json!({ "sub": "ann" }));
    assert!(matches!(signed, Err(SignTokenError::VerifyOnly)));
}

#[test]
fn debug_names_the_keys_that_were_kept_and_no_key_material() {
    assert_eq!(
        format!("{:?}", two_keys()),
        r#"JwtKeys { keys: [(Some("one"), RS256), (Some("two"), RS256)], .. }"#
    );
}

#[tokio::test]
async fn validation_rules_apply_to_every_key_and_leave_its_algorithm() {
    let keys = two_keys().with_validation(|validation| {
        validation.set_audience(&["billing"]);
        validation.algorithms = vec![Algorithm::RS512];
    });
    let claims =
        |audience: &str| json!({ "aud": audience, "sub": "ann", "exp": 4_102_444_800_u64 });

    for (key, kid) in [(rsa(), "one"), (other_rsa(), "two")] {
        let with =
            |algorithm, audience: &str| token_with(&key, algorithm, Some(kid), &claims(audience));
        assert_eq!(status(&keys, &with(Algorithm::RS256, "billing")).await, OK);
        assert_eq!(
            status(&keys, &with(Algorithm::RS256, "shipping")).await,
            REFUSED
        );
        assert_eq!(
            status(&keys, &with(Algorithm::RS512, "billing")).await,
            REFUSED
        );
        assert_eq!(
            status(&two_keys(), &with(Algorithm::RS256, "billing")).await,
            REFUSED
        );
    }
}

#[tokio::test]
async fn a_token_without_the_expected_audience_or_issuer_is_refused() {
    let keys = two_keys().with_validation(|validation| {
        validation.set_audience(&["billing"]);
        validation.set_issuer(&["https://auth.example.com"]);
    });
    let full = json!({
        "sub": "ann",
        "aud": "billing",
        "iss": "https://auth.example.com",
        "exp": 4_102_444_800_u64,
    });
    let with = |claims: &Value| token_with(&rsa(), Algorithm::RS256, Some("one"), claims);

    assert_eq!(status(&keys, &with(&full)).await, OK);
    for claim in ["aud", "iss", "exp"] {
        let mut without = full.clone();
        without.as_object_mut().unwrap().remove(claim);
        assert_eq!(status(&keys, &with(&without)).await, REFUSED, "{claim}");
        let mut empty = full.clone();
        empty[claim] = json!(null);
        assert_eq!(status(&keys, &with(&empty)).await, REFUSED, "{claim}: null");
    }
}

#[tokio::test]
async fn an_expired_token_is_refused() {
    let claims = json!({ "sub": "ann", "exp": 1 });
    let token = token_with(&rsa(), Algorithm::RS256, Some("one"), &claims);
    assert_eq!(status(&two_keys(), &token).await, REFUSED);
}

#[tokio::test]
async fn replacing_the_keys_in_state_rotates_them_without_a_restart() {
    let publish = |key: &EncodingKey, kid: &str| {
        JwtKeys::from_jwks(&set(&[jwk(key, Algorithm::RS256, json!({ "kid": kid }))])).unwrap()
    };
    let jwt = Arc::new(RwLock::new(publish(&rsa(), "old")));
    let app = app(AppState { jwt: jwt.clone() });
    let old = token(&rsa(), Algorithm::RS256, Some("old"));
    let new = token(&other_rsa(), Algorithm::RS256, Some("new"));

    assert_eq!(ask(&app, &old).await.status, OK);
    assert_eq!(ask(&app, &new).await.status, REFUSED);

    *jwt.write().unwrap() = publish(&other_rsa(), "new");

    assert_eq!(ask(&app, &old).await.status, REFUSED);
    assert_eq!(ask(&app, &new).await.status, OK);
}

#[tokio::test]
async fn text_that_is_no_token_is_refused() {
    for text in ["x", "a.b.c", "..", "e30.e30.e30"] {
        assert_eq!(status(&two_keys(), text).await, REFUSED, "{text}");
    }
}
