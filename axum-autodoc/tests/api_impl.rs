#![cfg(feature = "macros")]
#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

mod common;

mod served {
    use super::common::{PinDocument, get};
    use axum::Json;
    use axum::response::IntoResponse;
    use axum_autodoc::{ApiRouter, api_impl};
    use std::marker::PhantomData;

    pub struct Store<T>(PhantomData<T>);

    #[api_impl]
    impl<T: serde::Serialize + schemars::JsonSchema + Default + Send + 'static> Store<T> {
        #[api(response(200, "stored", body = Json<T>))]
        pub async fn current() -> impl IntoResponse {
            Json(T::default())
        }
    }

    pub struct Cache<T>(PhantomData<T>);

    #[api_impl]
    impl Cache<u32> {
        #[api(response(200, "n", body = Json<u32>))]
        pub async fn get() -> impl IntoResponse {
            Json(1u32)
        }
    }

    #[api_impl]
    impl Cache<String> {
        #[api(response(200, "s", body = Json<String>))]
        pub async fn get() -> impl IntoResponse {
            Json(String::new())
        }
    }

    #[derive(serde::Serialize, schemars::JsonSchema)]
    pub struct Note {
        pub text: String,
    }

    #[api_impl]
    impl Note {
        #[api(response(200, "note", body = Json<Self>))]
        pub async fn latest() -> impl IntoResponse {
            Json(Self {
                text: String::new(),
            })
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_methods_of_two_concrete_impls_and_a_self_body_serve_with_documentation_disabled()
     {
        let app = ApiRouter::new()
            .get("/n", Cache::<u32>::get)
            .get("/s", Cache::<String>::get)
            .get("/note", Note::latest)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/n").await.body, "1");
        assert_eq!(get(&app, "/s").await.body, "\"\"");
        assert_eq!(get(&app, "/note").await.body, "{\"text\":\"\"}");
    }

    pub trait Source {
        type Out: serde::Serialize + schemars::JsonSchema;

        async fn read() -> Json<Self::Out>;
    }

    pub struct Reading;

    #[api_impl]
    impl Source for Reading {
        type Out = String;

        #[api(response(200, "read", body = Json<Self::Out>))]
        async fn read() -> Json<Self::Out> {
            Json(String::new())
        }
    }

    #[tokio::test]
    async fn api_impl_trait_method_serves_a_body_naming_an_associated_type_of_self() {
        let app = ApiRouter::new()
            .get("/r", <Reading as Source>::read)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/r").await.body, "\"\"");
    }

    pub struct Window<'a, T: ?Sized, const N: usize>(PhantomData<&'a T>);

    #[api_impl]
    impl<'a, T, const N: usize> Window<'a, T, N>
    where
        T: serde::Serialize + schemars::JsonSchema + Default + Send + 'static,
    {
        #[api(response(200, "window", body = Json<Vec<T>>))]
        pub async fn items() -> impl IntoResponse + use<T, N>
        where
            T: Copy,
        {
            Json(vec![T::default(); N])
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_method_keeps_lifetime_const_and_where_clause_generics_serving() {
        let app = ApiRouter::new()
            .get("/w", Window::<'static, u8, 3>::items)
            .pinned()
            .finish(());

        let w = get(&app, "/w").await;

        assert_eq!(w.body, "[0,0,0]");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_with_a_generic_body_serves_with_documentation_disabled() {
        let app = ApiRouter::new()
            .get("/n", Store::<u32>::current)
            .get("/s", Store::<String>::current)
            .pinned()
            .finish(());

        let n = get(&app, "/n").await;
        let s = get(&app, "/s").await;

        assert_eq!(n.body, "0");
        assert_eq!(s.body, "\"\"");
    }

    #[derive(Default, serde::Serialize, schemars::JsonSchema)]
    pub struct Label<T> {
        pub value: T,
    }

    #[api_impl]
    impl<T: serde::Serialize + schemars::JsonSchema + Default + Send + 'static> Label<T> {
        #[api(response(
            200,
            "labelled",
            body = Json<T>,
            header("x-item", T, "the item"),
            header("x-label", Self)
        ))]
        pub async fn current() -> impl IntoResponse {
            Json(T::default())
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_method_with_headers_naming_the_impl_generic_serves_with_documentation_disabled()
     {
        let app = ApiRouter::new()
            .get("/n", Label::<u32>::current)
            .get("/s", Label::<String>::current)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/n").await.body, "0");
        assert_eq!(get(&app, "/s").await.body, "\"\"");
    }

    pub struct Boxed<T: ?Sized>(PhantomData<T>);

    #[api_impl]
    impl<T> Boxed<T>
    where
        T: ?Sized + Send + 'static,
    {
        #[api(response(200, "n", body = Json<u32>))]
        pub async fn get() -> impl IntoResponse {
            Json(1u32)
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_method_serves_for_an_unsized_param_bounded_in_the_where_clause() {
        let app = ApiRouter::new()
            .get("/str", Boxed::<str>::get)
            .get("/slice", Boxed::<[u8]>::get)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/str").await.body, "1");
        assert_eq!(get(&app, "/slice").await.body, "1");
    }

    pub struct Gated<T>(PhantomData<T>);

    pub trait Named {}

    impl<T> Named for Gated<T> {}

    #[api_impl]
    impl<T> Gated<T>
    where
        T: Send + 'static,
        Self: Named,
    {
        #[api(response(200, "n", body = Json<u32>))]
        pub async fn get() -> impl IntoResponse {
            Json(1u32)
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_method_serves_under_a_where_predicate_naming_self() {
        let app = ApiRouter::new()
            .get("/g", Gated::<u8>::get)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/g").await.body, "1");
    }

    pub struct Pinned<T>(PhantomData<T>);

    pub trait Tagged<S> {}

    impl Tagged<Pinned<u8>> for u8 {}

    #[api_impl]
    impl<T: Tagged<Self> + Send + 'static> Pinned<T> {
        #[api(response(200, "n", body = Json<u32>))]
        pub async fn get() -> impl IntoResponse {
            Json(1u32)
        }
    }

    #[tokio::test]
    async fn api_impl_opaque_method_serves_under_an_inline_bound_naming_self() {
        let app = ApiRouter::new()
            .get("/g", Pinned::<u8>::get)
            .pinned()
            .finish(());

        assert_eq!(get(&app, "/g").await.body, "1");
    }
}

#[cfg(not(autodoc_disabled))]
mod documented {
    use super::common::spec;
    use super::served::{Boxed, Cache, Gated, Label, Note, Pinned, Reading, Store};
    use axum::Json;
    use axum::response::IntoResponse;
    use axum_autodoc::{ApiRouter, api_impl};
    use std::marker::PhantomData;

    struct Users;

    #[api_impl]
    impl Users {
        /// Fallback summary
        #[api(summary = "List", tag = "Users", response(200, "All users"))]
        async fn list() -> &'static str {
            "[]"
        }
    }

    #[api_impl]
    impl Users {
        #[api(response(200, "One user", body = Json<String>))]
        async fn one() -> impl IntoResponse {
            Json("a".to_string())
        }
    }

    struct Repo<T>(PhantomData<T>);

    #[api_impl]
    impl<T: Send + 'static> Repo<T> {
        #[api(summary = "Fetch", tag = "Repo")]
        async fn fetch() -> &'static str {
            "fetched"
        }
    }

    #[tokio::test]
    async fn api_impl_attaches_meta_to_an_inherent_method() {
        let app = ApiRouter::new().get("/u", Users::list).finish(());
        let s = spec(&app).await;

        let list = &s["paths"]["/u"]["get"];
        assert_eq!(list["summary"], "List");
        assert_eq!(list["tags"][0], "Users");
        assert_eq!(list["responses"]["200"]["description"], "All users");
    }

    #[tokio::test]
    async fn api_impl_meta_found_for_generic_impls() {
        let app = ApiRouter::new()
            .get("/a", Repo::<u32>::fetch)
            .get("/b", Repo::<String>::fetch)
            .finish(());
        let s = spec(&app).await;

        for path in ["/a", "/b"] {
            let fetch = &s["paths"][path]["get"];
            assert_eq!(fetch["summary"], "Fetch", "{path}");
            assert_eq!(fetch["tags"][0], "Repo", "{path}");
        }
    }

    #[tokio::test]
    async fn api_impl_method_returning_impl_into_response_is_documented() {
        let app = ApiRouter::new().get("/u", Users::one).finish(());
        let s = spec(&app).await;

        let ok = &s["paths"]["/u"]["get"]["responses"]["200"];
        assert_eq!(ok["description"], "One user");
        assert_eq!(
            ok["content"]["application/json"]["schema"]["type"],
            "string"
        );
    }

    #[tokio::test]
    async fn api_impl_opaque_methods_of_two_concrete_impls_of_one_type_both_compile() {
        let app = ApiRouter::new()
            .get("/n", Cache::<u32>::get)
            .get("/s", Cache::<String>::get)
            .finish(());
        let s = spec(&app).await;

        let schema = |path: &str| {
            &s["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
        };
        assert_eq!(schema("/n")["type"], "integer");
        assert_eq!(schema("/s")["type"], "string");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_a_body_naming_the_impl_generic() {
        let app = ApiRouter::new()
            .get("/n", Store::<u32>::current)
            .get("/s", Store::<String>::current)
            .finish(());
        let s = spec(&app).await;

        let schema = |path: &str| {
            &s["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
        };
        assert_eq!(schema("/n")["type"], "integer");
        assert_eq!(schema("/s")["type"], "string");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_a_body_naming_self() {
        let app = ApiRouter::new().get("/note", Note::latest).finish(());
        let s = spec(&app).await;

        let schema = &s["paths"]["/note"]["get"]["responses"]["200"]["content"]["application/json"]
            ["schema"];
        let resolved = schema["$ref"]
            .as_str()
            .and_then(|reference| reference.strip_prefix("#/components/schemas/"))
            .map_or(schema, |name| &s["components"]["schemas"][name]);
        assert_eq!(resolved["properties"]["text"]["type"], "string");
    }

    #[tokio::test]
    async fn api_impl_trait_method_documents_a_body_naming_an_associated_type_of_self() {
        let app = ApiRouter::new()
            .get("/r", <Reading as super::served::Source>::read)
            .finish(());
        let s = spec(&app).await;

        let schema =
            &s["paths"]["/r"]["get"]["responses"]["200"]["content"]["application/json"]["schema"];
        assert_eq!(schema["type"], "string");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_headers_naming_the_impl_generic_per_instantiation() {
        let app = ApiRouter::new()
            .get("/n", Label::<u32>::current)
            .get("/s", Label::<String>::current)
            .finish(());
        let s = spec(&app).await;

        let headers = |path: &str| &s["paths"][path]["get"]["responses"]["200"]["headers"];
        let label_value_type = |path: &str| {
            let schema = &headers(path)["x-label"]["schema"];
            let resolved = schema["$ref"]
                .as_str()
                .and_then(|reference| reference.strip_prefix("#/components/schemas/"))
                .map_or(schema, |name| &s["components"]["schemas"][name]);
            resolved["properties"]["value"]["type"].clone()
        };
        assert_eq!(headers("/n")["x-item"]["schema"]["type"], "integer");
        assert_eq!(headers("/n")["x-item"]["description"], "the item");
        assert_eq!(headers("/s")["x-item"]["schema"]["type"], "string");
        assert_eq!(label_value_type("/n"), "integer");
        assert_eq!(label_value_type("/s"), "string");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_for_an_unsized_param_bounded_in_the_where_clause() {
        let app = ApiRouter::new().get("/str", Boxed::<str>::get).finish(());
        let s = spec(&app).await;

        let schema =
            &s["paths"]["/str"]["get"]["responses"]["200"]["content"]["application/json"]["schema"];
        assert_eq!(schema["type"], "integer");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_under_a_where_predicate_naming_self() {
        let app = ApiRouter::new().get("/g", Gated::<u8>::get).finish(());
        let s = spec(&app).await;

        let schema =
            &s["paths"]["/g"]["get"]["responses"]["200"]["content"]["application/json"]["schema"];
        assert_eq!(schema["type"], "integer");
    }

    #[tokio::test]
    async fn api_impl_opaque_method_documents_under_an_inline_bound_naming_self() {
        let app = ApiRouter::new().get("/g", Pinned::<u8>::get).finish(());
        let s = spec(&app).await;

        let schema =
            &s["paths"]["/g"]["get"]["responses"]["200"]["content"]["application/json"]["schema"];
        assert_eq!(schema["type"], "integer");
    }
}
