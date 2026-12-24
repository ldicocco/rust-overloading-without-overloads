// harness: run
//! The five parameters of rhai's `RhaiNativeFunc` trait, inferred and printed.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_rhai_tags`

use mini_bevy::short_type_name;
use rhai::{EvalAltResult, NativeCallContext, RhaiNativeFunc};

// ANCHOR: tag
/// Everything the compiler infers when `f` is registered.
fn tag_of<A, const N: usize, const X: bool, R, const F: bool, Func>(_: &Func) -> String
where
    A: 'static,
    R: 'static,
    Func: RhaiNativeFunc<A, N, X, R, F>,
{
    let (args, result) = (short_type_name::<A>(), short_type_name::<R>());
    format!("A = {args}, N = {N}, X = {X}, R = {result}, F = {F}")
}
// ANCHOR_END: tag

// ANCHOR: functions
fn add(a: i64, b: i64) -> i64 {
    a + b
}
fn push(list: &mut Vec<i64>, item: i64) {
    list.push(item);
}
fn half(n: i64) -> Result<i64, Box<EvalAltResult>> {
    if n % 2 == 0 {
        Ok(n / 2)
    } else {
        Err("odd".into())
    }
}
fn whoami(context: NativeCallContext, n: i64) -> String {
    format!("{} {n}", context.fn_name())
}
// ANCHOR_END: functions

fn main() {
    // ANCHOR: calls
    println!("add:    {}", tag_of(&add));
    println!("push:   {}", tag_of(&push));
    println!("half:   {}", tag_of(&half));
    println!("whoami: {}", tag_of(&whoami));
    // ANCHOR_END: calls
}
