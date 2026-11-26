use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, Meta, Token, TypePath, parse::Parser, punctuated::Punctuated};

#[derive(Default)]
pub(super) struct Options {
    pub(super) description: Option<TokenStream>,
    pub(super) links: Option<TokenStream>,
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
                _ => {
                    return Err(syn::Error::new_spanned(
                        argument,
                        "expected description or links, each specified at most once",
                    ));
                }
            }
        }
        Ok(Some((path, options)))
    }
}
