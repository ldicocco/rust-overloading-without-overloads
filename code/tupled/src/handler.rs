use crate::{Function, private};

// ANCHOR: context
/// What handlers are called with: a request, a message, a command line.
///
/// Implement it for your own type. The context carries the data that extractors
/// read, and `Output` is the one type that every call produces.
///
/// ```
/// struct Message {
///     text: String,
/// }
///
/// impl tupled::Context for Message {
///     type Output = String;
/// }
/// ```
pub trait Context {
    /// The result of a call, whether the handler ran or an extraction failed.
    type Output;
}
// ANCHOR_END: context

// ANCHOR: from_context
/// An extractor: a value that can be built from a context.
///
/// Implement it for every type that handlers may take as an argument. The type
/// may also come from another crate, because the context is yours:
///
/// ```
/// use tupled::{Context, FromContext};
///
/// struct Message {
///     text: String,
/// }
/// impl Context for Message {
///     type Output = String;
/// }
///
/// struct Text(String);
/// impl FromContext<Message> for Text {
///     fn from_context(message: &mut Message) -> Result<Self, String> {
///         Ok(Text(message.text.clone()))
///     }
/// }
///
/// impl FromContext<Message> for u32 {
///     fn from_context(message: &mut Message) -> Result<Self, String> {
///         message.text.parse().map_err(|_| "expected a number".to_string())
///     }
/// }
/// ```
///
/// A tuple of up to sixteen extractors is an extractor, and so is
/// `Result<T, C::Output>` for an extractor `T`: with it, a handler sees the
/// failure instead of not being called.
///
/// Arguments are extracted from left to right, and each extractor may change the
/// context for the next one. That includes extractors that fail, after which a
/// handler with a `Result` goes on. A tuple, for example, does not give back what its
/// first elements took from the context when a later one fails.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be extracted from `{C}`",
    label = "an argument of type `{Self}` is not supported here",
    note = "implement `FromContext<{C}>` for `{Self}` to use it as an argument"
)]
pub trait FromContext<C: Context>: Sized {
    /// Build the value.
    ///
    /// # Errors
    ///
    /// An `Err` is the output of the whole call: the handler does not run.
    fn from_context(ctx: &mut C) -> Result<Self, C::Output>;
}
// ANCHOR_END: from_context

// ANCHOR: result
/// Extracts a `T` and hands a failure to the handler, instead of ending the call.
impl<C: Context, T: FromContext<C>> FromContext<C> for Result<T, C::Output> {
    #[inline]
    fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
        Ok(T::from_context(ctx))
    }
}
// ANCHOR_END: result

// ANCHOR: handler
/// A function that can be called with nothing but a context.
///
/// Implemented for every [`Function`] whose arguments implement [`FromContext`]
/// and whose result converts into the context's output. `Args` is the tuple of the
/// argument types, and the compiler infers it from the function:
///
/// ```
/// # use tupled::{Context, FromContext};
/// # struct Message { text: String }
/// # impl Context for Message { type Output = String; }
/// # struct Text(String);
/// # impl FromContext<Message> for Text {
/// #     fn from_context(message: &mut Message) -> Result<Self, String> {
/// #         Ok(Text(message.text.clone()))
/// #     }
/// # }
/// use tupled::Handler;
///
/// fn run<Args>(handler: impl Handler<Message, Args>, text: &str) -> String {
///     handler.handle(&mut Message { text: text.to_string() })
/// }
///
/// assert_eq!(run(|| "pong", "ping"), "pong");
/// assert_eq!(run(|Text(text): Text| text.to_uppercase(), "ping"), "PING");
/// ```
///
/// This trait is sealed. To write a handler by hand, implement
/// [`Endpoint`](crate::Endpoint), which has no `Args`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a handler for `{C}`",
    label = "not a handler for `{C}`"
)]
pub trait Handler<C: Context, Args> {
    /// Extract the arguments from `ctx` and call the function with them.
    fn handle(&self, ctx: &mut C) -> C::Output;

    #[doc(hidden)]
    fn __seal(&self) -> private::Seal;
}

impl<C, Args, F> Handler<C, Args> for F
where
    C: Context,
    F: Function<Args>,
    Args: FromContext<C>,
    F::Output: Into<C::Output>,
{
    #[inline]
    fn handle(&self, ctx: &mut C) -> C::Output {
        match Args::from_context(ctx) {
            Ok(args) => self.call_with(args).into(),
            Err(output) => output,
        }
    }

    fn __seal(&self) -> private::Seal {
        private::Seal
    }
}
// ANCHOR_END: handler
