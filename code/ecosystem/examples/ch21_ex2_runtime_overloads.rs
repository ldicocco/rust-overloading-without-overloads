// harness: run
//! Chapter 21, Exercise 2: overloads chosen at run time from the arguments'
//! `TypeId`s, as in rhai, with the standard library only.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_ex2_runtime_overloads`

// ANCHOR: solution
use std::any::{Any, TypeId};
use std::collections::HashMap;

type Value = Box<dyn Any>;
type Erased = Box<dyn Fn(Vec<Value>) -> Value>;

/// `Args` is the tag; `signature` is what is left of it after registration.
trait NativeFn<Args> {
    fn signature() -> Vec<TypeId>;
    fn erase(self) -> Erased;
}

macro_rules! impl_native_fn {
    ($($A:ident),*) => {
        #[allow(non_snake_case)]
        impl<Func, Out: Any, $($A: Any),*> NativeFn<($($A,)*)> for Func
        where
            Func: Fn($($A),*) -> Out + 'static,
        {
            fn signature() -> Vec<TypeId> {
                vec![$(TypeId::of::<$A>()),*]
            }
            fn erase(self) -> Erased {
                Box::new(move |args| {
                    let mut args = args.into_iter();
                    $(
                        let $A = args.next().and_then(|arg| arg.downcast::<$A>().ok());
                        let $A = *$A.expect("the engine compared the signature");
                    )*
                    Box::new(self($($A),*))
                })
            }
        }
    };
}
impl_native_fn!(A);
impl_native_fn!(A, B);

#[derive(Default)]
struct Engine {
    functions: HashMap<(&'static str, Vec<TypeId>), Erased>,
}

impl Engine {
    fn register<Args, F: NativeFn<Args>>(&mut self, name: &'static str, f: F) {
        self.functions.insert((name, F::signature()), f.erase());
    }
    fn call(&self, name: &'static str, args: Vec<Value>) -> Option<Value> {
        // `(**arg)`: the type of the value, not of the box around it.
        let signature = args.iter().map(|arg| (**arg).type_id()).collect();
        self.functions.get(&(name, signature)).map(|f| f(args))
    }
}
// ANCHOR_END: solution

fn main() {
    let mut engine = Engine::default();
    engine.register("area", |side: f64| side * side);
    engine.register("area", |w: f64, h: f64| w * h);
    engine.register("area", |name: String| {
        format!("the area of {name}").len() as f64
    });

    let calls: [Vec<Value>; 4] = [
        vec![Box::new(3.0)],
        vec![Box::new(2.0), Box::new(5.0)],
        vec![Box::new("a circle".to_string())],
        vec![Box::new(3)],
    ];
    for args in calls {
        let result = engine
            .call("area", args)
            .and_then(|v| v.downcast::<f64>().ok());
        println!("{result:?}");
    }
}
