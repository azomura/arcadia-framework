use std::sync::Arc;

use arcadia_macros::injectable;
use tea_cinema::contracts::movie::{
    GetMovieRequest, GetMovieResponse, ListMoviesRequest, ListMoviesResponse, Movie, MovieDetails,
    get_movie_request::Key, movie_service_server::MovieService as MovieRpc,
};
use tonic::{Request, Response, Status};

use super::service::MovieService;

#[derive(Clone)]
pub struct MovieController {
    movies: Arc<MovieService>,
}

#[injectable]
impl MovieController {
    fn new(movies: Arc<MovieService>) -> Self {
        Self { movies }
    }
}

#[tonic::async_trait]
impl MovieRpc for MovieController {
    async fn list_movies(
        &self, request: Request<ListMoviesRequest>,
    ) -> Result<Response<ListMoviesResponse>, Status> {
        let query = request.into_inner();
        if !(0..=100).contains(&query.limit) {
            return Err(Status::invalid_argument("limit must be between 0 and 100"));
        }
        let limit = (query.limit > 0).then_some(query.limit as usize);
        let movies = self
            .movies
            .list(&query.category, query.random, limit)
            .into_iter()
            .map(|movie| Movie {
                id: movie.id.into(),
                slug: movie.slug.into(),
                title: movie.title.into(),
                rating_age: movie.rating_age,
                ..Movie::default()
            })
            .collect();
        Ok(Response::new(ListMoviesResponse { movies }))
    }

    async fn get_movie(
        &self, request: Request<GetMovieRequest>,
    ) -> Result<Response<GetMovieResponse>, Status> {
        let request = request.into_inner();
        let (key, by_slug) = match request.key.as_ref() {
            Some(Key::Id(key)) => (key, false),
            Some(Key::Slug(key)) => (key, true),
            None => return Err(Status::invalid_argument("movie id or slug is required")),
        };
        let movie =
            self.movies.find(key, by_slug).ok_or_else(|| Status::not_found("Movie not found"))?;
        let movie = MovieDetails {
            id: movie.id.into(),
            slug: movie.slug.into(),
            title: movie.title.into(),
            rating_age: movie.rating_age,
            ..MovieDetails::default()
        };
        Ok(Response::new(GetMovieResponse { movie: Some(movie) }))
    }
}
