use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{Empty, Full, BodyExt};

use crate::Error;

/// The body type used throughout the server crate.
pub type BoxBodyServer = BoxBody<Bytes, Error>;

/// Create a full body from bytes.
pub fn full_body(data: impl Into<Bytes>) -> BoxBodyServer {
    Full::new(data.into()).map_err(|e| match e {}).boxed()
}

/// Create an empty body.
pub fn empty_body() -> BoxBodyServer {
    Empty::new().map_err(|e| match e {}).boxed()
}
