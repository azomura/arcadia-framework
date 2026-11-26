use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::quote;
use syn::{Expr, Ident, Token, parse::Parser, punctuated::Punctuated};

mod entry;
mod options;
mod status;

use entry::Entry;

pub(super) fn expand(arguments: &TokenStream, head: bool) -> syn::Result<TokenStream> {
    let description = operation_argument(arguments, "description")?;
    let operation_id = operation_argument(arguments, "operation_id")?;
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
                .map(|entry| entry.expand(head, description.as_ref(), operation_id.as_ref()))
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

fn operation_argument(arguments: &TokenStream, key: &str) -> syn::Result<Option<Expr>> {
    let mut start = true;
    let mut tokens = arguments.clone().into_iter();
    while let Some(token) = tokens.next() {
        if start && matches!(&token, TokenTree::Ident(name) if name == key) {
            return (|input: syn::parse::ParseStream| {
                input.parse::<Ident>()?;
                input.parse::<Token![=]>()?;
                let value = input.parse()?;
                input.parse::<TokenStream>()?;
                Ok(Some(value))
            })
            .parse2(std::iter::once(token).chain(tokens).collect());
        }
        start = matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',');
    }
    Ok(None)
}
