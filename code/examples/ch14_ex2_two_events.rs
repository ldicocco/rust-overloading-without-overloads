// harness: run
//! Exercise 2: a subscriber that asks for two events never runs, because a
//! delivery carries one event. An enum of events expresses "either".
//!
//! Run with: `cargo run --example ch14_ex2_two_events`

use overload_lab::extractor_framework;
use std::any::Any;

pub struct Delivery {
    event: Box<dyn Any>,
}

extractor_framework! {
    context   = Delivery;
    output    = Option<String>;
    extractor = FromDelivery;
    handler   = Subscriber;
}

pub struct On<E>(pub E);

impl<E: Clone + 'static> FromDelivery for On<E> {
    fn extract(d: &mut Delivery) -> Result<Self, Option<String>> {
        d.event.downcast_ref::<E>().cloned().map(On).ok_or(None)
    }
}

#[derive(Clone)]
struct Joined(&'static str);

#[derive(Clone)]
struct Left(&'static str);

// ANCHOR: solution
/// Both at once: never.
fn both(On(Joined(a)): On<Joined>, On(Left(b)): On<Left>) -> Option<String> {
    Some(format!("{a} joined and {b} left"))
}

/// Either: one event type that is an enum.
#[derive(Clone)]
enum Presence {
    Joined(&'static str),
    Left(&'static str),
}

fn either(On(p): On<Presence>) -> Option<String> {
    Some(match p {
        Presence::Joined(who) => format!("{who} joined"),
        Presence::Left(who) => format!("{who} left"),
    })
}

fn main() {
    let deliver = |event: Box<dyn Any>| Delivery { event };
    println!("{:?}", both.call(&mut deliver(Box::new(Joined("Ada")))));
    println!("{:?}", both.call(&mut deliver(Box::new(Left("Bob")))));
    println!(
        "{:?}",
        either.call(&mut deliver(Box::new(Presence::Joined("Ada"))))
    );
    println!(
        "{:?}",
        either.call(&mut deliver(Box::new(Presence::Left("Bob"))))
    );
}
// ANCHOR_END: solution
