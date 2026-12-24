// harness: run
//! Chapter 21, Exercise 1: the tags of three more functions.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_ex1_rhai_tag`

use mini_bevy::short_type_name;
use rhai::{EvalAltResult, NativeCallContext, RhaiNativeFunc};

fn tag_of<A, const N: usize, const X: bool, R, const F: bool, Func>(_: &Func) -> String
where
    A: 'static,
    R: 'static,
    Func: RhaiNativeFunc<A, N, X, R, F>,
{
    let (args, result) = (short_type_name::<A>(), short_type_name::<R>());
    format!("A = {args}, N = {N}, X = {X}, R = {result}, F = {F}")
}

// ANCHOR: solution
fn now() -> i64 {
    0
}
fn shout(text: &mut String) {
    text.push('!');
}
fn load(
    _: NativeCallContext,
    name: String,
    line: i64,
) -> Result<String, Box<EvalAltResult>> {
    Ok(format!("{name}:{line}"))
}
// ANCHOR_END: solution

fn main() {
    println!("now:   {}", tag_of(&now));
    println!("shout: {}", tag_of(&shout));
    println!("load:  {}", tag_of(&load));
}
