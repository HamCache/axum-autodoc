// Run: `JWT_KEYS=axum-autodoc/tests/keys cargo run -p axum-autodoc --example jwks --features jwt,test-client`; it checks tokens of an identity provider that rotates its keys, serving nothing
use axum::Json;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum_autodoc::error::InvalidJwks;
use axum_autodoc::jsonwebtoken::jwk::{Jwk, JwkSet};
use axum_autodoc::jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use serde::Deserialize;
use std::error::Error;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

#[derive(Clone)]
struct SharedKeys(Arc<RwLock<JwtKeys>>);

impl SharedKeys {
    fn new(keys: JwtKeys) -> Self {
        Self(Arc::new(RwLock::new(keys)))
    }

    fn current(&self) -> JwtKeys {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn replace(&self, keys: JwtKeys) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = keys;
    }
}

#[derive(Clone)]
struct AppState {
    jwt: SharedKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.current()
    }
}

fn provider_keys(jwks: &JwkSet) -> Result<JwtKeys, InvalidJwks> {
    let keys = JwtKeys::from_jwks(jwks)?;
    Ok(keys.with_validation(|validation| {
        validation.set_audience(&["user-api"]);
        validation.set_issuer(&["https://auth.example.com"]);
    }))
}

async fn keep_fresh<F>(keys: SharedKeys, every: Duration, load: impl Fn() -> F)
where
    F: Future<Output = Result<JwkSet, Box<dyn Error + Send + Sync>>>,
{
    loop {
        tokio::time::sleep(every).await;
        let loaded = match tokio::time::timeout(Duration::from_secs(10), load()).await {
            Ok(Ok(jwks)) => provider_keys(&jwks).map_err(Into::into),
            Ok(Err(error)) => Err(error),
            Err(too_slow) => Err(too_slow.into()),
        };
        match loaded {
            Ok(fresh) => keys.replace(fresh),
            Err(error) => eprintln!("keeping the keys from before: {error}"),
        }
    }
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
}

async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

struct Provider {
    kid: &'static str,
    key: EncodingKey,
}

impl Provider {
    fn new(kid: &'static str, private_pem: &[u8]) -> Result<Self, Box<dyn Error>> {
        let key = EncodingKey::from_rsa_pem(private_pem)?;
        Ok(Self { kid, key })
    }

    fn jwks(&self) -> Result<JwkSet, Box<dyn Error>> {
        let mut jwk = Jwk::from_encoding_key(&self.key, Algorithm::RS256)?;
        jwk.common.key_id = Some(self.kid.to_string());
        Ok(JwkSet { keys: vec![jwk] })
    }

    fn token(&self) -> Result<String, Box<dyn Error>> {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.kid.to_string());
        let claims = serde_json::json!({
            "sub": "ann",
            "aud": "user-api",
            "iss": "https://auth.example.com",
            "exp": 4_102_444_800_u64,
        });
        Ok(encode(&header, &claims, &self.key)?)
    }
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::path::PathBuf::from(std::env::var("JWT_KEYS")?);
    let private_pem = |name: &str| std::fs::read(folder.join(name));
    let january = Provider::new("2026-01", &private_pem("rsa-test-private.pem")?)?;
    let february = Provider::new("2026-02", &private_pem("rsa-other-test-private.pem")?)?;

    let jwt = SharedKeys::new(provider_keys(&january.jwks()?)?);
    let app = ApiRouter::new()
        .get("/me", me)
        .test_client(AppState { jwt: jwt.clone() });
    let status = async |provider: &Provider| {
        let reply = app.get("/me").bearer(&provider.token()?).send().await;
        Ok::<_, Box<dyn Error>>(reply.status())
    };

    assert_eq!(status(&january).await?, StatusCode::OK);
    assert_eq!(status(&february).await?, StatusCode::UNAUTHORIZED);
    println!("before the rotation: {:?}", jwt.current());

    let published = february.jwks()?;
    let refresh = tokio::spawn(keep_fresh(
        jwt.clone(),
        Duration::from_millis(10),
        move || std::future::ready(Ok(published.clone())),
    ));
    for _ in 0..1_000 {
        if status(&february).await? == StatusCode::OK {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    refresh.abort();

    assert_eq!(status(&february).await?, StatusCode::OK);

    assert_eq!(status(&january).await?, StatusCode::UNAUTHORIZED);
    println!("after the rotation: {:?}", jwt.current());
    Ok(())
}
