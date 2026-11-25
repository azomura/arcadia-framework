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

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
struct GetMoviesQuery {
    category: Option<String>,
    random: Option<bool>,
    #[param(minimum = 1, maximum = 100)]
    limit: Option<i32>,
}

#[controller(path = "/", tag = "Movies")]
impl MovieController {
    #[get("/movies")]
    #[utoipa::path(
        summary = "List movies",
        params(GetMoviesQuery, ("X-Request-ID" = Option<String>, Header)),
        responses(
            (status = 200, description = "Movie list", body = [Movie]),
            (status = 400, description = "Invalid query or request ID"),
            (status = 502, description = "Movie service unavailable"),
            (status = 504, description = "Movie service timed out")
        )
    )]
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
    #[utoipa::path(
        summary = "Get a movie by slug",
        params(("slug" = String, Path), ("X-Request-ID" = Option<String>, Header)),
        responses(
            (status = 200, description = "Movie details", body = MovieDetails),
            (status = 400, description = "Invalid request ID"),
            (status = 404, description = "Movie not found"),
            (status = 502, description = "Movie service unavailable or returned an invalid response"),
            (status = 504, description = "Movie service timed out")
        )
    )]
    async fn get_by_slug(
        &self, PathParams(slug): PathParams<String>,
        RequestExtension(id): RequestExtension<RequestId>,
    ) -> HttpResult<Json<MovieDetails>> {
        self.movie.by_slug(slug, &id).await.map(Json)
    }
}
