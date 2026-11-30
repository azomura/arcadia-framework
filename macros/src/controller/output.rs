use quote::quote;
use syn::{ItemImpl, Type};

pub(super) fn controller(
    implementation: &ItemImpl, ty: &Type, documentation: proc_macro2::TokenStream,
    paths: Vec<proc_macro2::TokenStream>, routes: Vec<proc_macro2::TokenStream>,
    document: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    quote! {
        #implementation
        impl ::arcad::Controller for #ty {
            fn routes(self) -> ::arcad::axum::Router {
                Self::build_routes(self, ::arcad::Container::default(), false)
            }

            fn routes_with_container(
                self, container: ::arcad::Container,
            ) -> ::arcad::axum::Router {
                Self::build_routes(self, container, true)
            }

            fn openapi() -> ::arcad::utoipa::openapi::OpenApi {
                #(#paths)*
                #documentation
                #document
            }
        }
        impl #ty {
            fn build_routes(
                self, container: ::arcad::Container, request_scope: bool,
            ) -> ::arcad::axum::Router
            where Self: Clone + Send + Sync + 'static {
                let _ = (&self, &container, request_scope);
                let mut router = ::arcad::axum::Router::new();
                #(router = router.merge(#routes);)*
                router
            }
        }
    }
}
