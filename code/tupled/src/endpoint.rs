use core::fmt;
use core::marker::PhantomData;

use crate::{Context, Handler};

// ANCHOR: endpoint
/// Something that answers a context: a handler whose signature is forgotten.
///
/// Handlers of different signatures have different types. Behind a
/// `dyn Endpoint<C>`, they all have one. [`bind`] makes an endpoint from a
/// handler.
///
/// Implement this trait for your own types to write a handler by hand, or to
/// wrap another one:
///
/// ```
/// use tupled::{Context, Endpoint, bind};
///
/// struct Counter(u32);
/// impl Context for Counter {
///     type Output = u32;
/// }
///
/// /// Counts the calls of `E`.
/// struct Counted<E>(E);
/// impl<E: Endpoint<Counter>> Endpoint<Counter> for Counted<E> {
///     fn call(&self, ctx: &mut Counter) -> u32 {
///         ctx.0 += 1;
///         self.0.call(ctx)
///     }
/// }
///
/// let mut counter = Counter(0);
/// assert_eq!(Counted(bind(|| 7_u32)).call(&mut counter), 7);
/// assert_eq!(counter.0, 1);
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an endpoint for `{C}`",
    note = "use `tupled::bind` to make an endpoint from a function"
)]
pub trait Endpoint<C: Context> {
    /// Answer the context.
    fn call(&self, ctx: &mut C) -> C::Output;
}
// ANCHOR_END: endpoint

// ANCHOR: bind
/// A handler together with its context type and its argument types. See [`bind`].
pub struct Bound<C, H, Args> {
    handler: H,
    // `fn(..)`: a `Bound` owns neither a context nor arguments, so they do not
    // decide whether it is `Send` or `Sync`.
    signature: PhantomData<fn(&mut C, Args)>,
}

/// Make an [`Endpoint`] from a function.
///
/// It is a `const fn` and does not allocate, so a table of handlers can be a
/// `static`:
///
/// ```
/// use tupled::{Context, Endpoint, FromContext, bind};
///
/// struct Input(u8);
/// impl Context for Input {
///     type Output = u8;
/// }
/// impl FromContext<Input> for u8 {
///     fn from_context(input: &mut Input) -> Result<Self, u8> {
///         Ok(input.0)
///     }
/// }
///
/// fn zero() -> u8 {
///     0
/// }
/// fn double(n: u8) -> u8 {
///     n * 2
/// }
///
/// static TABLE: [&(dyn Endpoint<Input> + Sync); 2] = [&bind(zero), &bind(double)];
///
/// assert_eq!(TABLE[1].call(&mut Input(21)), 42);
/// ```
#[inline]
pub const fn bind<C, H, Args>(handler: H) -> Bound<C, H, Args>
where
    C: Context,
    H: Handler<C, Args>,
{
    Bound {
        handler,
        signature: PhantomData,
    }
}

impl<C, H, Args> Endpoint<C> for Bound<C, H, Args>
where
    C: Context,
    H: Handler<C, Args>,
{
    #[inline]
    fn call(&self, ctx: &mut C) -> C::Output {
        self.handler.handle(ctx)
    }
}
// ANCHOR_END: bind

// Written by hand: a derive would ask for `C: Clone` and `Args: Clone` too.
impl<C, H: Clone, Args> Clone for Bound<C, H, Args> {
    fn clone(&self) -> Self {
        Bound {
            handler: self.handler.clone(),
            signature: PhantomData,
        }
    }
}

impl<C, H: Copy, Args> Copy for Bound<C, H, Args> {}

impl<C, H, Args> fmt::Debug for Bound<C, H, Args> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bound")
            .field("handler", &format_args!("{}", core::any::type_name::<H>()))
            .finish()
    }
}

// ANCHOR: forward
macro_rules! forward {
    ($($(#[$attr:meta])* $Pointer:ty),* $(,)?) => {$(
        $(#[$attr])*
        impl<C: Context, E: Endpoint<C> + ?Sized> Endpoint<C> for $Pointer {
            #[inline]
            fn call(&self, ctx: &mut C) -> C::Output {
                (**self).call(ctx)
            }
        }
    )*};
}

forward! {
    &E,
    #[cfg(feature = "alloc")]
    alloc::boxed::Box<E>,
    #[cfg(feature = "alloc")]
    alloc::rc::Rc<E>,
    // `Arc` counts with an atomic compare-and-swap, which some targets lack.
    #[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
    alloc::sync::Arc<E>,
}
// ANCHOR_END: forward

// ANCHOR: boxed
/// An owned endpoint that can be shared between threads. See [`boxed`].
#[cfg(feature = "alloc")]
pub type BoxEndpoint<C> = alloc::boxed::Box<dyn Endpoint<C> + Send + Sync>;

/// Make an owned [`Endpoint`] from a function, for a map or a `Vec`.
///
/// ```
/// use std::collections::BTreeMap;
/// use tupled::{BoxEndpoint, Context, boxed};
///
/// struct Unit;
/// impl Context for Unit {
///     type Output = String;
/// }
///
/// let name = String::from("tupled");
/// let mut routes: BTreeMap<&str, BoxEndpoint<Unit>> = BTreeMap::new();
/// routes.insert("ping", boxed(|| "pong"));
/// routes.insert("name", boxed(move || name.clone()));
///
/// use tupled::Endpoint;
/// assert_eq!(routes["name"].call(&mut Unit), "tupled");
/// ```
///
/// For a handler that is not `Send + Sync`, write `Box::new(bind(handler))` and
/// store it as a `Box<dyn Endpoint<C>>`.
#[cfg(feature = "alloc")]
pub fn boxed<C, H, Args>(handler: H) -> BoxEndpoint<C>
where
    C: Context + 'static,
    H: Handler<C, Args> + Send + Sync + 'static,
    Args: 'static,
{
    alloc::boxed::Box::new(bind(handler))
}
// ANCHOR_END: boxed
