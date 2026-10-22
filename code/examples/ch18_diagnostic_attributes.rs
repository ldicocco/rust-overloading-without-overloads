// harness: run
//! A tiny handler framework with both diagnostic attributes. The attributes
//! change only error messages; programs that compile behave the same.
//!
//! Run with: `cargo run --example ch18_diagnostic_attributes`

pub struct Ctx {
    method: &'static str,
}

pub trait Extract: Sized {
    fn extract(ctx: &Ctx) -> Self;
}

pub struct Method(&'static str);

impl Extract for Method {
    fn extract(ctx: &Ctx) -> Self {
        Method(ctx.method)
    }
}

// ANCHOR: attributes
/// Not recommended in error messages: "`Option<T>` implements `Extract`" is
/// true but rarely the help a reader needs.
#[diagnostic::do_not_recommend]
impl<T: Extract> Extract for Option<T> {
    fn extract(ctx: &Ctx) -> Self {
        Some(T::extract(ctx))
    }
}

/// A custom message when a function is not a handler.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a handler",
    label = "this function has an argument that is not an extractor",
    note = "handler arguments must implement `Extract`; at most 3 are supported"
)]
pub trait Handler<T> {
    fn call(self, ctx: &Ctx) -> String;
}
// ANCHOR_END: attributes

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A: Extract),*> Handler<($($A,)*)> for F
        where
            F: FnOnce($($A),*) -> String,
        {
            fn call(self, ctx: &Ctx) -> String {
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

fn run<T, H: Handler<T>>(handler: H) -> String {
    handler.call(&Ctx { method: "GET" })
}

fn main() {
    println!("{}", run(|| "no arguments".to_string()));
    println!("{}", run(|Method(m): Method| format!("method {m}")));
    println!(
        "{}",
        run(|m: Option<Method>, Method(n): Method| format!("{} {n}", m.is_some()))
    );
}
