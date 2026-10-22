//! A minimal executor, so that the examples need no async runtime.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// ANCHOR: block_on
/// Run a future to completion on the current thread.
///
/// Nothing in this crate ever waits for I/O, so the futures are ready the first
/// time they are polled. A future that is not ready is polled again after
/// yielding the thread; a real executor would sleep until the waker is called.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        std::thread::yield_now();
    }
}
// ANCHOR_END: block_on
