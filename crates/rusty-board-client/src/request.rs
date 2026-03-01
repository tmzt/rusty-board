use bytes::Bytes;
use http::{HeaderName, HeaderValue, Method, Uri};
use serde::Serialize;

use crate::body::{empty_body, full_body, BoxBodyClient};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::response::Response;

/// A request builder for constructing and sending HTTP requests.
pub struct RequestBuilder {
    method: Method,
    uri: Uri,
    headers: Vec<(HeaderName, HeaderValue)>,
    body: Option<BoxBodyClient>,
}

impl RequestBuilder {
    pub(crate) fn new(method: Method, uri: Uri) -> Self {
        Self {
            method,
            uri,
            headers: Vec::new(),
            body: None,
        }
    }

    /// Add a header to the request.
    pub fn header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.headers.push((name, value));
        self
    }

    /// Set the body to a string.
    pub fn body_string(mut self, s: impl Into<String>) -> Self {
        self.body = Some(full_body(Bytes::from(s.into())));
        self
    }

    /// Set the body to raw bytes.
    pub fn body_bytes(mut self, b: impl Into<Bytes>) -> Self {
        self.body = Some(full_body(b.into()));
        self
    }

    /// Serialize the given value as JSON and set it as the body.
    pub fn body_json(mut self, value: &impl Serialize) -> Result<Self> {
        let json = serde_json::to_vec(value)?;
        self.body = Some(full_body(Bytes::from(json)));
        self.headers.push((
            http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        ));
        Ok(self)
    }

    /// Send the request and return the response.
    pub async fn send(self) -> Result<Response> {
        let body = self.body.unwrap_or_else(empty_body);
        let mut builder = http::Request::builder()
            .method(self.method)
            .uri(self.uri);

        for (name, value) in self.headers {
            builder = builder.header(name, value);
        }

        let req = builder.body(body).map_err(Error::from)?;
        Client::send_request(req).await
    }
}
