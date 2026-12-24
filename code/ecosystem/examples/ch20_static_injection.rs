// harness: run
//! Dependency injection checked by the compiler: the container is a frunk HList,
//! the handler's arguments are a tuple, and `Sculptor` finds each argument.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_static_injection`

use fortuples::fortuples;
use frunk::hlist::Sculptor;
use frunk::{Generic, hlist};

#[derive(Clone)]
struct Config {
    name: &'static str,
}
#[derive(Clone)]
struct Pool {
    size: u32,
}
#[derive(Clone)]
struct Clock {
    now: u64,
}

// ANCHOR: call
/// Call a function with its arguments as one tuple.
trait CallWith<Args> {
    type Output;
    fn call_with(&self, args: Args) -> Self::Output;
}

fortuples! {
    #[tuples::min_size(1)]
    #[tuples::max_size(8)]
    impl<F, Out> CallWith<#Tuple> for F
    where
        F: Fn(#(#Member),*) -> Out,
    {
        type Output = Out;
        fn call_with(&self, args: #Tuple) -> Out {
            self(#(#args),*)
        }
    }
}
// ANCHOR_END: call

// ANCHOR: inject
/// Call `f` with arguments taken, by type, from the list `deps`.
fn inject<F, Args, Deps, Indices>(f: F, deps: Deps) -> F::Output
where
    F: CallWith<Args>, // Args: read off the signature of f
    Args: Generic,     // Args::Repr: the same types, as an HList
    Deps: Sculptor<Args::Repr, Indices>, // every one of them is in deps
{
    let (wanted, _unused) = deps.sculpt();
    f.call_with(frunk::from_generic(wanted))
}
// ANCHOR_END: inject

// ANCHOR: handlers
fn banner(config: Config) -> String {
    format!("== {} ==", config.name)
}
fn report(clock: Clock, config: Config, pool: Pool) -> String {
    format!(
        "{}: {} connections at {}",
        config.name, pool.size, clock.now
    )
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: calls
    let deps = hlist![Config { name: "demo" }, Pool { size: 4 }, Clock { now: 99 }];
    println!("{}", inject(banner, deps.clone()));
    println!("{}", inject(report, deps));
    // ANCHOR_END: calls
}
