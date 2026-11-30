// harness: run
//! A bound `F: Fn(A, B) -> R` lets inference read the parameter types and the
//! return type off any function: the fact this book is built on.
//!
//! Run with: `cargo run --example ch05_signature_of`

use std::any::type_name;

// ANCHOR: helpers
/// The signature of a one-argument function, as inference sees it.
fn signature_of_1<F, A, R>(_: &F) -> String
where
    F: Fn(A) -> R,
{
    format!("fn({}) -> {}", type_name::<A>(), type_name::<R>())
}

/// The same for two arguments: a second helper, with a second bound.
fn signature_of_2<F, A, B, R>(_: &F) -> String
where
    F: Fn(A, B) -> R,
{
    format!(
        "fn({}, {}) -> {}",
        type_name::<A>(),
        type_name::<B>(),
        type_name::<R>()
    )
}
// ANCHOR_END: helpers

// ANCHOR: functions
fn parse_port(s: &str) -> u16 {
    s.parse().unwrap_or(80)
}

fn area(width: f64, height: f64) -> f64 {
    width * height
}

struct User {
    name: String,
}
// ANCHOR_END: functions

fn main() {
    // ANCHOR: calls
    let greet = |user: &User, excited: bool| {
        format!("hello, {}{}", user.name, if excited { "!" } else { "" })
    };

    println!("parse_port: {}", signature_of_1(&parse_port));
    println!("area:       {}", signature_of_2(&area));
    println!("greet:      {}", signature_of_2(&greet));
    println!("i32::pow:   {}", signature_of_2(&i32::pow));
    // ANCHOR_END: calls

    assert_eq!(f64::from(parse_port("8080")) + area(1.0, 2.0), 8082.0);
    let ada = User {
        name: "Ada".to_string(),
    };
    assert_eq!(greet(&ada, true), "hello, Ada!");
}
