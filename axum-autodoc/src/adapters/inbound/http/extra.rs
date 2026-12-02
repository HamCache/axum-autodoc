#[cfg(not(autodoc_disabled))]
mod documented {
    use crate::adapters::inbound::http::context::SecurityPart;
    use crate::adapters::inbound::http::input::{BAD_REQUEST_REJECTIONS, BODY_REJECTIONS};
    use crate::adapters::inbound::http::output::{
        DocPart, describe_with_headers, header, plain_errors,
    };
    use crate::adapters::inbound::http::{DocContext, DocError, DocInput, DocOutput};
    use crate::domain::{
        Json, MediaType, Operation, Parameter, ParameterLocation, RequestBody, Response,
        ResponseHeader,
    };
    use axum_extra::TypedHeader;
    use axum_extra::either::{Either, Either3, Either4, Either5, Either6, Either7, Either8};
    #[allow(deprecated)]
    use axum_extra::extract::Host;
    use axum_extra::extract::cookie::{CookieJar, PrivateCookieJar, SignedCookieJar};
    use axum_extra::extract::{
        Form, FormRejection, JsonLines, OptionalQuery, OptionalQueryRejection, Query,
        QueryRejection, WithRejection,
    };
    use axum_extra::headers::Header;
    use axum_extra::json_lines::{AsExtractor, AsResponse};
    use axum_extra::response::{Attachment, Css, ErasedJson, JavaScript, Wasm};
    use axum_extra::typed_header::TypedHeaderRejection;
    use futures_util::stream::TryStream;
    use schemars::JsonSchema;
    use std::collections::BTreeMap;

    impl<H: Header> DocInput for TypedHeader<H> {
        fn describe(cx: &mut DocContext<'_>) {
            let name = H::name().as_str();
            let schema = header_schema(name);
            cx.operation()
                .add_parameter(Parameter::header(name, schema.clone(), true));
            cx.raw_response(400, "text/plain", schema);
        }
    }

    fn header_schema(name: &str) -> Json {
        if NUMERIC_HEADERS.contains(&name) {
            Json::object([("type", Json::string("integer")), ("minimum", Json::Int(0))])
        } else {
            text_schema()
        }
    }

    const NUMERIC_HEADERS: [&str; 4] = [
        "content-length",
        "age",
        "access-control-max-age",
        "max-forwards",
    ];

    impl DocInput for CookieJar {}

    impl<K> DocInput for SignedCookieJar<K> {}

    impl<K> DocInput for PrivateCookieJar<K> {}

    #[allow(deprecated)]
    impl DocInput for Host {
        fn describe(cx: &mut DocContext<'_>) {
            cx.raw_response(400, "text/plain", text_schema());
        }
    }

    impl<T: JsonSchema> DocInput for Query<T> {
        fn describe(cx: &mut DocContext<'_>) {
            <axum::extract::Query<T> as DocInput>::describe(cx);
        }
    }

    impl<T: JsonSchema> DocInput for OptionalQuery<T> {
        fn describe(cx: &mut DocContext<'_>) {
            <Option<axum::extract::Query<T>> as DocInput>::describe(cx);
        }
    }

    impl<T: JsonSchema> DocInput for Form<T> {
        fn describe(cx: &mut DocContext<'_>) {
            <axum::extract::Form<T> as DocInput>::describe(cx);
        }
    }

    impl<H: Header> DocPart for TypedHeader<H> {
        fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
            add_typed::<H>(headers);
        }
    }

    impl DocPart for CookieJar {
        fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
            add_set_cookie(headers);
        }
    }

    impl<K> DocPart for SignedCookieJar<K> {
        fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
            add_set_cookie(headers);
        }
    }

    impl<K> DocPart for PrivateCookieJar<K> {
        fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
            add_set_cookie(headers);
        }
    }

    fn add_typed<H: Header>(headers: &mut BTreeMap<String, ResponseHeader>) {
        let name = H::name().as_str();
        ResponseHeader {
            description: None,
            required: true,
            schema: header_schema(name),
        }
        .insert_into(headers, name);
    }

    fn add_set_cookie(headers: &mut BTreeMap<String, ResponseHeader>) {
        header(headers, "Set-Cookie", false);
    }

    impl<H: Header> DocOutput for TypedHeader<H> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_with_headers::<()>(cx, None, add_typed::<H>);
        }
    }

    impl DocOutput for CookieJar {
        fn describe(cx: &mut DocContext<'_>) {
            describe_with_headers::<()>(cx, None, add_set_cookie);
        }
    }

    impl<K> DocOutput for SignedCookieJar<K> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_with_headers::<()>(cx, None, add_set_cookie);
        }
    }

    impl<K> DocOutput for PrivateCookieJar<K> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_with_headers::<()>(cx, None, add_set_cookie);
        }
    }

    impl<E: DocInput, R> DocInput for WithRejection<E, R> {
        fn describe(cx: &mut DocContext<'_>) {
            let saved = std::mem::take(&mut cx.operation().responses);
            E::describe(cx);
            cx.operation().responses = saved;
            cx.response(Operation::DEFAULT_STATUS, "");
        }
    }

    impl<S: JsonSchema> DocInput for JsonLines<S, AsExtractor> {
        fn describe(cx: &mut DocContext<'_>) {
            let item = cx.input_schema::<S>();
            cx.operation().request_body = Some(RequestBody {
                required: true,
                content: json_lines(item),
            });
        }
    }

    impl<S> DocOutput for JsonLines<S, AsResponse>
    where
        S: TryStream,
        S::Ok: JsonSchema,
    {
        fn describe(cx: &mut DocContext<'_>) {
            let item = cx.output_schema::<S::Ok>();
            let response = Response {
                summary: None,
                description: "OK".to_string(),
                headers: BTreeMap::new(),
                content: json_lines(item),
            };
            cx.operation().add_response(200, response);
        }
    }

    fn json_lines(item: Json) -> BTreeMap<String, MediaType> {
        let media = MediaType::new(text_schema()).with_item_schema(item);
        BTreeMap::from([(JSON_LINES.to_string(), media)])
    }

    impl DocOutput for ErasedJson {
        fn describe(cx: &mut DocContext<'_>) {
            cx.raw_response(
                200,
                "application/json",
                Json::object(Vec::<(String, Json)>::new()),
            );
            cx.raw_response(500, "text/plain", text_schema());
        }
    }

    impl<T: DocOutput> DocOutput for Attachment<T> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_with_headers::<T>(cx, None, |headers| {
                header(headers, "Content-Disposition", true);
            });
        }
    }

    impl<T: DocOutput> DocOutput for JavaScript<T> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_as::<T>(cx, "application/javascript", &text_schema());
        }
    }

    impl<T: DocOutput> DocOutput for Css<T> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_as::<T>(cx, "text/css", &text_schema());
        }
    }

    impl<T: DocOutput> DocOutput for Wasm<T> {
        fn describe(cx: &mut DocContext<'_>) {
            let schema = Json::object([
                ("type", Json::string("string")),
                ("format", Json::string("binary")),
                ("contentMediaType", Json::string(WASM)),
            ]);
            describe_as::<T>(cx, WASM, &schema);
        }
    }

    const WASM: &str = "application/wasm";

    fn describe_as<T: DocOutput>(cx: &mut DocContext<'_>, media_type: &str, schema: &Json) {
        for (status, mut response) in side_responses::<T>(cx) {
            if !response.content.is_empty() {
                response.content =
                    BTreeMap::from([(media_type.to_string(), MediaType::new(schema.clone()))]);
            }
            cx.operation().add_response(status, response);
        }
    }

    plain_errors! {
        TypedHeaderRejection => BAD_REQUEST_REJECTIONS;
        QueryRejection => BAD_REQUEST_REJECTIONS;
        OptionalQueryRejection => BAD_REQUEST_REJECTIONS;
        FormRejection => BODY_REJECTIONS;
    }

    const JSON_LINES: &str = "application/jsonl";

    fn text_schema() -> Json {
        Json::object([("type", Json::string("string"))])
    }

    fn side_responses<T: DocOutput>(cx: &mut DocContext<'_>) -> BTreeMap<u16, Response> {
        let saved = std::mem::take(&mut cx.operation().responses);
        T::describe(cx);
        std::mem::replace(&mut cx.operation().responses, saved)
    }

    fn add_alternative(cx: &mut DocContext<'_>, status: u16, response: Response) {
        if response.headers.is_empty()
            && let Some(existing) = cx.operation().responses.get_mut(&status)
        {
            for header in existing.headers.values_mut() {
                header.required = false;
            }
        }
        cx.operation().add_response(status, response);
    }

    fn describe_union<T: DocOutput>(cx: &mut DocContext<'_>) {
        for (status, response) in side_responses::<T>(cx) {
            add_alternative(cx, status, response);
        }
    }

    fn describe_side<T: DocInput>(cx: &mut DocContext<'_>, keep_rejections: bool) -> SecurityPart {
        let saved = std::mem::take(&mut cx.operation().responses);
        let before = cx.operation().parameters.len();
        let security = cx.isolate_security(T::describe);
        let operation = cx.operation();
        let added = std::mem::replace(&mut operation.responses, saved);
        for parameter in operation.parameters.iter_mut().skip(before) {
            if parameter.location != ParameterLocation::Path {
                parameter.required = false;
            }
        }
        if keep_rejections {
            for (status, response) in added {
                operation.add_response(status, response);
            }
        }
        security
    }

    macro_rules! document_either {
        ($either:ident => [$($side:ident),+], $last:ident) => {
            impl<$($side: DocInput,)+ $last: DocInput> DocInput for $either<$($side,)+ $last> {
                fn describe(cx: &mut DocContext<'_>) {
                    let sides = [
                        $(describe_side::<$side>(cx, false),)+
                        describe_side::<$last>(cx, true),
                    ];
                    cx.add_alternative_security(sides);
                }
            }

            impl<$($side: DocOutput,)+ $last: DocOutput> DocOutput for $either<$($side,)+ $last> {
                fn describe(cx: &mut DocContext<'_>) {
                    $(describe_union::<$side>(cx);)+
                    describe_union::<$last>(cx);
                }
            }
        };
    }

    document_either!(Either => [E1], E2);
    document_either!(Either3 => [E1, E2], E3);
    document_either!(Either4 => [E1, E2, E3], E4);
    document_either!(Either5 => [E1, E2, E3, E4], E5);
    document_either!(Either6 => [E1, E2, E3, E4, E5], E6);
    document_either!(Either7 => [E1, E2, E3, E4, E5, E6], E7);
    document_either!(Either8 => [E1, E2, E3, E4, E5, E6, E7], E8);
}

#[cfg(autodoc_disabled)]
mod empty {
    use crate::adapters::inbound::http::{DocError, DocInput, DocOutput};
    use axum_extra::TypedHeader;
    use axum_extra::either::{Either, Either3, Either4, Either5, Either6, Either7, Either8};
    #[allow(deprecated)]
    use axum_extra::extract::Host;
    use axum_extra::extract::cookie::{CookieJar, PrivateCookieJar, SignedCookieJar};
    use axum_extra::extract::{
        Form, FormRejection, JsonLines, OptionalQuery, OptionalQueryRejection, Query,
        QueryRejection, WithRejection,
    };
    use axum_extra::json_lines::{AsExtractor, AsResponse};
    use axum_extra::response::{Attachment, Css, ErasedJson, JavaScript, Wasm};
    use axum_extra::typed_header::TypedHeaderRejection;
    use futures_util::stream::TryStream;
    use schemars::JsonSchema;

    impl<H> DocInput for TypedHeader<H> {}
    impl DocInput for CookieJar {}
    #[allow(deprecated)]
    impl DocInput for Host {}
    impl<T> DocInput for Query<T> {}
    impl<T> DocInput for OptionalQuery<T> {}
    impl<T> DocInput for Form<T> {}
    impl<H> DocOutput for TypedHeader<H> {}
    impl DocOutput for CookieJar {}
    impl<K> DocOutput for SignedCookieJar<K> {}
    impl<K> DocOutput for PrivateCookieJar<K> {}
    impl<K> DocInput for SignedCookieJar<K> {}
    impl<K> DocInput for PrivateCookieJar<K> {}
    impl<E, R> DocInput for WithRejection<E, R> {}
    impl<S: JsonSchema> DocInput for JsonLines<S, AsExtractor> {}
    impl<S> DocOutput for JsonLines<S, AsResponse>
    where
        S: TryStream,
        S::Ok: JsonSchema,
    {
    }
    impl DocOutput for ErasedJson {}
    impl<T> DocOutput for Attachment<T> {}
    impl<T> DocOutput for JavaScript<T> {}
    impl<T> DocOutput for Css<T> {}
    impl<T> DocOutput for Wasm<T> {}

    macro_rules! empty_errors {
        ($($error:ty),+ $(,)?) => {
            $(impl DocError for $error {
                fn responses() -> Vec<(u16, &'static str)> {
                    Vec::new()
                }
            })+
        };
    }

    empty_errors! {
        TypedHeaderRejection,
        QueryRejection,
        OptionalQueryRejection,
        FormRejection,
    }

    macro_rules! empty_either {
        ($either:ident => [$($side:ident),+]) => {
            impl<$($side),+> DocInput for $either<$($side),+> {}
            impl<$($side),+> DocOutput for $either<$($side),+> {}
        };
    }

    empty_either!(Either => [E1, E2]);
    empty_either!(Either3 => [E1, E2, E3]);
    empty_either!(Either4 => [E1, E2, E3, E4]);
    empty_either!(Either5 => [E1, E2, E3, E4, E5]);
    empty_either!(Either6 => [E1, E2, E3, E4, E5, E6]);
    empty_either!(Either7 => [E1, E2, E3, E4, E5, E6, E7]);
    empty_either!(Either8 => [E1, E2, E3, E4, E5, E6, E7, E8]);
}
