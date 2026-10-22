// harness: run
//! Exercise 15.4: a `rest()` filter for the mini-warp, which extracts every
//! segment that is left as one `Vec<String>`.
//!
//! Run with: `cargo run --example ch15_ex4_rest_filter`

use overload_lab::all_tuples;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HNil;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HCons<H, T>(pub H, pub T);

macro_rules! hlist {
    () => { HNil };
    ($head:expr $(, $rest:expr)* $(,)?) => { HCons($head, hlist!($($rest),*)) };
}

macro_rules! HList {
    () => { HNil };
    ($head:ty $(, $rest:ty)* $(,)?) => { HCons<$head, HList!($($rest),*)> };
}

macro_rules! hlist_pat {
    () => { HNil };
    ($head:pat $(, $rest:pat)* $(,)?) => { HCons($head, hlist_pat!($($rest),*)) };
}

pub trait Append<Rhs> {
    type Output;
    fn append(self, rhs: Rhs) -> Self::Output;
}

impl<Rhs> Append<Rhs> for HNil {
    type Output = Rhs;
    fn append(self, rhs: Rhs) -> Rhs {
        rhs
    }
}

impl<H, T: Append<Rhs>, Rhs> Append<Rhs> for HCons<H, T> {
    type Output = HCons<H, T::Output>;
    fn append(self, rhs: Rhs) -> Self::Output {
        HCons(self.0, self.1.append(rhs))
    }
}
/// What filters look at: the path segments not matched yet, and the query.
pub struct Route {
    segments: Vec<String>,
    next: usize,
    query: Vec<(String, String)>,
}

impl Route {
    pub fn new(uri: &str) -> Route {
        let (path, query) = uri.split_once('?').unwrap_or((uri, ""));
        let segments = path.split('/').filter(|s| !s.is_empty()).map(String::from);
        let query = query.split('&').filter_map(|pair| pair.split_once('='));
        Route {
            segments: segments.collect(),
            next: 0,
            query: query.map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        }
    }

    fn next_segment(&mut self) -> Option<String> {
        let segment = self.segments.get(self.next)?.clone();
        self.next += 1;
        Some(segment)
    }
}
/// A filter either rejects the route (`None`) or extracts a list of values.
pub trait Filter: Sized {
    type Extract;

    fn filter(&self, route: &mut Route) -> Option<Self::Extract>;

    /// Run `self`, then `other`; extract both lists, appended.
    fn and<F: Filter>(self, other: F) -> And<Self, F>
    where
        Self::Extract: Append<F::Extract>,
    {
        And {
            first: self,
            second: other,
        }
    }

    /// Call `fun` with the extracted values as its arguments.
    fn map<Fun: Func<Self::Extract>>(self, fun: Fun) -> Map<Self, Fun> {
        Map { filter: self, fun }
    }
}
/// Match one literal segment; extract nothing.
pub struct Path(&'static str);

pub fn path(segment: &'static str) -> Path {
    Path(segment)
}

impl Filter for Path {
    type Extract = HNil;
    fn filter(&self, route: &mut Route) -> Option<HNil> {
        (route.next_segment()? == self.0).then_some(HNil)
    }
}

/// Parse one segment as a `T`; extract it.
pub struct Param<T>(std::marker::PhantomData<fn() -> T>);

pub fn param<T: FromStr>() -> Param<T> {
    Param(std::marker::PhantomData)
}

impl<T: FromStr> Filter for Param<T> {
    type Extract = HList![T];
    fn filter(&self, route: &mut Route) -> Option<HList![T]> {
        Some(hlist![route.next_segment()?.parse().ok()?])
    }
}

/// Parse the query value `key` as a `T`; extract it.
pub struct Query<T>(&'static str, std::marker::PhantomData<fn() -> T>);

pub fn query<T: FromStr>(key: &'static str) -> Query<T> {
    Query(key, std::marker::PhantomData)
}

impl<T: FromStr> Filter for Query<T> {
    type Extract = HList![T];
    fn filter(&self, route: &mut Route) -> Option<HList![T]> {
        let (_, value) = route.query.iter().find(|(k, _)| k == self.0)?;
        Some(hlist![value.parse().ok()?])
    }
}

/// Succeed only if every segment has been matched.
pub struct End;

pub fn end() -> End {
    End
}

impl Filter for End {
    type Extract = HNil;
    fn filter(&self, route: &mut Route) -> Option<HNil> {
        (route.next == route.segments.len()).then_some(HNil)
    }
}
pub struct And<A, B> {
    first: A,
    second: B,
}

impl<A: Filter, B: Filter> Filter for And<A, B>
where
    A::Extract: Append<B::Extract>,
{
    type Extract = <A::Extract as Append<B::Extract>>::Output;

    fn filter(&self, route: &mut Route) -> Option<Self::Extract> {
        let first = self.first.filter(route)?;
        let second = self.second.filter(route)?;
        Some(first.append(second))
    }
}
/// A function that can be called with the values of the list `Args` spread out
/// as arguments. This is the tuple-dispatch pattern again, with a list as the tag.
pub trait Func<Args> {
    type Output;
    fn call(&self, args: Args) -> Self::Output;
}

macro_rules! impl_func {
    ($($T:ident),*) => {
        #[allow(non_snake_case)]
        impl<Fun, R, $($T),*> Func<HList![$($T),*]> for Fun
        where
            Fun: Fn($($T),*) -> R,
        {
            type Output = R;
            fn call(&self, args: HList![$($T),*]) -> R {
                let hlist_pat![$($T),*] = args;
                self($($T),*)
            }
        }
    };
}
all_tuples!(impl_func, 0, 6, T);
pub struct Map<F, Fun> {
    filter: F,
    fun: Fun,
}

impl<F: Filter, Fun: Func<F::Extract>> Filter for Map<F, Fun> {
    type Extract = HList![Fun::Output];

    fn filter(&self, route: &mut Route) -> Option<Self::Extract> {
        let args = self.filter.filter(route)?;
        Some(hlist![self.fun.call(args)])
    }
}
/// Erase a finished route: anything that extracts exactly one `String`.
type Endpoint = Box<dyn Fn(&mut Route) -> Option<String>>;

fn endpoint<F: Filter<Extract = HList![String]> + 'static>(f: F) -> Endpoint {
    Box::new(move |route| f.filter(route).map(|HCons(reply, HNil)| reply))
}

fn serve(endpoints: &[Endpoint], uri: &str) -> String {
    for endpoint in endpoints {
        if let Some(reply) = endpoint(&mut Route::new(uri)) {
            return reply;
        }
    }
    "404 not found".to_string()
}

// ANCHOR: solution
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
// ANCHOR_END: solution

fn main() {
    // ANCHOR: usage
    let endpoints =
        vec![endpoint(path("files").and(rest()).and(end()).map(
            |parts: Vec<String>| format!("file {}", parts.join("/")),
        ))];
    for uri in ["/files/docs/book/ch15.md", "/files", "/other"] {
        println!("{uri:<26} -> {}", serve(&endpoints, uri));
    }
    // ANCHOR_END: usage
}
