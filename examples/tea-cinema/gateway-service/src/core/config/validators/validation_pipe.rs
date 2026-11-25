use arcadia_framework::{HttpException, http::HttpResult};
use axum::extract::{Query, rejection::QueryRejection};

pub struct ValidationPipe;

pub fn get_validation_pipe_config() -> ValidationPipe {
    ValidationPipe
}

impl ValidationPipe {
    pub fn transform_query<T>(&self, query: Result<Query<T>, QueryRejection>) -> HttpResult<T> {
        query
            .map(|Query(query)| query)
            .map_err(|error| HttpException::bad_request(error.body_text()))
    }
}
