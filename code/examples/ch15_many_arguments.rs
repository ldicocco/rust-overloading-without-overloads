// harness: run
//! The largest curried handler that compiles with the default recursion limit
//! (128) and rustc 1.101.0: 124 arguments.
//!
//! Run with: `cargo run --example ch15_many_arguments`

use std::marker::PhantomData;

pub struct Ctx {
    args: Vec<i64>,
    next: usize,
}

pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Self;
}

pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Int {
        let value = ctx.args[ctx.next];
        ctx.next += 1;
        Int(value)
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);

pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> i64;
}

impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> i64 {
        self.into()
    }
}

impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
    fn run(self, ctx: &mut Ctx) -> i64 {
        let a = A::from_ctx(ctx);
        self(a).run(ctx)
    }
}

fn exec<M, H: Curried<M>>(handler: H, args: &[i64]) -> i64 {
    handler.run(&mut Ctx {
        args: args.to_vec(),
        next: 0,
    })
}

// ANCHOR: macro
/// `curried_sum!(a b c)` writes
/// `move |Int(a)| move |Int(b)| move |Int(c)| 0 + a + b + c`:
/// closures nest by juxtaposition, so a flat repetition is enough.
macro_rules! curried_sum {
    ($($arg:ident)*) => { $(move |Int($arg)|)* 0 $(+ $arg)* };
}
// ANCHOR_END: macro

fn main() {
    // ANCHOR: main
    let handler = curried_sum!(
        a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20
        a21 a22 a23 a24 a25 a26 a27 a28 a29 a30 a31 a32 a33 a34 a35 a36 a37 a38
        a39 a40 a41 a42 a43 a44 a45 a46 a47 a48 a49 a50 a51 a52 a53 a54 a55 a56
        a57 a58 a59 a60 a61 a62 a63 a64 a65 a66 a67 a68 a69 a70 a71 a72 a73 a74
        a75 a76 a77 a78 a79 a80 a81 a82 a83 a84 a85 a86 a87 a88 a89 a90 a91 a92
        a93 a94 a95 a96 a97 a98 a99 a100 a101 a102 a103 a104 a105 a106 a107
        a108 a109 a110 a111 a112 a113 a114 a115 a116 a117 a118 a119 a120 a121
        a122 a123 a124
    );
    let args: Vec<i64> = (1..=124).collect();
    println!("sum of 1..=124 = {}", exec(handler, &args));
    // ANCHOR_END: main
}
