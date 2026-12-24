// harness: run
//! The pattern cut in two: a trait that spreads a tuple over a function's
//! parameters, and a trait that extracts a tuple from a context.
//!
//! Run with: `cargo run --example ch22_two_halves`

struct Words(Vec<&'static str>);

// ANCHOR: function
/// Half one knows functions, and nothing about contexts.
trait Function<Args> {
    type Output;
    fn call_with(&self, args: Args) -> Self::Output;
}

impl<F: Fn(A) -> R, A, R> Function<(A,)> for F {
    type Output = R;
    fn call_with(&self, (a,): (A,)) -> R {
        self(a)
    }
}

impl<F: Fn(A, B) -> R, A, B, R> Function<(A, B)> for F {
    type Output = R;
    fn call_with(&self, (a, b): (A, B)) -> R {
        self(a, b)
    }
}
// ANCHOR_END: function

// ANCHOR: from_words
/// Half two knows contexts, and nothing about functions.
trait FromWords: Sized {
    fn from_words(words: &mut Words) -> Option<Self>;
}

impl FromWords for &'static str {
    fn from_words(words: &mut Words) -> Option<Self> {
        (!words.0.is_empty()).then(|| words.0.remove(0))
    }
}

impl FromWords for u32 {
    fn from_words(words: &mut Words) -> Option<Self> {
        <&str>::from_words(words)?.parse().ok()
    }
}

impl<A: FromWords> FromWords for (A,) {
    fn from_words(words: &mut Words) -> Option<Self> {
        Some((A::from_words(words)?,))
    }
}

impl<A: FromWords, B: FromWords> FromWords for (A, B) {
    fn from_words(words: &mut Words) -> Option<Self> {
        Some((A::from_words(words)?, B::from_words(words)?))
    }
}
// ANCHOR_END: from_words

// ANCHOR: run
/// The two halves meet in the tuple `Args`. There is one version of this
/// function, for every number of arguments.
fn run<F, Args>(f: F, words: &[&'static str]) -> Option<F::Output>
where
    F: Function<Args>,
    Args: FromWords,
{
    let args = Args::from_words(&mut Words(words.to_vec()))?;
    Some(f.call_with(args))
}

fn main() {
    println!("{:?}", run(|n: u32| n + 1, &["41"]));
    println!(
        "{:?}",
        run(|s: &'static str, n: u32| s.repeat(n as usize), &["ab", "3"])
    );
    println!(
        "{:?}",
        run(|a: (&'static str, u32), b: u32| (a, b), &["x", "1", "2"])
    );
    println!("{:?}", run(|a: u32, b: u32| a + b, &["1"]));
}
// ANCHOR_END: run
