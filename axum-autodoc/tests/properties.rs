#![allow(clippy::unwrap_used, clippy::panic)]

#[cfg(any(feature = "jwt", feature = "garde"))]
use axum::http::HeaderValue;
#[cfg(any(feature = "jwt", feature = "garde"))]
use proptest::prelude::*;

#[cfg(any(feature = "jwt", feature = "garde"))]
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

#[cfg(any(feature = "jwt", feature = "garde"))]
fn header_bytes() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 0..40).prop_filter("not a legal header value", |bytes| {
        HeaderValue::from_bytes(bytes).is_ok()
    })
}

#[cfg(feature = "jwt")]
mod bearer {
    use super::{header_bytes, runtime};
    use axum::Json;
    use axum::body::Body;
    use axum::extract::FromRef;
    use axum::http::{HeaderValue, Request, StatusCode};
    use axum_autodoc::{ApiRouter, Auth, JwtKeys};
    use proptest::prelude::*;
    use serde::{Deserialize, Serialize};
    use tower::ServiceExt;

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

    fn keys() -> JwtKeys {
        JwtKeys::hs256(b"property-secret").unwrap()
    }

    fn token() -> String {
        keys()
            .sign(&Claims {
                sub: "ann".into(),
                exp: 4_102_444_800,
            })
            .unwrap()
    }

    fn app() -> axum::Router {
        ApiRouter::new()
            .get("/me", me)
            .finish(AppState { jwt: keys() })
    }

    fn status_of(value: &HeaderValue) -> StatusCode {
        let request = Request::get("/me")
            .header("authorization", value)
            .body(Body::empty())
            .unwrap();
        runtime().block_on(async { app().oneshot(request).await.unwrap().status() })
    }

    fn scheme_in_any_case() -> impl Strategy<Value = String> {
        prop::collection::vec(any::<bool>(), 6).prop_map(|upper| {
            "bearer"
                .chars()
                .zip(upper)
                .map(|(c, up)| if up { c.to_ascii_uppercase() } else { c })
                .collect()
        })
    }

    fn is_bearer(scheme: &str) -> bool {
        scheme.eq_ignore_ascii_case("bearer")
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(48) })]

        #[test]
        fn a_bearer_scheme_in_any_case_with_spaces_around_a_valid_token_is_accepted(
            scheme in scheme_in_any_case(),
            before in 1usize..5,
            after in 0usize..5,
        ) {
            let header = format!("{scheme}{}{}{}", " ".repeat(before), token(), " ".repeat(after));
            let status = status_of(&HeaderValue::from_str(&header).unwrap());
            prop_assert_eq!(status, StatusCode::OK, "{:?}", header);
        }

        #[test]
        fn a_valid_token_under_another_scheme_is_rejected(
            scheme in "[A-Za-z]{1,8}",
            spaces in 1usize..4,
        ) {
            prop_assume!(!is_bearer(&scheme));
            let header = format!("{scheme}{}{}", " ".repeat(spaces), token());
            let status = status_of(&HeaderValue::from_str(&header).unwrap());
            prop_assert_eq!(status, StatusCode::UNAUTHORIZED, "{:?}", header);
        }

        #[test]
        fn a_bare_token_or_an_empty_credential_is_rejected(
            scheme in scheme_in_any_case(),
            spaces in 0usize..5,
        ) {
            for header in [token(), format!("{scheme}{}", " ".repeat(spaces))] {
                let status = status_of(&HeaderValue::from_str(&header).unwrap());
                prop_assert_eq!(status, StatusCode::UNAUTHORIZED, "{:?}", header);
            }
        }

        #[test]
        fn arbitrary_header_bytes_are_rejected_without_a_panic(bytes in header_bytes()) {
            let value = HeaderValue::from_bytes(&bytes).unwrap();
            prop_assert_eq!(status_of(&value), StatusCode::UNAUTHORIZED);
        }

        #[test]
        fn bytes_after_the_scheme_are_rejected_without_a_panic(
            scheme in scheme_in_any_case(),
            bytes in header_bytes(),
        ) {
            let mut raw = format!("{scheme} ").into_bytes();
            raw.extend(bytes);
            let value = HeaderValue::from_bytes(&raw).unwrap();
            prop_assert_eq!(status_of(&value), StatusCode::UNAUTHORIZED);
        }
    }
}

#[cfg(feature = "garde")]
mod inputs {
    use super::{header_bytes, runtime};
    use axum::extract::FromRequestParts;
    use axum::http::HeaderValue;
    use axum::http::request::Parts;
    use axum_autodoc::{Cookies, Headers};
    use garde::Validate;
    use proptest::prelude::*;
    use schemars::JsonSchema;
    use serde::Deserialize;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Mixed {
        #[serde(rename = "X-Request-Id")]
        #[garde(length(min = 1))]
        request_id: String,
        #[serde(rename = "x-Tenant")]
        #[garde(length(min = 1))]
        tenant: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Clash {
        #[serde(rename = "X-Id", default)]
        #[garde(skip)]
        upper: Option<String>,
        #[serde(rename = "x-id", default)]
        #[garde(skip)]
        lower: Option<String>,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Flat {
        #[serde(rename = "x-tenant")]
        #[garde(length(min = 1))]
        tenant: String,
        #[serde(flatten)]
        #[garde(skip)]
        #[allow(dead_code)]
        rest: std::collections::HashMap<String, String>,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Session {
        #[serde(default)]
        #[garde(skip)]
        session: Option<String>,
    }

    fn parts(headers: &[(String, Vec<u8>)]) -> Parts {
        let mut builder = axum::http::Request::get("/");
        for (name, value) in headers {
            builder = builder.header(name.as_str(), HeaderValue::from_bytes(value).unwrap());
        }
        builder.body(()).unwrap().into_parts().0
    }

    fn headers_of<T>(headers: &[(String, Vec<u8>)]) -> Result<T, ()>
    where
        T: serde::de::DeserializeOwned + Validate + JsonSchema + Send + 'static,
        T::Context: Default,
    {
        let mut parts = parts(headers);
        runtime().block_on(async {
            Headers::<T>::from_request_parts(&mut parts, &())
                .await
                .map(|Headers(value)| value)
                .map_err(|_| ())
        })
    }

    fn cookies_of(raw: &[u8]) -> Result<Session, ()> {
        let mut parts = parts(&[("cookie".to_string(), raw.to_vec())]);
        runtime().block_on(async {
            Cookies::<Session>::from_request_parts(&mut parts, &())
                .await
                .map(|Cookies(value)| value)
                .map_err(|_| ())
        })
    }

    fn in_any_case(name: &'static str) -> impl Strategy<Value = String> {
        prop::collection::vec(any::<bool>(), name.len()).prop_map(move |upper| {
            name.chars()
                .zip(upper)
                .map(|(c, up)| if up { c.to_ascii_uppercase() } else { c })
                .collect()
        })
    }

    fn value() -> impl Strategy<Value = String> {
        "[!-~]{1,16}"
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(64) })]

        #[test]
        fn a_header_name_in_any_case_reaches_its_field(
            id_name in in_any_case("x-request-id"),
            tenant_name in in_any_case("x-tenant"),
            id in value(),
            tenant in value(),
        ) {
            let found = headers_of::<Mixed>(&[
                (id_name, id.clone().into_bytes()),
                (tenant_name, tenant.clone().into_bytes()),
            ]);
            let found = found.map_err(|()| TestCaseError::fail("rejected"))?;
            prop_assert_eq!(found.request_id, id);
            prop_assert_eq!(found.tenant, tenant);
        }

        #[test]
        fn the_last_field_wins_when_names_differ_only_in_case(
            name in in_any_case("x-id"),
            text in value(),
        ) {
            let found = headers_of::<Clash>(&[(name, text.clone().into_bytes())]);
            let found = found.map_err(|()| TestCaseError::fail("rejected"))?;
            prop_assert_eq!(found.upper, None);
            prop_assert_eq!(found.lower, Some(text));
        }

        #[test]
        fn bytes_in_an_undeclared_header_never_reject(
            other in "x-[a-z]{1,8}",
            bytes in header_bytes(),
        ) {
            prop_assume!(other != "x-request-id" && other != "x-tenant");
            let found = headers_of::<Mixed>(&[
                ("x-request-id".to_string(), b"r1".to_vec()),
                ("x-tenant".to_string(), b"acme".to_vec()),
                (other, bytes),
            ]);
            prop_assert!(found.is_ok());
        }

        #[test]
        fn bytes_in_an_undeclared_header_never_reject_a_flattened_map(
            other in "x-[a-z]{1,8}",
            bytes in header_bytes(),
        ) {
            prop_assume!(other != "x-tenant");
            let found = headers_of::<Flat>(&[
                ("x-tenant".to_string(), b"acme".to_vec()),
                (other, bytes),
            ]);
            let found = found.map_err(|()| TestCaseError::fail("rejected"))?;
            prop_assert_eq!(found.tenant, "acme");
        }

        #[test]
        fn arbitrary_cookie_bytes_never_panic(bytes in header_bytes()) {
            let _ = cookies_of(&bytes);
        }

        #[test]
        fn cookie_strings_made_of_separators_never_panic(raw in "[a-c=; \"]{0,24}") {
            let _ = cookies_of(raw.as_bytes());
        }

        #[test]
        fn a_declared_cookie_is_found_among_others(
            before in "([a-z]{1,5}=[a-z0-9]{0,5}; ){0,3}",
            session in "[A-Za-z0-9]{1,12}",
            after in "(; [a-z]{1,5}=[a-z0-9]{0,5}){0,3}",
        ) {
            prop_assume!(!before.contains("session=") && !after.contains("session="));
            let raw = format!("{before}session={session}{after}");
            let found = cookies_of(raw.as_bytes()).map_err(|()| TestCaseError::fail("rejected"))?;
            prop_assert_eq!(found.session, Some(session));
        }
    }
}

#[cfg(all(feature = "ts", not(autodoc_disabled)))]
mod typescript {
    use axum_autodoc::openapi::{Document, Info, Json, Method, Operation, Response};
    use axum_autodoc::typescript_client;
    use proptest::prelude::*;
    use std::path::PathBuf;
    use std::process::Command;

    fn tsc() -> Option<PathBuf> {
        let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../e2e/node_modules/.bin/tsc");
        let candidates = [local, PathBuf::from("tsc")];
        candidates.into_iter().find(|candidate| {
            Command::new(candidate)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        })
    }

    fn word() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("class".to_string()),
            Just("delete".to_string()),
            Just("default".to_string()),
            Just("__proto__".to_string()),
            Just("constructor".to_string()),
            Just("prototype".to_string()),
            Just("toString".to_string()),
            Just("Client".to_string()),
            Just("Ok".to_string()),
            Just("Date".to_string()),
            Just("string".to_string()),
            Just("1st".to_string()),
            Just("it's".to_string()),
            Just("say \"hi\"".to_string()),
            Just("back\\slash".to_string()),
            Just("ünï-çødé".to_string()),
            Just("a b".to_string()),
            Just(String::new()),
            "\\PC{1,8}",
            "[A-Za-z0-9_$.-]{1,8}",
        ]
    }

    fn segment() -> impl Strategy<Value = String> {
        word().prop_map(|text| text.replace(['{', '}', '/'], "_"))
    }

    fn schema_of(properties: &[String]) -> Json {
        let entries: Vec<(String, Json)> = properties
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let kind = match index % 3 {
                    0 => Json::object([("type", Json::string("string"))]),
                    1 => Json::object([("type", Json::string("integer"))]),
                    _ => Json::object([
                        ("type", Json::string("string")),
                        ("format", Json::string("date-time")),
                    ]),
                };
                (name.clone(), kind)
            })
            .collect();
        Json::object([
            ("type", Json::string("object")),
            ("properties", Json::object(entries)),
        ])
    }

    fn document_of(types: &[(String, Vec<String>)], segments: &[String]) -> Document {
        let mut document = Document::new(Info::default());
        for (name, properties) in types {
            document
                .components
                .schemas
                .insert(name.clone(), schema_of(properties));
        }
        for (index, (name, _)) in types.iter().enumerate() {
            let segment = segments.get(index).cloned().unwrap_or_default();
            let schema =
                Json::object([("$ref", Json::string(format!("#/components/schemas/{name}")))]);
            let mut operation = Operation::default();
            operation.add_response(
                200,
                Response::with_content("ok", "application/json", schema),
            );
            document
                .paths
                .entry(format!("/{segment}"))
                .or_default()
                .insert(Method::Get, operation);
        }
        document
    }

    fn check(client: &str, tsc: &PathBuf) -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!(
            "axum-autodoc-properties-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("api.ts"), client).unwrap();
        let out = Command::new(tsc)
            .args([
                "--strict",
                "--noEmit",
                "--target",
                "ESNext",
                "--lib",
                "ESNext,DOM",
                "api.ts",
            ])
            .current_dir(&dir)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stdout).into_owned())
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(12) })]

        #[test]
        fn a_client_for_any_type_property_and_route_names_passes_tsc_strict(
            types in prop::collection::vec(
                (word(), prop::collection::vec(word(), 0..4)),
                1..4,
            ),
            segments in prop::collection::vec(segment(), 3),
        ) {
            let Some(tsc) = tsc() else {
                eprintln!("properties: tsc is not on the PATH or in e2e/node_modules, skipping the TypeScript property");
                return Ok(());
            };
            let mut seen = std::collections::HashSet::new();
            let types: Vec<(String, Vec<String>)> = types
                .into_iter()
                .filter(|(name, _)| seen.insert(name.clone()))
                .map(|(name, properties)| {
                    let mut props = std::collections::HashSet::new();
                    let properties = properties.into_iter().filter(|p| props.insert(p.clone())).collect();
                    (name, properties)
                })
                .collect();
            let document = document_of(&types, &segments);
            let client = typescript_client(&document);
            if let Err(report) = check(&client, &tsc) {
                return Err(TestCaseError::fail(format!("{report}\n{client}")));
            }
        }
    }
}
