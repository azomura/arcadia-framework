use proc_macro2::{Group, TokenStream};
use quote::{quote, quote_spanned};
use syn::{
    Expr, GenericArgument, PathArguments, TypePath,
    parse::{Parse, ParseStream},
};

use super::{
    options::{Options, operation_link},
    status,
};

pub(super) enum Entry {
    Tuple(Group),
    Type(TypePath, Options),
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(syn::token::Paren) {
            let group: Group = input.parse()?;
            Ok(match Options::take(group.stream())? {
                Some((path, options)) => Self::Type(path, options),
                None => Self::Tuple(group),
            })
        } else {
            Ok(Self::Type(input.parse()?, Options::default()))
        }
    }
}

impl Entry {
    pub(super) fn expand(
        self, head: bool, operation_description: Option<&Expr>, operation_id: Option<&Expr>,
    ) -> syn::Result<TokenStream> {
        let (path, options) = match self {
            Self::Type(path, options) => (path, options),
            Self::Tuple(group) => return Ok(quote!(#group)),
        };
        let segments = &path.path.segments;
        if path.qself.is_some()
            || path.path.leading_colon.is_some()
            || segments.len() != 2
            || segments[0].ident != "preset"
            || !segments[0].arguments.is_empty()
        {
            return Ok(quote!(#path));
        }

        let preset = &segments[1];
        let Some((code, description)) = status::lookup(&preset.ident.to_string()) else {
            return Err(syn::Error::new_spanned(&preset.ident, "unknown Arcadia response preset"));
        };
        let body = match &preset.arguments {
            PathArguments::None => None,
            PathArguments::AngleBracketed(arguments) if arguments.args.len() == 1 => {
                match arguments.args.first() {
                    Some(GenericArgument::Type(body)) => Some(body),
                    _ => return Err(syn::Error::new_spanned(arguments, "expected a body type")),
                }
            }
            arguments => {
                return Err(syn::Error::new_spanned(arguments, "expected one body type"));
            }
        };
        if (head || matches!(code, 204 | 205)) && (body.is_some() || options.example.is_some()) {
            return Err(syn::Error::new_spanned(preset, "this response cannot have a body"));
        }

        let default_error = body.is_none() && code >= 400 && !head;
        let body = match body {
            Some(body) => quote!(, body = #body),
            None if default_error => {
                quote!(, body = inline(::arcadia_framework::http::HttpErrorBody))
            }
            None => quote!(),
        };
        let inherited = operation_description.filter(|_| code < 300);
        let summary = options
            .description
            .or_else(|| inherited.map(|value| quote!(#value)))
            .unwrap_or_else(|| quote!(#description));
        let example = options
            .example
            .or_else(|| default_error.then(|| status::example(code, description)))
            .map(|value| quote!(, example = #value));
        let links = options
            .links
            .or_else(|| operation_id.map(operation_link))
            .map(|links| quote!(, #links));
        Ok(quote_spanned!(preset.ident.span()=>
            (status = #code, description = #summary #body #links #example)
        ))
    }
}
