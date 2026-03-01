use std::future::Future;
use std::pin::Pin;

use crate::request::Request;
use crate::response::{IntoResponse, Response};
use crate::Result;

/// Trait for endpoint handlers. Uses boxed futures for object safety.
pub trait Endpoint<State: Send + Sync + 'static>: Send + Sync + 'static {
    fn call<'a>(
        &'a self,
        req: Request<State>,
    ) -> Pin<Box<dyn Future<Output = Result<Response>> + Send + 'a>>;
}

/// Blanket impl for async functions: `Fn(Request<State>) -> Future<Output = Result<impl IntoResponse>>`.
impl<State, F, Fut, Res> Endpoint<State> for F
where
    State: Send + Sync + 'static,
    F: Fn(Request<State>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Res>> + Send + 'static,
    Res: IntoResponse,
{
    fn call<'a>(
        &'a self,
        req: Request<State>,
    ) -> Pin<Box<dyn Future<Output = Result<Response>> + Send + 'a>> {
        let fut = (self)(req);
        Box::pin(async move {
            let res = fut.await?;
            res.into_response()
        })
    }
}
