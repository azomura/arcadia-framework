use quote::quote;
use syn::LitStr;

#[allow(clippy::too_many_arguments)]
pub(super) fn register<'a>(
    path: &str, verb: &syn::Ident, name: &syn::Ident, parameters: &[proc_macro2::TokenStream],
    call: &proc_macro2::TokenStream, guards: impl Iterator<Item = &'a syn::Type>,
    interceptors: impl Iterator<Item = &'a syn::Type>, pipes: impl Iterator<Item = &'a syn::Type>,
    filters: impl Iterator<Item = &'a syn::Type>, middleware: impl Iterator<Item = &'a syn::Type>,
    metadata_keys: impl Iterator<Item = &'a LitStr>,
    metadata_values: impl Iterator<Item = &'a LitStr>,
) -> proc_macro2::TokenStream {
    quote! {{
        let route = ::arcad::axum::Router::new()
            .route(#path, ::arcad::axum::routing::#verb(
            move |::arcad::axum::extract::State(controller):
                ::arcad::axum::extract::State<Self>,
             ::arcad::RequestContainer(request_container),
             #(#parameters),*| async move {
                let controller = if request_scope {
                    (*request_container.resolve::<Self>()).clone()
                } else {
                    controller
                };
                #call
            }
        )).with_state(self.clone());
        let route = route.layer(::arcad::axum::middleware::from_fn(
            ::arcad::application::request::context,
        )).layer(::arcad::axum::Extension(container.clone()));
        let metadata = ::arcad::http::RouteMetadata::new(
            ::std::any::type_name::<Self>(), stringify!(#name),
        )#(.with(#metadata_keys, #metadata_values))*;
        let pipeline = ::arcad::http::HttpPipeline::new()
            #(.guard(<#guards as ::std::default::Default>::default()))*
            #(.interceptor(<#interceptors as ::std::default::Default>::default()))*
            #(.pipe(<#pipes as ::std::default::Default>::default()))*
            #(.filter(<#filters as ::std::default::Default>::default()))*
            #(.middleware(<#middleware as ::std::default::Default>::default()))*;
        pipeline.apply(route).layer(::arcad::axum::Extension(metadata))
    }}
}
