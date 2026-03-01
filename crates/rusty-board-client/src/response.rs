use bytes::Bytes;
use http::{HeaderMap, HeaderValue, StatusCode};
use http_body_util::BodyExt;
use hyper::body::Incoming;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};

/// A response received from the server.
pub struct Response {
    inner: http::Response<Incoming>,
}

impl Response {
    pub(crate) fn new(inner: http::Response<Incoming>) -> Self {
        Self { inner }
    }

    /// Returns the status code.
    pub fn status(&self) -> StatusCode {
        self.inner.status()
    }

    /// Returns all headers.
    pub fn headers(&self) -> &HeaderMap {
        self.inner.headers()
    }

    /// Returns a specific header value.
    pub fn header(&self, name: &str) -> Option<&HeaderValue> {
        self.inner.headers().get(name)
    }

    /// Consume the response and return the body as bytes.
    pub async fn body_bytes(self) -> Result<Bytes> {
        let collected = self.inner.into_body().collect().await?;
        Ok(collected.to_bytes())
    }

    /// Consume the response and return the body as a string.
    pub async fn body_string(self) -> Result<String> {
        let bytes = self.body_bytes().await?;
        String::from_utf8(bytes.to_vec())
            .map_err(|e| Error::custom(format!("invalid utf-8: {e}")))
    }

    /// Consume the response and deserialize the body as JSON.
    pub async fn body_json<T: DeserializeOwned>(self) -> Result<T> {
        let bytes = self.body_bytes().await?;
        serde_json::from_slice(&bytes).map_err(Error::from)
    }
}
