use std::collections::HashMap;
use std::sync::Arc;

use bytes::Bytes;
use http::uri::Uri;
use http::{HeaderMap, Method};
use http_body_util::BodyExt;
use hyper::body::Incoming;
use serde::de::DeserializeOwned;

use crate::Error;

/// A request wrapper that carries shared state and route parameters.
pub struct Request<State> {
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Option<Incoming>,
    state: Arc<State>,
    params: HashMap<String, String>,
}

impl<State: Send + Sync + 'static> Request<State> {
    pub(crate) fn new(
        parts: http::request::Parts,
        body: Incoming,
        state: Arc<State>,
        params: HashMap<String, String>,
    ) -> Self {
        Self {
            method: parts.method,
            uri: parts.uri,
            headers: parts.headers,
            body: Some(body),
            state,
            params,
        }
    }

    /// Returns the HTTP method.
    pub fn method(&self) -> &Method {
        &self.method
    }

    /// Returns the request URI.
    pub fn uri(&self) -> &Uri {
        &self.uri
    }

    /// Returns the request headers.
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// Returns a reference to the shared application state.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Returns a route parameter by name.
    pub fn param(&self, name: &str) -> crate::Result<&str> {
        self.params
            .get(name)
            .map(|s| s.as_str())
            .ok_or_else(|| Error::MissingParam(name.to_string()))
    }

    /// Consume the body and return it as bytes.
    pub async fn body_bytes(&mut self) -> crate::Result<Bytes> {
        let body = self.body.take().ok_or_else(|| {
            Error::custom("body already consumed")
        })?;
        let collected = body.collect().await?;
        Ok(collected.to_bytes())
    }

    /// Consume the body and return it as a string.
    pub async fn body_string(&mut self) -> crate::Result<String> {
        let bytes = self.body_bytes().await?;
        String::from_utf8(bytes.to_vec())
            .map_err(|e| Error::custom(format!("invalid utf-8: {e}")))
    }

    /// Consume the body and deserialize it as JSON.
    pub async fn body_json<T: DeserializeOwned>(&mut self) -> crate::Result<T> {
        let bytes = self.body_bytes().await?;
        serde_json::from_slice(&bytes).map_err(Error::from)
    }
}
