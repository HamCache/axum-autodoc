#![cfg(all(feature = "jwt", feature = "extra"))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum_autodoc::{ApiRouter, Auth, Detail, DocContext, DocInput, JwtKeys, SecurityScheme};
use axum_extra::either::Either;
use axum_extra::extract::Query;
use common::get;
#[cfg(not(autodoc_disabled))]
use common::spec;
use serde::{Deserialize, Serialize};
#[cfg(not(autodoc_disabled))]
use serde_json::json;
use std::future::{Future, ready};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct Filter {
    q: String,
}

#[derive(Clone)]
struct St {
    jwt: JwtKeys,
}

impl FromRef<St> for JwtKeys {
    fn from_ref(state: &St) -> Self {
        state.jwt.clone()
    }
}

macro_rules! always_ok_extractor {
    ($name:ident) => {
        struct $name;

        impl<S: Send + Sync> FromRequestParts<S> for $name {
            type Rejection = StatusCode;

            fn from_request_parts(
                _parts: &mut Parts,
                _state: &S,
            ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
                ready(Ok(Self))
            }
        }
    };
}

always_ok_extractor!(DirectBearer);
always_ok_extractor!(DirectOther);
always_ok_extractor!(Other);
always_ok_extractor!(Third);
always_ok_extractor!(RequiresOther);

#[cfg(not(autodoc_disabled))]
impl DocInput for DirectBearer {
    fn describe(cx: &mut DocContext<'_>) {
        cx.operation().require_security("bearerAuth");
    }
}

#[cfg(autodoc_disabled)]
impl DocInput for DirectBearer {}

#[cfg(not(autodoc_disabled))]
impl DocInput for DirectOther {
    fn describe(cx: &mut DocContext<'_>) {
        cx.operation().require_security("other");
    }
}

#[cfg(autodoc_disabled)]
impl DocInput for DirectOther {}

impl DocInput for Other {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme("other", SecurityScheme::bearer_jwt());
    }
}

impl DocInput for Third {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme("third", SecurityScheme::bearer_jwt());
    }
}

impl DocInput for RequiresOther {
    fn describe(cx: &mut DocContext<'_>) {
        cx.require_security("other");
    }
}

async fn opt(_a: Option<Auth<Claims>>) -> &'static str {
    "x"
}

async fn required(_a: Auth<Claims>) -> &'static str {
    "x"
}

async fn opt_direct(_a: Option<Auth<Claims>>, _r: DirectBearer) -> &'static str {
    "x"
}

async fn direct_opt(_r: DirectBearer, _a: Option<Auth<Claims>>) -> &'static str {
    "x"
}

async fn opt_direct_other(_a: Option<Auth<Claims>>, _r: DirectOther) -> &'static str {
    "x"
}

async fn direct_other_opt(_r: DirectOther, _a: Option<Auth<Claims>>) -> &'static str {
    "x"
}

async fn opt_requires_other(_a: Option<Auth<Claims>>, _r: RequiresOther) -> &'static str {
    "x"
}

async fn requires_other_opt(_r: RequiresOther, _a: Option<Auth<Claims>>) -> &'static str {
    "x"
}

async fn two_opt(_a: Option<Auth<Claims>>, _b: Option<Auth<Claims>>) -> &'static str {
    "x"
}

async fn either_opt_then_auth(
    _e: Either<Option<Auth<Claims>>, Query<Filter>>,
    _a: Auth<Claims>,
) -> &'static str {
    "x"
}

async fn auth_other(_a: Auth<Claims>, _o: Other) -> &'static str {
    "x"
}

async fn other_auth(_o: Other, _a: Auth<Claims>) -> &'static str {
    "x"
}

async fn either_secured(_e: Either<Auth<Claims>, Other>) -> &'static str {
    "x"
}

async fn either_then_third(_e: Either<Auth<Claims>, Other>, _t: Third) -> &'static str {
    "x"
}

async fn third_then_either(_t: Third, _e: Either<Auth<Claims>, Other>) -> &'static str {
    "x"
}

async fn either_open_then_other(
    _e: Either<Auth<Claims>, Query<Filter>>,
    _o: Other,
) -> &'static str {
    "x"
}

async fn other_then_either_open(
    _o: Other,
    _e: Either<Auth<Claims>, Query<Filter>>,
) -> &'static str {
    "x"
}

fn app() -> axum::Router {
    ApiRouter::new()
        .get("/route-sec", opt)
        .detail(&Detail::new().security("apiKey"))
        .get("/route-sec-required", required)
        .detail(&Detail::new().security("apiKey"))
        .group("/g", |g| {
            g.guard(Detail::new().security("apiKey"))
                .get("/guarded", opt)
        })
        .get("/opt-direct", opt_direct)
        .get("/direct-opt", direct_opt)
        .get("/opt-direct-other", opt_direct_other)
        .get("/direct-other-opt", direct_other_opt)
        .get("/opt-requires-other", opt_requires_other)
        .get("/requires-other-opt", requires_other_opt)
        .get("/two-opt", two_opt)
        .get("/either-opt-then-auth", either_opt_then_auth)
        .get("/auth-other", auth_other)
        .get("/other-auth", other_auth)
        .get("/either-secured", either_secured)
        .get("/either-then-third", either_then_third)
        .get("/third-then-either", third_then_either)
        .get("/either-open-then-other", either_open_then_other)
        .get("/other-then-either-open", other_then_either_open)
        .get("/opt", opt)
        .finish(St {
            jwt: JwtKeys::hs256(b"test-secret").unwrap(),
        })
}

#[cfg(not(autodoc_disabled))]
async fn security_of(path: &str) -> serde_json::Value {
    spec(&app()).await["paths"][path]["get"]["security"].clone()
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn route_level_security_with_optional_auth_has_no_anonymous_alternative() {
    assert_eq!(
        security_of("/route-sec").await,
        json!([{"apiKey": []}, {"apiKey": [], "bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn route_level_security_with_required_auth_is_one_requirement() {
    assert_eq!(
        security_of("/route-sec-required").await,
        json!([{"apiKey": [], "bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn group_guard_security_with_optional_auth_has_no_anonymous_alternative() {
    assert_eq!(
        security_of("/g/guarded").await,
        json!([{"apiKey": []}, {"apiKey": [], "bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn direct_operation_requirement_of_the_same_scheme_after_an_optional_one_is_required() {
    assert_eq!(
        security_of("/opt-direct").await,
        json!([{"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn direct_operation_requirement_of_the_same_scheme_before_an_optional_one_is_required() {
    assert_eq!(
        security_of("/direct-opt").await,
        json!([{"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn direct_operation_requirement_of_another_scheme_is_required_in_either_order() {
    let expected = json!([{"other": []}, {"bearerAuth": [], "other": []}]);
    assert_eq!(security_of("/opt-direct-other").await, expected);
    assert_eq!(security_of("/direct-other-opt").await, expected);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn context_require_security_is_required_in_either_order() {
    let expected = json!([{"other": []}, {"bearerAuth": [], "other": []}]);
    assert_eq!(security_of("/opt-requires-other").await, expected);
    assert_eq!(security_of("/requires-other-opt").await, expected);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn optional_auth_alone_keeps_the_anonymous_alternative_first() {
    assert_eq!(security_of("/opt").await, json!([{}, {"bearerAuth": []}]));
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn two_optional_auths_allow_anonymous_requests() {
    assert_eq!(
        security_of("/two-opt").await,
        json!([{}, {"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn an_either_of_an_optional_auth_then_a_required_auth_is_required() {
    assert_eq!(
        security_of("/either-opt-then-auth").await,
        json!([{"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn two_required_schemes_are_one_requirement_in_either_order() {
    let expected = json!([{"bearerAuth": [], "other": []}]);
    assert_eq!(security_of("/auth-other").await, expected);
    assert_eq!(security_of("/other-auth").await, expected);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_sides_stay_separate_alternatives() {
    assert_eq!(
        security_of("/either-secured").await,
        json!([{"bearerAuth": []}, {"other": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn a_required_scheme_is_distributed_into_each_either_side_in_either_order() {
    let expected = json!([{"bearerAuth": [], "third": []}, {"other": [], "third": []}]);
    assert_eq!(security_of("/either-then-third").await, expected);
    assert_eq!(security_of("/third-then-either").await, expected);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn an_either_side_needing_no_security_contributes_only_the_required_scheme() {
    let expected = json!([{"other": []}, {"bearerAuth": [], "other": []}]);
    assert_eq!(security_of("/either-open-then-other").await, expected);
    assert_eq!(security_of("/other-then-either-open").await, expected);
}

#[tokio::test]
async fn a_custom_input_requiring_security_through_the_context_runs_in_both_modes() {
    assert_eq!(
        get(&app(), "/opt-requires-other").await.status,
        StatusCode::OK
    );
}

#[cfg(not(autodoc_disabled))]
macro_rules! scoped {
    ($name:ident, $scope:literal) => {
        struct $name;

        impl<S: Send + Sync> FromRequestParts<S> for $name {
            type Rejection = StatusCode;

            fn from_request_parts(
                _parts: &mut Parts,
                _state: &S,
            ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
                ready(Ok(Self))
            }
        }

        impl DocInput for $name {
            fn describe(cx: &mut DocContext<'_>) {
                let requirement = axum_autodoc::openapi::SecurityRequirement::from([(
                    "oauth".to_string(),
                    vec![$scope.to_string()],
                )]);
                cx.operation().require_one_of(&[requirement]);
            }
        }
    };
}

#[cfg(not(autodoc_disabled))]
scoped!(ScopeRead, "read");
#[cfg(not(autodoc_disabled))]
scoped!(ScopeWrite, "write");

#[cfg(not(autodoc_disabled))]
async fn scopes_read_write(_r: ScopeRead, _w: ScopeWrite) -> &'static str {
    "ok"
}

#[cfg(not(autodoc_disabled))]
async fn scopes_write_read(_w: ScopeWrite, _r: ScopeRead) -> &'static str {
    "ok"
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn scoped_requirements_do_not_depend_on_argument_order() {
    let app = ApiRouter::new()
        .get("/rw", scopes_read_write)
        .get("/wr", scopes_write_read)
        .finish(());
    let doc = spec(&app).await;
    assert_eq!(
        doc["paths"]["/rw"]["get"]["security"],
        doc["paths"]["/wr"]["get"]["security"]
    );
    assert_eq!(
        doc["paths"]["/rw"]["get"]["security"],
        json!([{"oauth": ["read", "write"]}])
    );
}
