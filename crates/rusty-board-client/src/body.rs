use std::convert::Infallible;

use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{Empty, Full, BodyExt};

/// The body type used for client requests (infallible error).
pub type BoxBodyClient = BoxBody<Bytes, Infallible>;

/// Create a full body from bytes.
pub fn full_body(data: impl Into<Bytes>) -> BoxBodyClient {
    Full::new(data.into()).map_err(|e| match e {}).boxed()
}

/// Create an empty body.
pub fn empty_body() -> BoxBodyClient {
    Empty::new().map_err(|e| match e {}).boxed()
}
