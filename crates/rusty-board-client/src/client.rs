use http::{Method, Uri};
use smol::net::TcpStream;

use crate::body::BoxBodyClient;
use crate::error::{Error, Result};
use crate::request::RequestBuilder;
use crate::response::Response;

/// An HTTP client. Currently stateless (one TCP connection per request).
pub struct Client;

impl Client {
    /// Create a new client.
    pub fn new() -> Self {
        Client
    }

    /// Start building a GET request.
    pub fn get(&self, url: &str) -> Result<RequestBuilder> {
        self.request(Method::GET, url)
    }

    /// Start building a POST request.
    pub fn post(&self, url: &str) -> Result<RequestBuilder> {
        self.request(Method::POST, url)
    }

    /// Start building a PUT request.
    pub fn put(&self, url: &str) -> Result<RequestBuilder> {
        self.request(Method::PUT, url)
    }

    /// Start building a DELETE request.
    pub fn delete(&self, url: &str) -> Result<RequestBuilder> {
        self.request(Method::DELETE, url)
    }

    /// Start building a request with the given method and URL.
    pub fn request(&self, method: Method, url: &str) -> Result<RequestBuilder> {
        let uri: Uri = url.parse().map_err(Error::from)?;
        Ok(RequestBuilder::new(method, uri))
    }

    /// Internal: send a fully-built request over a new TCP connection.
    pub(crate) async fn send_request(
        req: http::Request<BoxBodyClient>,
    ) -> Result<Response> {
        let uri = req.uri().clone();
        let host = uri.host().ok_or_else(|| Error::custom("missing host in URI"))?;
        let port = uri.port_u16().unwrap_or(80);
        let addr = format!("{}:{}", host, port);

        let stream = TcpStream::connect(&addr).await?;
        let io = smol_hyper::rt::FuturesIo::new(stream);

        let (mut sender, conn) = hyper::client::conn::http1::handshake(io).await?;

        // Spawn the connection driver
        smol::spawn(async move {
            if let Err(e) = conn.await {
                log::error!("Client connection error: {}", e);
            }
        })
        .detach();

        let resp = sender.send_request(req).await?;
        Ok(Response::new(resp))
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}
