#[cfg(not(autodoc_disabled))]
mod documented {
    use crate::adapters::inbound::http::context::SecurityPart;
    use crate::adapters::inbound::http::output::DocPart;
    use crate::adapters::inbound::http::status::describe_moved;
    use crate::adapters::inbound::http::{DocContext, DocInput, DocOutput};
    use crate::domain::{
        Json, MediaType, Operation, Parameter, ParameterLocation, RequestBody, Response,
    };
    use axum::http::StatusCode;
    use axum_extra::either::{Either, Either3, Either4, Either5, Either6, Either7, Either8};
    use axum_extra::extract::cookie::{CookieJar, PrivateCookieJar, SignedCookieJar};
    #[allow(deprecated)]
    use axum_extra::extract::Host;
    use axum_extra::extract::{Form, JsonLines, OptionalQuery, Query, WithRejection};
    use axum_extra::headers::Header;
    use axum_extra::json_lines::{AsExtractor, AsResponse};
    use axum_extra::response::{Attachment, ErasedJson};
    use axum_extra::TypedHeader;
    use schemars::JsonSchema;
    use std::collections::BTreeMap;

    impl<H: Header> DocInput for TypedHeader<H> {
        fn describe(cx: &mut DocContext<'_>) {
            let schema = Json::object([("type", Json::string("string"))]);
            cx.operation().add_parameter(Parameter::header(
                H::name().as_str(),
                schema.clone(),
                true,
            ));
            cx.raw_response(400, "text/plain", schema);
        }
    }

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

    pub trait LeadPart {}

    impl<H: Header> LeadPart for TypedHeader<H> {}
    impl LeadPart for CookieJar {}
    impl<K> LeadPart for SignedCookieJar<K> {}
    impl<K> LeadPart for PrivateCookieJar<K> {}

    impl<H: Header> DocPart for TypedHeader<H> {}
    impl DocPart for CookieJar {}
    impl<K> DocPart for SignedCookieJar<K> {}
    impl<K> DocPart for PrivateCookieJar<K> {}

    impl<P: LeadPart, T: DocOutput> DocOutput for (P, T) {
        fn describe(cx: &mut DocContext<'_>) {
            T::describe(cx);
        }
    }

    impl<P: LeadPart, T: DocOutput> DocOutput for (StatusCode, P, T) {
        fn describe(cx: &mut DocContext<'_>) {
            describe_moved::<T>(cx, Operation::DEFAULT_STATUS);
        }
    }

    impl<H: Header> DocOutput for TypedHeader<H> {
        fn describe(cx: &mut DocContext<'_>) {
            <() as DocOutput>::describe(cx);
        }
    }

    impl DocOutput for CookieJar {
        fn describe(cx: &mut DocContext<'_>) {
            <() as DocOutput>::describe(cx);
        }
    }

    impl<K> DocOutput for SignedCookieJar<K> {
        fn describe(cx: &mut DocContext<'_>) {
            <() as DocOutput>::describe(cx);
        }
    }

    impl<K> DocOutput for PrivateCookieJar<K> {
        fn describe(cx: &mut DocContext<'_>) {
            <() as DocOutput>::describe(cx);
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

    impl<S> DocInput for JsonLines<S, AsExtractor> {
        fn describe(cx: &mut DocContext<'_>) {
            cx.operation().request_body = Some(RequestBody {
                required: true,
                content: json_lines(),
            });
        }
    }

    impl<S> DocOutput for JsonLines<S, AsResponse> {
        fn describe(cx: &mut DocContext<'_>) {
            let response = Response {
                description: "OK".to_string(),
                content: json_lines(),
            };
            cx.operation().add_response(200, response);
        }
    }

    fn json_lines() -> BTreeMap<String, MediaType> {
        let any = Json::object(Vec::<(String, Json)>::new());
        let media = MediaType::new(text_schema()).with_item_schema(any);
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
            T::describe(cx);
        }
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

    fn merge_media(into: &mut Response, from: Response) {
        for (content_type, media) in from.content {
            match into.content.get_mut(&content_type) {
                None => {
                    into.content.insert(content_type, media);
                }
                Some(existing) if existing.schema != media.schema => {
                    existing.schema = one_of(&existing.schema, media.schema);
                }
                Some(_) => {}
            }
        }
    }

    fn one_of(existing: &Json, added: Json) -> Json {
        let mut options = match existing.get("oneOf").and_then(Json::as_array) {
            Some(options) => options.to_vec(),
            None => vec![existing.clone()],
        };
        if !options.contains(&added) {
            options.push(added);
        }
        Json::object([("oneOf", Json::Array(options))])
    }

    fn describe_union<T: DocOutput>(cx: &mut DocContext<'_>) {
        for (status, response) in side_responses::<T>(cx) {
            match cx.operation().responses.get_mut(&status) {
                Some(existing) => merge_media(existing, response),
                None => cx.operation().add_response(status, response),
            }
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
    use crate::adapters::inbound::http::{DocInput, DocOutput};
    use axum_extra::either::{Either, Either3, Either4, Either5, Either6, Either7, Either8};
    use axum_extra::extract::cookie::{CookieJar, PrivateCookieJar, SignedCookieJar};
    #[allow(deprecated)]
    use axum_extra::extract::Host;
    use axum_extra::extract::{Form, JsonLines, OptionalQuery, Query, WithRejection};
    use axum_extra::json_lines::{AsExtractor, AsResponse};
    use axum_extra::response::{Attachment, ErasedJson};
    use axum_extra::TypedHeader;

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
    impl<S> DocInput for JsonLines<S, AsExtractor> {}
    impl<S> DocOutput for JsonLines<S, AsResponse> {}
    impl DocOutput for ErasedJson {}
    impl<T> DocOutput for Attachment<T> {}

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
