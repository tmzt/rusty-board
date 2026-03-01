pub mod body;
pub mod client;
pub mod error;
pub mod request;
pub mod response;

pub use client::Client;
pub use error::{Error, Result};
pub use request::RequestBuilder;
pub use response::Response;

/// Convenience: send a GET request.
pub async fn get(url: &str) -> Result<Response> {
    Client::new().get(url)?.send().await
}

/// Convenience: send a POST request with an empty body.
pub async fn post(url: &str) -> Result<Response> {
    Client::new().post(url)?.send().await
}

/// Convenience: send a PUT request with an empty body.
pub async fn put(url: &str) -> Result<Response> {
    Client::new().put(url)?.send().await
}

/// Convenience: send a DELETE request.
pub async fn delete(url: &str) -> Result<Response> {
    Client::new().delete(url)?.send().await
}
