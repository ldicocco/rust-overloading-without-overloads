// harness: run
//! Domain 4: a small dependency-injection container. A function asks for the
//! services it needs in its signature; the container supplies them.
//!
//! Run with: `cargo run --example ch14_di_container`

use overload_lab::extractor_framework;
use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

// ANCHOR: container
/// The context: services by type.
#[derive(Default)]
pub struct Container {
    services: HashMap<TypeId, Box<dyn Any>>,
}

impl Container {
    fn provide<T: Clone + 'static>(&mut self, service: T) -> &mut Self {
        self.services.insert(TypeId::of::<T>(), Box::new(service));
        self
    }

    /// Run any function whose arguments the container can supply.
    fn call<T, H: Injectable<T>>(&mut self, f: H) -> Result<String, String> {
        f.call(self)
    }
}

extractor_framework! {
    context   = Container;
    output    = Result<String, String>;
    extractor = FromContainer;
    handler   = Injectable;
}

/// A clone of the service of type `T` (share big services through `Arc`).
pub struct Inject<T>(pub T);

impl<T: Clone + 'static> FromContainer for Inject<T> {
    fn extract(c: &mut Container) -> Result<Self, Result<String, String>> {
        c.services
            .get(&TypeId::of::<T>())
            .and_then(|service| service.downcast_ref::<T>())
            .cloned()
            .map(Inject)
            .ok_or_else(|| Err(format!("no service of type {}", type_name::<T>())))
    }
}
// ANCHOR_END: container

// ANCHOR: services
#[derive(Clone)]
struct Config {
    greeting: &'static str,
}

/// A service shared by reference counting.
struct Templates {
    footer: String,
}

#[derive(Clone)]
struct Clock(u32);

fn greet(
    Inject(cfg): Inject<Config>,
    Inject(t): Inject<Arc<Templates>>,
) -> Result<String, String> {
    Ok(format!("{}! {}", cfg.greeting, t.footer))
}

fn uptime(Inject(clock): Inject<Clock>) -> Result<String, String> {
    Ok(format!("up for {}s", clock.0))
}

fn main() {
    let mut c = Container::default();
    c.provide(Config { greeting: "Hello" })
        .provide(Arc::new(Templates {
            footer: "-- the team".to_string(),
        }));

    println!("{:?}", c.call(greet));
    println!("{:?}", c.call(uptime));
    c.provide(Clock(42));
    println!("{:?}", c.call(uptime));
    println!(
        "{:?}",
        c.call(
            |Inject(Clock(t)): Inject<Clock>, Inject(cfg): Inject<Config>| {
                Ok::<_, String>(format!("{} at {t}s", cfg.greeting))
            }
        )
    );
}
// ANCHOR_END: services
