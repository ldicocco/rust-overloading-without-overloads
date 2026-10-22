// harness: compile-fail "may be added to the standard library in the future"
//! Calling a trait method named `call` on a function item collides with the
//! unstable method `call` of the `Fn` traits. The lint is a warning; it is
//! made an error here so that the harness can show it.
#![deny(unstable_name_collisions)]

pub struct Message {
    pub text: String,
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

impl<F: Fn() -> String> Handler<()> for F {
    fn call(&self, _msg: &Message) -> String {
        self()
    }
}

fn ping() -> String {
    "pong".to_string()
}

// ANCHOR: calls
pub fn caller(msg: &Message) -> String {
    let fine = Handler::call(&ping, msg);
    let warned = ping.call(msg);
    fine + &warned
}
// ANCHOR_END: calls
