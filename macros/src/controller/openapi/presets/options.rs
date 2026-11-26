use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Ident, Meta, Token, TypePath, parse::Parser, punctuated::Punctuated};

pub(super) fn operation_link(target: &Expr) -> TokenStream {
    quote!(links((#target = (operation_id = #target))))
}

#[derive(Default)]
pub(super) struct Options {
    pub(super) description: Option<TokenStream>,
    pub(super) links: Option<TokenStream>,
    pub(super) example: Option<TokenStream>,
}

impl Options {
    pub(super) fn take(tokens: TokenStream) -> syn::Result<Option<(TypePath, Self)>> {
        Self::parse_tuple.parse2(tokens)
    }

    fn parse_tuple(input: syn::parse::ParseStream) -> syn::Result<Option<(TypePath, Self)>> {
        let lookahead = input.fork();
        let preset = lookahead.parse::<Ident>().is_ok_and(|ident| ident == "preset");
        if !preset || !lookahead.peek(Token![::]) {
            input.parse::<TokenStream>()?;
            return Ok(None);
        }

        let path = input.parse()?;
        if input.is_empty() {
            return Ok(Some((path, Self::default())));
        }
        input.parse::<Token![,]>()?;
        let arguments = Punctuated::<Meta, Token![,]>::parse_terminated(input)?;
        let mut options = Self::default();
        for argument in arguments {
            match argument {
                Meta::NameValue(value)
                    if value.path.is_ident("description") && options.description.is_none() =>
                {
                    let value = value.value;
                    options.description = Some(quote!(#value));
                }
                Meta::List(ref list) if list.path.is_ident("links") && options.links.is_none() => {
                    options.links = Some(quote!(#argument));
                }
                Meta::NameValue(value)
                    if value.path.is_ident("link") && options.links.is_none() =>
                {
                    options.links = Some(operation_link(&value.value));
                }
                Meta::NameValue(value)
                    if value.path.is_ident("example") && options.example.is_none() =>
                {
                    let example = value.value;
                    options.example = Some(quote!(#example));
                }
                _ => {
                    return Err(syn::Error::new_spanned(
                        argument,
                        "expected description, example, or one of link and links",
                    ));
                }
            }
        }
        Ok(Some((path, options)))
    }
}
