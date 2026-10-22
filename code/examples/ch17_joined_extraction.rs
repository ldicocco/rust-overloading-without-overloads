// harness: run
//! Sequential extraction (axum: one `.await` after the other) and joined
//! extraction (Actix Web: every unfinished extraction is polled each time).
//!
//! Run with: `cargo run --example ch17_joined_extraction`

use mini_axum::block_on;
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

type Log = Rc<RefCell<Vec<String>>>;

// ANCHOR: slow
/// An extraction that needs `polls` more polls before it is ready, like one
/// that waits for a database or for the body to arrive.
struct Slow {
    name: &'static str,
    polls: u32,
    log: Log,
}

impl Future for Slow {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.polls == 0 {
            self.log.borrow_mut().push(format!("{} ready", self.name));
            return Poll::Ready(self.name);
        }
        self.polls -= 1;
        self.log.borrow_mut().push(format!("{} pending", self.name));
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
// ANCHOR_END: slow

// ANCHOR: join
/// Two extractions joined: each poll polls every extraction that is not done
/// yet, and the pair is ready when both are. Actix Web's `tuple_from_req!`
/// generates futures of this shape for tuples of extractors.
struct Join2<A: Future, B: Future> {
    a: A,
    b: B,
    a_out: Option<A::Output>,
    b_out: Option<B::Output>,
}

impl<A, B> Future for Join2<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self;
        if this.a_out.is_none() {
            if let Poll::Ready(out) = Pin::new(&mut this.a).poll(cx) {
                this.a_out = Some(out);
            }
        }
        if this.b_out.is_none() {
            if let Poll::Ready(out) = Pin::new(&mut this.b).poll(cx) {
                this.b_out = Some(out);
            }
        }
        match (this.a_out.take(), this.b_out.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            (a, b) => {
                (this.a_out, this.b_out) = (a, b);
                Poll::Pending
            }
        }
    }
}
// ANCHOR_END: join

fn extractions(log: &Log) -> (Slow, Slow) {
    let user = Slow {
        name: "user",
        polls: 2,
        log: log.clone(),
    };
    let body = Slow {
        name: "body",
        polls: 0,
        log: log.clone(),
    };
    (user, body)
}

fn main() {
    // ANCHOR: main
    let log: Log = Rc::default();

    // axum: extract the first argument, then the second.
    let (user, body) = extractions(&log);
    let result = block_on(async { (user.await, body.await) });
    println!("sequential {result:?}: {}", log.borrow().join(", "));

    log.borrow_mut().clear();

    // Actix Web: start both, poll whatever is not done yet.
    let (user, body) = extractions(&log);
    let result = block_on(Join2 {
        a: user,
        b: body,
        a_out: None,
        b_out: None,
    });
    println!("joined     {result:?}: {}", log.borrow().join(", "));
    // ANCHOR_END: main
}
