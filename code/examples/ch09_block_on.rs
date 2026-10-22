// harness: run
//! What `block_on` does: poll a future until it is ready.
//!
//! Run with: `cargo run --example ch09_block_on`

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ANCHOR: not_yet
/// A future that is not ready the first `remaining` times it is polled, like
/// a read from a socket on which no data has arrived yet.
struct NotYet {
    remaining: u32,
}

impl Future for NotYet {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            return Poll::Ready(());
        }
        self.remaining -= 1;
        // A real source would store the waker and call it when data arrives.
        // This one asks to be polled again right away.
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
// ANCHOR_END: not_yet

// ANCHOR: block_on
/// Run a future to completion, counting how many times it was polled.
fn block_on<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return (output, polls);
        }
    }
}
// ANCHOR_END: block_on

// ANCHOR: handler
async fn handler() -> &'static str {
    println!("  (the handler's body starts)");
    NotYet { remaining: 2 }.await;
    "done"
}
// ANCHOR_END: handler

fn main() {
    // ANCHOR: main
    let (output, polls) = block_on(async { 40 + 2 });
    println!("async block: {output} after {polls} poll(s)");

    let (output, polls) = block_on(handler());
    println!("handler:     {output} after {polls} poll(s)");

    let lazy = handler();
    println!("created the future, nothing ran yet");
    let (output, polls) = block_on(lazy);
    println!("handler:     {output} after {polls} poll(s)");
    // ANCHOR_END: main
}
