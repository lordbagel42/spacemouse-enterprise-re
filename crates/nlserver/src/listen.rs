//! The TLS listener: subprotocol negotiation and request routing.
//!
//! Two ports are served: a fixed discovery port (8181, plain HTTP-over-TLS) and the
//! configurable WebSocket port (default 8182). Discovery is pure request/response;
//! the WebSocket port additionally negotiates the `wamp` subprotocol and hands the
//! resulting stream to a caller-supplied handler.

use crate::cert::CaBundle;
use crate::discovery::{respond, Request};
use crate::error::{Error, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::{server::TlsStream, TlsAcceptor};
use tokio_tungstenite::WebSocketStream;

/// The only subprotocol carrying the 3Dconnexion object model.
pub const SUBPROTOCOL: &str = "wamp";

pub type WsStream = WebSocketStream<TlsStream<TcpStream>>;

/// Pick a subprotocol from the client's offer.
///
/// Only `wamp` is accepted. The real server also accepts `wamp.2.json` and then
/// silently ignores every subsequent call; reproducing that would turn a clear
/// handshake failure into an unexplained dead session.
pub fn negotiate_subprotocol(offered: Option<&str>) -> Result<&'static str> {
    let offered = offered.unwrap_or("");
    let has_wamp = offered
        .split(',')
        .map(|p| p.trim())
        .any(|p| p.eq_ignore_ascii_case(SUBPROTOCOL));
    if has_wamp {
        Ok(SUBPROTOCOL)
    } else {
        Err(Error::Protocol(format!(
            "no valid sub-protocol offered ({offered:?}); this server implements {SUBPROTOCOL}"
        )))
    }
}

/// Build a rustls server config from the generated leaf.
pub fn tls_config(bundle: &CaBundle) -> Result<Arc<ServerConfig>> {
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut bundle.leaf_pem.as_bytes())
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| Error::Cert(format!("leaf pem: {e}")))?;
    if certs.is_empty() {
        return Err(Error::Cert("no certificate in the leaf pem".into()));
    }
    let key: PrivateKeyDer<'static> =
        rustls_pemfile::private_key(&mut bundle.leaf_key_pem.as_bytes())
            .map_err(|e| Error::Cert(format!("leaf key: {e}")))?
            .ok_or_else(|| Error::Cert("no private key in the leaf key pem".into()))?;

    let mut cfg = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| Error::Cert(e.to_string()))?;
    // Deliberately no h2: the WebSocket upgrade is HTTP/1.1 only.
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(cfg))
}

/// Read an HTTP request head from a TLS stream, up to the blank line.
async fn read_head(stream: &mut TlsStream<TcpStream>) -> Result<String> {
    let mut buf = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    // Bounded so a client that never sends a blank line cannot grow this forever.
    while buf.len() < 16 * 1024 {
        let n = stream.read(&mut byte).await?;
        if n == 0 {
            break;
        }
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Serve the discovery endpoint only. Used on port 8181.
pub async fn serve_discovery(addr: SocketAddr, ws_port: u16, tls: Arc<ServerConfig>) -> Result<()> {
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("binding {addr}: {e} — is another 3Dx server running?"),
        ))
    })?;
    let acceptor = TlsAcceptor::from(tls);
    loop {
        let (tcp, _peer) = listener.accept().await?;
        let acceptor = acceptor.clone();
        // One task per connection; a failed handshake must not stop the listener.
        tokio::spawn(async move {
            let Ok(mut stream) = acceptor.accept(tcp).await else {
                return;
            };
            let Ok(head) = read_head(&mut stream).await else {
                return;
            };
            let Some(req) = Request::parse(&head) else {
                return;
            };
            let resp = respond(&req, ws_port);
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}

use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request as HsRequest, Response as HsResponse,
};
use tokio_tungstenite::tungstenite::http::{header, HeaderValue, StatusCode};

/// Handshake callback that enforces the subprotocol and echoes it back.
struct WampOnly;

impl Callback for WampOnly {
    fn on_request(
        self,
        request: &HsRequest,
        mut response: HsResponse,
    ) -> std::result::Result<HsResponse, ErrorResponse> {
        let offered = request
            .headers()
            .get("sec-websocket-protocol")
            .and_then(|v| v.to_str().ok());
        match negotiate_subprotocol(offered) {
            Ok(chosen) => {
                response.headers_mut().insert(
                    header::SEC_WEBSOCKET_PROTOCOL,
                    HeaderValue::from_static(chosen),
                );
                Ok(response)
            }
            Err(e) => {
                let mut resp = ErrorResponse::new(Some(e.to_string()));
                *resp.status_mut() = StatusCode::BAD_REQUEST;
                Err(resp)
            }
        }
    }
}

/// Serve the WebSocket port.
///
/// `_ws_port` is unused: discovery is served separately by [`serve_discovery`] on its
/// own port (8181). It stays in the signature — rather than being dropped — so this
/// function's call sites do not need to change if a later task ends up needing it
/// (e.g. to serve discovery here too; see the module-level note on that limitation).
pub async fn serve_ws<F, Fut>(
    addr: SocketAddr,
    _ws_port: u16,
    tls: Arc<ServerConfig>,
    on_conn: F,
) -> Result<()>
where
    F: Fn(WsStream, String) -> Fut + Send + Sync + Clone + 'static,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("binding {addr}: {e} — is another 3Dx server running?"),
        ))
    })?;
    let acceptor = TlsAcceptor::from(tls);
    let mut conn_seq: u64 = 0;

    loop {
        let (tcp, _peer) = listener.accept().await?;
        conn_seq += 1;
        let conn_id = format!("c{conn_seq}");
        let acceptor = acceptor.clone();
        let on_conn = on_conn.clone();

        tokio::spawn(async move {
            let Ok(stream) = acceptor.accept(tcp).await else {
                return;
            };
            // Peek at the head to decide: plain discovery, or a WebSocket upgrade.
            // tungstenite needs the head unconsumed, so this uses its own callback
            // rather than reading first. Serving plain discovery on this port from
            // here would conflict with that; see the module-level note — it is a
            // known, accepted limitation for this stage (discovery lives on 8181).
            match tokio_tungstenite::accept_hdr_async(stream, WampOnly).await {
                Ok(ws) => on_conn(ws, conn_id).await,
                Err(_) => {
                    // Not a WebSocket request (or a refused subprotocol). tungstenite
                    // has already written the error response for the refusal case.
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wamp_is_accepted() {
        assert_eq!(negotiate_subprotocol(Some("wamp")).unwrap(), "wamp");
        // Onshape sends a single value, but a browser may send a list.
        assert_eq!(negotiate_subprotocol(Some("wamp, wamp.2.json")).unwrap(), "wamp");
        assert_eq!(negotiate_subprotocol(Some("wamp.2.json, wamp")).unwrap(), "wamp");
    }

    #[test]
    fn wamp2_alone_is_refused_because_we_do_not_implement_it() {
        // The real server accepts this and then ignores every call. Accepting a
        // protocol we do not implement would reproduce that silent failure.
        assert!(negotiate_subprotocol(Some("wamp.2.json")).is_err());
        assert!(negotiate_subprotocol(Some("wamp.2.msgpack")).is_err());
        assert!(negotiate_subprotocol(Some("wamp.json")).is_err());
    }

    #[test]
    fn no_subprotocol_is_refused() {
        assert!(negotiate_subprotocol(None).is_err());
        assert!(negotiate_subprotocol(Some("")).is_err());
    }

    #[test]
    fn tls_config_builds_from_a_generated_bundle() {
        let bundle = crate::cert::generate().unwrap();
        let cfg = tls_config(&bundle).expect("tls config");
        assert!(!cfg.alpn_protocols.contains(&b"h2".to_vec()), "h2 would break ws");
    }

    #[test]
    fn tls_config_rejects_a_bundle_with_no_certificate() {
        let mut bundle = crate::cert::generate().unwrap();
        bundle.leaf_pem = String::new();
        assert!(tls_config(&bundle).is_err());
    }
}
