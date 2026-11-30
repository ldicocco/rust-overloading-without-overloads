// harness: run
//! Optional extractors: `Option<E>` for any extractor `E`. An extractor that
//! fails may already have consumed part of the context, so the optional
//! version must put it back.
//!
//! Run with: `cargo run --example ch14_optional_args`

use overload_lab::extractor_framework;
use std::str::FromStr;

pub struct CliCtx {
    positional: Vec<String>,
    cursor: usize,
}

extractor_framework! {
    context   = CliCtx;
    output    = String;
    extractor = FromCli;
    handler   = CliHandler;
}

/// The next positional argument, parsed. It moves the cursor *before* it
/// parses, so a failed parse leaves the cursor moved.
pub struct Arg<T>(pub T);

impl<T: FromStr> FromCli for Arg<T> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, String> {
        let n = ctx.cursor + 1;
        let raw = ctx
            .positional
            .get(ctx.cursor)
            .ok_or_else(|| format!("missing argument #{n}"))?;
        ctx.cursor += 1;
        raw.parse()
            .map(Arg)
            .map_err(|_| format!("argument #{n}: cannot parse {raw:?}"))
    }
}

// ANCHOR: naive
/// Optional, first attempt: a failure becomes `None`.
pub struct Naive<E>(pub Option<E>);

impl<E: FromCli> FromCli for Naive<E> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, String> {
        Ok(Naive(E::extract(ctx).ok()))
    }
}
// ANCHOR_END: naive

// ANCHOR: optional
/// Optional, done right: a failure becomes `None` *and* the context is put
/// back as it was, so that the next extractor sees what this one did not use.
impl<E: FromCli> FromCli for Option<E> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, String> {
        let saved = ctx.cursor;
        match E::extract(ctx) {
            Ok(value) => Ok(Some(value)),
            Err(_) => {
                ctx.cursor = saved;
                Ok(None)
            }
        }
    }
}
// ANCHOR_END: optional

// ANCHOR: handlers
/// `repeat [COUNT] WORD`: the count is optional.
fn repeat_naive(Naive(count): Naive<Arg<usize>>, Arg(word): Arg<String>) -> String {
    vec![word; count.map_or(1, |Arg(n)| n)].join(" ")
}

fn repeat(count: Option<Arg<usize>>, Arg(word): Arg<String>) -> String {
    vec![word; count.map_or(1, |Arg(n)| n)].join(" ")
}

fn main() {
    for line in ["3 hey", "hey"] {
        let args = || CliCtx {
            positional: line.split_whitespace().map(String::from).collect(),
            cursor: 0,
        };
        println!("{line:<6} naive: {}", repeat_naive.call(&mut args()));
        println!("{line:<6} fixed: {}", repeat.call(&mut args()));
    }
}
// ANCHOR_END: handlers
