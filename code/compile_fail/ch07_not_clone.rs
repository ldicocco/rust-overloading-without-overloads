// harness: compile-fail E0277
//! A closure is `Clone` only if everything it captures is; this one captures a
//! value of a type that is not.
pub struct Message {
    pub text: String,
}

pub enum Reply {
    Say(String),
    Error(String),
}

impl From<String> for Reply {
    fn from(text: String) -> Reply {
        Reply::Say(text)
    }
}

pub trait FromMessage: Sized {
    fn from_message(msg: &mut Message) -> Result<Self, Reply>;
}

pub struct Text(pub String);

impl FromMessage for Text {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        Ok(Text(msg.text.clone()))
    }
}

pub trait Handler<T>: Clone + 'static {
    fn call(self, msg: &mut Message) -> Reply;
}

macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, R, $($A),*> Handler<($($A,)*)> for F
        where
            F: FnOnce($($A),*) -> R + Clone + 'static,
            R: Into<Reply>,
            $($A: FromMessage,)*
        {
            fn call(self, msg: &mut Message) -> Reply {
                $(
                    let $A = match $A::from_message(msg) {
                        Ok(value) => value,
                        Err(reply) => return reply,
                    };
                )*
                self($($A),*).into()
            }
        }
    };
}

impl_handler!();
impl_handler!(A1);
impl_handler!(A1, A2);
impl_handler!(A1, A2, A3);

pub fn dispatch<T, H: Handler<T>>(handler: H, msg: &mut Message) -> Reply {
    handler.call(msg)
}

// ANCHOR: bad
pub struct Greeting(String);

impl Greeting {
    fn greet(&self, name: &str) -> String {
        format!("{} {name}", self.0)
    }
}

pub fn caller(msg: &mut Message) -> Reply {
    let greeting = Greeting(String::from("hello"));
    dispatch(move |Text(t): Text| greeting.greet(&t), msg)
}
// ANCHOR_END: bad
