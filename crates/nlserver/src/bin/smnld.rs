use clap::{Parser, Subcommand};
use futures_util::{SinkExt, StreamExt};
use nlserver::cert::{self, stores, CaBundle, Store};
use nlserver::device::{self, DeviceEvent};
use nlserver::listen::{self, WsStream};
use nlserver::protolog::{Direction, ProtoLog};
use nlserver::session::{Session, IDLE_TIMEOUT};
use nlserver::wamp::Message;
use nlserver::{Error, Result, DEFAULT_WS_PORT, DISCOVERY_PORT, NL_ADDR_STR};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use tokio_tungstenite::tungstenite::Message as WsMessage;

#[derive(Parser)]
#[command(name = "smnld", about = "Drive Onshape from a SpaceMouse Enterprise")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Generate the local CA and install it into trust stores.
    Setup {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long, default_value = "default")]
        stores: String,
        #[arg(long)]
        uninstall: bool,
        /// Skip the confirmation prompt.
        #[arg(long)]
        yes: bool,
    },
    /// Run the daemon.
    Serve {
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Append every frame, both directions, as NDJSON.
        #[arg(long)]
        log: Option<PathBuf>,
        #[arg(long, default_value_t = DEFAULT_WS_PORT)]
        port: u16,
    },
    /// Report ports, trust state and device presence.
    Status {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("smnld: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Setup {
            dir,
            stores: which,
            uninstall,
            yes,
        } => cmd_setup(dir, &which, uninstall, yes),
        Cmd::Serve { dir, log, port } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmd_serve(dir, log, port))
        }
        Cmd::Status { dir } => cmd_status(dir),
    }
}

fn resolve_dir(dir: Option<PathBuf>) -> PathBuf {
    dir.unwrap_or_else(cert::data_dir)
}

fn cmd_setup(dir: Option<PathBuf>, which: &str, uninstall: bool, yes: bool) -> Result<()> {
    let dir = resolve_dir(dir);
    let selected = Store::parse(which)?;

    let plan = if uninstall {
        stores::plan_uninstall(&selected)
    } else {
        let (bundle, made) = cert::load_or_generate(&dir)?;
        println!(
            "{} certificate material in {}",
            if made { "Generated" } else { "Using existing" },
            dir.display()
        );
        // The plan we are about to print — and the sudo prompt it earns — rests
        // entirely on the claim that this CA cannot sign for any host but
        // 127.51.68.120. Prove that before saying it: a `--dir` pointed at a
        // foreign bundle, or any CA dropped into the data dir by something else,
        // must not get laundered into a system trust store on the strength of an
        // unverified sentence.
        cert::generate::verify_ca_is_constrained(&bundle.ca_pem)?;
        stores::plan_install(&selected, &dir.join("ca.pem"))
    };

    if plan.steps.is_empty() {
        println!("Nothing to do for stores: {which}");
        return Ok(());
    }

    // Say exactly what is about to happen. This installs (or removes) a trust
    // anchor; the user gets to read the commands first. The "constrained to"
    // claim is only ever printed here for the install path, and only after
    // `verify_ca_is_constrained` has already succeeded above.
    if uninstall {
        println!(
            "\nAbout to REMOVE the smnld local CA. These commands will run:\n\n{}\n",
            plan.describe()
        );
    } else {
        println!(
            "\nAbout to TRUST the smnld local CA. It is constrained to {NL_ADDR_STR} and cannot\n\
             sign for any other host — verified just now. These commands will run:\n\n{}\n",
            plan.describe()
        );
    }
    if !yes {
        print!("Proceed? [y/N] ");
        use std::io::Write;
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if !answer.trim().eq_ignore_ascii_case("y") {
            println!("Aborted; nothing was changed.");
            return Ok(());
        }
    }

    let mut runner = stores::RealRunner;
    if uninstall {
        stores::uninstall(&selected, &mut runner)?;
        println!("Removed. Restart the browser for it to notice.");
    } else {
        stores::install(&selected, &dir.join("ca.pem"), &mut runner)?;
        println!("Trusted. Restart the browser, then run: smnld serve");
    }
    Ok(())
}

fn cmd_status(dir: Option<PathBuf>) -> Result<()> {
    let dir = resolve_dir(dir);
    println!("data dir     {}", dir.display());
    println!(
        "certificates {}",
        if CaBundle::exists_in(&dir) {
            "present"
        } else {
            "absent — run: smnld setup"
        }
    );
    println!(
        "device       {}",
        match device::HidSource::open() {
            Ok(_) => "present".to_string(),
            Err(e) => format!("absent ({e})"),
        }
    );
    println!(
        "spacenavd    {}",
        if device::spacenavd_running() {
            "RUNNING — smnld will refuse to start"
        } else {
            "not running"
        }
    );
    for port in [DISCOVERY_PORT, DEFAULT_WS_PORT] {
        let addr = format!("{NL_ADDR_STR}:{port}");
        let free = std::net::TcpListener::bind(&addr).is_ok();
        println!(
            "port {port}    {}",
            if free { "free" } else { "IN USE" }
        );
    }
    Ok(())
}

/// Probe-bind `addr` and drop the probe immediately. Used to report a port
/// conflict clearly and eagerly, before either real listener is spawned — the
/// alternative (binding lazily inside a spawned task) lets discovery die
/// silently while the process, and the "smnld listening on ..." banner, both
/// carry on as if nothing were wrong.
///
/// There is a race between the probe dropping and the real listener binding a
/// moment later; that window is accepted for a loopback-only daemon. The goal
/// here is a clear refusal in the common case, not airtight atomicity.
fn preflight_bind(addr: SocketAddr, what: &str) -> Result<()> {
    std::net::TcpListener::bind(addr).map(|_| ()).map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!(
                "binding {what} port {addr}: {e} — something else is already listening there \
                 (likely another smnld, or a leftover 3Dx server); find it with: \
                 ss -ltnp 2>/dev/null | grep :{}",
                addr.port()
            ),
        ))
    })
}

async fn cmd_serve(dir: Option<PathBuf>, log: Option<PathBuf>, port: u16) -> Result<()> {
    let dir = resolve_dir(dir);

    if device::spacenavd_running() {
        return Err(Error::Device(
            "spacenavd is running; stop it first (sudo systemctl stop spacenavd) — \
             running both produces doubled input"
                .into(),
        ));
    }

    if !CaBundle::exists_in(&dir) {
        return Err(Error::Cert(format!(
            "no certificates in {} — run: smnld setup",
            dir.display()
        )));
    }
    let bundle = CaBundle::read_from(&dir)?;
    let tls = listen::tls_config(&bundle)?;

    // One device reader for the whole process, fanned out to every session. An
    // absent device at boot must never take the daemon down: autostart racing
    // against a not-yet-plugged-in puck has to be routine, not a reason to make
    // the user come back and restart it by hand.
    let hid = match device::HidSource::open() {
        Ok(h) => h,
        Err(e) => {
            println!("no SpaceMouse detected yet ({e}); smnld will keep waiting for one");
            device::HidSource::disconnected()
        }
    };
    let (motion_tx, _) = broadcast::channel::<DeviceEvent>(256);
    {
        let motion_tx = motion_tx.clone();
        let mut rx = device::spawn(Box::new(hid));
        tokio::spawn(async move {
            while let Some(ev) = rx.recv().await {
                // A send error just means nobody is listening yet.
                let _ = motion_tx.send(ev);
            }
        });
    }

    let log_path = log.clone();
    let disc_addr: SocketAddr = format!("{NL_ADDR_STR}:{DISCOVERY_PORT}").parse().unwrap();
    let ws_addr: SocketAddr = format!("{NL_ADDR_STR}:{port}").parse().unwrap();

    // Bind both ports before claiming either is up. `serve_discovery` and
    // `serve_ws` each bind again internally moments later; probing first here is
    // what turns "discovery silently dies while the process stays up, and the
    // user is told everything is fine" into a refusal that names the port and
    // points at what is likely holding it.
    preflight_bind(disc_addr, "discovery")?;
    preflight_bind(ws_addr, "websocket")?;

    // The one controller allowed to drive the camera at a time, across every
    // connection — not just within one. Each connection owns its own `Session`
    // (and so its own focus state); without this, two Onshape tabs each believe
    // they hold focus and both push `view.affine`.
    let focus: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    {
        let tls = tls.clone();
        tokio::spawn(async move {
            if let Err(e) = listen::serve_discovery(disc_addr, port, tls).await {
                eprintln!("smnld: discovery listener stopped: {e}");
            }
        });
    }

    println!("smnld listening on https://{disc_addr} and wss://{ws_addr}");
    if let Some(p) = &log_path {
        println!("logging every frame to {}", p.display());
    }

    listen::serve_ws(ws_addr, port, tls, move |ws, conn_id| {
        let motion_rx = motion_tx.subscribe();
        let log_path = log_path.clone();
        let focus = focus.clone();
        async move {
            if let Err(e) = drive(ws, conn_id, motion_rx, log_path, focus).await {
                eprintln!("smnld: session ended: {e}");
            }
        }
    })
    .await
}

/// One connection's read loop, motion pump and idle tick.
async fn drive(
    ws: WsStream,
    conn_id: String,
    mut motion: broadcast::Receiver<DeviceEvent>,
    log_path: Option<PathBuf>,
    focus: Arc<Mutex<Option<String>>>,
) -> Result<()> {
    let log = match &log_path {
        Some(p) => ProtoLog::to_file(p)?,
        None => ProtoLog::disabled(),
    };
    // A second handle, independent of the one `Session` owns, so the read loop
    // can log a frame's raw text before the frame has even been decoded. This is
    // what the crate's Stage 2 deliverable actually depends on: the frames worth
    // capturing are exactly the ones whose shape the decoder rejects, and
    // `Session::handle` only ever sees a frame after it has already decoded.
    let mut raw_log = match &log_path {
        Some(p) => ProtoLog::to_file(p)?,
        None => ProtoLog::disabled(),
    };
    let session = Arc::new(Mutex::new(Session::new(conn_id.clone(), log)));
    let (mut sink, mut stream) = ws.split();

    // Greet first: the server speaks before the client does. Sent directly
    // rather than through `Session::handle`, so it has to be logged here
    // explicitly or the capture would be missing the first frame of every
    // session.
    let hello = session.lock().await.hello();
    raw_log.record(Direction::Tx, &conn_id, &hello.encode());
    sink.send(WsMessage::Text(hello.encode().to_string().into()))
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;

    let mut ticker = tokio::time::interval(IDLE_TIMEOUT / 2);

    loop {
        let mut to_send: Vec<Message> = Vec::new();

        tokio::select! {
            incoming = stream.next() => {
                match incoming {
                    Some(Ok(WsMessage::Text(txt))) => {
                        match serde_json::from_str::<serde_json::Value>(&txt) {
                            Ok(v) => {
                                // Log before decoding: a shape the decoder rejects
                                // must still land in the capture, not vanish.
                                raw_log.record(Direction::Rx, &conn_id, &v);
                                match Message::decode(&v) {
                                    Ok(msg) => {
                                        let mut guard = session.lock().await;
                                        to_send = guard.handle(msg);
                                        let has_focus = guard.focused_instance().is_some();
                                        drop(guard);
                                        update_process_focus(&focus, &conn_id, has_focus).await;
                                    }
                                    // Malformed but parseable: log and carry on
                                    // rather than dropping a session over one bad
                                    // frame. If it at least looks like a CALL,
                                    // answer it so the caller is not left waiting
                                    // on a callId that will never resolve.
                                    Err(e) => {
                                        eprintln!("smnld: undecodable frame: {e}");
                                        if let Some(reply) = call_error_for_undecodable(&v) {
                                            raw_log.record(Direction::Tx, &conn_id, &reply.encode());
                                            to_send = vec![reply];
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                // Not even JSON. Log the raw text verbatim — it is
                                // the only representation left — and carry on.
                                raw_log.record(
                                    Direction::Rx,
                                    &conn_id,
                                    &serde_json::Value::String(txt.to_string()),
                                );
                                eprintln!("smnld: non-JSON frame: {e}");
                            }
                        }
                    }
                    Some(Ok(WsMessage::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(e)) => return Err(Error::Protocol(e.to_string())),
                }
            }
            ev = motion.recv() => {
                match ev {
                    Ok(ev) => {
                        // Only the connection currently holding process-wide focus
                        // may integrate motion; every other connection drops the
                        // sample rather than each independently believing it is
                        // the one in control.
                        let holds_focus =
                            focus.lock().await.as_deref() == Some(conn_id.as_str());
                        if holds_focus {
                            to_send = session.lock().await.on_motion(ev, tokio::time::Instant::now().into_std());
                        }
                    }
                    // Lagged means we dropped old motion samples under load, which
                    // is the correct thing to do: stale motion is worse than none.
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = ticker.tick() => {
                to_send = session.lock().await.tick(tokio::time::Instant::now().into_std());
            }
        }

        for m in to_send {
            sink.send(WsMessage::Text(m.encode().to_string().into()))
                .await
                .map_err(|e| Error::Protocol(e.to_string()))?;
        }
    }
    Ok(())
}

/// Process-level focus arbitration. Last claim wins, matching how the real
/// driver behaves when you switch Onshape tabs: whichever connection's
/// `Session` most recently reported a focused controller is the one allowed to
/// drive the camera. A connection that loses its own focus releases the claim
/// only if it is the one currently holding it, so a stale release from a
/// connection that never had process focus cannot clobber the real holder.
async fn update_process_focus(focus: &Arc<Mutex<Option<String>>>, conn_id: &str, has_focus: bool) {
    let mut holder = focus.lock().await;
    if has_focus {
        *holder = Some(conn_id.to_string());
    } else if holder.as_deref() == Some(conn_id) {
        *holder = None;
    }
}

/// If an undecodable frame at least looks like a CALL (`[2, callId, ...]`),
/// build the `CallError` that answers it. Anything else about why decoding
/// failed leaves no callId to reply to, so there is nothing to answer.
fn call_error_for_undecodable(v: &serde_json::Value) -> Option<Message> {
    let a = v.as_array()?;
    if a.first()?.as_u64()? != 2 {
        return None;
    }
    let call_id = a.get(1)?.as_str()?;
    Some(Message::CallError {
        call_id: call_id.to_string(),
        error_uri: "3dx_rpc:call#undecodable".into(),
        desc: "malformed call frame".into(),
    })
}
