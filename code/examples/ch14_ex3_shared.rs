// harness: run
//! Exercise 3: services that are not `Clone`, shared through `Arc`.
//!
//! Run with: `cargo run --example ch14_ex3_shared`

use overload_lab::extractor_framework;
use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// ANCHOR: solution
#[derive(Default)]
pub struct Container {
    services: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl Container {
    /// Any `T` will do: it is stored behind an `Arc`, not cloned.
    fn provide<T: Send + Sync + 'static>(&mut self, service: T) {
        self.services.insert(TypeId::of::<T>(), Arc::new(service));
    }
}

extractor_framework! {
    context   = Container;
    output    = String;
    extractor = FromContainer;
    handler   = Injectable;
}

/// A shared handle to the service of type `T`.
pub struct Shared<T>(pub Arc<T>);

impl<T: Send + Sync + 'static> FromContainer for Shared<T> {
    fn extract(c: &mut Container) -> Result<Self, String> {
        c.services
            .get(&TypeId::of::<T>())
            // `Arc<dyn Any + Send + Sync>` can be downcast to `Arc<T>`.
            .and_then(|service| Arc::clone(service).downcast::<T>().ok())
            .map(Shared)
            .ok_or_else(|| format!("no service of type {}", type_name::<T>()))
    }
}
// ANCHOR_END: solution

/// Not `Clone`: a counter behind a mutex.
struct Visits(Mutex<u32>);

fn visit(Shared(visits): Shared<Visits>) -> String {
    let mut n = visits.0.lock().unwrap();
    *n += 1;
    format!("visit #{n}")
}

fn main() {
    let mut c = Container::default();
    println!("{}", visit.call(&mut c));
    c.provide(Visits(Mutex::new(0)));
    println!("{}", visit.call(&mut c));
    println!("{}", visit.call(&mut c));
}
