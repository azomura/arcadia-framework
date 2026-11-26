use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub(super) fn expand(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as DeriveInput);
    let derive = if args.is_empty() {
        quote!(::arcadia_framework::serde::Serialize)
    } else {
        let direction = parse_macro_input!(args as syn::Ident);
        if direction != "request" {
            return syn::Error::new_spanned(direction, "expected #[dto] or #[dto(request)]")
                .to_compile_error()
                .into();
        }
        quote!(::arcadia_framework::serde::Deserialize)
    };

    quote!(
        #[derive(#derive)]
        #[serde(crate = "::arcadia_framework::serde")]
        #item
    )
    .into()
}
