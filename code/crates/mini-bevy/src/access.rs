//! Access sets: which data a system reads and writes.
//!
//! Each parameter of a system registers its accesses when the system is
//! initialized, before it ever runs. Two accesses in one system that would
//! alias a mutable borrow are an error, reported right away; two systems whose
//! accesses are compatible may run in parallel.

use std::any::TypeId;
use std::collections::BTreeMap;

// ANCHOR: access
/// The reads and writes of one system.
#[derive(Debug, Clone, Default)]
pub struct Access {
    /// The system's name, for error messages.
    system: String,
    /// Every type read or written.
    entries: BTreeMap<Key, Entry>,
    /// An exclusive system: it may touch anything.
    exclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Resource(TypeId),
    Component(TypeId),
}

#[derive(Debug, Clone)]
struct Entry {
    mode: Mode,
    /// How the system asked for it: `Res<Score>`, `&mut Position`.
    param: String,
    /// What it is: `Score`, `Position`.
    data: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Read,
    Write,
}

impl Access {
    pub fn new(system: &str) -> Access {
        Access {
            system: system.to_string(),
            ..Access::default()
        }
    }

    pub fn add_resource_read<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Resource(TypeId::of::<T>()),
            Mode::Read,
            format!("Res<{data}>"),
            data,
        );
    }

    pub fn add_resource_write<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Resource(TypeId::of::<T>()),
            Mode::Write,
            format!("ResMut<{data}>"),
            data,
        );
    }

    pub fn add_component_read<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Component(TypeId::of::<T>()),
            Mode::Read,
            format!("&{data}"),
            data,
        );
    }

    pub fn add_component_write<T: 'static>(&mut self) {
        let data = short_type_name::<T>();
        self.add(
            Key::Component(TypeId::of::<T>()),
            Mode::Write,
            format!("&mut {data}"),
            data,
        );
    }

    pub fn set_exclusive(&mut self) {
        self.exclusive = true;
    }

    pub fn is_exclusive(&self) -> bool {
        self.exclusive
    }

    /// Record an access. Two reads of the same data are fine; anything else
    /// would create a mutable borrow that aliases another borrow.
    fn add(&mut self, key: Key, mode: Mode, param: String, data: String) {
        if let Some(previous) = self.entries.get(&key) {
            assert!(
                mode == Mode::Read && previous.mode == Mode::Read,
                "system `{}`: {param} conflicts with {} in the same system",
                self.system,
                previous.param
            );
            return;
        }
        self.entries.insert(key, Entry { mode, param, data });
    }

    /// Merge the accesses of another system (for a pipe of two systems, which
    /// run one after the other and so never conflict with each other).
    pub fn extend(&mut self, other: &Access) {
        for (key, entry) in &other.entries {
            // Keep a write already recorded: it is the stronger access.
            if self
                .entries
                .get(key)
                .is_none_or(|mine| mine.mode == Mode::Read)
            {
                self.entries.insert(*key, entry.clone());
            }
        }
        self.exclusive |= other.exclusive;
    }

    /// The independence relation of the scheduler: two systems may run at the
    /// same time if neither writes what the other reads or writes.
    pub fn is_compatible(&self, other: &Access) -> bool {
        self.conflicts_with(other).is_empty()
    }

    /// The data that both systems touch, at least one of them mutably.
    pub fn conflicts_with(&self, other: &Access) -> Vec<String> {
        if self.exclusive || other.exclusive {
            return vec!["World".to_string()];
        }
        self.entries
            .iter()
            .filter_map(|(key, mine)| {
                let theirs = other.entries.get(key)?;
                let conflict = mine.mode == Mode::Write || theirs.mode == Mode::Write;
                conflict.then(|| mine.data.clone())
            })
            .collect()
    }
}
// ANCHOR_END: access

/// `type_name` without module paths: `Vec<Score>`, not
/// `alloc::vec::Vec<game::Score>`.
pub fn short_type_name<T: ?Sized>() -> String {
    let in_path = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
    // Pieces such as `alloc::vec::Vec<` and `game::Score>`: a path, then at
    // most one other character. Keep the last segment of each path.
    std::any::type_name::<T>()
        .split_inclusive(|c| !in_path(c))
        .flat_map(|piece| {
            let path = piece.trim_end_matches(|c| !in_path(c));
            let last = path.rsplit_once("::").map_or(path, |(_, last)| last);
            [last, &piece[path.len()..]]
        })
        .collect()
}
