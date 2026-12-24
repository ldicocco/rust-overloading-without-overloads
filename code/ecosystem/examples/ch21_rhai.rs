// harness: run
//! rhai 1.27.0 accepts any function of up to 20 arguments and calls it from a
//! script. One name may have several functions: the overload is chosen while the
//! script runs.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_rhai`

use rhai::{Engine, EvalAltResult};

fn main() {
    // ANCHOR: register
    let mut engine = Engine::new();
    engine
        .register_fn("area", |side: f64| side * side)
        .register_fn("area", |w: f64, h: f64| w * h)
        .register_fn("area", |name: &str| format!("the area of {name}"))
        .register_fn("grow", |text: &mut String, times: i64| {
            *text = text.repeat(usize::try_from(times).unwrap_or(0));
        })
        .register_fn("checked", |n: i64| -> Result<i64, Box<EvalAltResult>> {
            if n < 0 { Err("negative".into()) } else { Ok(n) }
        });
    // ANCHOR_END: register

    // ANCHOR: run
    for script in [
        "area(3.0)",
        "area(2.0, 5.0)",
        r#"area("a circle")"#,
        "checked(7)",
        "checked(-7)",
        "area(3)",
        "let x = if checked(1) == 1 { 3.0 } else { `three` }; area(x)",
    ] {
        match engine.eval::<rhai::Dynamic>(script) {
            Ok(value) => println!("{script}\n    = {value}"),
            Err(error) => println!("{script}\n    ! {error}"),
        }
    }
    // ANCHOR_END: run
}
