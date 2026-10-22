// harness: run
//! Exercise 4: functions with different signatures in one `Vec`, by wrapping
//! each in an adapter with a common signature.
//!
//! Run with: `cargo run --example ch05_ex4_adapters`

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn negate(flag: bool) -> bool {
    !flag
}

// ANCHOR: solution
/// The common signature: arguments as strings in, text or an error out.
type Command = Box<dyn Fn(&[&str]) -> Result<String, String>>;

fn main() {
    let commands: Vec<(&str, Command)> = vec![
        (
            "add",
            Box::new(|args| {
                let [a, b] = args else {
                    return Err("add takes 2 arguments".into());
                };
                let a: i32 = a.parse().map_err(|_| format!("bad number {a:?}"))?;
                let b: i32 = b.parse().map_err(|_| format!("bad number {b:?}"))?;
                Ok(add(a, b).to_string())
            }),
        ),
        (
            "shout",
            Box::new(|args| match args {
                [s] => Ok(shout(s)),
                _ => Err("shout takes 1 argument".into()),
            }),
        ),
        (
            "negate",
            Box::new(|args| {
                let [flag] = args else {
                    return Err("negate takes 1 argument".into());
                };
                let flag: bool =
                    flag.parse().map_err(|_| format!("bad flag {flag:?}"))?;
                Ok(negate(flag).to_string())
            }),
        ),
    ];
    for (name, args) in [
        ("add", vec!["2", "40"]),
        ("shout", vec!["hi"]),
        ("negate", vec!["x"]),
    ] {
        let command = &commands.iter().find(|(n, _)| *n == name).unwrap().1;
        println!("{name} {args:?} -> {:?}", command(&args));
    }
}
// ANCHOR_END: solution
