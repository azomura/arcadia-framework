use std::time::Duration;

use arcadia_framework::{HttpException, ProviderToken, http::HttpResult};
use arcadia_macros::injectable;
use axum::http::StatusCode;
use tea_cinema::contracts::movie::{
    GetMovieRequest, ListMoviesRequest, Movie, MovieDetails, get_movie_request::Key,
    movie_service_client::MovieServiceClient,
};
use tonic::{
    Code, Request, Status,
    transport::{Channel, Endpoint},
};

use crate::shared::middleware::request_id::RequestId;

pub(super) const MOVIE_ENDPOINT: ProviderToken<Endpoint> = ProviderToken::new("MOVIE_PACKAGE");

pub(super) struct MovieClientGrpc {
    client: MovieServiceClient<Channel>,
}

#[injectable]
impl MovieClientGrpc {
    fn new(#[inject(MOVIE_ENDPOINT)] endpoint: std::sync::Arc<Endpoint>) -> Self {
        let channel = (*endpoint)
            .clone()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(5))
            .connect_lazy();
        Self { client: MovieServiceClient::new(channel) }
    }
}

impl MovieClientGrpc {
    pub async fn list(&self, query: ListMoviesRequest, id: &RequestId) -> HttpResult<Vec<Movie>> {
        let response =
            self.client.clone().list_movies(request(query, id)).await.map_err(http_error)?;
        Ok(response.into_inner().movies)
    }

    pub async fn by_slug(&self, slug: String, id: &RequestId) -> HttpResult<MovieDetails> {
        let query = GetMovieRequest { key: Some(Key::Slug(slug)) };
        let response =
            self.client.clone().get_movie(request(query, id)).await.map_err(http_error)?;
        response.into_inner().movie.ok_or_else(|| {
            HttpException::new(StatusCode::BAD_GATEWAY, "invalid_response", "Missing movie payload")
        })
    }
}

fn request<T>(payload: T, id: &RequestId) -> Request<T> {
    let mut request = Request::new(payload);
    if let Some(id) = &id.0 {
        request.metadata_mut().insert("x-request-id", id.clone());
    }
    request
}

fn http_error(error: Status) -> HttpException {
    match error.code() {
        Code::InvalidArgument => HttpException::bad_request("Invalid movie query"),
        Code::NotFound => HttpException::new(StatusCode::NOT_FOUND, "not_found", "Movie not found"),
        Code::DeadlineExceeded => HttpException::new(
            StatusCode::GATEWAY_TIMEOUT,
            "gateway_timeout",
            "Movie service timed out",
        ),
        _ => {
            HttpException::new(StatusCode::BAD_GATEWAY, "bad_gateway", "Movie service unavailable")
        }
    }
}
