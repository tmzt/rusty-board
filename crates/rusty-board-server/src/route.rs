use http::Method;

use crate::endpoint::Endpoint;
use crate::router::Router;

/// A route builder returned by `Server::at()`.
///
/// Allows registering handlers for different HTTP methods on a path.
pub struct Route<'a, State: Send + Sync + 'static> {
    path: String,
    router: &'a mut Router<State>,
}

impl<'a, State: Send + Sync + 'static> Route<'a, State> {
    pub(crate) fn new(path: String, router: &'a mut Router<State>) -> Self {
        Self { path, router }
    }

    /// Register a handler for GET requests.
    pub fn get(&mut self, ep: impl Endpoint<State>) -> &mut Self {
        self.method(Method::GET, ep)
    }

    /// Register a handler for POST requests.
    pub fn post(&mut self, ep: impl Endpoint<State>) -> &mut Self {
        self.method(Method::POST, ep)
    }

    /// Register a handler for PUT requests.
    pub fn put(&mut self, ep: impl Endpoint<State>) -> &mut Self {
        self.method(Method::PUT, ep)
    }

    /// Register a handler for DELETE requests.
    pub fn delete(&mut self, ep: impl Endpoint<State>) -> &mut Self {
        self.method(Method::DELETE, ep)
    }

    /// Register a handler for PATCH requests.
    pub fn patch(&mut self, ep: impl Endpoint<State>) -> &mut Self {
        self.method(Method::PATCH, ep)
    }

    /// Register a handler for a specific HTTP method.
    pub fn method(&mut self, method: Method, ep: impl Endpoint<State>) -> &mut Self {
        self.router.add(&self.path, method, ep);
        self
    }
}
