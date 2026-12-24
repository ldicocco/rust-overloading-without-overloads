// harness: run
//! Chapter 20, Exercise 4: two numbers with different meanings get two types.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_ex4_newtypes`

use frunk::hlist;

// ANCHOR: solution
struct Port(u32);
struct TimeoutMs(u32);

fn main() {
    let settings = hlist![Port(8080), "example.org", TimeoutMs(500)];
    let (TimeoutMs(timeout), rest) = settings.pluck();
    let (Port(port), _) = rest.pluck();
    println!("port {port}, timeout {timeout} ms");
}
// ANCHOR_END: solution
