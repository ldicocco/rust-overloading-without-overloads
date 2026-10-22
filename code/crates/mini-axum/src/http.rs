//! Requests, responses and status codes: just enough HTTP for the examples.

use std::fmt;

/// An HTTP status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusCode(pub u16);

impl StatusCode {
    pub const OK: StatusCode = StatusCode(200);
    pub const CREATED: StatusCode = StatusCode(201);
    pub const NO_CONTENT: StatusCode = StatusCode(204);
    pub const BAD_REQUEST: StatusCode = StatusCode(400);
    pub const UNAUTHORIZED: StatusCode = StatusCode(401);
    pub const NOT_FOUND: StatusCode = StatusCode(404);
    pub const METHOD_NOT_ALLOWED: StatusCode = StatusCode(405);
    pub const UNPROCESSABLE_ENTITY: StatusCode = StatusCode(422);
    pub const INTERNAL_SERVER_ERROR: StatusCode = StatusCode(500);
}

impl fmt::Display for StatusCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ANCHOR: parts
/// Everything about a request except its body. Extractors that implement
/// `FromRequestParts` see only this, through `&mut Parts`.
#[derive(Debug, Clone, Default)]
pub struct Parts {
    pub method: String,
    pub path: String,
    /// The decoded query string, in order: `?a=1&b=2` is `[("a", "1"), ("b", "2")]`.
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    /// Filled in by the router from the route's pattern: `/users/{id}` matched
    /// against `/users/7` gives `[("id", "7")]`.
    pub path_params: Vec<(String, String)>,
}
// ANCHOR_END: parts

impl Parts {
    /// The value of the first header named `name` (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

// ANCHOR: request
/// A request: its parts and a body, which can be consumed only once.
#[derive(Debug, Clone, Default)]
pub struct Request {
    pub parts: Parts,
    pub body: String,
}
// ANCHOR_END: request

impl Request {
    /// A request with the given method, URI (`/path?query`) and body.
    pub fn new(method: &str, uri: &str, body: &str) -> Request {
        let (path, query) = uri.split_once('?').unwrap_or((uri, ""));
        Request {
            parts: Parts {
                method: method.to_string(),
                path: path.to_string(),
                query: parse_pairs(query),
                ..Parts::default()
            },
            body: body.to_string(),
        }
    }

    pub fn get(uri: &str) -> Request {
        Request::new("GET", uri, "")
    }

    pub fn post(uri: &str, body: &str) -> Request {
        Request::new("POST", uri, body)
    }

    /// Add a header (builder style).
    pub fn header(mut self, name: &str, value: &str) -> Request {
        self.parts
            .headers
            .push((name.to_string(), value.to_string()));
        self
    }

    pub fn into_parts(self) -> (Parts, String) {
        (self.parts, self.body)
    }

    pub fn from_parts(parts: Parts, body: String) -> Request {
        Request { parts, body }
    }
}

// ANCHOR: response
/// A response: a status, headers and a text body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: StatusCode,
    pub headers: Vec<(String, String)>,
    pub body: String,
}
// ANCHOR_END: response

impl Response {
    pub fn new(status: StatusCode, body: impl Into<String>) -> Response {
        Response {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }
}

/// `200 hello`: the status and the body, as the examples print them (`204` alone
/// when the body is empty).
impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `f.pad` honors width and alignment: `{response:<20}`.
        match self.body.as_str() {
            "" => f.pad(&self.status.to_string()),
            body => f.pad(&format!("{} {body}", self.status)),
        }
    }
}

/// Split `a=1&b=2` into pairs (`+` stands for a space; no percent-decoding).
pub fn parse_pairs(s: &str) -> Vec<(String, String)> {
    s.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (k.replace('+', " "), v.replace('+', " "))
        })
        .collect()
}
