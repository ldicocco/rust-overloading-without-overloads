//! Handlers and endpoints, with the parts that need no feature.

use tupled::{Context, Endpoint, FromContext, Function, Handler, bind};

/// Hands out its numbers one by one.
struct Numbers {
    left: Vec<u32>,
    taken: u32,
}

impl Numbers {
    fn new(numbers: impl IntoIterator<Item = u32>) -> Self {
        Numbers {
            left: numbers.into_iter().collect(),
            taken: 0,
        }
    }
}

impl Context for Numbers {
    type Output = String;
}

#[derive(Debug, PartialEq)]
struct N(u32);

impl FromContext<Numbers> for N {
    fn from_context(ctx: &mut Numbers) -> Result<Self, String> {
        if ctx.left.is_empty() {
            return Err(format!("no number after {}", ctx.taken));
        }
        ctx.taken += 1;
        Ok(N(ctx.left.remove(0)))
    }
}

fn run<Args>(handler: impl Handler<Numbers, Args>, numbers: &[u32]) -> String {
    handler.handle(&mut Numbers::new(numbers.iter().copied()))
}

#[test]
fn no_arguments() {
    assert_eq!(run(|| "zero", &[]), "zero");
}

#[test]
fn arguments_are_extracted_from_left_to_right() {
    assert_eq!(run(|N(a): N, N(b): N| format!("{a} {b}"), &[1, 2]), "1 2");
}

#[test]
fn the_first_failure_is_the_output() {
    let mut ctx = Numbers::new([1]);
    let output = (|_: N, _: N, _: N| "called").handle(&mut ctx);
    assert_eq!(output, "no number after 1");
}

#[test]
fn a_handler_can_take_the_failure() {
    let first = |first: Result<N, String>| match first {
        Ok(N(n)) => n.to_string(),
        Err(why) => format!("handled: {why}"),
    };
    assert_eq!(run(first, &[7]), "7");
    assert_eq!(run(first, &[]), "handled: no number after 0");
}

// ANCHOR: sixteen
#[test]
#[rustfmt::skip]
fn sixteen_arguments_and_more_in_groups() {
    fn sixteen(
        N(a): N, _: N, _: N, _: N, _: N, _: N, _: N, _: N,
        _: N, _: N, _: N, _: N, _: N, _: N, _: N, N(p): N,
    ) -> String {
        format!("{a}..{p}")
    }
    fn eighteen(_: (N, N, N, N, N, N, N, N, N), last: (N, N, N, N, N, N, N, N, N)) -> String {
        last.8.0.to_string()
    }
    let numbers: Vec<u32> = (1..=18).collect();
    assert_eq!(run(sixteen, &numbers), "1..16");
    assert_eq!(run(eighteen, &numbers), "18");
}
// ANCHOR_END: sixteen

#[test]
fn functions_with_a_tuple() {
    fn apply<F: Function<Args>, Args>(f: F, args: Args) -> F::Output {
        f.call_with(args)
    }
    assert_eq!(apply(|| 1, ()), 1);
    assert_eq!(apply(u32::pow, (2, 10)), 1024);
}

// ANCHOR: static_table
#[test]
fn a_static_table_of_different_signatures() {
    fn none() -> &'static str {
        "none"
    }
    fn one(N(n): N) -> String {
        n.to_string()
    }
    static TABLE: &[&(dyn Endpoint<Numbers> + Sync)] = &[&bind(none), &bind(one)];

    let outputs: Vec<_> = TABLE
        .iter()
        .map(|e| e.call(&mut Numbers::new([5])))
        .collect();
    assert_eq!(outputs, ["none", "5"]);
}
// ANCHOR_END: static_table

// ANCHOR: auto_traits
#[test]
fn a_bound_handler_is_as_shareable_as_the_handler() {
    fn shareable<T: Send + Sync + Copy>(_: &T) {}

    // `*const u8` is neither `Send` nor `Sync`. As an argument type, it does not
    // matter: a `Bound` holds no arguments.
    struct Raw(#[expect(dead_code)] *const u8);
    impl FromContext<Numbers> for Raw {
        fn from_context(_: &mut Numbers) -> Result<Self, String> {
            Ok(Raw(core::ptr::null()))
        }
    }
    let bound = bind::<Numbers, _, _>(|_: Raw| "raw");
    shareable(&bound);
    assert_eq!(bound.call(&mut Numbers::new([])), "raw");
}
// ANCHOR_END: auto_traits

// ANCHOR: borrowing
/// A context that borrows, and an extractor that borrows from the same place.
struct Line<'a>(&'a str);
impl Context for Line<'_> {
    type Output = usize;
}
struct Word<'a>(&'a str);
impl<'a> FromContext<Line<'a>> for Word<'a> {
    fn from_context(line: &mut Line<'a>) -> Result<Self, usize> {
        let (word, rest) = line.0.split_once(' ').unwrap_or((line.0, ""));
        line.0 = rest;
        Ok(Word(word))
    }
}

#[test]
fn a_context_may_borrow() {
    fn second(_: Word<'_>, Word(word): Word<'_>) -> usize {
        word.len()
    }
    let text = String::from("one three");
    assert_eq!(bind(second).call(&mut Line(&text)), 5);
}
// ANCHOR_END: borrowing
