//! An spnav protocol server, so that Blender (and FreeCAD, and anything else linked against
//! libspnav) sees this daemon as `spacenavd` and gets real 6-DoF motion.
//!
//! Blender resolves the daemon over `$SPNAV_SOCKET`/`/etc/spnavrc`, so a user-owned `AF_UNIX`
//! socket is sufficient — no root, no `/var/run/spnav.sock`. See
//! `docs/superpowers/specs/2026-08-17-per-application-driver-design.md`.
//!
//! ## Wire protocol
//!
//! libspnav's classic `AF_UNIX` protocol is a stream of fixed-size 32-byte packets: eight
//! little-endian `i32` words. This was verified against the client-side decoder actually
//! linked into Blender, `spnav.c`'s `proc_event()` (also `proto.h`'s `UEV_*` enum), from the
//! locally installed libspnav sources (`/usr/include/spnav.h`, `pkg-config libspnav`, and the
//! full source checkout under `~/libspnav`). `/usr/include/spnav.h` only declares the
//! client-facing API (`spnav_event` structs); it does not document the wire format, so the
//! source in `spnav.c`/`proto.h` is the authority here, and it **corrects** one detail assumed
//! in the task brief:
//!
//! - Motion event: `[UEV_MOTION(0), x, y, z, rx, ry, rz, period_ms]` — exactly as assumed.
//! - Button event: `[UEV_PRESS(1) | UEV_RELEASE(2), button_index, 0, 0, 0, 0, 0, 0]`.
//!   The press/release state is **not** a separate word — it is carried by the leading word
//!   itself being `UEV_PRESS` (1) for a press or `UEV_RELEASE` (2) for a release. The second
//!   word is the button index directly (`data[1] = bnum` in `proc_event`). The brief's assumed
//!   layout — `[1, press_flag, button_index, ...]` with a fixed leading `1` and a separate
//!   press/release word — does not match the decoder Blender actually runs; `encode_button`
//!   below follows the header/source, not the brief.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Wire event type tags from libspnav's `proto.h` (`enum { UEV_MOTION, UEV_PRESS, UEV_RELEASE,
/// ... }`).
const UEV_MOTION: i32 = 0;
const UEV_PRESS: i32 = 1;
const UEV_RELEASE: i32 = 2;

/// A running spnav server: one listening socket plus whatever clients are currently connected.
pub struct SpnavServer {
    listener: UnixListener,
    path: PathBuf,
    clients: Vec<UnixStream>,
}

impl SpnavServer {
    /// Binds the spnav socket at `path`.
    ///
    /// If a file already exists at `path`, this first tries to connect to it: if the connect
    /// succeeds, some other process genuinely owns that socket and we must not steal it. If the
    /// connect fails, the file is a leftover from a crashed run and is removed before binding.
    pub fn bind(path: &Path) -> Result<SpnavServer> {
        if path.exists() {
            match UnixStream::connect(path) {
                Ok(_) => {
                    return Err(Error::Protocol(format!(
                        "spnav socket {} is already in use by another process",
                        path.display()
                    )));
                }
                Err(_) => {
                    // Nothing answered: this is a stale file from a previous run, not a live
                    // server. Safe to remove and rebind.
                    std::fs::remove_file(path)?;
                }
            }
        }

        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let listener = UnixListener::bind(path)?;
        listener.set_nonblocking(true)?;

        Ok(SpnavServer {
            listener,
            path: path.to_path_buf(),
            clients: Vec::new(),
        })
    }

    /// The path this server is bound to.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Accepts any pending connections and drops any clients that have gone away.
    /// Non-blocking: never waits on the network.
    pub fn poll_clients(&mut self) {
        loop {
            match self.listener.accept() {
                Ok((stream, _addr)) => {
                    if stream.set_nonblocking(true).is_ok() {
                        self.clients.push(stream);
                    }
                    // If we somehow can't make it non-blocking, drop it silently rather than
                    // risk stalling the motion path on it later.
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        self.clients.retain_mut(is_client_alive);
    }

    /// Broadcasts a motion event to every connected client.
    #[allow(clippy::too_many_arguments)] // one argument per 6-DoF axis plus period_ms, mirroring the wire packet
    pub fn send_motion(&mut self, x: i32, y: i32, z: i32, rx: i32, ry: i32, rz: i32, period_ms: i32) {
        let packet = encode_motion(x, y, z, rx, ry, rz, period_ms);
        self.broadcast(&packet);
    }

    /// Broadcasts a button event to every connected client.
    pub fn send_button(&mut self, index: i32, pressed: bool) {
        let packet = encode_button(index, pressed);
        self.broadcast(&packet);
    }

    /// The number of currently connected clients.
    pub fn client_count(&self) -> usize {
        self.clients.len()
    }

    /// Writes `packet` to every client, dropping any client that errors (including a full
    /// buffer, since writes are non-blocking) rather than ever waiting on it. A stalled or
    /// disconnected client must never hold up the motion path.
    fn broadcast(&mut self, packet: &[u8; 32]) {
        self.clients.retain_mut(|client| client.write_all(packet).is_ok());
    }
}

impl Drop for SpnavServer {
    fn drop(&mut self) {
        // Best-effort: leaving the socket file behind is harmless (the next `bind` cleans up a
        // stale one), but removing it promptly avoids a window where a new client could connect
        // to a socket file with nothing behind it.
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Returns whether `stream` still looks connected, draining (and discarding) any bytes the
/// client has sent in the process. This server does not implement libspnav's request/response
/// side channel, so incoming bytes are not meaningful to us — only whether the peer is still
/// there.
fn is_client_alive(stream: &mut UnixStream) -> bool {
    let mut buf = [0u8; 64];
    match stream.read(&mut buf) {
        Ok(0) => false,
        Ok(_) => true,
        Err(e) if e.kind() == ErrorKind::WouldBlock => true,
        Err(_) => false,
    }
}

/// Encodes a motion event: `[UEV_MOTION, x, y, z, rx, ry, rz, period_ms]` as eight
/// little-endian `i32` words. Pure and independently testable.
pub fn encode_motion(x: i32, y: i32, z: i32, rx: i32, ry: i32, rz: i32, period_ms: i32) -> [u8; 32] {
    encode_words([UEV_MOTION, x, y, z, rx, ry, rz, period_ms])
}

/// Encodes a button event. The leading word is `UEV_PRESS` or `UEV_RELEASE` (the press/release
/// state, per libspnav's wire format — see the module docs); the second word is the button
/// index; the rest are zero. Pure and independently testable.
pub fn encode_button(index: i32, pressed: bool) -> [u8; 32] {
    let event_type = if pressed { UEV_PRESS } else { UEV_RELEASE };
    encode_words([event_type, index, 0, 0, 0, 0, 0, 0])
}

fn encode_words(words: [i32; 8]) -> [u8; 32] {
    let mut buf = [0u8; 32];
    for (i, word) in words.iter().enumerate() {
        buf[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    buf
}

/// The default spnav socket path: `$XDG_RUNTIME_DIR/smnld/spnav.sock`, falling back to
/// `/tmp/smnld-$UID/spnav.sock` when `XDG_RUNTIME_DIR` isn't set. Never `/var/run/spnav.sock` —
/// that needs root, which this daemon does not have.
pub fn default_socket_path() -> PathBuf {
    match std::env::var("XDG_RUNTIME_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir).join("smnld").join("spnav.sock"),
        _ => PathBuf::from(format!("/tmp/smnld-{}", current_uid())).join("spnav.sock"),
    }
}

/// The exact shell line the user should run so libspnav clients (Blender, FreeCAD, ...) find
/// this server instead of a real `spacenavd`.
pub fn export_line(path: &Path) -> String {
    format!("export SPNAV_SOCKET={}", path.display())
}

/// The real UID of this process, read from `/proc/self/status` so that `default_socket_path`'s
/// fallback doesn't need a `libc` dependency just for `getuid(2)`.
fn current_uid() -> u32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                line.strip_prefix("Uid:")
                    .and_then(|rest| rest.split_whitespace().next())
                    .and_then(|s| s.parse().ok())
            })
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_socket_path(tag: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "nlserver-spnav-test-{}-{tag}-{n}.sock",
            std::process::id()
        ))
    }

    #[test]
    fn encode_motion_layout() {
        let packet = encode_motion(1, -2, 3, -4, 5, -6, 16);
        let mut expected = [0u8; 32];
        for (i, word) in [0i32, 1, -2, 3, -4, 5, -6, 16].iter().enumerate() {
            expected[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        assert_eq!(packet, expected);
        // Spot-check the leading tag and one negative value's byte layout directly.
        assert_eq!(&packet[0..4], &0i32.to_le_bytes()); // UEV_MOTION
        assert_eq!(&packet[4..8], &1i32.to_le_bytes());
        assert_eq!(&packet[12..16], &3i32.to_le_bytes());
        assert_eq!(&packet[28..32], &16i32.to_le_bytes()); // period_ms
    }

    #[test]
    fn encode_button_press_layout() {
        let packet = encode_button(2, true);
        let mut expected = [0u8; 32];
        for (i, word) in [1i32, 2, 0, 0, 0, 0, 0, 0].iter().enumerate() {
            expected[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        assert_eq!(packet, expected);
        assert_eq!(&packet[0..4], &1i32.to_le_bytes()); // UEV_PRESS
        assert_eq!(&packet[4..8], &2i32.to_le_bytes()); // button index
    }

    #[test]
    fn encode_button_release_layout() {
        let packet = encode_button(5, false);
        let mut expected = [0u8; 32];
        for (i, word) in [2i32, 5, 0, 0, 0, 0, 0, 0].iter().enumerate() {
            expected[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        assert_eq!(packet, expected);
        assert_eq!(&packet[0..4], &2i32.to_le_bytes()); // UEV_RELEASE
    }

    #[test]
    fn bind_connect_and_receive_round_trip() {
        let path = temp_socket_path("roundtrip");
        let mut server = SpnavServer::bind(&path).expect("bind should succeed on a fresh path");
        assert_eq!(server.path(), path.as_path());

        let mut client = UnixStream::connect(&path).expect("client should connect");
        server.poll_clients();
        assert_eq!(server.client_count(), 1);

        server.send_motion(10, 20, 30, 40, 50, 60, 16);

        let mut buf = [0u8; 32];
        client.read_exact(&mut buf).expect("client should receive a full motion packet");
        assert_eq!(buf, encode_motion(10, 20, 30, 40, 50, 60, 16));

        server.send_button(3, true);
        let mut buf = [0u8; 32];
        client.read_exact(&mut buf).expect("client should receive a full button packet");
        assert_eq!(buf, encode_button(3, true));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn abrupt_client_disconnect_is_dropped_without_error() {
        let path = temp_socket_path("disconnect");
        let mut server = SpnavServer::bind(&path).expect("bind should succeed on a fresh path");

        let client = UnixStream::connect(&path).expect("client should connect");
        server.poll_clients();
        assert_eq!(server.client_count(), 1);

        drop(client);

        // Neither of these must panic or otherwise propagate the peer's disappearance.
        server.send_motion(0, 0, 0, 0, 0, 0, 0);
        server.poll_clients();
        assert_eq!(server.client_count(), 0);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bind_refuses_to_steal_a_live_socket() {
        let path = temp_socket_path("active");
        let _owner = UnixListener::bind(&path).expect("owner listener should bind");

        let result = SpnavServer::bind(&path);
        assert!(
            result.is_err(),
            "bind must refuse a socket path something is genuinely listening on"
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bind_cleans_up_a_stale_socket_file() {
        let path = temp_socket_path("stale");
        {
            let _owner = UnixListener::bind(&path).expect("owner listener should bind");
            // Dropped here: the fd closes but the socket file is left behind on disk, exactly
            // like a crashed daemon would leave it.
        }
        assert!(path.exists(), "the stale socket file should still be on disk");

        let server = SpnavServer::bind(&path)
            .expect("bind should clean up a stale file that nothing is listening on");
        assert_eq!(server.path(), path.as_path());

        let _ = std::fs::remove_file(&path);
    }
}
