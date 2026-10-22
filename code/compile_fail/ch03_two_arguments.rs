// harness: compile-fail E0061 E0277
//! Two arguments where the function takes one tuple.

pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

pub trait IntoEndpoint {
    fn into_endpoint(self) -> Endpoint;
}

impl IntoEndpoint for (&str, u16) {
    fn into_endpoint(self) -> Endpoint {
        Endpoint {
            host: self.0.to_string(),
            port: self.1,
        }
    }
}

pub fn connect(target: impl IntoEndpoint) -> String {
    let Endpoint { host, port } = target.into_endpoint();
    format!("{host}:{port}")
}

// ANCHOR: caller
pub fn caller() -> String {
    connect("example.org", 8080)
}
// ANCHOR_END: caller
