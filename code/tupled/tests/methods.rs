//! Overloaded methods.
#![cfg(feature = "macros")]

use tupled::{call, overloads};

#[derive(Debug, Clone, PartialEq)]
struct Log<T> {
    items: Vec<T>,
}

// ANCHOR: log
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
// ANCHOR_END: log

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
    #[cfg(any())]
    fn open(&self, path: MissingType) {}
    fn open(&self, port: u16) -> u16 {
        port
    }
    #[cfg(all())]
    fn open(&self, host: &str, port: u16) -> String {
        format!("{host}:{port}")
    }
}

#[test]
fn clauses_with_cfg() {
    assert_eq!(call!(Platform.open(80)), 80);
    assert_eq!(call!(Platform.open("localhost", 80)), "localhost:80");
}
