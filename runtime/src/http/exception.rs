use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Clone, Debug)]
pub struct HttpException {
    status: StatusCode,
    code: &'static str,
    message: String,
    diagnostic: Option<String>,
}

#[doc(hidden)]
#[derive(Serialize, utoipa::ToSchema)]
pub struct HttpErrorBody<'a> {
    error: &'a str,
    message: &'a str,
}

impl HttpException {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into(), diagnostic: None }
    }

    /// Include operator diagnostics in the request log without changing the HTTP response body.
    pub fn with_diagnostic(mut self, diagnostic: impl Into<String>) -> Self {
        self.diagnostic = Some(diagnostic.into());
        self
    }

    pub(super) fn diagnostic(&self) -> Option<ExceptionDiagnostic> {
        self.diagnostic.as_ref().map(|details| ExceptionDiagnostic {
            message: self.message.clone(),
            details: details.clone(),
        })
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "unauthorized", message)
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub(crate) fn response(&self) -> Response {
        (self.status, Json(HttpErrorBody { error: self.code, message: &self.message }))
            .into_response()
    }
}

impl IntoResponse for HttpException {
    fn into_response(self) -> Response {
        let mut response = self.response();
        if let Some(diagnostic) = self.diagnostic() {
            response.extensions_mut().insert(diagnostic);
        }
        response.extensions_mut().insert(self);
        response
    }
}

#[derive(Clone)]
pub(crate) struct ExceptionDiagnostic {
    pub(crate) message: String,
    pub(crate) details: String,
}

pub type HttpResult<T> = Result<T, HttpException>;
