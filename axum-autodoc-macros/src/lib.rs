use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::{
    parenthesized, parse_macro_input, Attribute, Expr, ExprLit, ItemFn, Lit, LitInt, LitStr, Meta,
    Token,
};

#[derive(Default)]
struct Options {
    summary: Option<String>,
    description: Option<String>,
    tags: Vec<String>,
    operation_id: Option<String>,
    hidden: bool,
    deprecated: bool,
    responses: Vec<(LitInt, String)>,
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
            let status: LitInt = content.parse()?;
            status.base10_parse::<u16>()?;
            content.parse::<Token![,]>()?;
            let description: LitStr = content.parse()?;
            self.responses.push((status, description.value()));
        } else if meta.path.is_ident("hide") {
            self.hidden = true;
        } else if meta.path.is_ident("deprecated") {
            self.deprecated = true;
        } else {
            return Err(meta.error(
                "expected one of: tag, tags, operation_id, summary, description, response, hide, deprecated",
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

fn expand(mut options: Options, item: &ItemFn) -> TokenStream2 {
    let (summary, description) = split_docs(&doc_lines(&item.attrs));
    options.summary = options.summary.or(summary);
    options.description = options.description.or(description);
    options.deprecated |= item.attrs.iter().any(|a| a.path().is_ident("deprecated"));

    let name = &item.sig.ident;
    let summary = optional(options.summary.as_ref());
    let description = optional(options.description.as_ref());
    let operation_id = optional(options.operation_id.as_ref());
    let tags = &options.tags;
    let hidden = options.hidden;
    let deprecated = options.deprecated;
    let statuses = options.responses.iter().map(|(status, _)| status);
    let descriptions = options.responses.iter().map(|(_, description)| description);
    let key = if item.sig.generics.params.is_empty() {
        quote!(handler: #name)
    } else {
        quote!(generic: #name)
    };

    quote! {
        #item

        ::axum_autodoc::__private::route_meta! {
            #key,
            responses: [#((#statuses, #descriptions)),*],
            summary: #summary,
            description: #description,
            tags: [#(#tags),*],
            operation_id: #operation_id,
            deprecated: #deprecated,
            hidden: #hidden,
        }
    }
}

#[proc_macro_attribute]
pub fn api(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut options = Options::default();
    let parser = syn::meta::parser(|meta| options.parse(&meta));
    parse_macro_input!(args with parser);
    let item = parse_macro_input!(input as ItemFn);
    expand(options, &item).into()
}
