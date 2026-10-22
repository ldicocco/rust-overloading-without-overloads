// harness: run
//! Exercise 9.1: two `.await`s on futures that are each pending once.
//!
//! Run with: `cargo run --example ch09_ex1_poll_count`

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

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
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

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

// ANCHOR: solution
async fn handler() -> &'static str {
    NotYet { remaining: 1 }.await;
    NotYet { remaining: 1 }.await;
    "done"
}
// ANCHOR_END: solution

fn main() {
    let (output, polls) = block_on(handler());
    println!("{output} after {polls} polls");
    assert_eq!(polls, 3);
}
