use arcadia_macros::module;

use super::{controller::MovieController, repository::MovieRepository, service::MovieService};

#[derive(Default)]
#[module(providers(MovieRepository, MovieService, MovieController), exports(MovieController))]
pub struct MovieModule {}
