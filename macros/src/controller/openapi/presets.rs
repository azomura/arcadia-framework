use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::{quote, quote_spanned};
use syn::{
    GenericArgument, PathArguments, Token, TypePath,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
};

mod status;

pub(super) fn expand(arguments: &TokenStream, head: bool) -> syn::Result<TokenStream> {
    let mut expanded = TokenStream::new();
    let mut tokens = arguments.clone().into_iter().peekable();
    let mut argument_start = true;
    while let Some(token) = tokens.next() {
        if argument_start
            && matches!(&token, TokenTree::Ident(name) if name == "responses")
            && matches!(tokens.peek(), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis)
        {
            let Some(TokenTree::Group(group)) = tokens.next() else { unreachable!() };
            let responses = Punctuated::<Entry, Token![,]>::parse_terminated
                .parse2(group.stream())?
                .into_iter()
                .map(|entry| entry.expand(head))
                .collect::<syn::Result<Vec<_>>>()?;
            let mut group_out = Group::new(Delimiter::Parenthesis, quote!(#(#responses),*));
            group_out.set_span(group.span());
            expanded.extend([token, TokenTree::Group(group_out)]);
            argument_start = false;
        } else {
            argument_start = matches!(&token, TokenTree::Punct(punct) if punct.as_char() == ',');
            expanded.extend([token]);
        }
    }
    Ok(expanded)
}

enum Entry {
    Tuple(TokenTree),
    Type(TypePath),
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(syn::token::Paren) {
            Ok(Self::Tuple(input.parse()?))
        } else {
            Ok(Self::Type(input.parse()?))
        }
    }
}

impl Entry {
    fn expand(self, head: bool) -> syn::Result<TokenStream> {
        let path = match self {
            Self::Type(path) => path,
            Self::Tuple(tokens) => return Ok(quote!(#tokens)),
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
        if (head || matches!(code, 204 | 205)) && body.is_some() {
            return Err(syn::Error::new_spanned(preset, "this response cannot have a body"));
        }

        let body = match body {
            Some(body) => quote!(, body = #body),
            None if code >= 400 && !head => {
                quote!(, body = inline(::arcadia_framework::http::HttpErrorBody))
            }
            None => quote!(),
        };
        Ok(quote_spanned!(preset.ident.span()=> (status = #code, description = #description #body)))
    }
}
