//! The discovery endpoint: `GET /3dconnexion/nlproxy`.
//!
//! Served on both the fixed discovery port (8181) and the WebSocket port itself;
//! only the presence of `Upgrade: websocket` routes a request elsewhere. This module
//! is pure — it parses a request head string and returns a response string. No
//! sockets, no I/O; that belongs to the TLS listener.

/// Sent as the `Server:` header. The real one says `3DxNLServer`; being honest about
/// what this is costs nothing, because the client never inspects it.
pub const SERVER_NAME: &str = "smnld";
/// Reported in the discovery body. Shaped like the real one's `1.5.0.21893`.
pub const VERSION: &str = "0.1.0";

/// A parsed HTTP request head. Only what this server needs.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub origin: Option<String>,
    pub upgrade_websocket: bool,
    headers: Vec<(String, String)>,
}

impl Request {
    /// Parse a request head (everything up to and including the blank line).
    /// Returns `None` rather than erroring on garbage — a malformed head is simply
    /// not a request we serve.
    pub fn parse(head: &str) -> Option<Request> {
        let mut lines = head.split("\r\n").filter(|l| !l.is_empty());
        let start = lines.next()?;
        let mut parts = start.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();

        let mut headers = Vec::new();
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }

        let origin = headers
            .iter()
            .find(|(k, _)| k == "origin")
            .map(|(_, v)| v.clone());
        let upgrade_websocket = headers
            .iter()
            .any(|(k, v)| k == "upgrade" && v.eq_ignore_ascii_case("websocket"));

        Some(Request {
            method,
            path,
            origin,
            upgrade_websocket,
            headers,
        })
    }

    /// Look up a header by lowercase name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn cors(origin: Option<&String>) -> String {
    // Reflected, not allowlisted — this mirrors the real server, and Onshape's page
    // will not accept the response without it.
    match origin {
        Some(o) => format!("Access-Control-Allow-Origin: {o}\r\n"),
        None => String::new(),
    }
}

/// Build a complete HTTP/1.1 response for a discovery request.
pub fn respond(req: &Request, ws_port: u16) -> String {
    let is_nlproxy = req.path.starts_with("/3dconnexion/nlproxy");

    if req.method.eq_ignore_ascii_case("OPTIONS") {
        return format!(
            "HTTP/1.1 204 No Content\r\n\
             Server: {SERVER_NAME}\r\n\
             {}Access-Control-Allow-Methods: GET, OPTIONS\r\n\
             Access-Control-Allow-Headers: accept, content-type\r\n\
             Content-Length: 0\r\n\r\n",
            cors(req.origin.as_ref())
        );
    }

    if !is_nlproxy {
        return format!(
            "HTTP/1.1 404 Not Found\r\nServer: {SERVER_NAME}\r\nContent-Length: 0\r\n\r\n"
        );
    }

    if !req.method.eq_ignore_ascii_case("GET") {
        return format!(
            "HTTP/1.1 405 Method Not Allowed\r\n\
             Server: {SERVER_NAME}\r\nAllow: GET, OPTIONS\r\nContent-Length: 0\r\n\r\n"
        );
    }

    // The port is whatever we were configured with. Hardcoding it here would let
    // --port silently advertise a socket nobody is listening on.
    let body = format!("{{\"port\":{ws_port},\"version\":\"{VERSION}\"}}");
    format!(
        "HTTP/1.1 200 OK\r\n\
         Server: {SERVER_NAME}\r\n\
         {}Content-Type: application/json; charset=utf-8\r\n\
         Cache-Control: no-cache\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Content-Length: {}\r\n\r\n{body}",
        cors(req.origin.as_ref()),
        body.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_REQUEST: &str = "GET /3dconnexion/nlproxy HTTP/1.1\r\n\
        Host: 127.51.68.120:8181\r\n\
        Accept: application/json; charset=utf-8\r\n\
        Origin: https://cad.onshape.com\r\n\
        \r\n";

    #[test]
    fn parses_the_real_discovery_request() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        assert_eq!(r.method, "GET");
        assert_eq!(r.path, "/3dconnexion/nlproxy");
        assert_eq!(r.origin.as_deref(), Some("https://cad.onshape.com"));
        assert!(!r.upgrade_websocket);
    }

    #[test]
    fn detects_a_websocket_upgrade_case_insensitively() {
        let head = "GET /3dconnexion/3dmouse HTTP/1.1\r\n\
            Connection: Upgrade\r\n\
            UPGRADE: WebSocket\r\n\
            Sec-WebSocket-Protocol: wamp\r\n\r\n";
        let r = Request::parse(head).unwrap();
        assert!(r.upgrade_websocket);
        assert_eq!(r.header("sec-websocket-protocol").unwrap(), "wamp");
    }

    #[test]
    fn the_response_advertises_the_configured_port_not_a_constant() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        let body_of = |p: u16| {
            let resp = respond(&r, p);
            resp.split("\r\n\r\n").nth(1).unwrap().to_string()
        };
        assert!(body_of(8182).contains("\"port\":8182"), "{}", body_of(8182));
        assert!(body_of(9999).contains("\"port\":9999"), "{}", body_of(9999));
    }

    #[test]
    fn the_origin_is_echoed_not_allowlisted() {
        let head = REAL_REQUEST.replace("https://cad.onshape.com", "https://evil.example.com");
        let r = Request::parse(&head).unwrap();
        let resp = respond(&r, 8182);
        assert!(
            resp.contains("Access-Control-Allow-Origin: https://evil.example.com"),
            "the real server reflects the Origin; matching it is deliberate:\n{resp}"
        );
    }

    #[test]
    fn a_request_without_an_origin_omits_the_cors_header() {
        let head = "GET /3dconnexion/nlproxy HTTP/1.1\r\nHost: x\r\n\r\n";
        let r = Request::parse(head).unwrap();
        let resp = respond(&r, 8182);
        assert!(!resp.contains("Access-Control-Allow-Origin"), "{resp}");
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
    }

    #[test]
    fn carries_the_documented_headers() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        let resp = respond(&r, 8182);
        assert!(resp.contains("Content-Type: application/json; charset=utf-8"));
        assert!(resp.contains("Cache-Control: no-cache"));
        assert!(resp.contains("X-Content-Type-Options: nosniff"));
        assert!(resp.contains("Content-Length: "));
        let body = resp.split("\r\n\r\n").nth(1).unwrap();
        let declared: usize = resp
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(declared, body.len(), "Content-Length disagrees with the body");
    }

    #[test]
    fn an_unknown_path_is_404_and_a_bad_method_is_405() {
        let miss = Request::parse("GET /nope HTTP/1.1\r\n\r\n").unwrap();
        assert!(respond(&miss, 8182).starts_with("HTTP/1.1 404"));
        let bad = Request::parse("POST /3dconnexion/nlproxy HTTP/1.1\r\n\r\n").unwrap();
        assert!(respond(&bad, 8182).starts_with("HTTP/1.1 405"));
    }

    #[test]
    fn options_is_answered_for_preflight() {
        let head = "OPTIONS /3dconnexion/nlproxy HTTP/1.1\r\n\
            Origin: https://cad.onshape.com\r\n\r\n";
        let r = Request::parse(head).unwrap();
        let resp = respond(&r, 8182);
        assert!(resp.starts_with("HTTP/1.1 204"), "{resp}");
        assert!(resp.contains("Access-Control-Allow-Origin: https://cad.onshape.com"));
    }

    #[test]
    fn garbage_does_not_panic() {
        assert!(Request::parse("").is_none());
        assert!(Request::parse("\r\n\r\n").is_none());
        assert!(Request::parse("GET").is_none());
    }
}
