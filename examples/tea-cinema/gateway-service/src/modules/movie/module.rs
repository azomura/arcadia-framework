use arcadia_framework::DynamicModule;
use arcadia_macros::module;
use tonic::transport::Endpoint;

use super::{
    controller::MovieController,
    grpc::{MOVIE_ENDPOINT, MovieClientGrpc},
};

#[module(controllers(MovieController), providers(MovieClientGrpc))]
pub struct MovieModule {
    #[import]
    grpc: DynamicModule,
}

impl MovieModule {
    pub fn new(endpoint: Endpoint) -> Self {
        Self {
            grpc: DynamicModule::new(move |context| {
                context.value(MOVIE_ENDPOINT, endpoint);
                context.export_token(MOVIE_ENDPOINT);
            }),
        }
    }
}
