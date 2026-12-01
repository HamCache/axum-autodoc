use axum_autodoc_macros::api_impl;
use std::marker::PhantomData;

struct Json<T>(T);

struct Store<T>(PhantomData<T>);

struct Window<'a>(PhantomData<&'a ()>);

struct Bytes<const N: usize>;

#[api_impl]
impl<T: Default> Store<T> {
    #[api(response(200, "stored", body = Json<T>))]
    async fn current() -> Json<T> {
        Json(T::default())
    }
}

#[api_impl]
impl<'a> Window<'a> {
    #[api(response(200, "window", header("x-window", Json<&'a str>)))]
    async fn text() -> Json<&'a str> {
        Json("")
    }
}

#[api_impl]
impl<const N: usize> Bytes<N> {
    #[api(response(200, "bytes", body = Json<[u8; N]>))]
    async fn bytes() -> Json<[u8; N]> {
        Json([0; N])
    }
}

fn main() {}
