use std::collections::HashMap;
use std::sync::Arc;

use hyper::body::Incoming;
use hyper::service::service_fn;
use http::StatusCode;
use smol::net::TcpListener;

use crate::body::full_body;
use crate::middleware::{Middleware, Next};
use crate::request::Request;
use crate::response::Response;
use crate::route::Route;
use crate::router::Router;
use crate::{Error, Result};

/// The main server type, parameterized by shared state.
pub struct Server<State: Send + Sync + 'static> {
    state: Arc<State>,
    router: Router<State>,
    middleware: Vec<Arc<dyn Middleware<State>>>,
}

impl Server<()> {
    /// Create a new server with no shared state.
    pub fn new() -> Self {
        Self::with_state(())
    }
}

impl Default for Server<()> {
    fn default() -> Self {
        Self::new()
    }
}

impl<State: Send + Sync + 'static> Server<State> {
    /// Create a new server with the given shared state.
    pub fn with_state(state: State) -> Self {
        Self {
            state: Arc::new(state),
            router: Router::new(),
            middleware: Vec::new(),
        }
    }

    /// Define routes at the given path. Returns a `Route` builder.
    pub fn at(&mut self, path: &str) -> Route<'_, State> {
        Route::new(path.to_string(), &mut self.router)
    }

    /// Add a middleware to the stack.
    pub fn with(&mut self, middleware: impl Middleware<State>) -> &mut Self {
        self.middleware.push(Arc::new(middleware));
        self
    }

    /// Start listening on the given address. This is async and runs
    /// the accept loop until the process is terminated.
    pub async fn listen(self, addr: &str) -> Result<()> {
        let listener = TcpListener::bind(addr).await?;
        log::info!("Server listening on http://{}", addr);

        let inner = Arc::new(ServerInner {
            state: self.state,
            router: self.router,
            middleware: self.middleware,
        });

        loop {
            let (stream, peer_addr) = listener.accept().await?;
            let inner = inner.clone();

            smol::spawn(async move {
                log::debug!("Accepted connection from {}", peer_addr);

                let service = service_fn(move |req: http::Request<Incoming>| {
                    let inner = inner.clone();
                    async move { inner.handle_request(req).await }
                });

                let conn = hyper::server::conn::http1::Builder::new()
                    .serve_connection(smol_hyper::rt::FuturesIo::new(stream), service);

                if let Err(e) = conn.await {
                    log::error!("Connection error: {}", e);
                }
            })
            .detach();
        }
    }
}

/// Inner shared state for connection handling.
struct ServerInner<State: Send + Sync + 'static> {
    state: Arc<State>,
    router: Router<State>,
    middleware: Vec<Arc<dyn Middleware<State>>>,
}

impl<State: Send + Sync + 'static> ServerInner<State> {
    async fn handle_request(
        &self,
        req: http::Request<Incoming>,
    ) -> std::result::Result<http::Response<crate::body::BoxBodyServer>, std::convert::Infallible>
    {
        let resp = self.dispatch(req).await.unwrap_or_else(|e| {
            log::error!("Handler error: {}", e);
            let status = match &e {
                Error::NotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            let body = full_body(e.to_string());
            http::Response::builder()
                .status(status)
                .body(body)
                .unwrap()
        });
        Ok(resp)
    }

    async fn dispatch(&self, req: http::Request<Incoming>) -> Result<Response> {
        let method = req.method().clone();
        let path = req.uri().path().to_string();

        let route_match = self
            .router
            .lookup(&path, &method)
            .ok_or_else(|| Error::NotFound(format!("{} {}", method, path)))?;

        let (parts, body) = req.into_parts();
        let params: HashMap<String, String> = route_match.params;
        let request = Request::new(parts, body, self.state.clone(), params);

        let next = Next {
            endpoint: route_match.endpoint,
            middleware: &self.middleware,
        };

        next.run(request).await
    }
}
