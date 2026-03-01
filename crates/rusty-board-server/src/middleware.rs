use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::request::Request;
use crate::response::Response;
use crate::endpoint::Endpoint;
use crate::Result;

/// Middleware trait. Uses boxed futures for object safety.
pub trait Middleware<State: Send + Sync + 'static>: Send + Sync + 'static {
    fn handle<'a>(
        &'a self,
        req: Request<State>,
        next: Next<'a, State>,
    ) -> Pin<Box<dyn Future<Output = Result<Response>> + Send + 'a>>;
}

/// Represents the remaining middleware chain and final endpoint.
pub struct Next<'a, State: Send + Sync + 'static> {
    pub(crate) endpoint: &'a dyn Endpoint<State>,
    pub(crate) middleware: &'a [Arc<dyn Middleware<State>>],
}

impl<'a, State: Send + Sync + 'static> Next<'a, State> {
    /// Call the next middleware or the endpoint if no middleware remains.
    pub fn run(self, req: Request<State>) -> Pin<Box<dyn Future<Output = Result<Response>> + Send + 'a>> {
        if let Some((first, rest)) = self.middleware.split_first() {
            let next = Next {
                endpoint: self.endpoint,
                middleware: rest,
            };
            first.handle(req, next)
        } else {
            self.endpoint.call(req)
        }
    }
}
