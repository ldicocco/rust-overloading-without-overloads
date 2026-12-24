# Appendix B · Solutions to the Exercises

This appendix has a worked solution for every exercise in the book, chapter by
chapter. Try each exercise with the compiler at hand before you read its
solution: predicting what the compiler will say, and then checking, is most of
the lesson. Every program shown here is verified like the rest of the book; the
files are named `chNN_exK_*.rs`, in `code/examples/` when they compile and in
`code/compile_fail/` when they must be rejected, so you can run each one and
change it.

## Chapter 1 · One Name, One Item

### Exercise 1

Two modules may each define a `parse`: they are two items with two paths,
`json::parse` and `toml::parse`. Importing both under the same name is another
matter (`code/compile_fail/ch01_ex1_two_imports.rs`):

```rust
use json::parse;
use toml::parse;
```

```text
error[E0252]: the name `parse` is defined multiple times
  --> compile_fail/ch01_ex1_two_imports.rs:19:5
   |
18 | use json::parse;
   |     ----------- previous import of the value `parse` here
19 | use toml::parse;
   |     ^^^^^^^^^^^ `parse` reimported here
   |
   = note: `parse` must be defined only once in the value namespace of this module
help: you can use `as` to change the binding name of the import
   |
19 | use toml::parse as other_parse;
   |                 ++++++++++++++
```

The code is E0252, "the name `parse` is defined multiple times", and the note is
the same as for E0428: an import puts a name into the importing module's value
namespace, where it may appear once. The help suggests a rename with `as`. The
two fixes are a renamed import and a path (`code/examples/ch01_ex1_renamed_imports.rs`):

```rust
use json::parse;
use toml::parse as parse_toml;

fn main() {
    println!("{}", parse("{}"));
    println!("{}", parse_toml("a = 1"));
    println!("{}", toml::parse("b = 2")); // or a path
}
```

```text
json({})
toml(a = 1)
toml(b = 2)
```

### Exercise 2

`[double, double]` is an array of two values of the function item type of
`double`, which is zero-sized, so the array is zero bytes. `[double, square]`
needs one element type for two different function items; the compiler finds the
common type they both convert to, the function pointer `fn(i32) -> i32`, so the
array holds two pointers (`code/examples/ch01_ex2_array_sizes.rs`):

```rust
let same = [double, double];
let different = [double, square];
println!("[double, double]: {} bytes", size_of_val(&same));
println!("[double, square]: {} bytes", size_of_val(&different));
```

```text
[double, double]: 0 bytes
[double, square]: 16 bytes
```

### Exercise 3

The call is no longer ambiguous: method lookup considers inherent methods before
trait methods, so `report.render()` calls the inherent one. The trait methods
are still there, reachable through their traits
(`code/examples/ch01_ex3_inherent_first.rs`):

```rust
impl Report {
    fn render(&self) -> String {
        format!("[inherent] {}", self.title)
    }
}

fn main() {
    let report = Report {
        title: "Q3".to_string(),
    };
    println!("{}", report.render()); // no ambiguity: the inherent method wins
    println!("{}", Html::render(&report)); // the traits' methods are still reachable
    println!("{}", Summary::render(&report));
}
```

```text
[inherent] Q3
<h1>Q3</h1>
Report: Q3
```

This is still not overloading: each of the three `render`s lives in a different
namespace (the type's, and two traits'), and the inherent one simply comes first.

### Exercise 4

The handler takes the state and the path parameter, and returns
`Result<String, StatusCode>`; both `String` and `StatusCode` can be responses
(`code/examples/ch01_ex4_delete_route.rs`):

```rust
async fn remove(
    State(state): State<AppState>,
    Path(id): Path<usize>,
) -> Result<String, StatusCode> {
    let mut notes = state.notes.lock().unwrap();
    if id < notes.len() {
        Ok(format!("deleted {:?}", notes.remove(id)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

fn main() {
    let app = Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", delete(remove))
        .with_state(AppState::default());
```

```text
POST /notes      -> 201
POST /notes      -> 201
DELETE /notes/0  -> 200 deleted "buy milk"
DELETE /notes/5  -> 404
GET /notes       -> 200 call Ada
```

The two `POST` responses have an empty body because `create` returns just a
status code here. `delete` is one more generic function with the same bound as
`get`, so it accepts `remove` for the same reason `get` accepts `show`.

### Exercise 5

`speed_up` runs before `movement` in each update, so the first entity moves with
velocity 4.0 in the first update (2.0 units, with a step of 0.5) and 8.0 in the
second (4.0 more units). The second entity has no velocity, so neither
`speed_up` nor `movement` touches it. To keep the output short, the solution
leaves out `count_runs`, whose lines would be the same as in the teaser
(`code/examples/ch01_ex5_speed_up.rs`):

```rust
/// Doubles every velocity: one parameter, a query with mutable access.
fn speed_up(mut velocities: Query<&mut Velocity>) {
    for velocity in &mut velocities {
        velocity.0 *= 2.0;
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Time {
        step: 0.5,
        frame: 0,
    });
    app.world.spawn((Position(0.0), Velocity(2.0)));
    app.world.spawn(Position(10.0));
    app.add_systems((tick, speed_up, movement, report));
    app.update().update();
}
```

```text
frame 1: entity 0 at 2.0
frame 1: entity 1 at 10.0
frame 2: entity 0 at 6.0
frame 2: entity 1 at 10.0
```

## Chapter 2 · Overloading on Argument Types

### Exercise 1

It does not compile (`code/compile_fail/ch02_ex1_string_ref.rs`):

```rust
pub fn caller() {
    let separator = String::from("=");
    split_once_at("key=value", &separator);
}
```

```text
error[E0277]: the trait bound `&String: Needle` is not satisfied
  --> compile_fail/ch02_ex1_string_ref.rs:23:32
   |
23 |     split_once_at("key=value", &separator);
   |     -------------              ^^^^^^^^^^ the trait `Needle` is not implemented for `&String`
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `split_once_at`
  --> compile_fail/ch02_ex1_string_ref.rs:15:25
   |
15 | pub fn split_once_at<N: Needle>(s: &str, mut needle: N) -> Option<(&str, &str)> {
   |                         ^^^^^^ required by this bound in `split_once_at`
help: consider dereferencing here
   |
23 |     split_once_at("key=value", &*separator);
   |                                 +
```

The headline names the type exactly as it was passed, `&String`: the parameter
is a generic `N`, so there was no expected type for a coercion to aim at, and
`&separator` kept its type. The final `help` even suggests the explicit
dereference `&*separator`, which turns `&String` into `&str` by hand.

Both fixes are in `code/examples/ch02_ex1_string_needle.rs`. At the call site,
pass a `&str` (`separator.as_str()`, or `&*separator`). In the library, add an
impl for `&String` that reuses the one for `&str`:

```rust
/// Fix 2: one more impl, which reuses the one for `&str`.
impl Needle for &String {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        self.as_str().find_in(haystack)
    }
}
```

```rust
let separator = String::from("=");
println!("{:?}", split_once_at("key=value", separator.as_str())); // fix 1
println!("{:?}", split_once_at("key=value", &separator)); // fix 2
```

```text
Some(("key", "value"))
Some(("key", "value"))
```

The standard library makes the second choice: `alloc` implements `Pattern` for
`&String`, which is why `text.find(&comma)` worked in
`code/examples/ch02_std_pattern.rs`.

### Exercise 2

(`code/examples/ch02_ex2_slice_needle.rs`)

```rust
impl Needle for &[char] {
    fn find_in(&mut self, haystack: &str) -> Option<(usize, usize)> {
        haystack
            .char_indices()
            .find(|(_, c)| self.contains(c))
            .map(|(i, c)| (i, i + c.len_utf8()))
    }
}
```

```rust
let separators: Vec<char> = vec![':', '='];
println!("{:?}", split_once_at("key:value", separators.as_slice()));
println!("{:?}", split_once_at("key=value", &separators[..]));
```

```text
Some(("key", "value"))
Some(("key", "value"))
```

`separators.as_slice()` and `&separators[..]` both have type `&[char]`. Passing
`&separators` would not work: its type is `&Vec<char>`, and, as in Exercise 1,
nothing coerces it.

### Exercise 3

(`code/examples/ch02_ex3_extension_inner.rs`)

```rust
fn extension_of<P: AsRef<Path>>(path: P) -> Option<String> {
    fn inner(path: &Path) -> Option<String> {
        let ext = path.extension()?;
        Some(ext.to_string_lossy().into_owned())
    }
    inner(path.as_ref())
}
```

```text
Some("txt")
Some("rs")
```

### Exercise 4

`impl Mul<V2> for f64` mentions our type `V2`, so no other crate can write the
same impl: any crate that wants `f64 * V2` must depend on ours, and could only
write the impl if it owned `V2`. The orphan rules accept an impl of a foreign
trait for a foreign type as long as a local type appears in it in the right
place (Chapter 6 states the rule precisely).

`impl Mul<f64> for f64` mentions no local type. If your crate could write it,
so could any other crate, and two crates that both did could not be used
together; worse, std already has that impl, so yours would conflict with it
directly. The orphan rules forbid such impls so that every impl has one crate
that is responsible for it.

### Exercise 5

(`code/compile_fail/ch02_ex5_index_message.rs`)

```rust
#[diagnostic::on_unimplemented(
    message = "a `Text` cannot be indexed by `{Self}`",
    label = "not a text index",
    note = "index a `Text` with a `usize` or a `Range<usize>`"
)]
pub trait TextIndex {
    fn get(self, text: &Text) -> &str;
}
```

```rust
pub fn caller(text: &Text) -> &str {
    &text[1.5]
}
```

```text
error[E0277]: a `Text` cannot be indexed by `{float}`
  --> compile_fail/ch02_ex5_index_message.rs:40:6
   |
40 |     &text[1.5]
   |      ^^^^^^^^^ not a text index
   |
   = help: the trait `TextIndex` is not implemented for `{float}`
   = note: index a `Text` with a `usize` or a `Range<usize>`
help: the trait `TextIndex` is implemented for `usize`
  --> compile_fail/ch02_ex5_index_message.rs:19:1
   |
19 | impl TextIndex for usize {
   | ^^^^^^^^^^^^^^^^^^^^^^^^
note: required for `Text` to implement `Index<{float}>`
  --> compile_fail/ch02_ex5_index_message.rs:31:20
   |
31 | impl<I: TextIndex> Index<I> for Text {
   |         ---------  ^^^^^^^^     ^^^^
   |         |
   |         unsatisfied trait bound introduced here
```

The custom message, label and note all appear, although the expression is
`text[1.5]` and no function with a `TextIndex` bound is called directly. The
compiler looked for `Text: Index<{float}>`, found the blanket impl, and that impl
required `{float}: TextIndex`, which failed. The diagnostic reports the
innermost failed bound, so the attribute of `TextIndex` applies; the note
"required for `Text` to implement `Index<{float}>`" shows the path from the
expression to that bound. The `help` lists only the `usize` impl: it is the only
one the compiler considers close to a floating-point literal.

## Chapter 3 · Overloading on the Expected Type, and Optional Arguments

### Exercise 1

The error is E0283 (`code/compile_fail/ch03_ex1_sum_unknown.rs`):

```rust
pub fn caller() {
    let total = [1, 2, 3].iter().sum();
    println!("{total}");
}
```

```text
error[E0283]: type annotations needed
    --> compile_fail/ch03_ex1_sum_unknown.rs:6:9
     |
   6 |     let total = [1, 2, 3].iter().sum();
     |         ^^^^^                    --- type must be known at this point
     |
     = note: the type must implement `Sum<&i32>`
     = help: the following types implement trait `Sum<A>`:
               `Duration` implements `Sum<&'a Duration>`
               `Duration` implements `Sum`
               `Option<T>` implements `Sum<Option<U>>`
               `Result<T, E>` implements `Sum<Result<U, E>>`
               `Saturating<u128>` implements `Sum<&'a Saturating<u128>>`
               `Saturating<u128>` implements `Sum`
               `Saturating<u16>` implements `Sum<&'a Saturating<u16>>`
               `Saturating<u16>` implements `Sum`
             and 88 others
note: required by a bound in `std::iter::Iterator::sum`
    --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3678:12
     |
  42 | pub const trait Iterator {
...
3675 |     fn sum<S>(self) -> S
...
3678 |         S: [const] Sum<Self::Item>,
     |            ^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Iterator::sum`
help: consider giving `total` an explicit type
     |
   6 |     let total: /* Type */ = [1, 2, 3].iter().sum();
     |              ++++++++++++
```

The note "the type must implement `Sum<&i32>`" is the bound from the signature
of `sum`, and the `help` lists some of the types that implement `Sum` for
something, 96 impls in all. The last note quotes that bound in the standard
library: the header of the trait, `pub const trait Iterator {`, then the line
`fn sum<S>(self) -> S`, then the bound itself, in the `where` clause:
`S: [const] Sum<Self::Item>`.
The `[const]` belongs to the same unstable feature as the `const` in the header,
and for your code the bound reads as a plain `S: Sum<Self::Item>`.
`println!("{total}")` only adds "must implement `Display`", which does not
narrow the choice to one. Three fixes
(`code/examples/ch03_ex1_sum_fixes.rs`):

```rust
let items = [1, 2, 3];
let a: i32 = items.iter().sum(); // an annotation
let b = [1, 2, 3].iter().sum::<i64>(); // a turbofish (on a fresh array)
let c = mean(items.iter().map(|&i| f64::from(i)).sum(), items.len()); // a parameter
println!("{a} {b} {c}");
```

```text
6 6 2
```

The turbofish line uses a fresh array literal. With `items.iter().sum::<i64>()`
instead, the program does not compile: the line above has already fixed the
element type of `items` to `i32`, and `i64` implements `Sum<&i64>` and `Sum<i64>`,
not `Sum<&i32>`. Inference is per function body: a decision made by one line
constrains every other line that uses the same value. The third fix converts each
element to `f64` before summing, so that the sum has the type that `mean`'s
parameter expects.

### Exercise 2

`total` requires `T: Add<Output = T>`, which for `String` means
`String: Add<String>`, and the standard library only has
`impl Add<&str> for String`. Implementing `Zero` does not help; the `Add` bound
fails. A non-generic function can use `+` with a `&String` on the right
(`code/examples/ch03_ex2_concat.rs`):

```rust
fn concat_all(items: &[String]) -> String {
    // `acc + s` is `String + &String`. There is only one impl, `Add<&str>
    // for String`, so the right-hand side is expected to be a `&str`, and the
    // `&String` is coerced to it.
    items.iter().fold(String::new(), |acc, s| acc + s)
}
```

```text
overloading
```

In `acc + s`, the type of `acc` is known to be `String`, and `String` has a single
`Add` impl, so the compiler knows that the right-hand side is expected to be a
`&str`. With an expected type known, deref coercion applies, and `&String`
becomes `&str`. In the generic `total`, nothing like that can happen: the bound
`T: Add<Output = T>` is checked as written, for `T = String`, and fails. It is the
same rule as in Exercise 1 of Chapter 2: coercions need a known target.

### Exercise 3

(`code/examples/ch03_ex3_more_endpoints.rs`)

```rust
/// `connect(("example.org".to_string(), 8080))`
impl IntoEndpoint for (String, u16) {
    fn into_endpoint(self) -> Endpoint {
        (self.0.as_str(), self.1).into_endpoint()
    }
}

/// `connect(3000)`: a port on this machine.
impl IntoEndpoint for u16 {
    fn into_endpoint(self) -> Endpoint {
        ("localhost", self).into_endpoint()
    }
}
```

```rust
let host = String::from("example.org");
println!("{}", connect((host, 8080)));
// No suffix needed: of all the impls, only the one for `u16` can apply to an
// integer literal.
println!("{}", connect(3000));
```

```text
example.org:8080 (timeout 30s)
localhost:3000 (timeout 30s)
```

`connect(3000)` needs no suffix on the literal. The type of `3000` starts as an
integer inference variable, and of the five impls of `IntoEndpoint`, only the one
for `u16` has a self type that an integer could be; the compiler uses that unique
candidate and makes the literal a `u16`.

That convenience is fragile. Add an impl for `u32` as well
(`code/compile_fail/ch03_ex3_two_integer_impls.rs`), and the same call fails:

```rust
pub fn caller() -> u16 {
    connect(3000)
}
```

```text
error[E0277]: the trait bound `i32: IntoEndpoint` is not satisfied
  --> compile_fail/ch03_ex3_two_integer_impls.rs:29:13
   |
29 |     connect(3000)
   |     ------- ^^^^ the trait `IntoEndpoint` is not implemented for `i32`
   |     |
   |     required by a bound introduced by this call
   |
help: the following other types implement trait `IntoEndpoint`
  --> compile_fail/ch03_ex3_two_integer_impls.rs:10:1
   |
10 | impl IntoEndpoint for u16 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^ `u16`
...
16 | impl IntoEndpoint for u32 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^ `u32`
note: required by a bound in `connect`
  --> compile_fail/ch03_ex3_two_integer_impls.rs:23:29
   |
23 | pub fn connect(target: impl IntoEndpoint) -> u16 {
   |                             ^^^^^^^^^^^^ required by this bound in `connect`
```

The error talks about `i32`, a type that appears nowhere in the program. With two
integer impls, the literal has no unique candidate, so its type stays undecided
until the end of type checking, where the language's fallback rule for integer
literals makes it an `i32`; and `i32` has no impl. When a diagnostic names `i32`
or `f64` for a value you never annotated, look for a literal whose type was left
to the fallback. The fix is the suffix, `3000u16`.

### Exercise 4

`connect2` requires the type of its third argument, `Option<?>` for a bare
`None`, to implement `Into<Option<Duration>>`. Every `Into` comes from a `From`
through the standard library's blanket impl, so the question is which impls make
`Option<Duration>: From<Option<?>>` true. There are two candidates in the
standard library:

- `impl<T> From<T> for T`, which applies if `Option<?>` is `Option<Duration>`,
  that is, if `?` is `Duration`;
- `impl<T> From<T> for Option<T>`, which would need `Option<Duration>` to equal
  `Option<Option<?>>`, that is, `Duration` to equal `Option<?>`: impossible.

Only the first can apply, so the compiler uses it and learns `? = Duration`. It
is the reasoning the chapter applied to the port in
`connect2("example.org", None, None)`.

With the extra impl, `From<Option<Option<Duration>>> for Option<Duration>`, the
bare `None` could also be an `Option<Option<Duration>>`: there would be two
candidates, and the compiler would refuse to choose. We cannot add impls to the
standard library's `From`, but a local trait shows the effect, with `u16` in
place of `Duration` (`code/compile_fail/ch03_ex4_two_candidates.rs`):

```rust
pub trait IntoPort {
    fn into_port(self) -> Option<u16>;
}

impl IntoPort for Option<u16> {
    fn into_port(self) -> Option<u16> {
        self
    }
}

/// The extra impl: an `Option` of an `Option`.
impl IntoPort for Option<Option<u16>> {
    fn into_port(self) -> Option<u16> {
        self.flatten()
    }
}
```

```rust
pub fn caller() -> String {
    connect(None)
}
```

```text
error[E0283]: type annotations needed
  --> compile_fail/ch03_ex4_two_candidates.rs:30:13
   |
30 |     connect(None)
   |     ------- ^^^^ cannot infer type for enum `Option<_>`
   |     |
   |     required by a bound introduced by this call
   |
note: multiple `impl`s satisfying `Option<_>: IntoPort` found
  --> compile_fail/ch03_ex4_two_candidates.rs:10:1
   |
10 | impl IntoPort for Option<u16> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
17 | impl IntoPort for Option<Option<u16>> {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `connect`
  --> compile_fail/ch03_ex4_two_candidates.rs:24:27
   |
24 | pub fn connect(port: impl IntoPort) -> String {
   |                           ^^^^^^^^ required by this bound in `connect`
```

E0283 again, but with the most explicit note of the chapter: "multiple `impl`s
satisfying `Option<_>: IntoPort` found", pointing at both. This is inference by
unique candidate failing because the candidate is no longer unique, and it shows
a consequence that Chapter 16 develops: adding an impl can break a call that used
to compile, somewhere else entirely.

### Exercise 5

The impl, in `library/std/src/net/socket_addr.rs` of Rust 1.100, begins like this:

```rust
impl ToSocketAddrs for (&str, u16) {
    type Iter = vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<vec::IntoIter<SocketAddr>> {
        let (host, port) = *self;

        // Try to parse the host as a regular IP address first
        if let Ok(addr) = host.parse::<IpAddr>() {
            let addr = SocketAddr::new(addr, port);
            return Ok(vec![addr].into_iter());
        }

        // Otherwise, make the system look it up.
        crate::sys::net::lookup_host(host, port).map(|addrs| Vec::from_iter(addrs).into_iter())
    }
}
```

`"localhost"` does not parse as an IP address, so
`TcpStream::connect(("localhost", 80))` asks the system's resolver.
`"127.0.0.1"` parses, so `TcpStream::connect(("127.0.0.1", 80))` builds the
address directly and never looks anything up. That is why
`code/examples/ch03_to_socket_addrs.rs` can run without a network.

## Chapter 4 · Overloading on Bounds: Autoref Specialization

### Exercise 1

`(&&&C).which()` now prints `impl for &&C`. The receiver has type `&&&C`, and
the very first step of method lookup (by value, self type `&&&C`) matches a
`&self` method of an impl for `&&C`. Before the change, that step found nothing
for `C` and lookup continued down to the impl for `&C`. Adding an impl at a
higher level changed which impl wins, without touching the call: with autoref
specialization, the set of tiers is part of the meaning of every call.

### Exercise 2

With four tiers and `&self` methods, the receiver needs three `&`: `&&&W(x)`.
The lookup table for a receiver `&&&W` gives the order `&&W`, `&&&W`, `&W`, `W`,
so the `Error` tier goes on `&&W<T>`, `Display` moves to `&&&W<T>`, `Debug` to
`&W<T>`, and the fallback stays on `W<T>`
(`code/examples/ch04_ex2_error_tier.rs`):

```rust
/// The new top tier: with the receiver `&&&W(x)`, the by-value step looks for
/// impls on `&&W<T>` first.
pub trait ViaError {
    fn describe(&self) -> String;
}
impl<T: Error> ViaError for &&W<T> {
    fn describe(&self) -> String {
        let source = self
            .0
            .source()
            .map_or("none".to_string(), ToString::to_string);
        format!("Error    {} (source: {source})", self.0)
    }
}

/// The old tiers move down one level each.
pub trait ViaDisplay {
    fn describe(&self) -> String;
}
impl<T: Display> ViaDisplay for &&&W<T> {
    fn describe(&self) -> String {
        format!("Display  {}", self.0)
    }
}

pub trait ViaDebug {
    fn describe(&self) -> String;
}
impl<T: Debug> ViaDebug for &W<T> {
    fn describe(&self) -> String {
        format!("Debug    {:?}", self.0)
    }
}

pub trait ViaTypeName {
    fn describe(&self) -> String;
}
impl<T> ViaTypeName for W<T> {
    fn describe(&self) -> String {
        format!("TypeName {}", type_name::<T>())
    }
}

macro_rules! describe {
    ($x:expr) => {{
        #[allow(unused_imports)]
        use $crate::{ViaDebug as _, ViaDisplay as _, ViaError as _, ViaTypeName as _};
        (&&&$crate::W($x)).describe()
    }};
}
```

```text
Error    invalid digit found in string (source: none)
Display  42
Debug    [1, 2]
TypeName ch04_ex2_error_tier::Opaque
```

Note that the `Display` tier is on the impl with the *most* references, because
of the twist at the top of the table. With methods that take `self` by value
(the autoderef tower), the four tiers would simply go on `&&&W`, `&&W`, `&W` and
`W`, in priority order.

### Exercise 3

Two tiers: `IsCopy` on `&Probe<T>` with `T: Copy`, and `NotCopy` on `Probe<T>`
for every `T`, called through `&&Probe(&value)`. The probe holds a reference, so
the macro never moves its argument (`code/examples/ch04_ex3_is_copy.rs`):

```rust
pub struct Probe<'a, T>(pub &'a T);

pub trait IsCopy {
    fn is_copy(&self) -> bool {
        true
    }
}
impl<T: Copy> IsCopy for &Probe<'_, T> {}

pub trait NotCopy {
    fn is_copy(&self) -> bool {
        false
    }
}
impl<T> NotCopy for Probe<'_, T> {}

macro_rules! is_copy {
    ($value:expr) => {{
        #[allow(unused_imports)]
        use $crate::{IsCopy as _, NotCopy as _};
        (&&$crate::Probe(&$value)).is_copy()
    }};
}
```

```text
i32:        true
&str:       true
String:     false
(u8, char): true
Vec<u8>:    false
```

As Chapter 5 shows, this probe is not reliable for a closure tested in the
function that creates it.

### Exercise 4

The compiler rejects the program (`code/compile_fail/ch04_ex4_report_is_error.rs`):

```rust
impl Error for Report {}

impl<E: Error> From<E> for Report {
    fn from(error: E) -> Report {
        Report {
            message: error.to_string(),
        }
    }
}
```

```text
error[E0119]: conflicting implementations of trait `From<Report>` for type `Report`
  --> compile_fail/ch04_ex4_report_is_error.rs:22:1
   |
22 | impl<E: Error> From<E> for Report {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: conflicting implementation in crate `core`:
           - impl<T> From<T> for T;
```

Once `Report: Error`, the blanket impl `impl<E: Error> From<E> for Report` also
covers `E = Report`, that is, `From<Report> for Report`. The note shows the
other impl that covers it: `impl<T> From<T> for T` in `core`. Two impls apply to
the same trait and type, which coherence forbids. This is why `anyhow::Error`
does not implement `std::error::Error` either.

### Exercise 5

1. **Ask for `Display` in the signature:** `fn describe_display<T: Display>(x: T)`.
   Inside, the `Display` tier applies. The cost: the function no longer accepts
   types without `Display`, so you need a second function for them, and the
   caller has to choose, which is the overloading problem again.
2. **Call the macro where the type is concrete:** let the caller write
   `describe!("hi")` instead of calling `describe_debug("hi")`, or make
   `describe_debug` itself a macro. The cost: the logic is pasted into every call
   site, cannot be stored in a value or passed to a generic function, and every
   caller depends on the tier traits being nameable.

There is no third way on stable Rust: a generic function decides which tier to
use when it is checked, from its declared bounds.

## Chapter 5 · Functions as Types: Fn Traits, Closures and Tuples

### Exercise 1

`code/examples/ch05_ex1_closure_sizes.rs`:

```rust
let small: u8 = 1;
let big: u64 = 2;
// Moves a u8 and a u64 in: like `struct { small: u8, big: u64 }`.
let by_value = move || u64::from(small) + big;
// Borrows both: like `struct { small: &u8, big: &u64 }`.
let by_reference = || u64::from(small) + big;
// Uses `big` only: only `big` is captured.
let one_capture = move || big * 2;

println!("by value:     {} bytes", size_of_val(&by_value));
println!("by reference: {} bytes", size_of_val(&by_reference));
println!("one capture:  {} bytes", size_of_val(&one_capture));
```

```text
by value:     16 bytes
by reference: 16 bytes
one capture:  8 bytes
```

The `move` closure is laid out like `struct { small: u8, big: u64 }`: one byte,
seven bytes of padding to align the `u64`, eight bytes for it, sixteen in all.
Without `move` it holds two references, eight bytes each on a 64-bit machine:
also sixteen, for a different reason. A closure captures only what its body
uses, so the last one holds just the `u64`: eight bytes.

### Exercise 2

The compiler rejects the call (`code/compile_fail/ch05_ex2_wrong_arity.rs`):

```rust
pub fn caller() -> String {
    signature_of_2(&parse_port)
}
```

```text
error[E0593]: function is expected to take 2 arguments, but it takes 1 argument
  --> compile_fail/ch05_ex2_wrong_arity.rs:23:20
   |
17 | fn parse_port(s: &str) -> u16 {
   | ----------------------------- takes 1 argument
...
23 |     signature_of_2(&parse_port)
   |     -------------- ^^^^^^^^^^^ expected function that takes 2 arguments
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `signature_of_2`
  --> compile_fail/ch05_ex2_wrong_arity.rs:7:8
   |
 5 | fn signature_of_2<F, A, B, R>(_: &F) -> String
 6 | where
 7 |     F: Fn(A, B) -> R,
   |        ^^^^^^^^^^^^^ required by this bound in `signature_of_2`
```

Error E0593 says it directly: the bound `F: Fn(A, B) -> R` expects a function of
two arguments, and `parse_port` "takes 1 argument" (the label on its
declaration). The note points at the bound. Inference cannot invent a second
argument, and no bound can be "one or two arguments". Accepting several arities
takes several impls of a trait, which is the subject of Chapters 6 and 7.

### Exercise 3

`call_twice` requires `Fn`, so the closure may access its captures only through
shared references. `Cell` allows changing a value through a shared reference
(`code/examples/ch05_ex3_cell_counter.rs`):

```rust
let count = Cell::new(0);
// Only reads `count` (a shared borrow of the Cell): the closure is `Fn`.
let counter = || {
    count.set(count.get() + 1);
    count.get()
};
println!("sum of the two calls: {}", call_twice(counter));
println!("count afterwards:     {}", count.get());
```

```text
sum of the two calls: 3
count afterwards:     2
```

The closure captures `&Cell<u32>` (`u32` because the closure returns
`count.get()` and `call_twice` wants a `u32`). Calling `set` through a shared
reference is allowed, so the body never needs `&mut`, and the closure implements
`Fn`. The first call returns 1, the second 2.

### Exercise 4

Every adapter has the signature `Fn(&[&str]) -> Result<String, String>`, so all
of them fit in `Box<dyn Fn(&[&str]) -> Result<String, String>>`
(`code/examples/ch05_ex4_adapters.rs`):

```rust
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
```

```text
add ["2", "40"] -> Ok("42")
shout ["hi"] -> Ok("HI")
negate ["x"] -> Err("bad flag \"x\"")
```

Look at what each adapter does: check the number of arguments, parse each
argument into the type the function wants, report a parse failure, call the
function, convert the result to text. The steps depend only on the function's
signature. Chapter 7 makes the compiler write these adapters, one impl per
arity, with the parsing done by a trait implemented for each argument type.

### Exercise 5

The compiler rejects the second call (`code/compile_fail/ch05_ex5_call_once_twice.rs`):

```rust
pub fn caller() -> usize {
    let greeting = String::from("hello");
    let consume = move || greeting;
    let first = consume();
    let second = consume();
    first.len() + second.len()
}
```

```text
error[E0382]: use of moved value: `consume`
 --> compile_fail/ch05_ex5_call_once_twice.rs:8:18
  |
7 |     let first = consume();
  |                 --------- `consume` moved due to this call
8 |     let second = consume();
  |                  ^^^^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `greeting` out of its environment
 --> compile_fail/ch05_ex5_call_once_twice.rs:6:27
  |
6 |     let consume = move || greeting;
  |                           ^^^^^^^^
note: this value implements `FnOnce`, which causes it to be moved when called
 --> compile_fail/ch05_ex5_call_once_twice.rs:7:17
  |
7 |     let first = consume();
  |                 ^^^^^^^
```

The closure moves `greeting` out of its environment, so it implements only
`FnOnce`, whose `call_once` takes `self` by value. The first call consumes the
closure ("`consume` moved due to this call"); the second uses a moved value,
error E0382. The first note names the reason (the closure "moves the variable
`greeting` out of its environment") and the second the mechanism (a value that
implements `FnOnce` "is moved when called"). To call it twice, return a clone:
`move || greeting.clone()` is `Fn`.

### Exercise 6

`f` must accept its own result, so its argument and return types must be the
same `T` (`code/examples/ch05_ex6_twice.rs`):

```rust
/// `f` must accept its own output, so its argument and result types agree.
fn twice<F, T>(f: F) -> impl Fn(T) -> T
where
    F: Fn(T) -> T,
{
    move |x| f(f(x))
}

fn main() {
    let add_three_twice = twice(|x: i32| x + 3);
    let shout_twice = twice(|s: String| s + "!");
    let quadruple = twice(twice(|x: u64| x + x));
    println!("{}", add_three_twice(1));
    println!("{}", shout_twice("hey".to_string()));
    println!("{}", quadruple(1));
}
```

```text
7
hey!!
16
```

`twice(twice(..))` works because `twice` returns something that implements
`Fn(T) -> T`, which is exactly what `twice` accepts. The outer call's `F` is the
unnameable type behind the inner call's `impl Fn(u64) -> u64`: `1` doubled four
times is 16.

## Chapter 6 · Coherence, Overlap and the Tag Parameter

### Exercise 1

A function of no arguments takes the empty tuple, so the natural tag is `()`
(`code/examples/ch06_ex1_zero_arity.rs`):

```rust
/// The empty tuple: the argument tuple of a function of no arguments.
impl<F: Fn() -> String> Handler<()> for F {
    fn call(self) -> String {
        self()
    }
}
```

```text
no arguments
one argument: 1
```

The head `Handler<()> for F` cannot unify with `Handler<(u8,)> for F` or
`Handler<(u8, u8)> for F`, because `()` is not a one- or two-element tuple. Any
type that differs from the other tags and mentions the impl's parameters (here
there are none besides `F`) would do; axum, for its own reasons, tags the
zero-argument impl with `((),)` (Chapter 8).

### Exercise 2

The compiler rejects the second impl (`code/compile_fail/ch06_ex2_same_tag.rs`):

```rust
impl<F: Fn(u8) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}

impl<F: Fn(u16) -> String> Handler<(u8,)> for F {
    fn call(self) -> String {
        self(1)
    }
}
```

```text
error[E0119]: conflicting implementations of trait `Handler<(u8,)>`
  --> compile_fail/ch06_ex2_same_tag.rs:15:1
   |
 9 | impl<F: Fn(u8) -> String> Handler<(u8,)> for F {
   | ---------------------------------------------- first implementation here
...
15 | impl<F: Fn(u16) -> String> Handler<(u8,)> for F {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation
```

Both heads are now `Handler<(u8,)> for F`, the same head with the same type
parameter, and the overlap check is back where it started without a tag: it
cannot prove that no type implements both `Fn(u8)` and `Fn(u16)`. A tag only
helps if it differs exactly where the impls differ. Recording the argument types
in the tag (`(u8,)` and `(u16,)`) would fix it.

### Exercise 3

Name the tag with a turbofish; the `_` lets the compiler infer the handler type
as usual (`code/examples/ch06_ex3_turbofish.rs`):

```rust
println!("{}", run::<(u8,), _>(Both));
println!("{}", run::<(u8, u8), _>(Both));
```

```text
one
two
```

With the tag given, the obligation is `Both: Handler<(u8,)>` (or
`Handler<(u8, u8)>`), and exactly one impl matches it.

### Exercise 4

`shorten` stops compiling (`code/compile_fail/ch06_ex4_contravariant.rs`):

```rust
pub fn shorten<'a>(r: RecordsTag<u8, &'static str>) -> RecordsTag<u8, &'a str> {
    r
}
```

```text
error: lifetime may not live long enough
  --> compile_fail/ch06_ex4_contravariant.rs:13:5
   |
12 | pub fn shorten<'a>(r: RecordsTag<u8, &'static str>) -> RecordsTag<u8, &'a str> {
   |                -- lifetime `'a` defined here
13 |     r
   |     ^ returning this value requires that `'a` must outlive `'static`
```

`fn(T)` is contravariant in `T`: a function that accepts `&'a str` for a short
`'a` can be used where one accepting `&'static str` is expected, not the other
way round. A struct containing `PhantomData<fn(T)>` inherits that direction, so
converting a `&'static str` tag into a `&'a str` tag would require `'a` to
outlive `'static`, which the diagnostic reports as "returning this value
requires that `'a` must outlive `'static`". With `fn() -> T` the tag is in
return position, the struct is covariant, and the conversion is allowed. For a
tag, which nothing ever reads or writes, covariance is the behavior you want.

### Exercise 5

For the impls `impl<C: Component> Bundle for C` and
`impl<A: Bundle, B: Bundle> Bundle for (A, B)` to overlap, some tuple would have
to implement `Component`. Who could write such an impl? Only the crate that
defines `Component` (mini-bevy, which does not), or a crate that owns the tuple
type, and no crate owns tuples. So no crate can ever write it, the compiler may
assume that no tuple implements `Component`, and the impls cannot overlap.

In `code/compile_fail/ch06_upstream_may_add.rs` the corresponding question is
whether a tuple implements `Display`. Both `Display` and tuples belong to the
standard library, which may add `impl Display for (A, B)` in a future version.
The compiler may not assume it never will, so it rejects the overlap now.

If `Component` moved to a separate crate, `mini-bevy-core`, while `Bundle`
stayed in mini-bevy, the situation of mini-bevy would become that of the
rejected program: `Component` would be a foreign trait, and its owner,
`mini-bevy-core`, could add `impl Component for (A, B)` in a later version. The
compiler would reject mini-bevy's two `Bundle` impls with E0119 and the note
"upstream crates may add a new impl of trait `mini_bevy_core::Component`"
(checked with a two-crate build). The usual way out is to keep a marker trait
and the traits that reason about it in the same crate.

## Chapter 7 · The Tuple-Dispatch Pattern, Step by Step

The solutions that need the finished chat bot share it as a module,
`code/examples/ch07_bot/mod.rs` (the framework of step 7 without its
handlers), which each solution includes with
`#[path = "ch07_bot/mod.rs"] mod bot;`.

### Exercise 1

`Mention` looks for the first word that starts with `@`. If there is none, the
error reply becomes the answer and the handler does not run
(`code/examples/ch07_ex1_mention.rs`):

```rust
/// The first word of the message that starts with `@`, without the `@`.
pub struct Mention(pub String);

impl FromMessage for Mention {
    fn from_message(msg: &mut Message) -> Result<Self, Reply> {
        msg.text
            .split_whitespace()
            .find_map(|word| word.strip_prefix('@'))
            .map(|name| Mention(name.to_string()))
            .ok_or_else(|| Reply::Error("mention someone with @name".to_string()))
    }
}

fn poke(User(from): User, Mention(to): Mention) -> String {
    format!("{from} pokes {to}")
}
```

```text
!poke @bob           say: ada pokes bob
!poke bob            error: mention someone with @name
!poke please @carol  say: ada pokes carol
```

`Mention` does not consume arguments (it does not move the cursor), so it can
appear anywhere in the parameter list. An extractor that consumed the mention
would have to coordinate with `Arg`; it is simpler to keep it a reader.

### Exercise 2

The tag is the tuple of the argument types, in order; the return type is not
part of it, and a closure with no arguments has the empty tuple as its tag
(`code/examples/ch07_ex2_predict_tags.rs`):

```rust
fn remember(User(name): User, Rest(text): Rest, Data(n): Data<u32>) -> String {
    format!("{name} {text} {n}")
}

fn main() {
    println!(
        "{}",
        tag_of(&|User(u): User, Arg(n): Arg<u8>| format!("{u} {n}"))
    );
    println!("{}", tag_of(&remember));
    println!("{}", tag_of(&|| "hi"));
}
```

```text
(ch07_ex2_predict_tags::bot::User, ch07_ex2_predict_tags::bot::Arg<u8>)
(ch07_ex2_predict_tags::bot::User, ch07_ex2_predict_tags::bot::Rest, ch07_ex2_predict_tags::bot::Data<u32>)
()
```

The paths contain `bot::` because the framework lives in the module `bot` of
the example crate `ch07_ex2_predict_tags`.

### Exercise 3

The macro keeps two lists: the names already "done", in brackets, and the names
still to come. Each step emits the impl for the done names and moves one name
across; when no names remain, it emits the last impl
(`code/examples/ch07_ex3_all_prefixes.rs`):

```rust
/// `impl_all!([] A1 A2 A3)` expands to `impl_handler!()`, `impl_handler!(A1)`,
/// `impl_handler!(A1, A2)` and `impl_handler!(A1, A2, A3)`.
macro_rules! impl_all {
    ([$($done:ident)*]) => {
        impl_handler!($($done),*);
    };
    ([$($done:ident)*] $next:ident $($rest:ident)*) => {
        impl_handler!($($done),*);
        impl_all!([$($done)* $next] $($rest)*);
    };
}

impl_all!([] A1 A2 A3 A4 A5 A6 A7 A8);
```

```text
none
hi ... hi
```

The first line comes from a closure with no arguments, the second from a
function with eight. Chapter 13 develops this technique, and the
`extractor_framework!` macro of Chapter 14 uses it.

### Exercise 4

It compiles. `fn(A1)` and `fn(A1, A2)` are function-pointer types with
different numbers of parameters, so the heads of the impls cannot unify, just
like tuples of different lengths. The macro changes in one place
(`code/examples/ch07_ex4_fn_pointer_tags.rs`):

```rust
macro_rules! impl_handler {
    ($($A:ident),*) => {
        #[allow(non_snake_case, unused_variables)]
        impl<F, $($A),*> Handler<fn($($A),*)> for F
        where
            F: Fn($($A),*) -> String,
            $($A: FromMessage,)*
        {
            fn call(&self, msg: &Message) -> String {
                $(let $A = $A::from_message(msg);)*
                self($($A),*)
            }
        }
    };
}
```

```text
ada: hi  fn(ch07_ex4_fn_pointer_tags::User, ch07_ex4_fn_pointer_tags::Text)
ada: hi  fn((ch07_ex4_fn_pointer_tags::User, ch07_ex4_fn_pointer_tags::Text))
```

`quote` has the tag `fn(User, Text)`, a pointer to a function of two arguments,
and `quote_pair` has `fn((User, Text))`, a pointer to a function of one argument
that is a pair. The tag is never called and never created; it is only a type,
and a function-pointer type is a convenient way to write "a list of argument
types". Bevy uses this shape, with the return type included (Chapter 11).

### Exercise 5

One `From` impl is enough, because the handler impls already require only
`R: Into<Reply>`, and `Into` comes for free with `From`
(`code/examples/ch07_ex5_result_reply.rs`):

```rust
/// `Ok` becomes whatever `T` becomes; `Err` becomes an error reply.
impl<T: Into<Reply>> From<Result<T, String>> for Reply {
    fn from(result: Result<T, String>) -> Reply {
        match result {
            Ok(value) => value.into(),
            Err(message) => Reply::Error(message),
        }
    }
}

fn divide(Arg(a): Arg<i64>, Arg(b): Arg<i64>) -> Result<String, String> {
    match a.checked_div(b) {
        Some(q) => Ok(format!("{a} / {b} = {q}")),
        None => Err(format!("cannot divide {a} by {b}")),
    }
}
```

```text
!div 7 2   say: 7 / 2 = 3
!div 7 0   error: cannot divide 7 by 0
!div 7     error: missing argument 2
```

The impl does not overlap the other `From` impls of `Reply` (no `Result` is a
`String`, a `&str` or `()`), nor the standard library's `impl<T> From<T> for T`
(a `Result` is not a `Reply`). The third line shows that extraction failures
still come first: the handler never ran.

### Exercise 6

The compiler rejects the function with E0310
(`code/compile_fail/ch07_ex6_stored_tag.rs`):

```rust
/// A handler that remembers its tag.
pub struct Service<H, T> {
    handler: H,
    _tag: PhantomData<fn() -> T>,
}

impl<T, H: Handler<T>> Service<H, T> {
    pub fn call(&self, msg: &mut Message) -> String {
        self.handler.clone().call(msg)
    }
}

pub fn erase<T, H: Handler<T>>(handler: H) -> BoxedHandler {
    let service = Service {
        handler,
        _tag: PhantomData::<fn() -> T>,
    };
    Box::new(move |msg| service.call(msg))
}
```

```text
error[E0310]: the parameter type `T` may not live long enough
  --> compile_fail/ch07_ex6_stored_tag.rs:34:5
   |
34 |     Box::new(move |msg| service.call(msg))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |     |
   |     the parameter type `T` must be valid for the static lifetime...
   |     ...so that the type `T` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
29 | pub fn erase<T: 'static, H: Handler<T>>(handler: H) -> BoxedHandler {
   |               +++++++++
```

`BoxedHandler` is `Box<dyn Fn(&mut Message) -> String>`, and a trait object
type with no lifetime written in a `Box` means `+ 'static`: the boxed value may
contain no borrows. The closure owns `service`, of type `Service<H, T>`, so the
closure's type is `'static` only if `Service<H, T>` is, which requires
`H: 'static` (guaranteed by the supertrait of `Handler`) and `T: 'static`
(not guaranteed). The fix is the one in the `help`: add `T: 'static`. In the
chapter's `command`, the boxed closure captured only the handler, so no such
bound was needed. Axum's `get` requires `T: 'static` because the route it
builds owns a `HandlerService<H, T, S>`, which stores the tag in exactly this
kind of `PhantomData` (Chapter 8).

## Chapter 8 · Inside Axum: Extractors, Markers and the Router

### Exercise 1

`Lines` consumes the body, so it implements `FromRequest`. Writing
`FromRequest<S>` means `FromRequest<S, ViaRequest>`, the body family
(`code/examples/ch08_ex1_lines.rs`):

```rust
/// The non-empty lines of the body. It consumes the request, so it is a
/// `FromRequest` extractor (with the default marker, `ViaRequest`).
struct Lines(Vec<String>);

impl<S: Send + Sync> FromRequest<S> for Lines {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<Self, Infallible> {
        let lines = req.body.lines().filter(|l| !l.trim().is_empty());
        Ok(Lines(lines.map(str::to_string).collect()))
    }
}

async fn count(Method(method): Method, Lines(lines): Lines) -> String {
    format!("{method}: {} lines, last {:?}", lines.len(), lines.last())
}
```

```text
200 POST: 3 lines, last Some("three")
200 POST: 0 lines, last None
```

`Method` comes first, as a parts extractor; `Lines` comes last. Swapping them
would be rejected exactly like `ch08_body_not_last.rs`.

### Exercise 2

The tag is the marker followed by the argument types; the marker is decided by
the last argument (`code/examples/ch08_ex2_tags.rs`):

```rust
async fn f(Method(m): Method, Path(id): Path<u32>) -> String {
    format!("{m} {id}")
}

async fn g(Path(id): Path<u32>, body: String) -> String {
    format!("{id} {body}")
}

async fn h(State(_): State<AppState>) {}

fn main() {
    println!("f      {}", tag_of::<_, AppState, _>(&f));
    println!("g      {}", tag_of::<_, AppState, _>(&g));
    println!("h      {}", tag_of::<_, AppState, _>(&h));
    println!("\"hi\"   {}", tag_of::<_, AppState, _>(&"hi"));
}
```

```text
f      (ViaParts, Method, Path<u32>)
g      (ViaRequest, Path<u32>, String)
h      (ViaParts, State<AppState>)
"hi"   IntoResponseHandler
```

`f` ends with `Path<u32>`, a parts extractor: `ViaParts`. `g` ends with the
body: `ViaRequest`. `h` has one argument, a parts extractor: `ViaParts`. The
string `"hi"` is not a function at all; it is a value handler, whose tag is the
marker `IntoResponseHandler`. The state type, `AppState`, appears in none of the
tags: it is the trait's other parameter.

### Exercise 3

`Token` implements `OptionalFromRequestParts` and nothing else, so it can be
used only as `Option<Token>` (`code/examples/ch08_ex3_optional_token.rs`):

```rust
/// `Authorization: Bearer <token>`
struct Token(String);

impl<S: Send + Sync> OptionalFromRequestParts<S> for Token {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        let Some(value) = parts.header("authorization") else {
            return Ok(None);
        };
        match value.strip_prefix("Bearer ") {
            Some(token) => Ok(Some(Token(token.to_string()))),
            None => Err((StatusCode::BAD_REQUEST, "malformed authorization header")),
        }
    }
}

async fn whoami(token: Option<Token>) -> String {
    match token {
        Some(Token(t)) => format!("token {t}"),
        None => "anonymous".to_string(),
    }
}
```

```text
200 token abc123
200 anonymous
400 malformed authorization header
```

The third request shows the point of the axum 0.8 design: a header that is
present but malformed is a client error, not an anonymous request. To use
`Token` without `Option` as well, implement `FromRequestParts` for it too,
rejecting a missing header.

### Exercise 4

It compiles (`code/examples/ch08_ex4_both_not_last.rs`):

```rust
async fn path_length(Length(n): Length, body: String) -> String {
    format!("path length {n}, body {body:?}")
}
```

```text
200 path length 7, body "hello"
```

`Length` is in the initial segment, where the per-arity impl requires
`FromRequestParts<S>`. That trait has a single impl for `Length`, so there is
nothing to choose. The marker comes from the last argument, `String`, which has
only the `ViaRequest` impl. The ambiguity of `ch08_ambiguous_marker.rs` arises
only when the type with two `FromRequest` impls is the last argument. The value
`7` is the length of the path `/length`.

### Exercise 5

| Expression | Type | What it still knows |
|---|---|---|
| `greet` | the function item type `greet` | `H` (it is `H`), and through its signature, `T` |
| `get(greet)` | `MethodRouter<AppState>` | `S` only |
| `Router::new().route("/", ..)` | `Router<AppState>` | `S` only |
| `.with_state(state)` | `Router` (that is, `Router<()>`) | nothing |

`H` and `T` are last mentioned in the call `get(greet)`, inside
`BoxedIntoRoute::from_handler<H, T>`, which stores a `MakeErasedHandler<H, S>`
(no `T` in its type) behind `dyn ErasedIntoRoute<S>` (no `H` either). The code
of the function pointer `into_route` still knows `T`, but no type does. `S` is
last mentioned in `with_state`, which calls the function pointer with the
state: the pointer builds a `HandlerService<H, T, S>`, the only type in which all
three appear together, and `Route::new` boxes it, erasing all three. The program
`ch08_erasure_steps.rs` prints these types, and the erasure diagram draws the
same steps.

### Exercise 6

Capture an `Arc<Template>` instead of a `Template`. An `Arc` is `Clone` for any
contents (cloning it copies a pointer and increments a count), so the closure is
`Clone` (`code/examples/ch08_ex6_arc_capture.rs`):

```rust
fn app() -> Router {
    let template = Arc::new(Template("hello, {name}".to_string()));
    Router::new().route("/", get(move || async move { template.render() }))
}
```

```text
200 hello, world
200 hello, world
```

Each request clones the closure, which clones the `Arc`; the async block then
owns that clone. The template itself is never copied. Putting the template in
the application state and extracting it with `State` would work too, and is the
better choice when several handlers need it.

## Chapter 9 · Async Handlers, and Actix Web's Variant

### Exercise 1

Each `NotYet { remaining: 1 }` returns `Pending` once and then `Ready`. The first
poll runs the handler until the first `.await` returns `Pending`; the second
poll finishes the first `NotYet` and runs until the second one returns
`Pending`; the third poll finishes the second `NotYet` and the handler. Three
polls, the same number as one `NotYet { remaining: 2 }`
(`code/examples/ch09_ex1_poll_count.rs`):

```rust
async fn handler() -> &'static str {
    NotYet { remaining: 1 }.await;
    NotYet { remaining: 1 }.await;
    "done"
}
```

```text
done after 3 polls
```

### Exercise 2

A `std::sync::MutexGuard` is not `Send`: the standard library's source
(`std/src/sync/poison/mutex.rs`) explains that some platforms require a lock to
be released on the thread that acquired it. In the natural version the guard
`notes` is in scope at the `.await`
(`code/compile_fail/ch09_ex2_guard_across_await.rs`):

```rust
async fn add_note(text: String) -> usize {
    let mut notes = NOTES.lock().unwrap();
    notes.push(text);
    audit().await;
    notes.len()
}
```

```text
error: future cannot be sent between threads safely
  --> compile_fail/ch09_ex2_guard_across_await.rs:23:18
   |
23 |     require_send(add_note(String::new()));
   |                  ^^^^^^^^^^^^^^^^^^^^^^^ future returned by `add_note` is not `Send`
   |
   = help: within `impl Future<Output = usize>`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, Vec<String>>`
note: future is not `Send` as this value is used across an await
  --> compile_fail/ch09_ex2_guard_across_await.rs:15:13
   |
13 |     let mut notes = NOTES.lock().unwrap();
   |         --------- has type `std::sync::MutexGuard<'_, Vec<String>>` which is not `Send`
14 |     notes.push(text);
15 |     audit().await;
   |             ^^^^^ await occurs here, with `mut notes` maybe used later
note: required by a bound in `require_send`
  --> compile_fail/ch09_ex2_guard_across_await.rs:20:29
   |
20 | fn require_send<F: Future + Send>(_: F) {}
   |                             ^^^^ required by this bound in `require_send`
```

The diagnostic has the same structure as the one for `Rc` in the chapter: the
`help` names `MutexGuard<'_, Vec<String>>` as the type that is not `Send`, and
the note points at the line that created it and at the `.await` where it was
still alive. The fix is to end the guard's scope before the `.await`: lock,
push, read the length into a local `usize`, close the block (which unlocks), and
only then call `audit().await`. Holding a lock across an `.await` is a bad idea
even where it compiles, because the task may wait for a long time while every
other task that needs the lock is blocked.

### Exercise 3

`BodyLen` reads the payload through a shared reference and leaves it in place
(`code/examples/ch09_ex3_payload_order.rs`, a compact version of the miniature
with synchronous extraction, since only the order of the calls matters):

```rust
/// The length of the body, if it is still there. It does not take it.
pub struct BodyLen(pub usize);

impl FromRequest for BodyLen {
    fn from_request(payload: &mut Payload) -> Self {
        BodyLen(payload.0.as_ref().map_or(0, String::len))
    }
}
```

```text
(BodyLen, Body): length 5, body "hello"
(Body, BodyLen): length 0, body "hello"
```

With `(BodyLen, Body)`, `BodyLen` runs first and sees the whole body; `Body`
then takes it. With `(Body, BodyLen)`, `Body` takes the payload first and
`BodyLen` finds nothing: length 0. In Actix the order of a handler's arguments
is the order in which extractors see the request, and any extractor that
consumes something changes what the later ones see. axum makes the same
dependence explicit in its types: only the last argument may consume the body.

### Exercise 4

In Actix, `call` only spreads the tuple into a call of the function, so the
future it returns *is* the function's future, `Fut`, a type the impl has as a
parameter. In mini-axum (and axum), `call` must first extract the arguments,
which is itself asynchronous, and convert the result with `into_response`. The
future it returns is therefore a new `async` block that contains the
extraction, the call and the conversion. That block's type is not `Fut`, and it
has no name the impl could write; `impl Future` is not allowed in an associated
type on stable Rust (E0658). So the impl boxes it. Actix moved the extraction
out of the handler, into the service that calls it, and with it the need for a
box.

### Exercise 5

`code/examples/ch09_ex5_api_key.rs`:

```rust
struct ApiKey(String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        let key = parts.header("x-api-key").map(str::to_string);
        NotYet(false).await; // pretend to ask a key store
        match key {
            Some(key) if key.starts_with("k-") => Ok(ApiKey(key)),
            Some(_) => Err((StatusCode::UNAUTHORIZED, "unknown key")),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}

async fn secret(ApiKey(key): ApiKey) -> String {
    format!("hello, holder of {key}")
}
```

```text
401 missing key
401 unknown key
200 hello, holder of k-42
```

The header is read *before* the `.await` and copied into an owned
`Option<String>`, which `ApiKey` needs anyway. The order is a choice, not a
requirement: `&mut Parts` is `Send`, so a version that keeps `parts` across the
`.await` and reads the header afterward compiles too. The rejection type
`(StatusCode, &'static str)` implements `IntoResponse` through mini-axum's impl
for `(StatusCode, R)`, so a failed extraction becomes the response, and `secret`
never runs.

## Chapter 10 · Inside Bevy I: System Parameters and Queries

### Exercise 1

`Bundle::insert` for a tuple inserts its elements from left to right, and a
nested tuple inserts its own elements in the same way, so the components are
inserted in the order `Health(1)`, `Name("x")`, `Health(2)`. `World::insert`
replaces a component the entity already has, so the second `Health` wins
(`code/examples/ch10_ex1_duplicate_component.rs`):

```rust
let mut world = World::new();
let e = world.spawn((Health(1), (Name("x"), Health(2))));
// `Bundle::insert` inserts the elements left to right, depth first, and
// `World::insert` replaces a component the entity already has.
println!("health = {}", world.get::<Health>(e).unwrap().0);
println!("name = {}", world.get::<Name>(e).unwrap().0);
```

```text
health = 2
name = x
```

Nothing in the types prevents the duplicate: `(Health, (Name, Health))` is a
perfectly good bundle as far as the trait impls are concerned. Bevy checks it at
run time instead: in bevy_ecs 0.20.1, `src/bundle/info.rs` panics with
"Bundle {bundle_type_name} has duplicate components" when a bundle's component
types repeat. Silently keeping the last value, as `mini-bevy` does, is the kind
of behavior a real engine avoids.

### Exercise 2

The state remembers when the system last read the clock; the access is a read of
`Clock`, delegated to `Res` as `Reader` does in the chapter
(`code/examples/ch10_ex2_elapsed.rs`):

```rust
struct Elapsed<'w, 's> {
    clock: Res<'w, Clock>,
    last: &'s mut Option<f32>,
}

impl Elapsed<'_, '_> {
    /// Seconds since the previous call (0 the first time).
    fn get(&mut self) -> f32 {
        let now = self.clock.0;
        let elapsed = now - self.last.unwrap_or(now);
        *self.last = Some(now);
        elapsed
    }
}

impl SystemParam for Elapsed<'_, '_> {
    type State = Option<f32>;
    type Item<'w, 's> = Elapsed<'w, 's>;

    fn init_state(_: &mut World) -> Option<f32> {
        None
    }

    fn init_access(_: &Option<f32>, access: &mut Access, world: &World) {
        <Res<Clock> as SystemParam>::init_access(&(), access, world);
    }

    fn get_param<'w, 's>(
        last: &'s mut Option<f32>,
        world: &'w World,
    ) -> Elapsed<'w, 's> {
        let clock = <Res<Clock> as SystemParam>::get_param(&mut (), world);
        Elapsed { clock, last }
    }
}
```

`every_frame` runs every frame and `every_other_frame` calls `get` every other
frame, while `advance` moves the clock by 0.25 seconds per frame:

```text
every_frame: 0.00s since last run
every_frame: 0.25s since last run
every_other_frame: 0.00s since last run
every_frame: 0.25s since last run
every_frame: 0.25s since last run
every_other_frame: 0.50s since last run
```

The first call of each system reports 0, because its state starts as `None`.
After that, each system measures the time since *its own* previous call: 0.25
seconds for one, 0.5 for the other. Two systems, two states.

### Exercise 3

The two lifetimes of `Item<'w, 's>` name the two places an item can borrow from.
A `Local`'s value lives in the parameter's state, which `get_param` receives as
`&'s mut Self::State`. From a borrow for `'s` you can only make references that
last at most `'s`; an item `Local<'w, T>` would claim a borrow for `'w` that
`get_param` has no way to produce, and its body would not compile (the borrow of
the state does not live long enough). The lifetime is not a convention: it is
what the signature of `get_param` makes possible.

The reverse holds for `Res`. Its data lives in the world, which `get_param`
receives as `&'w World`; its state is `()`, which holds nothing to borrow. So
`Res` borrows for `'w`.

Keeping the two apart also says something true about the program. The world is
shared by every system, while the state belongs to one system; a value borrowed
for `'s` can never be confused with data that other systems may also be
borrowing.

### Exercise 4

`Option<&Velocity>` matches every entity, so the first query visits all four,
including the one with neither a name nor a position; a tuple matches only when
every element does, so the second visits the ant and the bee; `&Position` skips
the last entity (`code/examples/ch10_ex4_query_predictions.rs`):

```rust
fn with_optional_velocity(mut query: Query<(Entity, Option<&Velocity>)>) {
    let seen: Vec<_> = query
        .iter_mut()
        .map(|(e, v)| (e.0, v.map(|v| v.0)))
        .collect();
    println!("(Entity, Option<&Velocity>): {seen:?}");
}

fn named_and_moving(mut query: Query<(&Name, &Velocity)>) {
    let seen: Vec<_> = query.iter_mut().map(|(n, v)| (n.0, v.0)).collect();
    println!("(&Name, &Velocity): {seen:?}");
}

fn positions_only(mut query: Query<&Position>) {
    let seen: Vec<_> = query.iter_mut().map(|p| p.0).collect();
    println!("&Position: {seen:?}");
}
```

```text
(Entity, Option<&Velocity>): [(0, Some(1)), (1, None), (2, Some(3)), (3, Some(9))]
(&Name, &Velocity): [("ant", 1), ("bee", 3)]
&Position: [0, 5, 1]
```

### Exercise 5

`Has<T>` uses the same fetch as `&T` but turns each slot into a `bool`, and
every entity matches (`code/examples/ch10_ex5_has.rs`):

```rust
struct Has<T>(PhantomData<T>);

impl<T: Component> QueryData for Has<T> {
    // The column is borrowed to look at which slots are filled.
    type Fetch<'w> = Option<Ref<'w, Vec<Option<T>>>>;
    type Item<'f>
        = bool
    where
        Self: 'f;

    fn init_access(access: &mut Access) {
        // A shared borrow of the column: register it as a read.
        access.add_component_read::<T>();
    }

    fn fetch(world: &World) -> Self::Fetch<'_> {
        world.column::<T>()
    }

    fn iter<'f>(fetch: &'f mut Self::Fetch<'_>, n: usize) -> FetchIter<'f, bool>
    where
        Self: 'f,
    {
        // Every entity matches; the item is whether its slot is filled.
        let filled: Box<dyn Iterator<Item = bool> + 'f> = match fetch {
            Some(column) => Box::new(column.iter().map(Option::is_some)),
            None => Box::new(iter::empty()),
        };
        Box::new(filled.chain(iter::repeat(false)).take(n).map(Some))
    }
}
```

```rust
fn report(mut query: Query<(&Name, Has<Frozen>)>) {
    for (name, frozen) in &mut query {
        println!("{}: frozen = {frozen}", name.0);
    }
}
```

```text
lake: frozen = true
river: frozen = false
pond: frozen = true
```

Should it register an access? In `mini-bevy`, yes: `fetch` takes a shared
borrow of the column, so another parameter that borrows the same column mutably
would make the `RefCell` panic; registering a read lets the access check report
the conflict at initialization instead. Bevy's `Has<T>` (bevy_ecs 0.20.1,
`src/query/fetch.rs`) is different: Bevy knows from its storage metadata which
entities have a component without reading the component itself, and the
documentation of `Has` points out that a query using it does not actually access
the component's data, so it does not conflict with a query that writes `T`. The
difference comes from the storage, not from the trait: the same `QueryData`
shape fits both.

## Chapter 11 · Inside Bevy II: From Functions to Schedules

### Exercise 1

`scaled` takes an input, so its `SystemParamFunction` tag is the
`HasSystemInput` pair, with `In<u32>` as the first type of the function pointer;
the closure's body is an assignment, so it returns `()`, which `type_name`
leaves out of a function-pointer type (`code/examples/ch11_ex1_markers.rs`):

```rust
println!("scaled:  {}", tag_of(&scaled));
println!("closure: {}", tag_of(&|mut s: ResMut<Score>| s.0 += 1));
```

```text
scaled:  (IsFunctionSystem, (HasSystemInput, fn(In<u32>, Res<'_, Time>) -> u32))
closure: (IsFunctionSystem, fn(ResMut<'_, Score>))
```

### Exercise 2

With thirteen parameters, no impl of `SystemParamFunction` applies, so neither
does any impl of `IntoSystem` (`code/compile_fail/ch11_ex2_thirteen.rs`):

```rust
#[allow(clippy::too_many_arguments)]
fn thirteen(
    _: Local<u8>,
    _: Local<u16>,
    _: Local<u32>,
    _: Local<u64>,
    _: Local<i8>,
    _: Local<i16>,
    _: Local<i32>,
    _: Local<i64>,
    _: Local<bool>,
    _: Local<char>,
    _: Local<String>,
    _: Local<f32>,
    _: Local<f64>,
) {
}

pub fn caller(world: &mut World) {
    world.run_system_once(thirteen);
}
```

```text
error[E0277]: the trait bound `fn(Local<'a, u8>, Local<'b, u16>, Local<'c, u32>, Local<'d, u64>, Local<'e, i8>, Local<'f, i16>, Local<'g, i32>, Local<'h, i64>, Local<'i, bool>, Local<'j, char>, Local<'k, String>, Local<'l, f32>, Local<'m, f64>) {thirteen}: IntoSystem<(), _, _>` is not satisfied
   --> compile_fail/ch11_ex2_thirteen.rs:26:27
    |
 26 |     world.run_system_once(thirteen);
    |           --------------- ^^^^^^^^ unsatisfied trait bound
    |           |
    |           required by a bound introduced by this call
    |
    = help: the trait `IntoSystem<(), _, _>` is not implemented for fn item `fn(Local<'a, u8>, Local<'b, u16>, Local<'c, u32>, Local<'d, u64>, Local<'e, i8>, Local<'f, i16>, Local<'g, i32>, Local<'h, i64>, Local<'i, bool>, Local<'j, char>, Local<'k, String>, Local<'l, f32>, Local<'m, f64>) {thirteen}`
note: required by a bound in `system::<impl World>::run_system_once`
   --> crates/mini-bevy/src/system.rs:357:22
    |
353 | impl World {
354 |     /// Initialize and run a system once.
355 |     pub fn run_system_once<Out, M>(
356 |         &mut self,
357 |         system: impl IntoSystem<(), Out, M>,
    |                      ^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `system::<impl World>::run_system_once`
```

As in the chapter, the error names the outer trait, `IntoSystem<(), _, _>`, and
the whole function type; it does not mention the arity. You have to know that
the impls stop at twelve.

The fix uses the tuple impl of Chapter 10: a tuple of parameters is one
parameter, so the thirteen parameters can be grouped into two arguments
(`code/examples/ch11_ex2_grouped.rs`):

```rust
#[allow(clippy::type_complexity)]
fn thirteen(
    small: (
        Local<u8>,
        Local<u16>,
        Local<u32>,
        Local<u64>,
        Local<i8>,
        Local<i16>,
    ),
    large: (
        Local<i32>,
        Local<i64>,
        Local<bool>,
        Local<char>,
        Local<String>,
        Local<f32>,
        Local<f64>,
    ),
) {
    let (mut a, ..) = small;
    let (.., mut g) = large;
    *a += 1;
    *g += 0.5;
    println!("a = {}, g = {}", *a, *g);
}
```

```text
a = 1, g = 0.5
```

Bevy users do the same when they reach Bevy's limit of sixteen, or they define a
parameter with `#[derive(SystemParam)]` that bundles several of them.

### Exercise 3

It still does not compile (`code/compile_fail/ch11_ex3_one_bound_direct_call.rs`):

```rust
impl<Func, P0: SystemParam, P1: SystemParam> ParamFunction<fn(P0, P1)> for Func
where
    for<'a> &'a mut Func: FnMut(SystemParamItem<P0>, SystemParamItem<P1>),
{
    type Param = (P0, P1);
    fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
        let (p0, p1) = param;
        self(p0, p1)
    }
}
```

```text
error[E0618]: expected function, found `&mut Func`
  --> compile_fail/ch11_ex3_one_bound_direct_call.rs:19:9
   |
17 |     fn run(&mut self, param: SystemParamItem<'_, '_, (P0, P1)>) {
   |            --------- `self` has type `&mut Func`
18 |         let (p0, p1) = param;
19 |         self(p0, p1)
   |         ^^^^--------
   |         |
   |         call expression requires function
```

With a single bound there are not "multiple impls of `FnMut`" to choose from,
and the direct call is rejected all the same; in `ch11_bound_on_func`, with two
bounds written on `Func`, it is accepted. So with rustc 1.100.1 what decides is
where the bound is written, not how many there are: the compiler does not use a
`where` clause about `&'a mut Func` to treat a value of type `&mut Func` as
callable. Bevy's comment says "potentially", and the experiments refine its
guess. The helper works in both cases because it moves the question from "can I
call this value?" to "does this value satisfy `impl FnMut(..)`?", which the
`where` clause answers.

### Exercise 4

The reads and writes are: `regenerate` writes `Health`; `repair` writes `Armor`;
`harden` reads `Health` and `Difficulty` and writes `Armor`; `count` reads
`Health` and writes `Stats`; `tune` writes `Difficulty` and reads `Stats`. Going
down the list: `repair` joins `regenerate` (different components); `harden`
conflicts with both (it reads `Health`, writes `Armor`), so it starts batch 1;
`count` only reads `Health`, which `harden` also only reads, and writes `Stats`,
which `harden` does not touch, so it joins; `tune` writes `Difficulty`, which
`harden` reads, so it starts batch 2 (`code/examples/ch11_ex4_predict_batches.rs`):

```rust
let mut schedule = Schedule::new();
schedule.add_systems((regenerate, repair, harden, count, tune));
schedule.initialize(&mut world);
for (i, batch) in schedule.batches().iter().enumerate() {
    println!("batch {i}: {}", batch.join(" | "));
}
```

```text
batch 0: regenerate | repair
batch 1: harden | count
batch 2: tune
```

### Exercise 5

A condition is any system that returns `bool`, so an exclusive function works in
`mini-bevy` (`code/examples/ch11_ex5_exclusive_condition.rs`):

```rust
/// A condition is any system that returns `bool`, exclusive ones included.
fn below_cap(world: &mut World) -> bool {
    world.resource::<Score>().0 < 3
}

fn add_point(mut score: ResMut<Score>) {
    score.0 += 1;
}
```

```text
after run 1: score = 1
after run 2: score = 2
after run 3: score = 3
after run 4: score = 3
after run 5: score = 3
```

Bevy 0.20 would reject it. `run_if` requires `SystemCondition<M>`, which is
implemented for `F: IntoSystem<In, bool, Marker, System: ReadOnlySystem>`
(`src/schedule/condition.rs`), and a `FunctionSystem` is a `ReadOnlySystem` only
when its parameters are `ReadOnlySystemParam` (`src/system/function_system.rs`).
`&World` is one (`unsafe impl<'w> ReadOnlySystemParam for &'w World` in
`src/system/system_param.rs`); `&mut World` is not. In Bevy you would write
`fn below_cap(world: &World) -> bool`, or more simply
`fn below_cap(score: Res<Score>) -> bool`. A condition that could write would
make the result of a schedule depend on when conditions are evaluated, which is
why Bevy forbids it in the types; `mini-bevy` does not check it.

## Chapter 12 · Named Overload Sets

### Exercise 1

Neither clause is the unique candidate for the literal `300`: both `u8` and
`u16` are integers. The compiler postpones the choice, nothing else decides
the literal's type, and the fallback makes it an `i32`, for which there is no
clause (`code/compile_fail/ch12_ex1_two_unsigned.rs`):

```rust
overload! {
    pub fn pick {
        (n: u8) -> &'static str { "u8" }
        (n: u16) -> &'static str { "u16" }
    }
}

pub fn caller() -> &'static str {
    ov!(pick(300))
}
```

```text
error[E0277]: `pick` has no overload for the arguments `(i32,)`
  --> compile_fail/ch12_ex1_two_unsigned.rs:15:5
   |
15 |     ov!(pick(300))
   |     ^^^^^^^^^^^^^^
   |     |
   |     no overload of `pick` takes these arguments
   |     required by a bound introduced by this call
   |
```

Note that the error does not mention that `300` would not fit in a `u8`: the
call fails before the value matters. To call the `u16` clause, give the literal
a suffix, `ov!(pick(300u16))`, or a type through a variable,
`let n: u16 = 300; ov!(pick(n))`.

### Exercise 2

A clause can take a reference. The impl header becomes
`impl Overload<(&Circle,)> for area`, with an elided lifetime, which makes the
impl generic over the lifetime of the borrow; no lifetime parameter needs to be
written (`code/examples/ch12_ex2_borrowed_clause.rs`):

```rust
overload! {
    pub fn area {
        (c: Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
        (c: &Circle) -> f64 { std::f64::consts::PI * c.r * c.r }
    }
}

fn main() {
    let c = Circle { r: 2.0 };
    let borrowed = ov!(area(&c));
    println!("{borrowed:.3} {c:?}"); // `c` is still ours
    let moved = ov!(area(c));
    println!("{moved:.3}");
}
```

```text
12.566 Circle { r: 2.0 }
12.566
```

`c` is printed after the borrowed call, so it was not moved; the last call
moves it into the `Circle` clause. The two clauses do not overlap: `Circle` and
`&Circle` are different types.

### Exercise 3

`map` requires a closure, `FnMut(&str) -> U`, and the set only implements
`Overload` (`code/compile_fail/ch12_ex3_map_set.rs`):

```rust
pub fn caller() -> [String; 2] {
    ["a", "b"].map(describe)
}
```

```text
error[E0277]: expected an `FnMut(&str)` closure, found `describe`
   --> compile_fail/ch12_ex3_map_set.rs:14:20
    |
 14 |     ["a", "b"].map(describe)
    |                --- ^^^^^^^^ expected an `FnMut(&str)` closure, found `describe`
    |                |
    |                required by a bound introduced by this call
    |
help: the trait `FnMut(&str)` is not implemented for `describe`
   --> compile_fail/ch12_ex3_map_set.rs:6:1
    |
  6 | / overload! {
  7 | |     pub fn describe {
  8 | |         (s: &str) -> String { format!("str {s:?}") }
  9 | |     }
 10 | | }
    | |_^
```

The message, "expected an `FnMut(&str)` closure, found `describe`", says
exactly that. (The rest of the diagnostic, omitted, points at the bound on
`map` in the standard library.) An adapter that picks one clause and wraps it
in a closure bridges the two worlds (`code/examples/ch12_ex3_as_fn.rs`):

```rust
/// The clause of `set` for one argument of type `A`, as a closure.
fn as_fn<S, A>(set: S) -> impl Fn(A) -> S::Output
where
    S: Overload<(A,)>,
{
    move |a| set.call((a,))
}

fn main() {
    println!("{:?}", ["a", "b"].map(as_fn(describe)));
    println!("{:?}", [1, 2].map(as_fn(describe)));
}
```

```text
["str \"a\"", "str \"b\""]
["int 1", "int 2"]
```

`as_fn(describe)` is a different closure for each argument type: the type `A`
is inferred from what `map` passes to it, and the bound `S: Overload<(A,)>`
selects the clause.

### Exercise 4

The two impls are `impl<T> Trait<(T,)> for Stack<T>` and
`impl<T> Trait<(Vec<T>,)> for Stack<T>`. For them to overlap, some `Stack<X>`
would need `(X,)` and `(Vec<X>,)` to be the same tuple, that is `X = Vec<X>`,
a type that would contain itself. No such type exists, so the compiler accepts
both impls (`code/examples/ch12_ex4_stack.rs`):

```rust
#[overloads]
impl<T> Stack<T> {
    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn push(&mut self, items: Vec<T>) {
        self.items.extend(items);
    }
}
```

```text
[1, 2, 3]
[[1, 2]]
```

On a `Stack<Vec<u8>>`, the argument `vec![1, 2]` is a `Vec<{integer}>`. The
clause `(T,)` needs a `Vec<u8>`, which fits; the clause `(Vec<T>,)` needs a
`Vec<Vec<u8>>`, which does not. So the vector is pushed as *one* item: the
output is `[[1, 2]]`. A good reason to give the two methods different names
after all, if your users will put vectors in stacks.

### Exercise 5

Give single shapes a trait of their own and write one generic clause for every
type that implements it. Other crates implement the trait for their own types,
which the orphan rule allows because the type is the trait's `Self`
(`code/examples/ch12_ex5_open_set.rs`, where a module stands for the other
crate):

```rust
/// Implement this for your type to make it an argument of `area`.
pub trait HasArea {
    fn area(&self) -> f64;
}

#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub struct area;

/// One argument: anything with an area. Other crates implement `HasArea` for
/// their own types, which the orphan rule allows.
impl<T: HasArea> Overload<(T,)> for area {
    type Output = f64;
    fn call(&self, (shape,): (T,)) -> f64 {
        shape.area()
    }
}

/// Two arguments: width and height. A different arity cannot overlap.
impl Overload<(f64, f64)> for area {
    type Output = f64;
    fn call(&self, (w, h): (f64, f64)) -> f64 {
        w * h
    }
}

mod other_crate {
    pub struct Square(pub f64);

    impl super::HasArea for Square {
        fn area(&self) -> f64 {
            self.0 * self.0
        }
    }
}

fn main() {
    println!("{}", ov!(area(other_crate::Square(3.0))));
    println!("{}", ov!(area(2.0, 4.5)));
}
```

```text
9
9
```

The two-argument clause cannot overlap the generic one: their tuples have
different lengths. Concrete one-argument clauses are still possible for types
that do not implement `HasArea`, for example `(f32,)`: `HasArea` belongs to our
crate, so the compiler knows that `f32` does not implement it, and the orphan
rule guarantees that no other crate can add that impl (the crate-local
negative reasoning of Chapter 6). What you cannot have is both, for one type:
a concrete clause and an impl of `HasArea`, which would make two clauses apply.

This is the split that axum and Bevy use: the tuple-keyed trait is closed and
written by the library; the per-argument trait is open, and that is where users
extend the framework.

## Chapter 13 · Generating the Impls: Declarative and Procedural Macros

### Exercise 1

The macro emits the impl for the current prefix *before* recursing, so the
impls come out from the shortest to the longest: `impl_describe!()`,
`impl_describe!(A)`, `impl_describe!(A, B)`, `impl_describe!(A, B, C)`.

With `[] A B A`, the first three impls are fine, but the last one has the
generic parameters `<A, B, A>`. The macro does not check its names, so the
error comes from the compiler, about the generated impl
(`code/compile_fail/ch13_ex1_repeated_name.rs`, which declares a trait and the
two macros):

```rust
impl_every_prefix!([] A B A);
```

```text
error[E0403]: the name `A` is already used for a generic parameter in this item's generic parameters
  --> compile_fail/ch13_ex1_repeated_name.rs:30:27
   |
30 | impl_every_prefix!([] A B A);
   |                       -   ^ already used
   |                       |
   |                       first use of `A`
```

The labels point at the two `A`s in the invocation, not inside the macro:
generated code that copies a token keeps that token's span, so the error lands
where the name was written.

### Exercise 2

One impl per arity, with the bound `Into<f64>` on every element, and a body that
adds the elements with a repetition (`code/examples/ch13_ex2_sum.rs`):

```rust
trait SumF64 {
    fn sum_f64(self) -> f64;
}

macro_rules! impl_sum {
    ($($T:ident),*) => {
        #[allow(non_snake_case)]
        impl<$($T: Into<f64>),*> SumF64 for ($($T,)*) {
            fn sum_f64(self) -> f64 {
                let ($($T,)*) = self;
                0.0 $(+ $T.into())*
            }
        }
    };
}

all_tuples!(impl_sum, 0, 8, T);

fn main() {
    println!("{}", ().sum_f64());
    println!("{}", (1u8, 2.5f32, 3i32, 0.25f64).sum_f64());
}
```

```text
0
6.75
```

`0.0 $(+ $T.into())*` expands to `0.0` for the empty tuple and to
`0.0 + T0.into() + T1.into()` for two elements: starting from `0.0` avoids
treating the first element specially. The type of each `into()` comes from the
bound: inside the impl, `T0: Into<f64>` is what the compiler knows about `T0`,
and it uses that bound to resolve the call, so each term is an `f64`.

### Exercise 3

With four names, every element is a group `(A0, a0, B0, b0)`: a type and a
variable for the element of each tuple (`code/examples/ch13_ex3_zip.rs`):

```rust
trait Zip<Other> {
    type Out;
    fn zip(self, other: Other) -> Self::Out;
}

macro_rules! impl_zip {
    ($(($A:ident, $a:ident, $B:ident, $b:ident)),*) => {
        impl<$($A,)* $($B,)*> Zip<($($B,)*)> for ($($A,)*) {
            type Out = ($(($A, $B),)*);
            fn zip(self, other: ($($B,)*)) -> Self::Out {
                let ($($a,)*) = self;
                let ($($b,)*) = other;
                ($(($a, $b),)*)
            }
        }
    };
}

// impl_zip!((A0, a0, B0, b0), (A1, a1, B1, b1), ...)
all_tuples!(impl_zip, 0, 6, A, a, B, b);

fn main() {
    println!("{:?}", (1, 'x', "s").zip((2.0, true, [3])));
}
```

```text
((1, 2.0), ('x', true), ("s", [3]))
```

The trait takes the other tuple as a type parameter, `Zip<Other>`, and the impl
for arity `n` is `Zip<(B0, .., Bn-1)> for (A0, .., An-1)`: the two tuples must
have the same length, because only impls with equal lengths exist.

### Exercise 4

`Debug` is implemented for tuples of up to twelve elements whose elements are
`Debug`, and a 12-tuple is `Debug`, so a pair of a 12-tuple and a number is
too. An array has no limit on its length (`code/examples/ch13_ex4_thirteen.rs`):

```rust
fn main() {
    // Nest: a 2-tuple whose first element is a 12-tuple.
    let nested = ((1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12), 13);
    println!("{nested:?}");

    // Or use a type with no arity limit.
    let array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
    println!("{array:?}");
}
```

```text
((1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12), 13)
[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]
```

Arrays need elements of one type. For thirteen values of different types,
nesting tuples or defining a struct with `#[derive(Debug)]` are the options.

### Exercise 5

With three names, each element is a group of three identifiers, and each
invocation lists the elements of one arity (`code/examples/ch13_ex5_three_names.rs`):

```rust
macro_rules! show {
    ($($input:tt)*) => {
        println!("show!({})", stringify!($($input)*));
    };
}

fn main() {
    all_tuples!(show, 1, 2, A, B, C);
}
```

```text
show!((A0, B0, C0))
show!((A0, B0, C0), (A1, B1, C1))
```

`stringify!` turns tokens into a string literal at compile time, which makes it
a convenient way to see what a macro passes to another macro.

## Chapter 14 · A Reusable Extractor Framework

### Exercise 1

`Need<K>` is `Opt<K>` without the default: a missing option is an error
(`code/examples/ch14_ex1_required.rs`, which has a smaller command-line context
with only options):

```rust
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
```

```text
serving on port 8080
error: --port is required
error: --port: cannot parse "http"
```

The program calls `serve` with three option sets: a valid port, no port, and a
port that does not parse. `ok_or_else` builds the message only when the option
is missing, and the `?` returns it as the output of the whole call.

### Exercise 2

A delivery carries one event, so `On<Joined>` and `On<Left>` can never both
succeed: the subscriber that takes both never runs. The way to say "either" is a
single event type with variants (`code/examples/ch14_ex2_two_events.rs`, which
uses an output of `Option<String>`, `None` meaning "not for me"):

```rust
/// Both at once: never.
fn both(On(Joined(a)): On<Joined>, On(Left(b)): On<Left>) -> String {
    format!("{a} joined and {b} left")
}

/// Either: one event type that is an enum.
#[derive(Clone)]
enum Presence {
    Joined(&'static str),
    Left(&'static str),
}

fn either(On(p): On<Presence>) -> String {
    match p {
        Presence::Joined(who) => format!("{who} joined"),
        Presence::Left(who) => format!("{who} left"),
    }
}

fn main() {
    let deliver = |event: Box<dyn Any>| Delivery { event };
    println!("{:?}", both.call(&mut deliver(Box::new(Joined("Ada")))));
    println!("{:?}", both.call(&mut deliver(Box::new(Left("Bob")))));
    println!(
        "{:?}",
        either.call(&mut deliver(Box::new(Presence::Joined("Ada"))))
    );
    println!(
        "{:?}",
        either.call(&mut deliver(Box::new(Presence::Left("Bob"))))
    );
}
```

```text
None
None
Some("Ada joined")
Some("Bob left")
```

Extractors combine with *and*: a handler runs when all of them succeed. *Or*
must live inside one extractor or one type, here the enum `Presence`. The
handlers return a plain `String`, which the standard library's `From<T>` impl
for `Option<T>` turns into `Some`.

### Exercise 3

Store each service as `Arc<dyn Any + Send + Sync>`. `Arc` has a method
`downcast` for exactly that type, which turns it into an `Arc<T>` when the
service has type `T`; cloning the `Arc` first leaves the container's copy in
place (`code/examples/ch14_ex3_shared.rs`):

```rust
#[derive(Default)]
pub struct Container {
    services: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl Container {
    /// Any `T` will do: it is stored behind an `Arc`, not cloned.
    fn provide<T: Send + Sync + 'static>(&mut self, service: T) {
        self.services.insert(TypeId::of::<T>(), Arc::new(service));
    }
}

extractor_framework! {
    context   = Container;
    output    = String;
    extractor = FromContainer;
    handler   = Injectable;
}

/// A shared handle to the service of type `T`.
pub struct Shared<T>(pub Arc<T>);

impl<T: Send + Sync + 'static> FromContainer for Shared<T> {
    fn extract(c: &mut Container) -> Result<Self, String> {
        c.services
            .get(&TypeId::of::<T>())
            // `Arc<dyn Any + Send + Sync>` can be downcast to `Arc<T>`.
            .and_then(|service| Arc::clone(service).downcast::<T>().ok())
            .map(Shared)
            .ok_or_else(|| format!("no service of type {}", type_name::<T>()))
    }
}
```

```text
no service of type ch14_ex3_shared::Visits
visit #1
visit #2
```

`Visits` holds a `Mutex` and is not `Clone`, yet it can be injected, and every
call sees the same counter. The `downcast` cannot actually fail: the map is
keyed by `TypeId::of::<T>()`, so the service stored under that key has type
`T`. Its `Result` is turned into an `Option` with `ok()` only so that the lookup
and the downcast share one error message.

### Exercise 4

The test's context records what was built; a fixture can build another fixture
by calling its `extract` (`code/examples/ch14_ex4_fixtures.rs`):

```rust
/// The context: a log of the fixtures built for the current test.
#[derive(Default)]
pub struct TestCtx {
    built: Vec<&'static str>,
}

/// The output: pass or fail.
pub type Verdict = Result<(), String>;

extractor_framework! {
    context   = TestCtx;
    output    = Verdict;
    extractor = Fixture;
    handler   = TestFn;
}

pub struct TempDir(String);

impl Fixture for TempDir {
    fn extract(ctx: &mut TestCtx) -> Result<Self, Verdict> {
        ctx.built.push("TempDir");
        Ok(TempDir("/tmp/test-1".to_string()))
    }
}

/// A fixture built from another fixture.
pub struct Database(String);

impl Fixture for Database {
    fn extract(ctx: &mut TestCtx) -> Result<Self, Verdict> {
        let TempDir(dir) = TempDir::extract(ctx)?;
        ctx.built.push("Database");
        Ok(Database(format!("{dir}/db.sqlite")))
    }
}

fn run_test<T, H: TestFn<T>>(name: &str, test: H) {
    let mut ctx = TestCtx::default();
    let verdict = test.call(&mut ctx);
    println!("{name}: {verdict:?} (built: {})", ctx.built.join(", "));
}
```

```text
no fixtures: Ok(()) (built: )
uses a dir: Ok(()) (built: TempDir)
uses a database: Err("cannot open /tmp/test-1/db.sqlite") (built: TempDir, Database)
```

Each test gets a fresh context, so fixtures are built per test. The third test
shows the dependency: asking for a `Database` built a `TempDir` first.

### Exercise 5

A generic function whose bounds mention only the result type asks the narrower
question (`code/compile_fail/ch14_ex5_check_output.rs`, with the same context
and extractor as the chapter's examples):

```rust
/// Compiles only if `f`, a one-argument function, returns something that
/// converts into the output.
fn assert_output<F, A, R>(_: &F)
where
    F: FnOnce(A) -> R,
    R: Into<String>,
{
}

fn double(N(n): N) -> i64 {
    2 * n
}

pub fn check() {
    assert_output(&double);
}
```

```text
error[E0277]: the trait bound `String: From<i64>` is not satisfied
  --> compile_fail/ch14_ex5_check_output.rs:40:5
   |
40 |     assert_output(&double);
   |     ^^^^^^^^^^^^^^^^^^^^^^ the trait `From<i64>` is not implemented for `String`
   |
   = help: `String` implements trait `From<T>`:
             From<&String>
             From<&mut str>
             From<&str>
             From<Box<str>>
             From<Cow<'_, str>>
             From<char>
   = note: required for `i64` to implement `Into<String>`
note: required by a bound in `assert_output`
  --> compile_fail/ch14_ex5_check_output.rs:31:8
   |
28 | fn assert_output<F, A, R>(_: &F)
...
31 |     R: Into<String>,
   |        ^^^^^^^^^^^^ required by this bound in `assert_output`
```

The error now names the real problem: `i64` does not convert into `String`
because `String` has no `From<i64>` impl, and the `help` lists the conversions
that do exist. Like `assert_extractor`, the helper costs nothing at run time.
A version for every arity would need one helper per arity, which is, once more,
a job for a macro.

## Chapter 15 · Beyond the Arity Cap: Currying and Heterogeneous Lists

### Exercise 1

The extractor trait and the handler trait both return a `Result`, and the step
impl uses `?` after extracting its argument
(`code/examples/ch15_ex1_fallible_curried.rs`):

```rust
pub trait FromCtx: Sized {
    fn from_ctx(ctx: &mut Ctx) -> Result<Self, String>;
}

pub struct Int(pub i64);

impl FromCtx for Int {
    fn from_ctx(ctx: &mut Ctx) -> Result<Int, String> {
        let value = *ctx
            .args
            .get(ctx.next)
            .ok_or_else(|| format!("missing argument #{}", ctx.next + 1))?;
        ctx.next += 1;
        Ok(Int(value))
    }
}

/// Accepts only positive numbers.
pub struct Positive(pub i64);

impl FromCtx for Positive {
    fn from_ctx(ctx: &mut Ctx) -> Result<Positive, String> {
        let Int(value) = Int::from_ctx(ctx)?;
        if value > 0 {
            Ok(Positive(value))
        } else {
            Err(format!("{value} is not positive"))
        }
    }
}

pub struct Done;
pub struct More<M>(PhantomData<M>);

pub trait Curried<M> {
    fn run(self, ctx: &mut Ctx) -> Result<i64, String>;
}

impl<R: Into<i64>> Curried<Done> for R {
    fn run(self, _: &mut Ctx) -> Result<i64, String> {
        Ok(self.into())
    }
}

impl<F, A, G, M> Curried<More<(A, M)>> for F
where
    F: FnOnce(A) -> G,
    A: FromCtx,
    G: Curried<M>,
{
    fn run(self, ctx: &mut Ctx) -> Result<i64, String> {
        let a = A::from_ctx(ctx)?; // the first failure ends the call
        self(a).run(ctx)
    }
}
```

With `let ratio = |Int(a)| move |Positive(b)| a / b;` the program prints:

```text
Ok(5)
Err("0 is not positive")
Err("missing argument #2")
```

When a step fails, `?` returns before `self(a)` is called, so the closures after
the failed step are never even created: with `[10, 0]`, the outer closure ran
(it received the 10), and the inner closure that would have divided by zero
never ran. That is the same early return as the per-arity impls of Chapter 7,
one level at a time.

### Exercise 2

One `More` per argument, in the order of the arguments, with the extractor type
first in each pair and `Done` at the end:
`More<(Remaining, More<(Int, More<(Int, Done)>)>)>`. The program
`code/examples/ch15_ex2_predict_tag.rs` checks it:

```rust
let handler = |Remaining(r)| move |Int(a)| move |Int(b)| a + b + r;
println!("{}", tag_of(&handler));
```

```text
More<(Remaining, More<(Int, More<(Int, Done)>)>)>
```

### Exercise 3

The helper trait moves one element at a time from the front of `Self` to the
front of the accumulator; when `Self` is empty, the accumulator holds the
reversed list (`code/examples/ch15_ex3_reverse.rs`):

```rust
/// Move the elements of `Self`, one by one, onto the front of `Acc`.
pub trait ReverseOnto<Acc> {
    type Output;
    fn reverse_onto(self, acc: Acc) -> Self::Output;
}

/// Nothing left to move: the accumulator is the answer.
impl<Acc> ReverseOnto<Acc> for HNil {
    type Output = Acc;
    fn reverse_onto(self, acc: Acc) -> Acc {
        acc
    }
}

/// Move the head onto the accumulator, then continue with the tail.
impl<H, T, Acc> ReverseOnto<Acc> for HCons<H, T>
where
    T: ReverseOnto<HCons<H, Acc>>,
{
    type Output = T::Output;
    fn reverse_onto(self, acc: Acc) -> Self::Output {
        self.1.reverse_onto(HCons(self.0, acc))
    }
}

/// Reversing is moving everything onto the empty list.
pub fn reverse<L: ReverseOnto<HNil>>(list: L) -> L::Output {
    list.reverse_onto(HNil)
}
```

```text
HCons(3.0, HCons("two", HCons(1, HNil)))
HCons<f64, HCons<&str, HCons<i32, HNil>>>
```

Note the bound on the step impl: `T: ReverseOnto<HCons<H, Acc>>`. The
accumulator grows by one element at every step, and the compiler computes its
type the same way, so `Output` is the exact type of the reversed list.

### Exercise 4

`rest()` extracts a one-element list holding the remaining segments, and moves
the cursor to the end (`code/examples/ch15_ex4_rest_filter.rs`, which repeats
the mini-warp and adds this filter):

```rust
/// Extract every segment not matched yet; it always succeeds.
pub struct Rest;

pub fn rest() -> Rest {
    Rest
}

impl Filter for Rest {
    type Extract = HList![Vec<String>];
    fn filter(&self, route: &mut Route) -> Option<Self::Extract> {
        let rest = route.segments[route.next..].to_vec();
        route.next = route.segments.len();
        Some(hlist![rest])
    }
}
```

```rust
let endpoints =
    vec![endpoint(path("files").and(rest()).and(end()).map(
        |parts: Vec<String>| format!("file {}", parts.join("/")),
    ))];
for uri in ["/files/docs/book/ch15.md", "/files", "/other"] {
    println!("{uri:<26} -> {}", serve(&endpoints, uri));
}
```

```text
/files/docs/book/ch15.md   -> file docs/book/ch15.md
/files                     -> file 
/other                     -> 404 not found
```

Because `rest()` marks every segment as matched, `end()` after it always
succeeds; `/files` with nothing after it gives an empty `Vec`.

### Exercise 5

In warp 0.4.4, `FilterBase` declares `type Extract: Tuple;`: whatever a filter
extracts must be a tuple. `And` converts both tuples to lists, combines them
(with no limit), and converts the result back with `HList::flatten`, which is
implemented only for the lists that correspond to tuples. Those impls, and the
`Tuple` impls, are generated by the `generics!` macro in `src/generic.rs` for
`T1` to `T16`. A list of seventeen values has no `Tuple` type to flatten into,
so the bound on `and` cannot be satisfied. The same macro generates `Func` for
functions of up to sixteen arguments, so `map` has the same limit.

## Chapter 16 · Why It Works: Traits as a Logic Program

### Exercise 1

The pair dictionary holds the two component dictionaries and calls into them;
the constructor takes two dictionaries and returns one
(`code/examples/ch16_ex1_pair_dictionary.rs`):

```rust
/// The dictionary for `(A, B)`: it needs both component dictionaries, so it
/// holds them, and its methods call into them.
pub struct PairDict<'d, A, B> {
    first: &'d ShapeDict<A>,
    second: &'d ShapeDict<B>,
}

impl<A, B> PairDict<'_, A, B> {
    fn area(&self, pair: &(A, B)) -> f64 {
        (self.first.area)(&pair.0) + (self.second.area)(&pair.1)
    }
    fn name(&self, pair: &(A, B)) -> String {
        format!(
            "{} and {}",
            (self.first.name)(&pair.0),
            (self.second.name)(&pair.1)
        )
    }
}

/// The dictionary constructor: two dictionaries in, one out.
fn pair_dict<'d, A, B>(
    first: &'d ShapeDict<A>,
    second: &'d ShapeDict<B>,
) -> PairDict<'d, A, B> {
    PairDict { first, second }
}
```

```text
circle and square of total area 7
```

This is what `impl<A: Shape, B: Shape> Shape for (A, B)` means in the dictionary
view: a rule with two premises is a function that needs two dictionaries.

### Exercise 2

The new rule has one premise, so the proof of `Option<Vec<i32>>` is a chain of
three lines (`code/examples/ch16_ex2_option_rule.rs`):

```rust
impl<T: Show> Show for Option<T> {
    fn proof(depth: usize, lines: &mut Vec<String>) {
        step::<Self>(depth, "Show(Option<T>) if Show(T)", lines);
        T::proof(depth + 1, lines);
    }
}
```

```text
Show(Option<Vec<i32>>)       by Show(Option<T>) if Show(T)
  Show(Vec<i32>)             by Show(Vec<T>) if Show(T)
    Show(i32)                by Show(i32)
```

### Exercise 3

Three arguments select the arity-3 rule; the first two must be parts extractors
(`State` and `Path` are), and the last one, `String`, is proved by the body
fact, so the marker is `ViaRequest`. The tag is
`(ViaRequest, State<AppState>, Path<u32>, String)`
(`code/examples/ch16_ex3_predict_tag.rs`):

```rust
async fn update(
    State(_): State<AppState>,
    Path(id): Path<u32>,
    body: String,
) -> String {
    format!("{id}: {body}")
}
```

```text
(ViaRequest, State<AppState>, Path<u32>, String)
```

### Exercise 4

Name the tag with a turbofish. For `print`, the tag is the first generic
parameter; for `route`, it is the whole tuple `(M, A)`, so naming it means
choosing the marker. Both markers are valid for `Token` after the new impl, and
the solution picks the body one (`code/examples/ch16_ex4_name_the_tag.rs`, which
contains both programs):

```rust
println!("{}", print::<Short, _>(5));
println!("{}", print::<Long, _>(5));
println!(
    "{}",
    route::<(ViaBody, Token), _>(|_: Token| {})
        .replace("ch16_ex4_name_the_tag::", "")
);
```

```text
5
the integer 5
(ViaBody, Token)
```

In a real framework this is rarely a good fix, because users would have to name
tags in every call; it is better not to create the second candidate.

### Exercise 5

Make `Self` a local type. A tuple struct `Raw<F>` that wraps the function is
local, so `impl<F, S> Handler<RawRequest, S> for Raw<F>` has a local type in
the first position and the orphan rule is satisfied. It does not overlap
mini-axum's own rules, because its tag `RawRequest` differs from all of theirs
(`code/examples/ch16_ex5_wrapper_shape.rs`):

```rust
/// Our tag, and our wrapper: the wrapper is a local type, so it can be the
/// `Self` type of an impl of the foreign trait `Handler`.
pub enum RawRequest {}

#[derive(Clone)]
pub struct Raw<F>(pub F);

impl<F, S> Handler<RawRequest, S> for Raw<F>
where
    F: FnOnce(Request) -> Response + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, req: Request, _state: S) -> Self::Future {
        ready((self.0)(req))
    }
}
```

```rust
let app = Router::new().route(
    "/raw/{anything}",
    get(Raw(|req: Request| {
        Response::new(StatusCode::OK, req.parts.path)
    })),
);
println!("{}", app.handle(Request::get("/raw/xyz")));
```

```text
200 /raw/xyz
```

The price is the `Raw(..)` at the call site: the wrapper is how the user tells
the framework which rule to use, since the closure alone no longer can.

## Chapter 17 · Effects, Order and Independence

### Exercise 1

Each `Seen` reads the count left by the previous one (0 if there is none), adds
one, and writes it back (`code/examples/ch17_ex1_counting_extractor.rs`):

```rust
/// The number of `Seen` extractors that ran before this one, plus one.
struct Seen(u32);

impl<S: Send + Sync> FromRequestParts<S> for Seen {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let count = parts
            .header("x-seen")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
            + 1;
        parts.headers.retain(|(k, _)| k != "x-seen");
        parts
            .headers
            .push(("x-seen".to_string(), count.to_string()));
        Ok(Seen(count))
    }
}

async fn three(Seen(a): Seen, Seen(b): Seen, Seen(c): Seen) -> String {
    format!("{a} {b} {c}")
}
```

```text
200 1 2 3
200 11 12 13
```

The three arguments see 1, 2 and 3 because they run in order on the same
`&mut Parts`. With `x-seen: 10` already in the request, the first extractor
starts from 10. The same extractor in Actix Web could not do this: it would see
the request through `&HttpRequest` and could not leave a note for the next one.

### Exercise 2

The sequential version uses `?`, so it stops at the first error; the independent
version runs both extractions and then looks at the pair of results
(`code/examples/ch17_ex2_all_errors.rs`):

```rust
/// Sequential: the first error ends the extraction (`?`).
fn sequential<A: FromReq, B: FromReq>(req: &Req) -> Result<(A, B), Vec<String>> {
    let a = A::from_req(req).map_err(|e| vec![e])?;
    let b = B::from_req(req).map_err(|e| vec![e])?;
    Ok((a, b))
}

/// Independent: run both, then combine; keep every error.
fn all_errors<A: FromReq, B: FromReq>(req: &Req) -> Result<(A, B), Vec<String>> {
    match (A::from_req(req), B::from_req(req)) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err(a.err().into_iter().chain(b.err()).collect()),
    }
}
```

```text
sequential, empty: errors: missing user
all errors, empty: errors: missing user, missing lang
all errors, full:  ok: ada speaks en
```

`all_errors` can collect both errors only because `B`'s extraction does not
depend on `A`'s. In the sequential version, `B` might need something `A`
produced, so it cannot sensibly run after `A` failed.

### Exercise 3

`a` writes `A`: batch 0. `b` reads `A`, which `a` writes: new batch 1. `c` reads
`B`, which `b` writes: new batch 2. `d` reads `A`; batch 2 holds only `c`, which
does not touch `A`, so `d` joins it. `e` writes `C`, which nobody in batch 2
touches, so it joins too (`code/examples/ch17_ex3_batches.rs`):

```rust
fn a(_: ResMut<A>) {}
fn b(_: Res<A>, _: ResMut<B>) {}
fn c(_: Res<B>) {}
fn d(_: Res<A>) {}
fn e(_: ResMut<C>) {}
```

```text
0: a
1: b
2: c | d | e
```

Note that `d` is compatible with `b` too (both only read `A`), but the greedy
algorithm only ever adds to the *last* batch. Putting `d` in batch 1 would make
it run before `c`, which comes earlier in the list; that would be harmless here,
since `c` does not touch `A`, but the simple algorithm keeps the order of the
systems instead of checking every later batch.

### Exercise 4

An exclusive system receives `&mut World`: a mutable borrow of *everything*. Any
other system touches some part of the world, so running it at the same time
would mean a second borrow of something that is already borrowed mutably. That
is why mini-bevy's `Access::conflicts_with` reports a conflict on `World` as soon
as one side is exclusive, and why such a system always gets a batch of its own.

A system with `Res<Score>` and `ResMut<Score>` would receive a shared and an
exclusive borrow of the same resource at the same time: exactly the aliasing that
`&` and `&mut` forbid. In mini-bevy the `RefCell` of the resource would panic in
`get_param` when the second borrow is taken; in Bevy, which hands out the
borrows with `unsafe` code, it would be undefined behavior. Both libraries
therefore reject the system when its accesses are recorded, before it runs.

### Exercise 5

Two systems that both add to the score write the same resource, so their
accesses conflict; but additions commute
(`code/examples/ch17_ex5_conservative.rs`):

```rust
fn add_one(mut score: ResMut<Score>) {
    score.0 += 1;
}
fn add_two(mut score: ResMut<Score>) {
    score.0 += 2;
}
```

```text
conflicts: [("add_one", "add_two", ["Score"])]
one then two: 8, two then one: 8
```

The access sets record *that* a system writes `Score`, not *what* it writes. A
scheduler that could prove that two writes commute could run such systems in
either order, but that needs knowledge of the code, which a signature does not
carry.

## Chapter 18 · Pitfalls, Diagnostics and Design Guidelines

### Exercise 1

The checks for `list_notes` (`code/compile_fail/ch18_ex1_find_argument.rs`),
where `Paging` is a struct without a `FromPairs` impl:

```rust
pub fn check_list_notes() {
    assert_parts::<Query<Paging>, ()>();
    assert_last::<Method, (), _>();
}
```

```text
error[E0277]: the trait bound `Paging: FromPairs` is not satisfied
   --> compile_fail/ch18_ex1_find_argument.rs:17:20
    |
 17 |     assert_parts::<Query<Paging>, ()>();
    |                    ^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `FromPairs` is not implemented for `Paging`
   --> compile_fail/ch18_ex1_find_argument.rs:8:1
    |
  8 | pub struct Paging {
    | ^^^^^^^^^^^^^^^^^
help: the trait `FromPairs` is implemented for `Vec<(String, String)>`
   --> crates/mini-axum/src/extract.rs:194:1
    |
194 | impl FromPairs for Vec<(String, String)> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for `Query<Paging>` to implement `FromRequestParts<()>`
note: required by a bound in `assert_parts`
   --> compile_fail/ch18_ex1_find_argument.rs:12:20
    |
 12 | fn assert_parts<T: FromRequestParts<S>, S>() {}
    |                    ^^^^^^^^^^^^^^^^^^^ required by this bound in `assert_parts`
```

The `Method` check passes; the `Query<Paging>` check fails, and the message goes
straight to the root cause: `Paging: FromPairs` is not satisfied, `Paging` is
the type to fix, the only type that does implement `FromPairs` is
`Vec<(String, String)>`, and the first note connects the two: this is
"required for `Query<Paging>` to implement `FromRequestParts<()>`".

The error is detailed because there is exactly one impl that could make
`Query<Paging>` a parts extractor, `impl<S, T> FromRequestParts<S> for Query<T>`
(with `S: Send + Sync` and `T: FromPairs + Send`), and it carries no
`do_not_recommend`. With a single candidate, the compiler commits to it and
reports which of its conditions failed. Through `get`, the question was "which of the eighteen `Handler` impls
applies?", none did, and the compiler does not pick one to explain. The fix is
`impl FromPairs for Paging`.

### Exercise 2

An arm that matches a body without a return type and calls the macro again
with `-> ()` (`code/examples/ch18_ex2_unit_return.rs`):

```rust
// No return type: the handler returns `()`.
(
    state = $S:ty;
    async fn $name:ident($($args:tt)*) $body:block
) => {
    debug_handler! {
        state = $S;
        async fn $name($($args)*) -> () $body
    }
};
```

```text
status 204
deleted: [4]
200 1
```

The new arm comes first. An input with a return type does not match it: after
the argument list the arm expects a block, and a block cannot start with `->`,
so the macro engine moves on to the original arm. The example uses both forms
to show it. The handler without a return type returns `()`, which mini-axum
turns into a `204` response.

### Exercise 3

`code/compile_fail/ch18_ex3_extract_message.rs`:

```rust
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an extractor",
    label = "this type cannot be built from a `Ctx`",
    note = "implement `Extract` for it, or wrap it in a type that does"
)]
pub trait Extract: Sized {
    fn extract(ctx: &Ctx) -> Self;
}
```

```text
error[E0277]: `u32` is not an extractor
  --> compile_fail/ch18_ex3_extract_message.rs:21:22
   |
21 |     assert_extract::<u32>();
   |                      ^^^ this type cannot be built from a `Ctx`
   |
   = help: the trait `Extract` is not implemented for `u32`
   = note: implement `Extract` for it, or wrap it in a type that does
help: this trait has no implementations, consider adding one
  --> compile_fail/ch18_ex3_extract_message.rs:13:1
   |
13 | pub trait Extract: Sized {
   | ^^^^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `assert_extract`
  --> compile_fail/ch18_ex3_extract_message.rs:18:22
   |
18 | fn assert_extract<T: Extract>() {}
   |                      ^^^^^^^ required by this bound in `assert_extract`
```

The `message`, `label` and `note` appear as written, with `{Self}` replaced by
`u32`, and the compiler's own sentence moves to a `help` line. The last `help`,
"this trait has no implementations, consider adding one", is the compiler's: the
test program defines `Extract` but implements it for nothing, so there is no
list of implementing types to show. In the chapter's framework, which
implements it for `Method` and `Option<T>`, that line would list those types
instead.

### Exercise 4

`code/examples/ch18_ex4_owned_capture.rs`:

```rust
let motd = String::from("welcome");
let shared: Arc<str> = Arc::from(motd.as_str());
let app = Router::new()
    .route("/owned", get(move || async move { motd.to_uppercase() }))
    .route("/shared", get(move || async move { shared.to_uppercase() }));
```

```text
200 WELCOME
200 WELCOME
```

Both closures own what they capture, so both are `'static`. The difference is
the cost of the clone the router makes for every request: cloning the first
closure copies the `String`'s bytes into a new allocation; cloning the second
increments the `Arc`'s reference count. For a short message the difference is
negligible; for a large configuration or a lookup table, use `Arc` (or put the
data in the router's state, which is the usual place for it in axum).

### Exercise 5

There is no single right answer; here is one reasonable list.

For the change:

- New kinds of argument can be added without changing the entry point: a
  `Timestamp` or `Payload<T>` extractor is one impl, and every callback can use
  any combination of them. With `&Event`, every callback must dig what it needs
  out of the event itself.
- Callbacks document what they use in their signatures, and the library can
  read those signatures, for example to deserialize only the payload type a
  callback asks for, or to skip callbacks whose extraction fails.

Against the change:

- If the set of argument kinds is small and fixed, and only the library adds
  new ones, a method on `Event` (`event.payload::<T>()`) gives the same
  convenience with one signature and ordinary error messages.
- Every user error ("the trait bound `{closure}: Handler<_>` is not satisfied")
  becomes the terse kind this chapter is about, the entry point gains an arity
  cap, and closures need full type annotations. If `on_event` is called a few
  times in an application, the ergonomic gain does not pay for that.

A useful way to decide: the pattern is worth it when *other people* will write
extractors, and when the entry point is used often enough that the shorter
callbacks matter more than the longer error messages.

## Chapter 19 · Overloading from a Crate

The programs of the last three chapters are in `code/ecosystem/`; run them from
that directory.

### Exercise 1

`code/compile_fail/ch19_ex1_one_tuple.rs`:

```rust
//! `(3.0)` is a number in parentheses; the clause is for the tuple `(3.0,)`.
use function_group::function_group;

function_group! {
    fn area -> f64 {
        (side: f64) { side * side }
        (w: f64, h: f64) { w * h }
    }
}

pub fn caller() -> f64 {
    area((3.0))
}
```

```text
error[E0277]: the trait bound `{float}: area` is not satisfied
  --> compile_fail/ch19_ex1_one_tuple.rs:13:10
   |
13 |     area((3.0))
   |     ---- ^^^^^ the trait `area` is not implemented for `{float}`
   |     |
   |     required by a bound introduced by this call
   |
help: the following other types implement trait `area`
  --> compile_fail/ch19_ex1_one_tuple.rs:5:1
   |
 5 | / function_group! {
 6 | |     fn area -> f64 {
 7 | |         (side: f64) { side * side }
 8 | |         (w: f64, h: f64) { w * h }
 9 | |     }
10 | | }
   | | ^
   | | |
   | |_`(f64, f64)`
   |   `(f64,)`
note: required by a bound in `area`
  --> compile_fail/ch19_ex1_one_tuple.rs:6:8
   |
 6 |     fn area -> f64 {
   |        ^^^^ required by this bound in `area`
   = note: this error originates in the macro `function_group` (in Nightly builds, run with -Z macro-backtrace for more info)
help: use a unary tuple instead
   |
13 |     area(((3.0),))
   |          +     ++
```

E0277, about `{float}`: the parentheses around `3.0` do nothing, so the argument
is a number and not a tuple. There is only one error this time, because the number
of arguments is right. And the last `help`, which was misleading for two
arguments, is now exactly what you need: a one-element tuple. The compiler gives
the same advice in both cases. It cannot know which of the two you meant.

### Exercise 2

`code/ecosystem/examples/ch19_ex2_generic_sum.rs`:

```rust
struct Perimeter;

// The tag is local, so any argument type is allowed, even a bare tuple.
impl Invoke<Perimeter> for (f64, f64) {
    type Output = f64;
    fn invoke(self) -> f64 {
        2.0 * (self.0 + self.1)
    }
}

fn total_area<A: Invoke<Area, Output = f64>>(
    shapes: impl IntoIterator<Item = A>,
) -> f64 {
    shapes.into_iter().map(area).sum()
}
```

```text
14
11
25
```

The impl for a bare tuple is allowed, because `Perimeter`, a parameter of the
trait, is a local type. The orphan rules ask for one local type in the header, with
no uncovered type parameter before it, and `(f64, f64)` contains none. Whoever owns the *set* may add any clause; whoever owns
an *argument type* may add clauses for that type alone. The bound
`Invoke<Area, Output = f64>` admits every argument of `area` whose clause returns
an `f64`, and a list of tuples and a list of numbers both qualify.

### Exercise 3

`code/ecosystem/examples/ch19_ex3_bon_methods.rs`:

```rust
#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}

#[bon]
impl Rect {
    #[builder]
    fn new(w: f64, h: Option<f64>) -> Self {
        Rect {
            w,
            h: h.unwrap_or(w),
        } // a square unless told otherwise
    }

    #[builder]
    fn scale(
        &mut self,
        #[builder(default = 1.0)] x: f64,
        #[builder(default = 1.0)] y: f64,
    ) {
        self.w *= x;
        self.h *= y;
    }
}
```

```text
Rect { w: 2.0, h: 2.0 }
Rect { w: 2.0, h: 6.0 }
```

A function named `new` gets the builder `Rect::builder()` with a final `build()`;
any other method keeps its name and ends with `call()`. The two kinds of default
differ in what they can see. `#[builder(default = 1.0)]` fills the parameter
before the body runs. An `Option` reaches the body as it is, so there the default
may depend on another argument.

### Exercise 4

`code/ecosystem/examples/ch19_ex4_spez_error.rs`:

```rust
macro_rules! describe {
    ($value:expr) => {
        spez! {
            for v = &$value;
            match<T: Error> &T -> String { format!("Error: {v}") }
            match<T: Display> &T -> String { format!("Display: {v}") }
            match<T: Debug> &T -> String { format!("Debug: {v:?}") }
            match<T> T -> String { format!("a {}", std::any::type_name::<T>()) }
        }
    };
}
```

```text
Error: invalid digit found in string
Display: 7
Debug: Some(7)
```

`Error` has the supertraits `Debug` and `Display`, so every error also matches the
second tier. If that came first, the tier for errors would never be reached. The
rule is the one of Chapter 4, and of `match`: the more special case goes first.

### Exercise 5

Three arguments against:

- **The documentation shows the machinery.** `describe` appears as
  `pub fn describe<T: FnDescribe>(args: T) -> T::FnDescribeReturn`, with a public
  trait next to it whose method is called `fn_describe`. A reader finds the
  accepted arguments only in the trait's list of implementors, and nobody can
  document one clause.
- **It is a promise you did not intend.** The trait is public, so users can
  implement it for their own types and call its method. Removing a clause, or
  changing macro crates later, breaks them.
- **Ownership is lost.** Callers give the arguments away, and the clauses receive
  references. A clause that needs the value must clone it, and the caller pays for
  a copy that an ordinary function would not make.

One could add that a wrong call is reported as an unsatisfied `FnDescribe` bound,
and that the crate is new and has one author.

For the alternative, ask what the three cases have in common. If they are one
operation on several types, write the trait yourself, `pub trait Describe`, with a
documented method and a `#[diagnostic::on_unimplemented]` message. If the pair is a
different operation, joining two things, give it a different name.

## Chapter 20 · Tuples and Lists from Crates

### Exercise 1

`code/ecosystem/examples/ch20_ex1_indices.rs`:

```rust
fn indices_of<Ts, Is, L: Sculptor<Ts, Is>>(_: &L) -> String {
    short_type_name::<Is>()
}

fn main() {
    let list = hlist![1_u8, "two", 3.0_f64, '4'];
    println!("{}", indices_of::<HList![u8, &str], _, _>(&list));
    println!("{}", indices_of::<HList![char, u8], _, _>(&list));
}
```

```text
HCons<Here, HCons<Here, HNil>>
HCons<There<There<There<Here>>>, HCons<Here, HNil>>
```

In the first line both indices are `Here`. The `u8` is the head, and once it is
taken out the `&str` is the head of what is left. In the second line the `char` is
the fourth element, three times `There` and then `Here`, and the `u8` is still the
head of the rest.

### Exercise 2

`code/ecosystem/examples/ch20_ex2_total_size.rs`:

```rust
trait Encoded {
    const BYTES: usize;
    fn encode(&self, out: &mut Vec<u8>);
}

impl Encoded for u8 {
    const BYTES: usize = 1;
    fn encode(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }
}
impl Encoded for u32 {
    const BYTES: usize = 4;
    fn encode(&self, out: &mut Vec<u8>) {
        out.extend(self.to_be_bytes());
    }
}

#[impl_for_tuples(1, 12)]
impl Encoded for Tuple {
    for_tuples!( const BYTES: usize = #( Tuple::BYTES )+*; );
    fn encode(&self, out: &mut Vec<u8>) {
        for_tuples!( #( Tuple.encode(out); )* );
    }
}
```

```text
7 bytes: [1, 0, 0, 1, 2, 2, 3]
```

Nested tuples work without any extra code. The impl asks each element to be
`Encoded`, and a tuple of `Encoded` elements is. The inner tuple adds two bytes to
the outer constant. This is also the way around the cap: a tuple of twelve tuples
of twelve has 144 values.

### Exercise 3

`code/ecosystem/examples/ch20_ex3_last_is_different.rs`:

```rust
trait FromParts {
    fn from_parts(message: &Message) -> Self;
}
trait FromWhole {
    fn from_whole(message: Message) -> Self;
}
trait Handler<Args> {
    fn handle(&self, message: Message) -> String;
}

#[typle(Tuple for 1..=8)]
impl<F, Args> Handler<Args> for F
where
    Args: Tuple,
    Args<{ ..Args::LAST }>: FromParts, // all but the last
    Args<{ Args::LAST }>: FromWhole,   // the last
    F: Fn(typle!(i in .. => Args<{i}>)) -> String,
{
    #[allow(clippy::redundant_locals)]
    fn handle(&self, message: Message) -> String {
        self(
            typle!(i in ..Args::LAST => Args::<{i}>::from_parts(&message)),
            Args::<{ Args::LAST }>::from_whole(message),
        )
    }
}
```

```text
hello
ada: hello
```

The two bounds on `Args<..>` are the two extractor traits of Chapter 8. In axum the
macro needs a separate name for the last type, passed as `[$($ty:ident),*], $last:ident`;
here the range `..Args::LAST` says the same with an index. Notice what is missing:
this handler trait has no marker `M`, so a type cannot be used in both positions
unless it implements both traits. axum closes that gap with the marker and a
blanket impl.

### Exercise 4

`code/ecosystem/examples/ch20_ex4_newtypes.rs`:

```rust
struct Port(u32);
struct TimeoutMs(u32);

fn main() {
    let settings = hlist![Port(8080), "example.org", TimeoutMs(500)];
    let (TimeoutMs(timeout), rest) = settings.pluck();
    let (Port(port), _) = rest.pluck();
    println!("port {port}, timeout {timeout} ms");
}
```

```text
port 8080, timeout 500 ms
```

No annotation is necessary, because the patterns `TimeoutMs(..)` and `Port(..)`
already say which type is wanted. The newtypes also document the list, and nobody
can exchange the two numbers any more.

### Exercise 5

For `fn(&Config) -> String`, `Args` is `(&'a Config,)` for some lifetime `'a`, and
`Args::Repr` is `HList![&'a Config]`. The list contains a `Config` and no
`&Config`. These are different types, and `Plucker` compares types for equality,
so the search ends at `HNil`.

What has to change is the list that is searched: a list of references to the
services. frunk's `to_ref` makes one, from `&'a HList![Config, Pool]` to
`HList![&'a Config, &'a Pool]` (`code/ecosystem/examples/ch20_ex5_borrowed.rs`,
with `CallWith` written by hand for two arities):

```rust
trait CallWith<Args> {
    type Out;
    fn call_with(&self, args: Args) -> Self::Out;
}
impl<F: Fn(A) -> Out, A, Out> CallWith<(A,)> for F {
    type Out = Out;
    fn call_with(&self, (a,): (A,)) -> Out {
        self(a)
    }
}
impl<F: Fn(A, B) -> Out, A, B, Out> CallWith<(A, B)> for F {
    type Out = Out;
    fn call_with(&self, (a, b): (A, B)) -> Out {
        self(a, b)
    }
}

fn inject<'a, F, Args, Deps, Indices>(f: F, deps: &'a Deps) -> F::Out
where
    F: CallWith<Args>,
    Args: Generic,
    Deps: ToRef<'a>, // HList![Config, Pool] -> HList![&Config, &Pool]
    Deps::Output: HList + Sculptor<Args::Repr, Indices>,
{
    let (args, _unused) = deps.to_ref().sculpt();
    f.call_with(Args::from(args))
}

fn banner(config: &Config) -> String {
    format!("== {} ==", config.name)
}
fn report(pool: &Pool, config: &Config) -> String {
    format!("{}: {} connections", config.name, pool.size)
}
```

```text
== demo ==
demo: 4 connections
```

The services are neither cloned nor moved, and they no longer need to be `Clone`.
The unused rest is a list of references, so nothing is thrown away. Now a handler
cannot take a `Config` by value, for the same reason as before. A container that
offers both needs an extractor trait between the list and the arguments, and that
is the road to Chapter 14.

## Chapter 21 · The Pattern in the Wild

### Exercise 1

`code/ecosystem/examples/ch21_ex1_rhai_tag.rs`:

```rust
fn now() -> i64 {
    0
}
fn shout(text: &mut String) {
    text.push('!');
}
fn load(
    _: NativeCallContext,
    name: String,
    line: i64,
) -> Result<String, Box<EvalAltResult>> {
    Ok(format!("{name}:{line}"))
}
```

```text
now:   A = (), N = 0, X = false, R = i64, F = false
shout: A = (Mut<String>,), N = 1, X = false, R = (), F = false
load:  A = (String, i64), N = 2, X = true, R = String, F = true
```

`now` has the empty tuple and arity 0. `shout` has the marker `Mut<String>` in
place of `&mut String`. For `load`, the context appears only as `X = true`. It is
not an argument that a script passes, so it does not count in `N` either. `R` is
the `String` inside the `Result`, and `F = true` records that there was one.

### Exercise 2

`code/ecosystem/examples/ch21_ex2_runtime_overloads.rs`, which uses the standard
library only:

```rust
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
```

```text
Some(9.0)
Some(10.0)
Some(20.0)
None
```

The four calls are `area(3.0)`, `area(2.0, 5.0)`, `area("a circle")` with a
`String`, and `area(3)` with an `i32`, for which there is no function. The tag
`Args` does its work twice. It keeps the two impls apart, and its `TypeId`s become
the key of the table. After `register` it is gone, and what remains is a value
that can be compared with the arguments of a call.

Mind the `(**arg).type_id()`. A `Box<dyn Any>` is itself a type that implements
`Any`, so `arg.type_id()` compiles as well and answers with the type of the box,
the same for every argument.

### Exercise 3

`code/ecosystem/examples/ch21_ex3_api_key.rs`:

```rust
use axum::extract::FromRequestParts;
use axum::http::{StatusCode, request::Parts};

struct ApiKey(String);

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        let key = parts.headers.get("x-api-key");
        match key.and_then(|value| value.to_str().ok()) {
            Some(key) => Ok(ApiKey(key.to_string())),
            None => Err((StatusCode::UNAUTHORIZED, "missing key")),
        }
    }
}

async fn admin(ApiKey(key): ApiKey) -> String {
    format!("welcome, {key}")
}
```

```text
200 welcome, s3cret
401 missing key
```

The trait is `FromRequestParts<S>`: the header is in the request's parts, and the
body is not touched. So the argument may stand at any position, also last. The impl
is generic over the state `S`, so `ApiKey` works in every router, and the bound
`Send + Sync` is there because the returned future may hold `&S` across an
`.await`. The `Rejection` can be anything that implements `IntoResponse`, and a pair
of status and text does.

### Exercise 4

The bounds of the two impls, for one parameter, are

```rust
F: FnOnce(&S, T0) -> MaybeBoxFuture<'_, R>   // the method:   AsyncMethodAdapter<(T0,), R>
F: FnOnce(T0) -> R                           // the function: SyncAdapter<(T0,), R>
```

With the tag `(T0,)` for both, these would be two impls of
`CallToolHandler<S, (T0,)>` for a type parameter `F`, and that is E0119. Coherence
compares the headers and does not know that no type implements both kinds of
`FnOnce` (Chapter 6).

Could one function satisfy two of the bounds? The two above, no: their numbers of
parameters differ. But compare the two adapters for free functions. An `async fn`
of one parameter satisfies `FnOnce(T0) -> Fut`, and also the synchronous
`FnOnce(T0) -> R`, with `R` the future itself. What rules the second out is the
other bound, `R: IntoCallToolResult`, which a future does not fulfill. That is the
design of rhai's flag `F` again: different tags keep the impls apart, and a bound
on the result makes the choice unique.

### Exercise 5

`code/compile_fail/ch21_ex5_no_fallible_flag.rs`:

```rust
pub trait NativeFunc<A, R> {
    fn call(&self, a: A) -> Result<String, String>;
}

impl<Func, A, R> NativeFunc<(A,), R> for Func
where
    Func: Fn(A) -> R,
    R: ToString,
{
    fn call(&self, (a,): (A,)) -> Result<String, String> {
        Ok(self(a).to_string())
    }
}

impl<Func, A, R> NativeFunc<(A,), R> for Func
where
    Func: Fn(A) -> Result<R, String>,
    R: ToString,
{
    fn call(&self, (a,): (A,)) -> Result<String, String> {
        self(a).map(|r| r.to_string())
    }
}
```

```text
error[E0119]: conflicting implementations of trait `NativeFunc<(_,), _>`
  --> compile_fail/ch21_ex5_no_fallible_flag.rs:20:1
   |
10 | / impl<Func, A, R> NativeFunc<(A,), R> for Func
11 | | where
12 | |     Func: Fn(A) -> R,
13 | |     R: ToString,
   | |________________- first implementation here
...
20 | / impl<Func, A, R> NativeFunc<(A,), R> for Func
21 | | where
22 | |     Func: Fn(A) -> Result<R, String>,
23 | |     R: ToString,
   | |________________^ conflicting implementation
```

E0119: the two headers are the same. You could object that no function matches both
impls, because with one `R` it would have to return `R` and `Result<R, String>`.
The compiler does not draw that conclusion. `Func` is any type, so what it returns
is unknown, and coherence decides on the headers (Chapter 6). The bound
`R: ToString` cannot help either: both impls have it, for the same `R`. With a `const FALLIBLE: bool` in the trait,
the first impl is for `NativeFunc<(A,), R, false>`, the second for
`NativeFunc<(A,), R, true>`, and the bound that did not help coherence now does its
real job: it leaves one candidate for inference.

## Chapter 22 · From Lesson to Library

### Exercise 1

`code/examples/ch22_ex1_two_outputs.rs`:

```rust
/// The same request, answered with a text.
struct Page<'a>(&'a Request);
impl Context for Page<'_> {
    type Output = String;
}

/// The same request, answered with a decision.
struct Check<'a>(&'a Request);
impl Context for Check<'_> {
    type Output = bool;
}

/// What the two contexts have in common.
trait HasRequest {
    fn request(&self) -> &Request;
}
impl HasRequest for Page<'_> {
    fn request(&self) -> &Request {
        self.0
    }
}
impl HasRequest for Check<'_> {
    fn request(&self) -> &Request {
        self.0
    }
}

struct User(String);

/// One extractor for every context that has a request.
impl<C: Context + HasRequest> FromContext<C> for User {
    fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
        Ok(User(ctx.request().user.to_string()))
    }
}

fn main() {
    let request = Request { user: "ada" };
    let page = bind(|User(user): User| format!("hello, {user}"));
    let check = bind(|User(user): User| user == "ada");
    println!("{}", page.call(&mut Page(&request)));
    println!("{}", check.call(&mut Check(&request)));
}
```

```text
hello, ada
true
```

`Page` and `Check` are two contexts around the same request, so they can have
two outputs. `User` is generic over the context: it asks for a `Context` that
has a request, and returns whatever error type that context uses, `C::Output`.
Axum's extractors are generic over the state in the same way. The framework of
Chapter 14 could not do this, because each of its extractor traits belongs to
one context.

### Exercise 2

`code/compile_fail/ch22_ex2_borrowed_argument.rs`:

```text
error[E0277]: `&'static str` cannot be extracted from `Line`
  --> compile_fail/ch22_ex2_borrowed_argument.rs:19:18
   |
19 |     bind::<Line, _, _>(|text: &'static str| text.len());
   |                  ^ an argument of type `&'static str` is not supported here
   |
   = help: the trait `FromContext<Line>` is not implemented for `&'static str`
   = note: implement `FromContext<Line>` for `&'static str` to use it as an argument
help: the trait `FromContext<Line>` is implemented for `Text`
  --> compile_fail/ch22_ex2_borrowed_argument.rs:12:1
   |
12 | impl FromContext<Line> for Text {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: required for `(&'static str,)` to implement `FromContext<Line>`
   = note: required for `{closure@compile_fail/ch22_ex2_borrowed_argument.rs:19:24: 19:44}` to implement `Handler<Line, (&'static str,)>`
```

The message names the argument, and lists `Text` as an extractor that exists.
The note suggests an impl for `&'static str`, and for this context it would be a
bad idea. The text lives in the `String` inside `Line`, which dies long before
`'static` ends, so the impl could only return a constant or leak memory. If
handlers should see borrowed text, the context must borrow it:
`struct Line<'a>(&'a str)`, with an extractor `Word<'a>`, as in the crate's
tests.

### Exercise 3

`code/examples/ch22_ex3_retry.rs`:

```rust
/// Calls `endpoint` up to `times` times, until it succeeds.
struct Retry<E> {
    endpoint: E,
    times: u32,
}

impl<E: Endpoint<Job>> Endpoint<Job> for Retry<E> {
    fn call(&self, job: &mut Job) -> Result<String, String> {
        let mut last = Err("never tried".to_string());
        for attempt in 1..=self.times {
            job.attempt = attempt;
            last = self.endpoint.call(job);
            if last.is_ok() {
                break;
            }
        }
        last
    }
}
```

```rust
let flaky = |Attempt(n): Attempt| match n {
    3 => Ok(format!("done at attempt {n}")),
    _ => Err(format!("attempt {n} failed")),
};
static NEVER: &(dyn Endpoint<Job> + Sync) = &Retry {
    endpoint: bind(|| Err::<String, _>("no".to_string())),
    times: 2,
};
for times in [2, 3] {
    let retry = Retry {
        endpoint: bind(flaky),
        times,
    };
    println!("{:?}", retry.call(&mut Job { attempt: 0 }));
}
println!("{:?}", NEVER.call(&mut Job { attempt: 0 }));
```

```text
Err("attempt 2 failed")
Ok("done at attempt 3")
Err("no")
```

With two attempts, the flaky handler does not get to its third, and `Retry`
returns the last failure. The `static` `NEVER` answers the second question:
`Retry { .. }` is a constant expression if its fields are, and `bind` is a
`const fn`. `Retry` is generic over `E`, so it can also wrap a `BoxEndpoint`, or
another `Retry`.

### Exercise 4

`code/examples/ch22_ex4_generic_clause.rs`:

```rust
overload! {
    fn count {
        (text: &str) -> usize { text.chars().count() }
        (from: u32, to: u32) -> usize { (from..to).count() }
    }
}

/// The clause for slices, of any length and any element.
impl<T> Overload<(&[T],)> for count {
    type Output = usize;
    fn call(&self, (items,): (&[T],)) -> usize {
        items.len()
    }
}

fn main() {
    println!("{}", call!(count("naïve")));
    println!("{}", call!(count(3, 7)));
    println!("{}", call!(count(["a", "b"].as_slice())));
}
```

```text
5
4
2
```

`Overload` is an open trait, and `count` is a type of our own crate, so we may
add impls next to the ones that the macro wrote. The clause for every iterator
is rejected (`code/compile_fail/ch22_ex4_conflict.rs`):

```text
error[E0119]: conflicting implementations of trait `Overload<(&str,)>` for type `count`
  --> compile_fail/ch22_ex4_conflict.rs:6:1
   |
 6 | / overload! {
 7 | |     pub fn count {
 8 | |         (text: &str) -> usize { text.chars().count() }
 9 | |     }
10 | | }
   | |_^ conflicting implementation for `count`
11 |
12 |   impl<I: IntoIterator> Overload<(I,)> for count {
   |   ---------------------------------------------- first implementation here
   |
   = note: upstream crates may add a new impl of trait `std::iter::IntoIterator` for type `&str` in future versions
   = note: this error originates in the macro `overload` (in Nightly builds, run with -Z macro-backtrace for more info)
```

The tuples `(&str,)` and `(I,)` overlap if `&str` could ever be `IntoIterator`.
It is not today. But `IntoIterator` and `str` belong to the standard library,
which may add the impl, and the coherence check does not bet on what other
crates will not do (Chapter 6). A slice `&[T]` can never be a `&str`, so that
clause is fine.

### Exercise 5

What they can do today: implement `Endpoint<C>` for the struct. It has one
method, gets the context, and may call extractors itself, as in
`User::from_context(ctx)`. Where the crate takes an endpoint, the struct
is as good as a function.

What would break: `bind(their_struct)` needs to infer `Args`. For a closure,
exactly one impl of `Function` fits, and that gives `Args` (Chapter 16). A
struct could implement `Handler<C, (User,)>` and `Handler<C, ()>`, and then the
call would be ambiguous. Even with one impl, `Args` would be a tag without a
meaning. We would also lose freedom: a new method on `Handler` or a second
blanket impl would become a breaking change.

## Chapter 23 · One Crate, Four Environments

### Exercise 1

Cargo stops before it compiles the example: "target `bot` in package `tupled`
requires the features: `alloc`", followed by the option that enables it. The
entry `[[example]]` with `name = "bot"` and `required-features = ["alloc"]`
causes this. Without it, two things would happen. The command would fail inside
`bot.rs` with an unresolved import of `boxed`. And
`cargo test --no-default-features`, which also builds the examples, would fail
for everyone who checks the crate without its features, our script included.

### Exercise 2

`code/examples/ch23_ex2_fixed_text.rs`:

```rust
/// Up to 16 bytes of text. What does not fit is cut off.
#[derive(Default)]
struct Text {
    bytes: [u8; 16],
    len: usize,
}

impl Text {
    fn as_str(&self) -> &str {
        str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}

impl Write for Text {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let end = self.len + c.len_utf8();
            let place = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
            c.encode_utf8(place);
            self.len = end;
        }
        Ok(())
    }
}

/// Everything that can be displayed converts into the output.
impl<T: fmt::Display> From<T> for Text {
    fn from(value: T) -> Self {
        let mut text = Text::default();
        // An error means that the text is full, which is what we want.
        let _ = write!(text, "{value}");
        text
    }
}

struct Reading(i32);
impl Context for Reading {
    type Output = Text;
}
impl FromContext<Reading> for i32 {
    fn from_context(reading: &mut Reading) -> Result<Self, Text> {
        Ok(reading.0)
    }
}

static SCREENS: [&(dyn Endpoint<Reading> + Sync); 3] = [
    &bind(|n: i32| n),
    &bind(|n: i32| if n > 30 { "too warm" } else { "fine" }),
    &bind(|| "a text of more than 16 bytes"),
];
```

```text
31
too warm
a text of more t
```

The impl is for every `T: Display`. The standard library has
`impl<T> From<T> for T`, so if `Text` were `Display` itself, there would be two
impls of `From<Text> for Text`. `Text` is our type, and the compiler can see
that it is not `Display`, so it accepts the impl. The last line shows the price
of the fixed size. A more careful output would count what was cut off.

### Exercise 3

Both `Send` and `Sync` fail, at the closure that is passed to `boxed`
(`code/compile_fail/ch23_ex3_not_send.rs`; the second error is the same for
`Sync`):

```text
error[E0277]: `Rc<Vec<&str>>` cannot be sent between threads safely
   --> compile_fail/ch23_ex3_not_send.rs:14:11
    |
 14 |     boxed(move || names.len())
    |     ----- -------^^^^^^^^^^^^
    |     |     |
    |     |     `Rc<Vec<&str>>` cannot be sent between threads safely
    |     |     within this `{closure@compile_fail/ch23_ex3_not_send.rs:14:11: 14:18}`
    |     required by a bound introduced by this call
    |
    = help: within `{closure@compile_fail/ch23_ex3_not_send.rs:14:11: 14:18}`, the trait `Send` is not implemented for `Rc<Vec<&str>>`
note: required because `names` is used within this closure
   --> compile_fail/ch23_ex3_not_send.rs:14:19
    |
 14 |     boxed(move || names.len())
    |                   ^^^^^
note: required by a bound in `boxed`
   --> tupled/src/endpoint.rs:185:27
    |
182 | pub fn boxed<C, H, Args>(handler: H) -> BoxEndpoint<C>
...
185 |     H: Handler<C, Args> + Send + Sync + 'static,
    |                           ^^^^ required by this bound in `boxed`
```

An `Rc` counts its owners without atomics, so neither it nor a reference to it
may go to another thread. On one thread, `code/examples/ch23_ex3_local.rs`
works:

```rust
let names = Rc::new(vec!["ada", "bob"]);
let shared = Rc::clone(&names);
let endpoint: Box<dyn Endpoint<Ctx>> = Box::new(bind(move || shared.len()));
println!("{} of {:?}", endpoint.call(&mut Ctx), names);
```

```text
2 of ["ada", "bob"]
```

`bind` has no such bound. The requirement was in `boxed` and in the alias, and
we need neither.

### Exercise 4

- **(a) `tracing`: possible.** It adds a dependency and side effects, and
  changes no signature. It is still doubtful: a wrapper endpoint that logs does
  the same for those who want it, and only where they want it.
- **(b) `send`: no.** It adds a bound to a trait. A crate with an `Rc` in an
  endpoint compiles until some other crate in the program turns the feature on.
- **(c) `arity-32`: possible.** It only adds impls, and the longer compile time
  is paid by whoever asks. It has the subtle problem of the next chapter: a user
  may have written an impl for a larger tuple.
- **(d) `serde`: not in this form.** An impl for every deserializable type,
  `impl<C, T: Deserialize> FromContext<C> for T`, would overlap with every other
  extractor. With a wrapper type of our own, `Json<T>`, it would be additive.
  But we do not know what the context has to deserialize from, so it belongs in
  the user's crate.

### Exercise 5

The impls in `src/nightly.rs` need no feature gate on that compiler any more.
You could then compile them always, but this requires the new version of Rust,
and thereby raises `rust-version`. By Decision 32 that is a minor release, 0.2.0
or later. The other possibility is to keep the feature. It would work on stable
compilers from that version on, and users with an older one would not turn it
on.

The feature `nightly` should remain in the manifest in any case, even if it does
nothing, because removing a feature breaks everyone who names it. Users of
`call!` notice nothing. The second way is a good first step, since it takes
nothing from anyone. The first can follow when the new version is no longer new.

## Chapter 24 · Ready for crates.io

### Exercise 1

- **(a)** 0.1.4. Existing implementors get the default. (In rare cases a new
  method makes a call ambiguous, if another trait has a method with that name.
  By convention, this counts as compatible.)
- **(b)** 0.1.4. Nobody can have written an impl for a type that did not exist.
- **(c)** 0.2.0. `impl FromContext<TheirContext> for Duration` is allowed,
  because their context is a parameter of the trait. If someone has written it,
  ours would overlap.
- **(d)** 0.1.4. The text of a diagnostic is not part of the interface.
- **(e)** Strictly, 0.2.0. A user may have implemented
  `FromContext<TheirContext>` for a tuple of 17 elements, for the same reason as
  in (c). It is unlikely, and it costs nothing to wait for the next breaking
  release.

### Exercise 2

Two files are new: `CONTRIBUTING.md` and `check.sh`. The folders `macros/` and
`bare-metal/` have a `Cargo.toml` of their own, so they are packages of their
own, and Cargo never puts one package into another. Here the list saves little.
It pays off when somebody adds a folder with test data.

### Exercise 3

On stable, all tests pass, `NoClause` included. On nightly, it fails: "Some
expected error codes were not found: ["E0277"]", and the compiler's actual error
is E0308, "mismatched types". With one clause there is one impl of `Overload`,
so inference takes the argument type from it, `f64`, and compares it with the
argument that you wrote (Chapter 12). The bound itself is never the problem.
With two clauses, the compiler cannot choose before it has seen the argument,
and then the error is about the missing impl.

### Exercise 4

The next version of the library gets a new hidden function, and the next version of
the macro crate generates code that calls it. Both are tested together, and both
pass. A user has a lock file with the versions of today and runs
`cargo update -p tupled-macros`. Now the new macro generates calls to a function
that the old library does not have. The error is in generated code, about a name
that the user has never seen. With the equals sign, Cargo refuses to combine them, and
the two can only be updated together.

### Exercise 5

There is no single solution. If the last column stays empty for a decision, you
have probably found something that you did not decide, but copied. That is worth
knowing too.
