// harness: run
//! Async handlers without support for them: the output is a boxed future.
//!
//! Run with: `cargo run --example ch22_async`

use std::future::{Future, ready};
use std::pin::{Pin, pin};
use std::task::{Context as TaskContext, Poll, Waker};

use tupled::{BoxEndpoint, Context, Endpoint, FromContext, boxed};

struct Request {
    path: &'static str,
}

// ANCHOR: reply
/// The output of every call: a future of the text to send.
struct Reply(Pin<Box<dyn Future<Output = String> + Send>>);

impl Context for Request {
    type Output = Reply;
}

/// Every future whose result is text converts into a `Reply`, and an `async fn`
/// returns such a future.
impl<F> From<F> for Reply
where
    F: Future<Output: Into<String>> + Send + 'static,
{
    fn from(future: F) -> Self {
        Reply(Box::pin(async { future.await.into() }))
    }
}
// ANCHOR_END: reply

// ANCHOR: handlers
struct Path(&'static str);

impl FromContext<Request> for Path {
    fn from_context(request: &mut Request) -> Result<Self, Reply> {
        match request.path {
            "" => Err(ready("no path").into()),
            path => Ok(Path(path)),
        }
    }
}

async fn show(Path(path): Path) -> String {
    let size = async { path.len() }.await;
    format!("{path} has {size} characters")
}

async fn health() -> &'static str {
    "healthy"
}
// ANCHOR_END: handlers

/// Polls a future that never waits for anything.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = TaskContext::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

fn main() {
    // ANCHOR: main
    let endpoints: [BoxEndpoint<Request>; 2] = [boxed(show), boxed(health)];
    for path in ["/users", ""] {
        for endpoint in &endpoints {
            let Reply(future) = endpoint.call(&mut Request { path });
            println!("{path:?}: {}", block_on(future));
        }
    }
    // ANCHOR_END: main
}
