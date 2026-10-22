// harness: run
//! Overloading on the result: the same call, `parse` or `collect`, runs
//! different code depending on the type it is expected to produce.
//!
//! Run with: `cargo run --example ch03_parse_and_collect`

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;
use std::num::ParseIntError;

fn main() {
    // ANCHOR: parse
    let a: i32 = "42".parse().unwrap();
    let b: f64 = "42".parse().unwrap();
    let c: u8 = "42".parse().unwrap();
    let d: IpAddr = "10.0.0.42".parse().unwrap();
    let e: Result<u8, _> = "420".parse::<u8>();
    println!("{a} {b:?} {c} {d} {e:?}");
    // ANCHOR_END: parse

    // ANCHOR: collect
    let words = "the quick brown fox jumps over the lazy dog";
    let as_vec: Vec<&str> = words.split(' ').collect();
    let as_set: BTreeSet<&str> = words.split(' ').collect();
    let initials: String = words.split(' ').map(|w| &w[..1]).collect();
    let lengths: BTreeMap<&str, usize> =
        words.split(' ').map(|w| (w, w.len())).collect();
    println!("{} words, {} distinct", as_vec.len(), as_set.len());
    println!("initials: {initials}");
    println!("lengths: {lengths:?}");
    // ANCHOR_END: collect

    // ANCHOR: collect_result
    let good: Result<Vec<i32>, ParseIntError> =
        "1 2 3".split(' ').map(str::parse).collect();
    let bad: Result<Vec<i32>, ParseIntError> =
        "1 x 3".split(' ').map(str::parse).collect();
    println!("{good:?}");
    println!("{bad:?}");
    // ANCHOR_END: collect_result

    // ANCHOR: default
    let n: u32 = Default::default();
    let s: String = Default::default();
    let v: Vec<char> = Default::default();
    let t: (bool, Option<u8>) = Default::default();
    println!("{n:?} {s:?} {v:?} {t:?}");
    // ANCHOR_END: default
}
