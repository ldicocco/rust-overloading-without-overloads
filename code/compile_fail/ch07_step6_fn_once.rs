// harness: compile-fail E0525
//! A closure that gives away a captured value can be called only once, so it
//! implements `FnOnce` but not `Fn`, and a framework that requires `Fn`
//! rejects it.
pub struct Message {
    pub text: String,
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

impl<F> Handler<()> for F
where
    F: Fn() -> String,
{
    fn call(&self, _msg: &Message) -> String {
        self()
    }
}

pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
    handler.call(msg)
}

// ANCHOR: motd
pub fn caller(msg: &Message) -> String {
    let motd = String::from("welcome to #general");
    dispatch(move || motd, msg)
}
// ANCHOR_END: motd
