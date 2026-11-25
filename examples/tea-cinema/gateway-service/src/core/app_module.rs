use arcadia_macros::module;
use tonic::transport::Endpoint;

use crate::modules::movie::MovieModule;

#[module]
pub struct AppModule {
    #[import]
    movie: MovieModule,
}

impl AppModule {
    pub fn new(endpoint: Endpoint) -> Self {
        Self { movie: MovieModule::new(endpoint) }
    }
}
