// harness: run
//! Exercise 3: one macro invocation generates the impls for every arity from
//! zero to eight, by moving one name at a time into the list of done names.
//!
//! Run with: `cargo run --example ch07_ex3_all_prefixes`

pub struct Message {
    pub text: String,
}

pub trait FromMessage {
    fn from_message(msg: &Message) -> Self;
}

pub struct Text(pub String);

impl FromMessage for Text {
    fn from_message(msg: &Message) -> Self {
        Text(msg.text.clone())
    }
}

pub trait Handler<T> {
    fn call(&self, msg: &Message) -> String;
}

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A),*> Handler<($($A,)*)> for F
        where
            F: Fn($($A),*) -> String,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &Message) -> String {
                $(let $A = $A::from_message(msg);)*
                self($($A),*)
            }
        }
    };
}

// ANCHOR: solution
/// `impl_all!([] A1 A2 A3)` expands to `impl_handler!()`, `impl_handler!(A1)`,
/// `impl_handler!(A1, A2)` and `impl_handler!(A1, A2, A3)`.
macro_rules! impl_all {
    ([$($done:ident)*]) => {
        impl_handler!($($done),*);
    };
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        impl_handler!($($done),*);
        impl_all!([$($done)* $next] $($rest)*);
    };
}

impl_all!([] A1 A2 A3 A4 A5 A6 A7 A8);
// ANCHOR_END: solution

fn dispatch<T, H: Handler<T>>(handler: H, msg: &Message) -> String {
    handler.call(msg)
}

#[allow(clippy::too_many_arguments)]
fn eight(
    Text(a): Text,
    _: Text,
    _: Text,
    _: Text,
    _: Text,
    _: Text,
    _: Text,
    Text(h): Text,
) -> String {
    format!("{a} ... {h}")
}

fn main() {
    let msg = Message {
        text: "hi".to_string(),
    };
    println!("{}", dispatch(|| "none".to_string(), &msg));
    println!("{}", dispatch(eight, &msg));
}
