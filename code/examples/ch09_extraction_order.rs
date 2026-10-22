// harness: run
//! Sequential extraction (axum) and joined extraction (Actix), observed.
//!
//! Run with: `cargo run --example ch09_extraction_order`

use mini_axum::{FromRequestParts, Parts, Request, Router, block_on, get};
use std::convert::Infallible;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Mutex;
use std::task::{Context, Poll};

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log(line: String) {
    LOG.lock().unwrap().push(line);
}

fn print_log() {
    for line in LOG.lock().unwrap().drain(..) {
        println!("  {line}");
    }
}

/// A future that is not ready the first time it is polled.
struct NotYet(bool);

impl Future for NotYet {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// ANCHOR: lookup
/// A lookup that has to wait once, like a query to a database.
async fn lookup(name: &'static str) -> String {
    log(format!("{name}: start"));
    NotYet(false).await;
    log(format!("{name}: done"));
    name.to_lowercase()
}
// ANCHOR_END: lookup

// ANCHOR: extractors
struct User(String);
struct Tenant(String);

impl<S: Send + Sync> FromRequestParts<S> for User {
    type Rejection = Infallible;
    async fn from_request_parts(_: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(User(lookup("User").await))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Tenant {
    type Rejection = Infallible;
    async fn from_request_parts(_: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Tenant(lookup("Tenant").await))
    }
}

async fn whoami(User(user): User, Tenant(tenant): Tenant) -> String {
    log("handler runs".to_string());
    format!("{user}@{tenant}")
}
// ANCHOR_END: extractors

// ANCHOR: join
/// Poll two futures together until both have finished, as Actix's tuple
/// extractor does.
async fn join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut out_a, mut out_b) = (None, None);
    poll_fn(|cx| {
        if out_a.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                out_a = Some(v);
            }
        }
        if out_b.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                out_b = Some(v);
            }
        }
        match (out_a.take(), out_b.take()) {
            (Some(x), Some(y)) => Poll::Ready((x, y)),
            (x, y) => {
                (out_a, out_b) = (x, y);
                Poll::Pending
            }
        }
    })
    .await
}
// ANCHOR_END: join

fn main() {
    // ANCHOR: main
    println!("axum: one extractor after the other");
    let app = Router::new().route("/", get(whoami));
    let response = app.handle(Request::get("/"));
    print_log();
    println!("  -> {response}");

    println!("Actix: all extractors polled together");
    let (user, tenant) = block_on(join(lookup("User"), lookup("Tenant")));
    log("handler runs".to_string());
    print_log();
    println!("  -> {user}@{tenant}");
    // ANCHOR_END: main
}
