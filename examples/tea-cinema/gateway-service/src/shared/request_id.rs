use arcadia_framework::{
    HttpException,
    http::{HttpResult, Middleware},
};
use axum::extract::Request;
use tonic::metadata::{Ascii, MetadataValue};

#[derive(Clone)]
pub struct RequestId(pub Option<MetadataValue<Ascii>>);

pub struct RequestIdMiddleware;

impl Middleware for RequestIdMiddleware {
    fn before(&self, request: &mut Request) -> HttpResult<()> {
        let id = request
            .headers()
            .get("x-request-id")
            .map(|header| {
                let id = header
                    .to_str()
                    .map_err(|_| HttpException::bad_request("Invalid request ID"))?;
                if id.is_empty() || id.len() > 128 {
                    return Err(HttpException::bad_request("Invalid request ID"));
                }
                id.parse().map_err(|_| HttpException::bad_request("Invalid request ID"))
            })
            .transpose()?;
        request.extensions_mut().insert(RequestId(id));
        Ok(())
    }
}
