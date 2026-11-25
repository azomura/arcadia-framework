use std::sync::Arc;

use arcadia_framework::{
    HttpException, RequestExtension,
    http::{HttpResult, PathParams},
};
use arcadia_macros::{controller, injectable};
use axum::{
    Json,
    extract::{Query, rejection::QueryRejection},
};
use serde::Deserialize;
use tea_cinema::contracts::movie::{ListMoviesRequest, Movie, MovieDetails};

use super::grpc::MovieClientGrpc;
use crate::shared::middleware::request_id::RequestId;

#[derive(Clone)]
pub(super) struct MovieController {
    movie: Arc<MovieClientGrpc>,
}

#[injectable]
impl MovieController {
    fn new(movie: Arc<MovieClientGrpc>) -> Self {
        Self { movie }
    }
}

#[derive(Deserialize)]
struct GetMoviesQuery {
    category: Option<String>,
    random: Option<bool>,
    limit: Option<i32>,
}

#[controller("/")]
impl MovieController {
    #[get("/movies")]
    async fn get_all(
        &self, query: Result<Query<GetMoviesQuery>, QueryRejection>,
        RequestExtension(id): RequestExtension<RequestId>,
    ) -> HttpResult<Json<Vec<Movie>>> {
        let query = crate::core::config::get_validation_pipe_config().transform_query(query)?;
        if query.limit.is_some_and(|limit| !(1..=100).contains(&limit)) {
            return Err(HttpException::bad_request("limit must be between 1 and 100"));
        }
        let query = ListMoviesRequest {
            category: query.category.unwrap_or_default().trim().to_owned(),
            random: query.random.unwrap_or_default(),
            limit: query.limit.unwrap_or_default(),
        };
        self.movie.list(query, &id).await.map(Json)
    }

    #[get("/movies/{slug}")]
    async fn get_by_slug(
        &self, PathParams(slug): PathParams<String>,
        RequestExtension(id): RequestExtension<RequestId>,
    ) -> HttpResult<Json<MovieDetails>> {
        self.movie.by_slug(slug, &id).await.map(Json)
    }
}
