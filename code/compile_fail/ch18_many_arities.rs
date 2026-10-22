// harness: compile-fail E0277
//! With one impl per arity, the compiler stops at the surface: it does not
//! choose a candidate to explain.

pub struct Ctx;

pub trait Extract: Sized {
    fn extract(ctx: &Ctx) -> Self;
}

pub struct Method;

impl Extract for Method {
    fn extract(_: &Ctx) -> Self {
        Method
    }
}

// ANCHOR: handler_trait
pub trait Handler<T> {
    fn call(self, ctx: &Ctx);
}
// ANCHOR_END: handler_trait

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case)]
        impl<F, $($A: Extract),*> Handler<($($A,)*)> for F
        where
            F: FnOnce($($A),*),
        {
            fn call(self, ctx: &Ctx) {
                $( let $A = $A::extract(ctx); )*
                self($($A),*)
            }
        }
    };
}
impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);

pub fn register<T, H: Handler<T>>(_: H) {}

// ANCHOR: caller
fn show(_: Method, _: u32) {}

pub fn caller() {
    register(show);
}
// ANCHOR_END: caller
