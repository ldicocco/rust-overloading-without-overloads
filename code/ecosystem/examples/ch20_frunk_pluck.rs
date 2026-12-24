// harness: run
//! Finding an element of a heterogeneous list by its type (frunk 0.5.0), and the
//! tag the compiler infers for the search.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_frunk_pluck`

use frunk::hlist::{Plucker, Sculptor};
use frunk::{HList, hlist};

struct Config {
    name: &'static str,
}
struct Pool {
    size: u32,
}
struct Clock {
    now: u64,
}

// ANCHOR: helpers
/// The index `I` of the `Plucker` impl chain that finds a `T` in `L`.
fn index_of<T, I, L: Plucker<T, I>>(_: &L) -> String {
    short(std::any::type_name::<I>())
}

/// The indices `Is` of the `Sculptor` impl chain that finds all of `Ts` in `L`.
fn indices_of<Ts, Is, L: Sculptor<Ts, Is>>(_: &L) -> String {
    short(std::any::type_name::<Is>())
}
// ANCHOR_END: helpers

/// `a::b::C<d::E>` as `C<E>`.
fn short(name: &str) -> String {
    let mut out = String::new();
    for piece in name.split_inclusive(['<', '>', ',', ' ']) {
        out.push_str(piece.rsplit("::").next().unwrap_or(piece));
    }
    out
}

fn main() {
    // ANCHOR: pluck
    let deps = hlist![Config { name: "demo" }, Pool { size: 4 }, Clock { now: 99 }];

    println!("Config is at {}", index_of::<Config, _, _>(&deps));
    println!("Pool   is at {}", index_of::<Pool, _, _>(&deps));
    println!("Clock  is at {}", index_of::<Clock, _, _>(&deps));

    let (pool, rest): (Pool, _) = deps.pluck();
    println!("pool of {}, {} left", pool.size, rest.len());
    // ANCHOR_END: pluck

    // ANCHOR: sculpt
    println!(
        "indices: {}",
        indices_of::<HList![Clock, Config], _, _>(&rest)
    );
    let (wanted, _): (HList![Clock, Config], _) = rest.sculpt();
    let (clock, config) = wanted.into_tuple2();
    println!("{} at {}", config.name, clock.now);
    // ANCHOR_END: sculpt
}
