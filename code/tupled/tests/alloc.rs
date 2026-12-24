//! What the `alloc` feature adds.
#![cfg(feature = "alloc")]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use tupled::{BoxEndpoint, Context, Endpoint, bind, boxed};

struct Unit;
impl Context for Unit {
    type Output = u32;
}

#[test]
fn boxed_handlers_with_captures() {
    let offset = 10_u32;
    let endpoints: Vec<BoxEndpoint<Unit>> =
        vec![boxed(|| 1_u32), boxed(move || 1 + offset)];
    let outputs: Vec<u32> = endpoints.iter().map(|e| e.call(&mut Unit)).collect();
    assert_eq!(outputs, [1, 11]);
}

#[test]
fn boxed_handlers_cross_threads() {
    let endpoint = boxed::<Unit, _, _>(|| 5_u32);
    let output = std::thread::spawn(move || endpoint.call(&mut Unit)).join();
    assert_eq!(output.unwrap(), 5);
}

#[test]
fn a_handler_that_cannot_be_shared() {
    let calls = Rc::new(Cell::new(0_u32));
    let counter = Rc::clone(&calls);
    let endpoint: Box<dyn Endpoint<Unit>> = Box::new(bind(move || {
        counter.set(counter.get() + 1);
        counter.get()
    }));
    endpoint.call(&mut Unit);
    endpoint.call(&mut Unit);
    assert_eq!(calls.get(), 2);
}

#[test]
fn pointers_are_endpoints() {
    fn call(endpoint: impl Endpoint<Unit>) -> u32 {
        endpoint.call(&mut Unit)
    }
    let shared: Arc<dyn Endpoint<Unit> + Send + Sync> = Arc::new(bind(|| 3_u32));
    assert_eq!(call(&shared), 3);
    assert_eq!(call(Rc::new(bind(|| 4_u32))), 4);
    assert_eq!(call(shared), 3);
}
