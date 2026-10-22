// harness: run
//! Domain 1: a command-line dispatcher built with `extractor_framework!`.
//! Positional arguments are consumed left to right, so the order of the
//! extractors in a handler's signature matters.
//!
//! Run with: `cargo run --example ch14_cli`

use overload_lab::extractor_framework;
use std::collections::BTreeMap;
use std::str::FromStr;

// ANCHOR: context
/// The context: a parsed command line and a cursor over its positional
/// arguments.
pub struct CliCtx {
    positional: Vec<String>,
    options: BTreeMap<String, String>,
    cursor: usize,
}

impl CliCtx {
    /// `add 2 40 --verbose --base=16` → ("add", positional [2, 40], options).
    fn parse(line: &str) -> (String, CliCtx) {
        let mut words = line.split_whitespace();
        let command = words.next().unwrap_or("").to_string();
        let mut ctx = CliCtx {
            positional: Vec::new(),
            options: BTreeMap::new(),
            cursor: 0,
        };
        for word in words {
            match word.strip_prefix("--") {
                Some(opt) => {
                    let (k, v) = opt.split_once('=').unwrap_or((opt, "true"));
                    ctx.options.insert(k.to_string(), v.to_string());
                }
                None => ctx.positional.push(word.to_string()),
            }
        }
        (command, ctx)
    }
}

/// The output: success or failure, and a text.
#[derive(Debug, PartialEq)]
pub struct Reply {
    pub ok: bool,
    pub text: String,
}

fn fail(text: impl Into<String>) -> Reply {
    Reply {
        ok: false,
        text: text.into(),
    }
}

impl From<String> for Reply {
    fn from(text: String) -> Reply {
        Reply { ok: true, text }
    }
}

impl From<&'static str> for Reply {
    fn from(text: &'static str) -> Reply {
        Reply {
            ok: true,
            text: text.to_string(),
        }
    }
}

impl From<i64> for Reply {
    fn from(n: i64) -> Reply {
        Reply {
            ok: true,
            text: n.to_string(),
        }
    }
}

/// `None` is a failure.
impl<T: Into<Reply>> From<Option<T>> for Reply {
    fn from(value: Option<T>) -> Reply {
        value.map(Into::into).unwrap_or_else(|| fail("no result"))
    }
}
// ANCHOR_END: context

// ANCHOR: framework
extractor_framework! {
    context   = CliCtx;
    output    = Reply;
    extractor = FromCli;
    handler   = CliHandler;
}
// ANCHOR_END: framework

// ANCHOR: extractors
/// The next positional argument, parsed.
pub struct Arg<T>(pub T);

impl<T: FromStr> FromCli for Arg<T> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, Reply> {
        let n = ctx.cursor + 1;
        let raw = ctx
            .positional
            .get(ctx.cursor)
            .ok_or_else(|| fail(format!("missing argument #{n}")))?;
        ctx.cursor += 1;
        raw.parse()
            .map(Arg)
            .map_err(|_| fail(format!("argument #{n}: cannot parse {raw:?}")))
    }
}

/// All the positional arguments not consumed yet.
pub struct Rest(pub Vec<String>);

impl FromCli for Rest {
    fn extract(ctx: &mut CliCtx) -> Result<Self, Reply> {
        let rest = ctx.positional[ctx.cursor..].to_vec();
        ctx.cursor = ctx.positional.len();
        Ok(Rest(rest))
    }
}

/// An option `--name=value`, named by a type: `Opt<Base>` reads `--base`.
pub trait OptKey {
    const NAME: &'static str;
    type Value: FromStr;
    const DEFAULT: Self::Value;
}

pub struct Opt<K: OptKey>(pub K::Value);

impl<K: OptKey> FromCli for Opt<K> {
    fn extract(ctx: &mut CliCtx) -> Result<Self, Reply> {
        match ctx.options.get(K::NAME) {
            None => Ok(Opt(K::DEFAULT)),
            Some(raw) => raw
                .parse()
                .map(Opt)
                .map_err(|_| fail(format!("--{}: cannot parse {raw:?}", K::NAME))),
        }
    }
}

pub struct Base;

impl OptKey for Base {
    const NAME: &'static str = "base";
    type Value = u32;
    const DEFAULT: u32 = 10;
}

pub struct Verbose;

impl OptKey for Verbose {
    const NAME: &'static str = "verbose";
    type Value = bool;
    const DEFAULT: bool = false;
}
// ANCHOR_END: extractors

// ANCHOR: dispatcher
/// Commands by name, with their types erased.
#[derive(Default)]
pub struct Cli {
    commands: BTreeMap<String, Box<dyn Fn(&mut CliCtx) -> Reply>>,
}

impl Cli {
    fn command<T, H: CliHandler<T>>(mut self, name: &str, handler: H) -> Self {
        self.commands.insert(name.to_string(), handler.into_boxed());
        self
    }

    fn run(&self, line: &str) -> Reply {
        let (command, mut ctx) = CliCtx::parse(line);
        match self.commands.get(&command) {
            Some(handler) => handler(&mut ctx),
            None => fail(format!("unknown command {command:?}")),
        }
    }
}
// ANCHOR_END: dispatcher

// ANCHOR: handlers
fn add(Arg(a): Arg<i64>, Arg(b): Arg<i64>) -> i64 {
    a + b
}

fn show(Arg(n): Arg<u32>, Opt(base): Opt<Base>) -> Option<String> {
    let digits = "0123456789abcdef";
    if !(2..=16).contains(&base) {
        return None;
    }
    let (mut n, mut out) = (n, Vec::new());
    loop {
        out.push(digits.as_bytes()[(n % base) as usize] as char);
        n /= base;
        if n == 0 {
            return Some(out.iter().rev().collect());
        }
    }
}

fn main() {
    let cli = Cli::default()
        .command("add", add)
        .command("show", show)
        .command("echo", |Opt(v): Opt<Verbose>, Rest(words): Rest| {
            let text = words.join(" ");
            if v {
                format!("[{} words] {text}", words.len())
            } else {
                text
            }
        })
        .command("ping", || "pong");
    // ANCHOR_END: handlers

    // ANCHOR: run
    for line in [
        "add 2 40",
        "add 2",
        "add 2 x",
        "show 255 --base=16",
        "show 5 --base=2",
        "show 5 --base=99",
        "echo a b c",
        "echo --verbose a b c",
        "ping",
        "pong",
    ] {
        let reply = cli.run(line);
        let status = if reply.ok { "ok " } else { "ERR" };
        println!("{line:<22} {status} {}", reply.text);
    }
    // ANCHOR_END: run
}
