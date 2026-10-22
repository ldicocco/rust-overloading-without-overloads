// harness: run
//! Exercise 1: a required option, named by a type.
//!
//! Run with: `cargo run --example ch14_ex1_required`

use overload_lab::extractor_framework;
use std::collections::BTreeMap;
use std::str::FromStr;

pub struct CliCtx {
    options: BTreeMap<String, String>,
}

extractor_framework! {
    context   = CliCtx;
    output    = String;
    extractor = FromCli;
    handler   = CliHandler;
}

// ANCHOR: solution
pub trait OptName {
    const NAME: &'static str;
    type Value: FromStr;
}

/// `--name=value`, which must be present.
pub struct Need<K: OptName>(pub K::Value);

impl<K: OptName> FromCli for Need<K> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, String> {
        let raw = ctx
            .options
            .get(K::NAME)
            .ok_or_else(|| format!("error: --{} is required", K::NAME))?;
        raw.parse()
            .map(Need)
            .map_err(|_| format!("error: --{}: cannot parse {raw:?}", K::NAME))
    }
}
// ANCHOR_END: solution

pub struct Port;

impl OptName for Port {
    const NAME: &'static str = "port";
    type Value = u16;
}

fn serve(Need(port): Need<Port>) -> String {
    format!("serving on port {port}")
}

fn main() {
    for args in [vec![("port", "8080")], vec![], vec![("port", "http")]] {
        let options = args
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        println!("{}", serve.call(&mut CliCtx { options }));
    }
}
