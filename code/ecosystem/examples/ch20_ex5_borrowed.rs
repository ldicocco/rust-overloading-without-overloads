// harness: run
//! Chapter 20, Exercise 5: handlers that borrow their services. The list of
//! services becomes a list of references before it is searched.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_ex5_borrowed`

use frunk::hlist::{HList, Sculptor};
use frunk::{Generic, ToRef, hlist};

struct Config {
    name: &'static str,
}
struct Pool {
    size: u32,
}

// ANCHOR: solution
trait CallWith<Args> {
    type Out;
    fn call_with(&self, args: Args) -> Self::Out;
}
impl<F: Fn(A) -> Out, A, Out> CallWith<(A,)> for F {
    type Out = Out;
    fn call_with(&self, (a,): (A,)) -> Out {
        self(a)
    }
}
impl<F: Fn(A, B) -> Out, A, B, Out> CallWith<(A, B)> for F {
    type Out = Out;
    fn call_with(&self, (a, b): (A, B)) -> Out {
        self(a, b)
    }
}

fn inject<'a, F, Args, Deps, Indices>(f: F, deps: &'a Deps) -> F::Out
where
    F: CallWith<Args>,
    Args: Generic,
    Deps: ToRef<'a>, // HList![Config, Pool] -> HList![&Config, &Pool]
    Deps::Output: HList + Sculptor<Args::Repr, Indices>,
{
    let (args, _unused) = deps.to_ref().sculpt();
    f.call_with(Args::from(args))
}

fn banner(config: &Config) -> String {
    format!("== {} ==", config.name)
}
fn report(pool: &Pool, config: &Config) -> String {
    format!("{}: {} connections", config.name, pool.size)
}
// ANCHOR_END: solution

fn main() {
    let deps = hlist![Config { name: "demo" }, Pool { size: 4 }];
    println!("{}", inject(banner, &deps));
    println!("{}", inject(report, &deps));
}
