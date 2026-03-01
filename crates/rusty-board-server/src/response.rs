use bytes::Bytes;
use http::StatusCode;

use crate::body::{BoxBodyServer, empty_body, full_body};
use crate::Error;

/// The response type returned by handlers.
pub type Response = http::Response<BoxBodyServer>;

/// Trait for types that can be converted into a Response.
pub trait IntoResponse {
    fn into_response(self) -> Result<Response, Error>;
}

impl IntoResponse for Response {
    fn into_response(self) -> Result<Response, Error> {
        Ok(self)
    }
}

impl IntoResponse for &str {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/plain; charset=utf-8")
            .body(full_body(Bytes::copy_from_slice(self.as_bytes())))?)
    }
}

impl IntoResponse for String {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/plain; charset=utf-8")
            .body(full_body(Bytes::from(self)))?)
    }
}

impl IntoResponse for Bytes {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "application/octet-stream")
            .body(full_body(self))?)
    }
}

impl IntoResponse for Vec<u8> {
    fn into_response(self) -> Result<Response, Error> {
        Bytes::from(self).into_response()
    }
}

impl IntoResponse for StatusCode {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(self)
            .body(empty_body())?)
    }
}

impl IntoResponse for (StatusCode, &str) {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(self.0)
            .header("content-type", "text/plain; charset=utf-8")
            .body(full_body(Bytes::copy_from_slice(self.1.as_bytes())))?)
    }
}

impl IntoResponse for (StatusCode, String) {
    fn into_response(self) -> Result<Response, Error> {
        Ok(http::Response::builder()
            .status(self.0)
            .header("content-type", "text/plain; charset=utf-8")
            .body(full_body(Bytes::from(self.1)))?)
    }
}

impl IntoResponse for () {
    fn into_response(self) -> Result<Response, Error> {
        StatusCode::OK.into_response()
    }
}
