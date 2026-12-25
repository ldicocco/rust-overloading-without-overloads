//! Overloaded methods.
#![cfg(feature = "macros")]

use tupled::{call, overloads};

#[derive(Debug, Clone, PartialEq)]
struct Log<T> {
    items: Vec<T>,
}

#[overloads]
impl<T> Log<T>
where
    T: Clone,
{
    /// An empty log.
    fn new() -> Self {
        Log { items: Vec::new() }
    }
    /// A log with one item.
    fn new(first: T) -> Self {
        Log { items: vec![first] }
    }

    fn push(&mut self, item: T) -> &'static str {
        self.items.push(item);
        "one"
    }
    fn push<const N: usize>(&mut self, items: [T; N]) -> usize {
        self.items.extend(items);
        N
    }
    fn push<I>(&mut self, items: I, times: usize)
    where
        I: IntoIterator<Item = T> + Clone,
    {
        for _ in 0..times {
            self.items.extend(items.clone());
        }
    }

    /// Consumes the log.
    fn finish(self) -> Vec<T> {
        self.items
    }
    #[inline]
    #[must_use]
    fn finish(self, limit: usize) -> Vec<T> {
        self.items.into_iter().take(limit).collect()
    }

    // Not overloaded: left as it is, qualifiers and borrows included.
    const fn items(&self) -> &Vec<T> {
        &self.items
    }
}

#[test]
fn constructors() {
    assert_eq!(Log::<u8>::new(()).items(), &[]);
    assert_eq!(call!(Log::new(1_u8)).items(), &[1]);
}

#[test]
fn clauses_differ_in_generics_and_result() {
    let mut log = Log::<u8>::new(());
    assert_eq!(call!(log.push(1)), "one");
    assert_eq!(call!(log.push([2, 3])), 2);
    call!(log.push(vec![4], 2));
    assert_eq!(log.items(), &[1, 2, 3, 4, 4]);
    assert_eq!(call!(log.finish(2)), [1, 2]);
}

struct Holder {
    log: Log<char>,
}

#[test]
fn calls_through_fields() {
    let mut holder = (Holder { log: Log::new(()) },);
    call!(holder.0.log.push('a'));
    assert_eq!(holder.0.log.finish(()), ['a']);
}

struct Platform;

#[overloads]
impl Platform {
    #[cfg(false)]
    fn open(&self, path: MissingType) {}
    fn open(&self, port: u16) -> u16 {
        port
    }
    #[cfg(feature = "macros")]
    fn open(&self, host: &str, port: u16) -> String {
        format!("{host}:{port}")
    }
}

#[test]
fn clauses_with_cfg() {
    assert_eq!(call!(Platform.open(80)), 80);
    assert_eq!(call!(Platform.open("localhost", 80)), "localhost:80");
}

/// A number, for blocks with unusual syntax in them. The macro reads tokens and has
/// no grammar of Rust, so each of these is a case of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Number(u8);

#[overloads]
#[allow(unused_variables)]
impl Number {
    const SWAP: fn(u8) -> u8 = u8::swap_bytes;
    const TWO: Array<{ 1 + 1 }> = Array([2; 2]);

    fn with(mut self, value: u8) -> Self {
        self.0 = value;
        self
    }
    fn with(self, value: self::Number, unused: u8) -> Self {
        value
    }

    fn r#match(&self, other: Self) -> bool {
        *self == other
    }
    fn r#match(&self, range: std::ops::Range<u8>) -> bool {
        range.contains(&self.0)
    }

    #[rustfmt::skip]
    fn read(&self, array:&Array<{ 1 + 1 }>) -> u8 {
        array.0[0]
    }
    fn read<F>(&self, function: F, array: Array<2>) -> Array<{ 1 + 1 }>
    where
        F: for<'a> Fn(&'a Self) -> u8,
        Array<{ 1 + 1 }>: Copy,
    {
        Array([function(self), array.0[1]])
    }

    #[track_caller]
    fn line(&self) -> u32 {
        std::panic::Location::caller().line()
    }
    fn line(&self, offset: u32) -> u32 {
        offset
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Array<const N: usize>([u8; N]);

#[test]
fn unusual_syntax() {
    let five = Number(0).with((5,));
    assert_eq!(five.with((Number(6), 0)), Number(6));
    assert!(five.r#match((Number(5),)) && five.r#match((0..9,)));
    assert_eq!(five.read((&Number::TWO,)), 2);
    assert_eq!(five.read((|n: &Number| n.0, Array([7, 8]))), Array([5, 8]));
    assert_eq!((Number::SWAP)(5), 5);
}

#[test]
fn the_caller_is_tracked_through_the_method() {
    assert_eq!(Number(0).line(()), line!());
}

/// A block with a type parameter, and a clause with a lifetime.
struct Named<T>(T);

#[overloads]
impl<T: Clone> Named<T> {
    fn longest<'a>(&self, a: &'a str, b: &'a str) -> &'a str {
        if a.len() < b.len() { b } else { a }
    }
    fn longest(&self) -> T {
        self.0.clone()
    }
}

/// A block written by a macro, whose fragments arrive in invisible groups.
macro_rules! impl_named {
    (
        $Type:ty, $lifetime:lifetime,
        $(#[$meta:meta])* $vis:vis fn $name:ident($Arg:ty) -> $Output:ty $body:block
    ) => {
        #[overloads]
        impl $Type {
            $(#[$meta])*
            $vis fn $name(&self, _: Missing) {}
            $vis fn $name(&self, _: $Arg) -> $Output $body
            $vis fn $name<T, $lifetime>(&self, text: &$lifetime str, _: T) -> &$lifetime str {
                text
            }
        }
    };
}
impl_named!(Named<u8>, 'a, #[cfg(false)] fn first(&str) -> u8 { 1 });
impl_named!(Named<u8>, 'b, #[cfg(false)] pub(crate) fn second(&str) -> u8 { 2 });

#[test]
fn clauses_with_lifetimes() {
    let text = String::from("four");
    let named = Named(1);
    assert_eq!(call!(named.longest("one", text.as_str())), "four");
    assert_eq!(call!(named.longest()), 1);
}

#[test]
fn blocks_from_macros() {
    let named = Named(0_u8);
    assert_eq!(call!(named.first("")) + call!(named.second("")), 3);
    assert_eq!(call!(named.first("a", 0)), "a");
    assert_eq!(call!(named.second("b", ())), "b");
}

/// Methods from the caller of a macro. Each `$item` arrives in an invisible group, and the
/// `self` of the caller is not the `self` of the macro.
macro_rules! impl_tally {
    ({ $constant:item } { $($item:item)* } $($rest:tt)*) => {
        #[overloads]
        impl Tally {
            $constant
            fn next(&self, steps: u8, size: u8) -> u8 {
                self.0 + steps * size
            }
            $($item)*
            $($rest)*
        }
    };
}

struct Tally(u8);

impl_tally! {
    { const STEP: u8 = { 1 }; }
    {
        /// The number after this one.
        #[must_use]
        fn next(&self) -> u8 {
            self.0 + Self::STEP
        }
        const DOUBLE: fn(u8) -> u8 = |number| number * 2;
        fn next(&self, steps: u8) -> u8 {
            self.0 + steps
        }
    }
    fn into_double(mut self) -> u8 {
        self.0 = Self::DOUBLE(self.0);
        self.0
    }
    fn into_double(self, times: u8) -> u8 {
        (0..times).fold(self.0, |number, _| Self::DOUBLE(number))
    }
}

#[test]
fn methods_from_the_caller_of_a_macro() {
    let one = Tally(1);
    assert_eq!(call!(one.next()), 2);
    assert_eq!(call!(one.next(4)), 5);
    assert_eq!(call!(one.next(2, 3)), 7);
    assert_eq!(Tally(3).into_double(()), 6);
    assert_eq!(Tally(3).into_double((3,)), 24);
}

/// Private methods, whose results are types as private as they are.
mod counter {
    pub(crate) struct Counter;
    struct Private(u8);
    pub(crate) struct Internal(pub(crate) u8);

    #[tupled::overloads]
    impl Counter {
        fn step(&self) -> Private {
            Private(1)
        }
        fn step(&self, by: u8) -> Private {
            Private(by)
        }
        pub(crate) fn state(&self) -> Internal {
            Internal(self.step(()).0)
        }
        pub(crate) fn state(&self, by: u8) -> Internal {
            Internal(self.step((by,)).0)
        }
    }
}

#[test]
fn private_methods_with_private_types() {
    assert_eq!(counter::Counter.state(()).0, 1);
    assert_eq!(counter::Counter.state((5,)).0, 5);
}

/// Attributes that depend on a condition: those of Rust itself, `true` and `false`.
mod conditions {
    #![deny(unused_attributes, unused_variables)]

    pub(crate) struct Switch;

    #[tupled::overloads]
    impl Switch {
        #![allow(unused_variables)]

        // A `cfg` in a `cfg_attr` counts only if the condition of the latter holds.
        #[cfg_attr(true, cfg(false))]
        pub(crate) fn turn(&self, on: Missing) {}
        #[cfg_attr(false, cfg(false))]
        pub(crate) fn turn(&self, on: bool) -> bool {
            true
        }
        pub(crate) fn turn(&self, on: bool, dimmed: u8) {}

        // The compiler does not look at a condition after one that does not hold. This
        // one would be an error on stable.
        #[cfg(false)]
        #[cfg(version("1.94"))]
        #[must_use]
        pub(crate) fn dim(&self) {}
        #[cfg_attr(false, cfg(version("1.94")))]
        #[cfg_attr(true, must_use)]
        pub(crate) fn dim(&self, level: u8) -> u8 {
            level
        }
        #[cfg(true)]
        #[cfg_attr(true, cfg(true))]
        #[must_use]
        pub(crate) fn dim(&self, level: u8, max: u8) -> u8 {
            level.min(max)
        }

        // The same conditions, written as raw identifiers.
        #[cfg(r#not(r#all()))]
        #[must_use]
        pub(crate) fn toggle(&self, on: Missing) -> bool {
            true
        }

        // Many conditions, and the only clause to be used is not there.
        #[cfg(false)]
        #[cfg_attr(true, cfg(unix))]
        #[cfg_attr(unix, cfg(target_pointer_width = "64"))]
        #[cfg_attr(target_pointer_width = "64", cfg(target_endian = "little"))]
        #[cfg_attr(target_endian = "little", cfg(target_has_atomic = "8"))]
        #[cfg_attr(target_has_atomic = "8", must_use)]
        pub(crate) fn toggle(&self) -> bool {
            true
        }
        pub(crate) fn toggle(&self, on: bool) -> bool {
            !on
        }
        pub(crate) fn toggle(&self, on: bool, times: u8) -> bool {
            on == times.is_multiple_of(2)
        }

        // The clause that is not there does not track the caller, and the other does.
        #[cfg(false)]
        #[track_caller]
        pub(crate) fn line(&self, unit: Missing) {}
        #[cfg_attr(true, inline, track_caller)]
        pub(crate) fn line(&self) -> u32 {
            std::panic::Location::caller().line()
        }
        #[track_caller]
        pub(crate) fn line(&self, offset: u32) -> u32 {
            std::panic::Location::caller().line() + offset
        }
    }
}

/// An `expect` on the block holds for the conditions that its method repeats. `check.sh
/// lint` fails if a warning escapes it. (Rust 1.94 ignores this `expect`, and warns.)
mod expected_condition {
    pub(crate) struct Lamp;

    #[tupled::overloads]
    #[expect(unexpected_cfgs)]
    impl Lamp {
        #[cfg_attr(unix_like, must_use, doc = "Between 0 and 10.")]
        pub(crate) fn level(&self) -> u8 {
            10
        }
        #[cfg_attr(unix_like, must_use)]
        pub(crate) fn level(&self, max: u8) -> u8 {
            max.min(10)
        }
    }
}

#[test]
fn condition_with_an_expected_lint() {
    use expected_condition::Lamp;
    assert_eq!(Lamp.level(()) + Lamp.level((5,)), 15);
}

#[test]
fn attributes_with_conditions() {
    use conditions::Switch;
    assert!(call!(Switch.turn(false)));
    call!(Switch.turn(true, 5));
    assert_eq!(call!(Switch.dim(3)) + call!(Switch.dim(5, 4)), 7);
    #[deny(unused_must_use)]
    {
        call!(Switch.toggle(true));
    }
    assert!(call!(Switch.toggle(true, 4)));
    assert_eq!(Switch.line(()), line!());
    assert_eq!(Switch.line((1,)), line!() + 1);
}
