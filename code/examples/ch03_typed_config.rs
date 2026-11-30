// harness: run
//! A configuration getter overloaded on its result: the caller's expected type
//! decides how the raw text is interpreted.
//!
//! Run with: `cargo run --example ch03_typed_config`

use std::collections::BTreeMap;

// ANCHOR: trait
/// A type that can be read from the raw text of a configuration entry.
/// `None` means the entry is missing.
trait FromConfig: Sized {
    fn from_config(key: &str, raw: Option<&str>) -> Result<Self, String>;
}

impl FromConfig for u16 {
    fn from_config(key: &str, raw: Option<&str>) -> Result<u16, String> {
        let raw = raw.ok_or_else(|| format!("missing `{key}`"))?;
        raw.parse()
            .map_err(|_| format!("`{key}`: {raw:?} is not a port number"))
    }
}

impl FromConfig for String {
    fn from_config(key: &str, raw: Option<&str>) -> Result<String, String> {
        raw.map(str::to_string)
            .ok_or_else(|| format!("missing `{key}`"))
    }
}

impl FromConfig for bool {
    fn from_config(key: &str, raw: Option<&str>) -> Result<bool, String> {
        match raw {
            Some("yes" | "true" | "on") => Ok(true),
            Some("no" | "false" | "off") | None => Ok(false),
            Some(other) => Err(format!("`{key}`: {other:?} is not yes or no")),
        }
    }
}

/// A comma-separated list.
impl FromConfig for Vec<String> {
    fn from_config(_key: &str, raw: Option<&str>) -> Result<Self, String> {
        let raw = raw.unwrap_or("");
        Ok(raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect())
    }
}

/// An optional entry: missing is fine, malformed is still an error. The impl
/// for `Option<T>` is built from the impl for `T`.
impl<T: FromConfig> FromConfig for Option<T> {
    fn from_config(key: &str, raw: Option<&str>) -> Result<Self, String> {
        match raw {
            None => Ok(None),
            Some(_) => T::from_config(key, raw).map(Some),
        }
    }
}
// ANCHOR_END: trait

// ANCHOR: config
struct Config {
    entries: BTreeMap<String, String>,
}

impl Config {
    fn parse(text: &str) -> Config {
        let entries = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .collect();
        Config { entries }
    }

    /// One method, many result types.
    fn get<T: FromConfig>(&self, key: &str) -> Result<T, String> {
        T::from_config(key, self.entries.get(key).map(String::as_str))
    }
}
// ANCHOR_END: config

fn main() {
    // ANCHOR: calls
    let config =
        Config::parse("port = 8080\nname = notes\nverbose = yes\ntags = a, b, c");

    let port: u16 = config.get("port").unwrap();
    let name: String = config.get("name").unwrap();
    let verbose: bool = config.get("verbose").unwrap();
    let tags: Vec<String> = config.get("tags").unwrap();
    let timeout: Option<u16> = config.get("timeout").unwrap();
    println!("{port} {name} {verbose} {tags:?} {timeout:?}");

    println!("{:?}", config.get::<u16>("name"));
    println!("{:?}", config.get::<u16>("timeout"));
    println!("{:?}", config.get::<Option<u16>>("name"));
    // ANCHOR_END: calls
}
