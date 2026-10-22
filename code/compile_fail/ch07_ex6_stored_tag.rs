// harness: compile-fail E0310
//! Erasing a handler together with a value whose type mentions the tag (as
//! axum's `HandlerService` does) requires the tag to be `'static`.
use std::marker::PhantomData;

pub struct Message {
    pub text: String,
}

pub trait Handler<T>: Clone + 'static {
    fn call(self, msg: &mut Message) -> String;
}

pub type BoxedHandler = Box<dyn Fn(&mut Message) -> String>;

// ANCHOR: service
/// A handler that remembers its tag.
pub struct Service<H, T> {
    handler: H,
    _tag: PhantomData<fn() -> T>,
}

impl<T, H: Handler<T>> Service<H, T> {
    pub fn call(&self, msg: &mut Message) -> String {
        self.handler.clone().call(msg)
    }
}

pub fn erase<T, H: Handler<T>>(handler: H) -> BoxedHandler {
    let service = Service {
        handler,
        _tag: PhantomData::<fn() -> T>,
    };
    Box::new(move |msg| service.call(msg))
}
// ANCHOR_END: service
