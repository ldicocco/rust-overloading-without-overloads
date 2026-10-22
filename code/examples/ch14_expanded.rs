// harness: run
//! What `extractor_framework!` writes, by hand, for a tiny context and for the
//! arities 0 and 2 only (the macro writes 0 to 12).
//!
//! Run with: `cargo run --example ch14_expanded`

/// The context.
pub struct Words {
    words: Vec<&'static str>,
    next: usize,
}

// ANCHOR: expansion
pub trait FromWords: Sized {
    fn extract(ctx: &mut Words) -> Result<Self, String>;
}

pub trait WordsHandler<T>: Clone + 'static {
    fn call(self, ctx: &mut Words) -> String;

    fn into_boxed(self) -> Box<dyn Fn(&mut Words) -> String> {
        Box::new(move |ctx| self.clone().call(ctx))
    }
}

/// Arity 0: the tag is `()`.
impl<Func, Ret> WordsHandler<()> for Func
where
    Func: FnOnce() -> Ret + Clone + 'static,
    Ret: Into<String>,
{
    fn call(self, _ctx: &mut Words) -> String {
        self().into()
    }
}

/// Arity 2: the tag is `(A1, A2)`.
#[allow(non_snake_case)]
impl<Func, Ret, A1, A2> WordsHandler<(A1, A2)> for Func
where
    Func: FnOnce(A1, A2) -> Ret + Clone + 'static,
    Ret: Into<String>,
    A1: FromWords,
    A2: FromWords,
{
    fn call(self, ctx: &mut Words) -> String {
        let A1 = match <A1 as FromWords>::extract(ctx) {
            Ok(value) => value,
            Err(out) => return out,
        };
        let A2 = match <A2 as FromWords>::extract(ctx) {
            Ok(value) => value,
            Err(out) => return out,
        };
        self(A1, A2).into()
    }
}
// ANCHOR_END: expansion

/// The next word.
pub struct Next(&'static str);

impl FromWords for Next {
    fn extract(ctx: &mut Words) -> Result<Self, String> {
        let word = ctx.words.get(ctx.next).ok_or("out of words")?;
        ctx.next += 1;
        Ok(Next(word))
    }
}

fn main() {
    let handlers = [
        (|| "no arguments").into_boxed(),
        (|Next(a): Next, Next(b): Next| format!("{b} {a}")).into_boxed(),
    ];
    for handler in &handlers {
        let mut ctx = Words {
            words: vec!["world", "hello"],
            next: 0,
        };
        println!("{}", handler(&mut ctx));
    }
    let mut short = Words {
        words: vec!["alone"],
        next: 0,
    };
    println!("{}", handlers[1](&mut short));
}
