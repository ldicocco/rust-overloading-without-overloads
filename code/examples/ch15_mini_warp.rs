// harness: run
//! A miniature of warp's filters: each filter extracts a heterogeneous list of
//! values, `and` appends the lists, and `map` calls a function with the values
//! spread out as arguments.
//!
//! Run with: `cargo run --example ch15_mini_warp`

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

// ANCHOR: route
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
// ANCHOR_END: route

// ANCHOR: filter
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
// ANCHOR_END: filter

// ANCHOR: basic_filters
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
// ANCHOR_END: basic_filters

// ANCHOR: and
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
// ANCHOR_END: and

// ANCHOR: func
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
// ANCHOR_END: func

// ANCHOR: map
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
// ANCHOR_END: map

// ANCHOR: serve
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
// ANCHOR_END: serve

fn short<T>(_: &T) -> String {
    std::any::type_name::<T>().replace("ch15_mini_warp::", "")
}

fn main() {
    // ANCHOR: main
    let post_of_user = path("users")
        .and(param::<u32>())
        .and(path("posts"))
        .and(param::<String>())
        .and(end());

    // What `post_of_user` extracts: the two `path` filters contributed nothing.
    let mut route = Route::new("/users/7/posts/hello");
    let extracted = post_of_user.filter(&mut route).unwrap();
    println!("{extracted:?}");
    println!("{}", short(&extracted));

    let endpoints = vec![
        endpoint(
            post_of_user
                .map(|id: u32, slug: String| format!("post {slug} of user {id}")),
        ),
        endpoint(
            path("search")
                .and(query::<String>("q"))
                .and(query::<u32>("page"))
                .and(end())
                .map(|q: String, page: u32| format!("search {q:?}, page {page}")),
        ),
        endpoint(path("ping").and(end()).map(|| "pong".to_string())),
    ];

    for uri in [
        "/users/7/posts/hello",
        "/users/x/posts/hello",
        "/search?q=rust&page=2",
        "/search?q=rust",
        "/ping",
    ] {
        println!("{uri:<22} -> {}", serve(&endpoints, uri));
    }
    // ANCHOR_END: main
}
