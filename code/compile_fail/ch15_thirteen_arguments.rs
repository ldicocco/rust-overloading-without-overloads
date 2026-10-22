// harness: compile-fail E0277 extern=overload_lab
//! `extractor_framework!` generates impls for up to twelve arguments. A handler
//! with thirteen matches none of them.
use overload_lab::extractor_framework;

pub struct Numbers {
    values: Vec<i64>,
}

extractor_framework! {
    context   = Numbers;
    output    = i64;
    extractor = FromNumbers;
    handler   = NumbersHandler;
}

pub struct N(i64);

impl FromNumbers for N {
    fn extract(ctx: &mut Numbers) -> Result<Self, i64> {
        ctx.values.pop().map(N).ok_or(-1)
    }
}

fn run<T, H: NumbersHandler<T>>(handler: H, values: Vec<i64>) -> i64 {
    handler.call(&mut Numbers { values })
}

// ANCHOR: thirteen
pub fn caller() -> i64 {
    #[rustfmt::skip]
    let sum13 = |N(a): N, N(b): N, N(c): N, N(d): N, N(e): N, N(f): N, N(g): N,
                 N(h): N, N(i): N, N(j): N, N(k): N, N(l): N, N(m): N| {
        a + b + c + d + e + f + g + h + i + j + k + l + m
    };
    run(sum13, (1..=13).collect())
}
// ANCHOR_END: thirteen
