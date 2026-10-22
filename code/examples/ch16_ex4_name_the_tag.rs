// harness: run
//! Exercise 16.4: when two proofs exist, you can still choose one by naming the
//! tag yourself.
//!
//! Run with: `cargo run --example ch16_ex4_name_the_tag`

pub struct Short;
pub struct Long;

pub trait Describe<Format> {
    fn describe(&self) -> String;
}

impl Describe<Short> for i32 {
    fn describe(&self) -> String {
        format!("{self}")
    }
}

impl Describe<Long> for i32 {
    fn describe(&self) -> String {
        format!("the integer {self}")
    }
}

fn print<Format, T: Describe<Format>>(value: T) -> String {
    value.describe()
}

pub enum ViaParts {}
pub enum ViaBody {}
pub trait FromParts {}
pub trait FromBody<M> {}
impl<T: FromParts> FromBody<ViaParts> for T {}
pub trait Handler<T> {}
impl<F: Fn(A), M, A: FromBody<M>> Handler<(M, A)> for F {}

fn route<T, H: Handler<T>>(_: H) -> &'static str {
    std::any::type_name::<T>()
}

pub struct Token;
impl FromParts for Token {}
impl FromBody<ViaBody> for Token {}

fn main() {
    // ANCHOR: solution
    println!("{}", print::<Short, _>(5));
    println!("{}", print::<Long, _>(5));
    println!(
        "{}",
        route::<(ViaBody, Token), _>(|_: Token| {})
            .replace("ch16_ex4_name_the_tag::", "")
    );
    // ANCHOR_END: solution
}
