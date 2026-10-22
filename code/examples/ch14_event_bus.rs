// harness: run
//! Domain 3: an event bus. Every handler sees every event; the extractor
//! `On<E>` succeeds only when the event is an `E`, so a handler's signature
//! says which events it wants.
//!
//! Run with: `cargo run --example ch14_event_bus`

use overload_lab::extractor_framework;
use std::any::Any;

// ANCHOR: context
/// The context: the event being delivered, and its sequence number.
pub struct Delivery {
    event: Box<dyn Any>,
    seq: u64,
}

/// The output: whether the handler ran.
#[derive(Debug, PartialEq)]
pub enum Handled {
    Yes(String),
    NotForMe,
}

impl From<String> for Handled {
    fn from(s: String) -> Handled {
        Handled::Yes(s)
    }
}

extractor_framework! {
    context   = Delivery;
    output    = Handled;
    extractor = FromDelivery;
    handler   = Subscriber;
}
// ANCHOR_END: context

// ANCHOR: extractors
/// The event, if it is an `E`. Any other event: the handler does not run.
pub struct On<E>(pub E);

impl<E: Clone + 'static> FromDelivery for On<E> {
    fn extract(d: &mut Delivery) -> Result<Self, Handled> {
        d.event
            .downcast_ref::<E>()
            .cloned()
            .map(On)
            .ok_or(Handled::NotForMe)
    }
}

pub struct Seq(pub u64);

impl FromDelivery for Seq {
    fn extract(d: &mut Delivery) -> Result<Self, Handled> {
        Ok(Seq(d.seq))
    }
}
// ANCHOR_END: extractors

// ANCHOR: bus
#[derive(Default)]
pub struct Bus {
    subscribers: Vec<(String, Box<dyn Fn(&mut Delivery) -> Handled>)>,
    seq: u64,
}

impl Bus {
    fn subscribe<T, H: Subscriber<T>>(&mut self, name: &str, handler: H) {
        self.subscribers
            .push((name.to_string(), handler.into_boxed()));
    }

    fn publish<E: 'static>(&mut self, event: E) {
        self.seq += 1;
        let mut delivery = Delivery {
            event: Box::new(event),
            seq: self.seq,
        };
        for (name, handler) in &self.subscribers {
            if let Handled::Yes(text) = handler(&mut delivery) {
                println!("  {name}: {text}");
            }
        }
    }
}
// ANCHOR_END: bus

#[derive(Clone)]
struct UserJoined(String);

#[derive(Clone)]
struct OrderPlaced {
    id: u32,
    total_cents: u64,
}

// ANCHOR: subscribers
fn welcome(On(UserJoined(name)): On<UserJoined>) -> String {
    format!("welcome, {name}!")
}

fn bill(On(order): On<OrderPlaced>, Seq(seq): Seq) -> String {
    format!(
        "order {} for {:.2} (event #{seq})",
        order.id,
        order.total_cents as f64 / 100.0
    )
}

fn main() {
    let mut bus = Bus::default();
    bus.subscribe("welcome", welcome);
    bus.subscribe("billing", bill);
    bus.subscribe("audit", |Seq(seq): Seq| format!("saw event #{seq}"));

    for step in 0..3 {
        println!("event {}:", step + 1);
        match step {
            0 => bus.publish(UserJoined("Ada".into())),
            1 => bus.publish(OrderPlaced {
                id: 7,
                total_cents: 1999,
            }),
            _ => bus.publish("an event nobody but the auditor wants"),
        }
    }
}
// ANCHOR_END: subscribers
