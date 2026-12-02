//! Procedural macros for [axum-autodoc](https://docs.rs/axum-autodoc).
//!
//! Depend on `axum-autodoc` with its default `macros` feature and import them from there:
//!
//! - `#[api]` attaches route details to a handler: summary, description, tags, operation id,
//!   extra responses, examples, `hide` and `deprecated`.
//! - `#[api_impl]` makes `#[api]` work on the methods of an `impl` block.
//! - `#[derive(DocError)]` turns an error enum into a typed error that lists its statuses once.
//!
//! ```no_run
//! use axum::Json;
//! use axum_autodoc::{ApiRouter, api};
//!
//! /// List the users
//! #[api(tag = "Users")]
//! async fn list_users() -> Json<Vec<String>> {
//!     Json(Vec::new())
//! }
//!
//! let app = ApiRouter::new().get("/users", list_users).finish(());
//! ```
#![warn(missing_docs)]

use proc_macro::TokenStream;
use proc_macro2::{Group, Spacing, Span, TokenStream as TokenStream2, TokenTree};
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::ParseStream;
use syn::spanned::Spanned;
use syn::{
    Attribute, Block, Data, DeriveInput, Expr, ExprLit, GenericParam, Generics, Ident, ImplItem,
    ImplItemFn, ItemFn, ItemImpl, Lit, LitInt, LitStr, Meta, Path, ReturnType, Signature, Token,
    Type, TypeParamBound, Visibility, parenthesized, parse_macro_input, parse_quote,
};

struct ExampleSpec {
    name: String,
    json: LitStr,
}

struct HeaderSpec {
    name: LitStr,
    schema: Type,
    description: String,
}

struct ResponseSpec {
    status: LitInt,
    description: String,
    body: Option<Type>,
    headers: Vec<HeaderSpec>,
    examples: Vec<ExampleSpec>,
}

impl ResponseSpec {
    fn is_typed(&self) -> bool {
        self.body.is_some() || !self.headers.is_empty() || !self.examples.is_empty()
    }
}

fn status_code(literal: &LitInt) -> syn::Result<u16> {
    let status = literal.base10_parse::<u16>()?;
    if (100..=599).contains(&status) {
        Ok(status)
    } else {
        Err(syn::Error::new(
            literal.span(),
            "the status must be between 100 and 599",
        ))
    }
}

fn checked_json(literal: &LitStr) -> syn::Result<()> {
    serde_json::from_str::<serde_json::Value>(&literal.value())
        .map(|_| ())
        .map_err(|error| {
            syn::Error::new(
                literal.span(),
                format!("the example is not valid JSON: {error}"),
            )
        })
}

fn parse_example_args(content: ParseStream<'_>) -> syn::Result<ExampleSpec> {
    let first: LitStr = content.parse()?;
    let (name, json) = if content.peek(Token![,]) {
        content.parse::<Token![,]>()?;
        (first.value(), content.parse::<LitStr>()?)
    } else {
        ("default".to_string(), first)
    };
    checked_json(&json)?;
    Ok(ExampleSpec { name, json })
}

fn parse_response(content: ParseStream<'_>) -> syn::Result<ResponseSpec> {
    let status: LitInt = content.parse()?;
    status_code(&status)?;
    content.parse::<Token![,]>()?;
    let description: LitStr = content.parse()?;
    let mut spec = ResponseSpec {
        status,
        description: description.value(),
        body: None,
        headers: Vec::new(),
        examples: Vec::new(),
    };
    while content.peek(Token![,]) {
        content.parse::<Token![,]>()?;
        if content.is_empty() {
            break;
        }
        let key: Ident = content.parse()?;
        if key == "body" {
            content.parse::<Token![=]>()?;
            spec.body = Some(content.parse()?);
        } else if key == "header" {
            let inner;
            parenthesized!(inner in content);
            let name: LitStr = inner.parse()?;
            inner.parse::<Token![,]>()?;
            let schema: Type = inner.parse()?;
            let description = if inner.peek(Token![,]) {
                inner.parse::<Token![,]>()?;
                inner.parse::<LitStr>()?.value()
            } else {
                String::new()
            };
            spec.headers.push(HeaderSpec {
                name,
                schema,
                description,
            });
        } else if key == "example" {
            if content.peek(Token![=]) {
                content.parse::<Token![=]>()?;
                let json: LitStr = content.parse()?;
                checked_json(&json)?;
                spec.examples.push(ExampleSpec {
                    name: "default".to_string(),
                    json,
                });
            } else {
                let inner;
                parenthesized!(inner in content);
                spec.examples.push(parse_example_args(&inner)?);
            }
        } else {
            return Err(syn::Error::new(
                key.span(),
                "expected one of: body, header, example",
            ));
        }
    }
    Ok(spec)
}

#[derive(Default)]
struct Options {
    summary: Option<String>,
    description: Option<String>,
    tags: Vec<String>,
    operation_id: Option<String>,
    hidden: bool,
    deprecated: bool,
    responses: Vec<ResponseSpec>,
    request_examples: Vec<ExampleSpec>,
}

impl Options {
    fn parse(&mut self, meta: &ParseNestedMeta<'_>) -> syn::Result<()> {
        if meta.path.is_ident("tag") {
            self.tags.push(meta.value()?.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("tags") {
            meta.parse_nested_meta(|inner| {
                let name = inner
                    .path
                    .get_ident()
                    .map(ToString::to_string)
                    .ok_or_else(|| inner.error("expected a tag name"))?;
                self.tags.push(name);
                Ok(())
            })?;
        } else if meta.path.is_ident("operation_id") {
            self.operation_id = Some(meta.value()?.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("summary") {
            self.summary = Some(meta.value()?.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("description") {
            self.description = Some(meta.value()?.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("response") {
            let content;
            parenthesized!(content in meta.input);
            self.responses.push(parse_response(&content)?);
        } else if meta.path.is_ident("example") {
            let content;
            parenthesized!(content in meta.input);
            self.request_examples.push(parse_example_args(&content)?);
        } else if meta.path.is_ident("hide") {
            self.hidden = true;
        } else if meta.path.is_ident("deprecated") {
            self.deprecated = true;
        } else {
            return Err(meta.error(
                "expected one of: tag, tags, operation_id, summary, description, response, example, hide, deprecated",
            ));
        }
        Ok(())
    }
}

fn doc_lines(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(nv) => match &nv.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
        .flat_map(|text| {
            text.lines()
                .map(|line| {
                    line.strip_prefix(' ')
                        .unwrap_or(line)
                        .trim_end()
                        .to_string()
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn split_docs(lines: &[String]) -> (Option<String>, Option<String>) {
    let mut lines = lines.iter().skip_while(|l| l.trim().is_empty());
    let summary = lines.next().map(|l| l.trim().to_string());
    let rest: Vec<&str> = lines
        .map(String::as_str)
        .skip_while(|l| l.trim().is_empty())
        .collect();
    let description = rest.join("\n").trim_end().to_string();
    (summary, (!description.is_empty()).then_some(description))
}

fn optional(value: Option<&String>) -> TokenStream2 {
    value.map_or_else(
        || quote!(::core::option::Option::None),
        |v| quote!(::core::option::Option::Some(#v)),
    )
}

fn submission(mut options: Options, attrs: &[Attribute], key: &TokenStream2) -> TokenStream2 {
    let (summary, description) = split_docs(&doc_lines(attrs));
    options.summary = options.summary.or(summary);
    options.description = options.description.or(description);
    options.deprecated |= attrs.iter().any(|a| a.path().is_ident("deprecated"));

    let summary = optional(options.summary.as_ref());
    let description = optional(options.description.as_ref());
    let operation_id = optional(options.operation_id.as_ref());
    let tags = &options.tags;
    let hidden = options.hidden;
    let deprecated = options.deprecated;
    let statuses = options.responses.iter().map(|spec| &spec.status);
    let descriptions = options.responses.iter().map(|spec| &spec.description);
    let detail = detail_tokens(&options);

    quote! {
        ::axum_autodoc::__private::route_meta! {
            #key,
            responses: [#((#statuses, #descriptions)),*],
            summary: #summary,
            description: #description,
            tags: [#(#tags),*],
            operation_id: #operation_id,
            deprecated: #deprecated,
            hidden: #hidden,
            detail: #detail,
        }
    }
}

fn detail_tokens(options: &Options) -> TokenStream2 {
    let typed = options.responses.iter().any(ResponseSpec::is_typed);
    if !typed && options.request_examples.is_empty() {
        return quote!(::core::option::Option::None);
    }
    let mut calls = Vec::new();
    for spec in &options.responses {
        let status = &spec.status;
        let description = &spec.description;
        if let Some(body) = &spec.body {
            calls.push(quote!(.response_with::<#body>(#status, #description)));
        }
        for header in &spec.headers {
            let HeaderSpec {
                name,
                schema,
                description,
            } = header;
            calls.push(quote!(.response_header::<#schema>(#status, #name, #description)));
        }
        for example in &spec.examples {
            let ExampleSpec { name, json } = example;
            calls.push(quote! {
                .response_example(#status, #name, ::axum_autodoc::__private::example_value(#json))
            });
        }
    }
    for example in &options.request_examples {
        let ExampleSpec { name, json } = example;
        calls.push(quote! {
            .request_example(#name, ::axum_autodoc::__private::example_value(#json))
        });
    }
    quote! {{
        fn __axum_autodoc_detail() -> ::axum_autodoc::Detail {
            ::axum_autodoc::Detail::new() #(#calls)*
        }

        ::core::option::Option::Some(
            __axum_autodoc_detail as fn() -> ::axum_autodoc::Detail
        )
    }}
}

fn is_impl_into_response(ty: &Type) -> bool {
    let Type::ImplTrait(opaque) = ty else {
        return false;
    };
    opaque.bounds.iter().any(|bound| match bound {
        TypeParamBound::Trait(bound) => bound
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "IntoResponse"),
        _ => false,
    })
}

fn replace_self(tokens: TokenStream2, self_ty: &Type, qualified: &TokenStream2) -> TokenStream2 {
    let mut out = TokenStream2::new();
    let mut iter = tokens.into_iter().peekable();
    while let Some(tree) = iter.next() {
        match tree {
            TokenTree::Ident(ident) if ident == "Self" => {
                let path_follows = matches!(
                    iter.peek(),
                    Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Joint
                );
                if path_follows {
                    out.extend(qualified.clone());
                } else {
                    out.extend(quote!(#self_ty));
                }
            }
            TokenTree::Group(group) => {
                let mut replaced = Group::new(
                    group.delimiter(),
                    replace_self(group.stream(), self_ty, qualified),
                );
                replaced.set_span(group.span());
                out.extend([TokenTree::Group(replaced)]);
            }
            other => out.extend([other]),
        }
    }
    out
}

fn qualified_self(self_ty: &Type, trait_path: Option<&Path>) -> TokenStream2 {
    trait_path.map_or_else(
        || quote!(<#self_ty>),
        |trait_path| quote!(<#self_ty as #trait_path>),
    )
}

fn replace_self_in_options(
    options: &mut Options,
    self_ty: &Type,
    trait_path: Option<&Path>,
) -> syn::Result<()> {
    let qualified = qualified_self(self_ty, trait_path);
    let resolve = |ty: &Type| syn::parse2(replace_self(quote!(#ty), self_ty, &qualified));
    for spec in &mut options.responses {
        if let Some(body) = &mut spec.body {
            *body = resolve(body)?;
        }
        for header in &mut spec.headers {
            header.schema = resolve(&header.schema)?;
        }
    }
    Ok(())
}

fn replace_self_in_generics(
    generics: &Generics,
    self_ty: &Type,
    trait_path: Option<&Path>,
) -> syn::Result<Generics> {
    let qualified = qualified_self(self_ty, trait_path);
    let mut resolved = generics.clone();
    for param in &mut resolved.params {
        *param = syn::parse2(replace_self(quote!(#param), self_ty, &qualified))?;
    }
    if let Some(clause) = &generics.where_clause {
        resolved.where_clause = Some(syn::parse2(replace_self(
            quote!(#clause),
            self_ty,
            &qualified,
        ))?);
    }
    Ok(resolved)
}

struct GenericNames {
    types: Vec<String>,
    lifetimes: Vec<String>,
}

impl GenericNames {
    fn of(generics: &Generics) -> Self {
        let mut names = Self {
            types: Vec::new(),
            lifetimes: Vec::new(),
        };
        for param in &generics.params {
            match param {
                GenericParam::Lifetime(lifetime) => {
                    names.lifetimes.push(lifetime.lifetime.ident.to_string());
                }
                GenericParam::Type(ty) => names.types.push(ty.ident.to_string()),
                GenericParam::Const(constant) => names.types.push(constant.ident.to_string()),
            }
        }
        names
    }

    fn first_use(&self, tokens: TokenStream2) -> Option<Span> {
        let mut after_apostrophe = false;
        for tree in tokens {
            let mut apostrophe = false;
            match tree {
                TokenTree::Ident(ident) => {
                    let name = ident.to_string();
                    let named = if after_apostrophe {
                        self.lifetimes.contains(&name)
                    } else {
                        name == "Self" || self.types.contains(&name)
                    };
                    if named {
                        return Some(ident.span());
                    }
                }
                TokenTree::Group(group) => {
                    if let Some(span) = self.first_use(group.stream()) {
                        return Some(span);
                    }
                }
                TokenTree::Punct(punct) => apostrophe = punct.as_char() == '\'',
                TokenTree::Literal(_) => {}
            }
            after_apostrophe = apostrophe;
        }
        None
    }
}

fn check_plain_method_names_no_generics(options: &Options, generics: &Generics) -> syn::Result<()> {
    let names = GenericNames::of(generics);
    let schemas = options.responses.iter().flat_map(|spec| {
        spec.body
            .iter()
            .chain(spec.headers.iter().map(|header| &header.schema))
    });
    for schema in schemas {
        if let Some(span) = names.first_use(quote!(#schema)) {
            return Err(syn::Error::new(
                span,
                "a body or header naming the impl's generics needs `-> impl IntoResponse` \
                 in a generic #[api_impl]",
            ));
        }
    }
    Ok(())
}

fn doc_struct_generics(generics: &Generics) -> (Generics, TokenStream2) {
    let mut stripped = generics.clone();
    stripped.where_clause = None;
    let mut markers = Vec::new();
    for param in &mut stripped.params {
        match param {
            GenericParam::Lifetime(lifetime) => {
                lifetime.colon_token = None;
                lifetime.bounds.clear();
                let lifetime = &lifetime.lifetime;
                markers.push(quote!(&#lifetime ()));
            }
            GenericParam::Type(ty) => {
                ty.bounds = parse_quote!(?Sized);
                ty.colon_token = Some(<Token![:]>::default());
                ty.eq_token = None;
                ty.default = None;
                let ident = &ty.ident;
                markers.push(quote!(fn() -> *const #ident));
            }
            GenericParam::Const(_) => {}
        }
    }
    (
        stripped,
        quote!(::core::marker::PhantomData<(#(#markers,)*)>),
    )
}

fn document_opaque_return(
    options: &Options,
    sig: &mut Signature,
    block: &mut Block,
    vis: &Visibility,
    doc: &Ident,
    impl_generics: &Generics,
) -> syn::Result<Option<TokenStream2>> {
    let ReturnType::Type(arrow, ty) = &sig.output else {
        return Ok(None);
    };
    if !is_impl_into_response(ty) {
        return Ok(None);
    }
    if !options.responses.iter().any(|spec| spec.body.is_some()) {
        return Err(syn::Error::new(
            ty.span(),
            "an `impl IntoResponse` return type cannot be documented; \
             name the body with #[api(response(200, \"..\", body = Json<T>))] \
             or return a concrete type",
        ));
    }

    let generic = !impl_generics.params.is_empty();
    let describes = options.responses.iter().map(|spec| {
        let status = &spec.status;
        let description = &spec.description;
        let response = if let Some(body) = &spec.body {
            quote! {
                ::axum_autodoc::__private::describe_response::<#body>(cx, #status, #description);
            }
        } else {
            quote!(cx.response(#status, #description);)
        };
        let headers = spec.headers.iter().filter(|_| generic).map(
            |HeaderSpec {
                 name,
                 schema,
                 description: text,
             }| {
                quote! {
                    ::axum_autodoc::__private::describe_response_header::<#schema>(
                        cx, #status, #name, #text
                    );
                }
            },
        );
        quote! {
            #response
            #(#headers)*
        }
    });
    let (struct_generics, marker) = doc_struct_generics(impl_generics);
    let (impl_params, type_args, where_clause) = impl_generics.split_for_impl();
    let definition = quote! {
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #[derive(::core::fmt::Debug)]
        #vis struct #doc #struct_generics (#marker);

        impl #impl_params ::axum_autodoc::DocOutput for #doc #type_args #where_clause {
            fn describe(cx: &mut ::axum_autodoc::DocContext<'_>) {
                #(#describes)*
            }
        }
    };

    let opaque = ty.clone();
    let arrow = *arrow;
    sig.output = ReturnType::Type(
        arrow,
        Box::new(parse_quote!(::axum_autodoc::Documented<#opaque, #doc #type_args>)),
    );
    let inner = &*block;
    let rewritten: Block = if sig.asyncness.is_some() {
        parse_quote!({ ::axum_autodoc::Documented::new((async move #inner).await) })
    } else {
        parse_quote!({ ::axum_autodoc::Documented::new((move || #inner)()) })
    };
    *block = rewritten;
    Ok(Some(definition))
}

fn expand(options: Options, item: &mut ItemFn) -> TokenStream2 {
    if let Some(receiver) = item.sig.receiver() {
        return syn::Error::new(
            receiver.span(),
            "#[api] on a method needs #[api_impl] on its impl block",
        )
        .into_compile_error();
    }

    let name = &item.sig.ident;
    let key = if item.sig.generics.params.is_empty() {
        quote!(handler: #name)
    } else {
        quote!(generic: #name)
    };
    let doc = quote::format_ident!("__AutodocResponses_{}", name);
    let documented = match document_opaque_return(
        &options,
        &mut item.sig,
        &mut item.block,
        &item.vis,
        &doc,
        &Generics::default(),
    ) {
        Ok(documented) => documented,
        Err(error) => return error.into_compile_error(),
    };
    let submission = submission(options, &item.attrs, &key);

    quote! {
        #item

        #documented

        #submission
    }
}

fn take_api_options(method: &mut ImplItemFn) -> syn::Result<Option<Options>> {
    let mut found = None;
    let mut kept = Vec::with_capacity(method.attrs.len());
    for attr in std::mem::take(&mut method.attrs) {
        if !attr.path().is_ident("api") {
            kept.push(attr);
            continue;
        }
        if found.is_some() {
            return Err(syn::Error::new(
                attr.span(),
                "a method takes one #[api]; merge the options into the first",
            ));
        }
        let mut options = Options::default();
        if !matches!(attr.meta, Meta::Path(_)) {
            attr.parse_nested_meta(|meta| options.parse(&meta))?;
        }
        found = Some(options);
    }
    method.attrs = kept;
    Ok(found)
}

fn self_type_name(self_ty: &Type) -> syn::Result<&Ident> {
    match self_ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| &segment.ident)
            .ok_or_else(|| syn::Error::new(self_ty.span(), "expected a type path")),
        _ => Err(syn::Error::new(
            self_ty.span(),
            "#[api_impl] needs an impl for a named type",
        )),
    }
}

fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn expand_impl(mut block: ItemImpl) -> syn::Result<TokenStream2> {
    let generic = !block.generics.params.is_empty();
    let self_ty = (*block.self_ty).clone();
    let trait_path = block.trait_.as_ref().map(|(_, path, _)| path.clone());
    if generic && trait_path.is_some() {
        return Err(syn::Error::new(
            block.generics.span(),
            "#[api_impl] supports generic impls of a type, not of a trait",
        ));
    }
    let type_name = if generic {
        Some(self_type_name(&self_ty)?.clone())
    } else {
        None
    };

    let doc_generics = replace_self_in_generics(&block.generics, &self_ty, trait_path.as_ref())?;

    let mut submissions = Vec::new();
    let mut documented = Vec::new();
    for item in &mut block.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        let Some(mut options) = take_api_options(method)? else {
            continue;
        };
        let opaque = matches!(
            &method.sig.output,
            ReturnType::Type(_, ty) if is_impl_into_response(ty)
        );
        if generic && !opaque {
            check_plain_method_names_no_generics(&options, &block.generics)?;
        }
        replace_self_in_options(&mut options, &self_ty, trait_path.as_ref())?;
        let name = &method.sig.ident;
        let key = match (&type_name, &trait_path) {
            (Some(type_name), _) => quote!(generic_method: #type_name, #name),
            (None, Some(trait_path)) => quote!(method: <#self_ty as #trait_path>::#name),
            (None, None) => quote!(method: <#self_ty>::#name),
        };
        if let ReturnType::Type(_, ty) = &method.sig.output
            && is_impl_into_response(ty)
        {
            let identity = quote!(#self_ty for #trait_path).to_string();
            let doc = quote::format_ident!(
                "__AutodocResponses_{}_{}_{:016x}",
                self_type_name(&self_ty)?,
                name,
                stable_hash(&identity)
            );
            if let Some(definition) = document_opaque_return(
                &options,
                &mut method.sig,
                &mut method.block,
                &method.vis,
                &doc,
                &doc_generics,
            )? {
                documented.push(definition);
                if generic {
                    for spec in &mut options.responses {
                        spec.body = None;
                        spec.headers.clear();
                    }
                }
            }
        }
        submissions.push(submission(options, &method.attrs, &key));
    }

    Ok(quote! {
        #block

        #(#documented)*

        #(#submissions)*
    })
}

/// Attaches route details to a handler: what inference cannot read from its signature.
///
/// The handler's doc comment becomes the operation's summary (its first line) and description
/// (the rest), and `#[deprecated]` marks the operation deprecated. Options are comma separated:
///
/// - `tag = "Users"` adds one tag; `tags(Users, Admin)` adds several.
/// - `summary = ".."`, `description = ".."` and `operation_id = ".."` set those fields and win over
///   the doc comment and the default operation id.
/// - `response(404, "No such user")` documents a status; add `body = Type` for its body type,
///   `header("x-rate-limit", u32, "description")` for a header and `example("name", "{..}")` or
///   `example = "{..}"` for a JSON example. A status between 100 and 599 is required.
/// - `example("name", "{..}")` outside `response` is a request body example.
/// - `hide` serves the route and leaves it out of the document.
/// - `deprecated` marks the operation deprecated.
///
/// On a method of an `impl` block, put `#[api_impl]` on the block as well.
///
/// ```no_run
/// use axum::Json;
/// use axum::extract::Path;
/// use axum_autodoc::{ApiRouter, api};
/// use schemars::JsonSchema;
/// use serde::Serialize;
///
/// #[derive(Serialize, JsonSchema)]
/// struct Problem {
///     message: String,
/// }
///
/// /// List the users
/// ///
/// /// The first line is the summary and the rest is the description.
/// #[api(
///     tag = "Users",
///     response(
///         200,
///         "The users",
///         header("x-total-count", u64, "Users in every page"),
///         example("two", r#"["Ann", "Bob"]"#)
///     )
/// )]
/// async fn list_users() -> Json<Vec<String>> {
///     Json(Vec::new())
/// }
///
/// /// Find a user
/// #[api(tag = "Users", response(404, "No such user", body = Json<Problem>))]
/// async fn find_user(Path(id): Path<u32>) -> Json<String> {
///     Json(format!("user {id}"))
/// }
///
/// #[api(hide)]
/// async fn health() -> &'static str {
///     "ok"
/// }
///
/// let app = ApiRouter::new()
///     .get("/users", list_users)
///     .get("/users/{id}", find_user)
///     .get("/health", health)
///     .finish(());
/// ```
#[proc_macro_attribute]
pub fn api(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut options = Options::default();
    let parser = syn::meta::parser(|meta| options.parse(&meta));
    parse_macro_input!(args with parser);
    let mut item = parse_macro_input!(input as ItemFn);
    expand(options, &mut item).into()
}

/// Documents the methods of an `impl` block that carry `#[api]`.
///
/// In a generic impl, a method whose body or header schema names the impl's generics must
/// return `impl IntoResponse`; any other return type is a compile error.
///
/// ```no_run
/// use axum::Json;
/// use axum::response::IntoResponse;
/// use axum_autodoc::{ApiRouter, api, api_impl};
///
/// struct Users;
///
/// #[api_impl]
/// impl Users {
///     /// List the users
///     #[api(tag = "Users", response(200, "The users", body = Json<Vec<String>>))]
///     pub async fn list() -> impl IntoResponse {
///         Json(Vec::<String>::new())
///     }
/// }
///
/// let app = ApiRouter::new().get("/users", Users::list).finish(());
/// ```
#[proc_macro_attribute]
pub fn api_impl(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(
            TokenStream2::from(args).span(),
            "#[api_impl] takes no arguments",
        )
        .into_compile_error()
        .into();
    }
    let block = parse_macro_input!(input as ItemImpl);
    expand_impl(block)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[derive(Default)]
struct DocErrorOptions {
    body: Option<Type>,
    status: Option<u16>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DocErrorLevel {
    Enum,
    Variant,
}

fn doc_error_options(attrs: &[Attribute], level: DocErrorLevel) -> syn::Result<DocErrorOptions> {
    let mut options = DocErrorOptions::default();
    for attr in attrs.iter().filter(|a| a.path().is_ident("doc_error")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("body") {
                if level == DocErrorLevel::Variant {
                    return Err(
                        meta.error("body goes on the enum: #[doc_error(body = ..)] above `enum`")
                    );
                }
                options.body = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("status") {
                if level == DocErrorLevel::Enum {
                    return Err(meta.error(
                        "status goes on a variant: #[doc_error(status = ..)] above the variant",
                    ));
                }
                options.status = Some(status_code(&meta.value()?.parse::<LitInt>()?)?);
            } else {
                return Err(meta.error("expected one of: body, status"));
            }
            Ok(())
        })?;
    }
    Ok(options)
}

fn expand_doc_error(item: &DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Enum(data) = &item.data else {
        return Err(syn::Error::new(
            item.ident.span(),
            "#[derive(DocError)] needs an enum",
        ));
    };
    let body = doc_error_options(&item.attrs, DocErrorLevel::Enum)?.body;

    let mut responses = Vec::with_capacity(data.variants.len());
    for variant in &data.variants {
        let status = doc_error_options(&variant.attrs, DocErrorLevel::Variant)?
            .status
            .ok_or_else(|| {
                syn::Error::new(
                    variant.ident.span(),
                    format!(
                        "variant `{}` needs #[doc_error(status = ..)]",
                        variant.ident
                    ),
                )
            })?;
        let (description, _) = split_docs(&doc_lines(&variant.attrs));
        let description = description.unwrap_or_default();
        responses.push(quote!((#status, #description)));
    }

    let name = &item.ident;
    let (impl_generics, type_generics, where_clause) = item.generics.split_for_impl();
    let describe = body.map(|body| {
        quote! {
            fn describe(cx: &mut ::axum_autodoc::DocContext<'_>) {
                cx.error_responses::<#body>(
                    &<Self as ::axum_autodoc::DocError>::responses(),
                );
            }
        }
    });

    Ok(quote! {
        impl #impl_generics ::axum_autodoc::DocError for #name #type_generics #where_clause {
            fn responses() -> ::std::vec::Vec<(u16, &'static str)> {
                ::std::vec![#(#responses),*]
            }

            #describe
        }
    })
}

/// Derives `DocError` for an enum: the statuses a typed error adds to every handler returning it.
///
/// Each variant needs `#[doc_error(status = 404)]`, and its doc comment's first line is that
/// status's description. `#[doc_error(body = Type)]` on the enum names the JSON body every status
/// carries; without it the statuses are documented without a body. Only enums can derive it.
///
/// ```no_run
/// use axum::Json;
/// use axum::http::StatusCode;
/// use axum::response::{IntoResponse, Response};
/// use axum_autodoc::{ApiRouter, DocError};
/// use schemars::JsonSchema;
/// use serde::Serialize;
///
/// #[derive(Serialize, JsonSchema)]
/// struct ErrorBody {
///     message: String,
/// }
///
/// #[derive(DocError)]
/// #[doc_error(body = ErrorBody)]
/// enum UserError {
///     /// No such user
///     #[doc_error(status = 404)]
///     NotFound,
///     /// The store is unavailable
///     #[doc_error(status = 503)]
///     Unavailable,
/// }
///
/// impl IntoResponse for UserError {
///     fn into_response(self) -> Response {
///         let status = match self {
///             Self::NotFound => StatusCode::NOT_FOUND,
///             Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
///         };
///         let body = ErrorBody { message: status.to_string() };
///         (status, Json(body)).into_response()
///     }
/// }
///
/// async fn find_user() -> Result<Json<String>, UserError> {
///     Err(UserError::NotFound)
/// }
///
/// let app = ApiRouter::new().get("/users/1", find_user).finish(());
/// ```
#[proc_macro_derive(DocError, attributes(doc_error))]
pub fn derive_doc_error(input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as DeriveInput);
    expand_doc_error(&item)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
