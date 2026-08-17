use clap::{Parser, Subcommand};
use futures_util::{SinkExt, StreamExt};
use nlserver::cert::{self, stores, CaBundle, Store};
use nlserver::device::{self, DeviceEvent};
use nlserver::listen::{self, WsStream};
use nlserver::protolog::ProtoLog;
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
        let (_bundle, made) = cert::load_or_generate(&dir)?;
        println!(
            "{} certificate material in {}",
            if made { "Generated" } else { "Using existing" },
            dir.display()
        );
        stores::plan_install(&selected, &dir.join("ca.pem"))
    };

    if plan.steps.is_empty() {
        println!("Nothing to do for stores: {which}");
        return Ok(());
    }

    // Say exactly what is about to happen. This installs a trust anchor; the user
    // gets to read the commands first.
    println!(
        "\nAbout to {} the smnld local CA. It is constrained to {NL_ADDR_STR} and cannot\n\
         sign for any other host. These commands will run:\n\n{}\n",
        if uninstall { "REMOVE" } else { "TRUST" },
        plan.describe()
    );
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

    // One device reader for the whole process, fanned out to every session.
    let (motion_tx, _) = broadcast::channel::<DeviceEvent>(256);
    {
        let motion_tx = motion_tx.clone();
        let mut rx = device::spawn(Box::new(device::HidSource::open()?));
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
        async move {
            if let Err(e) = drive(ws, conn_id, motion_rx, log_path).await {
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
) -> Result<()> {
    let log = match &log_path {
        Some(p) => ProtoLog::to_file(p)?,
        None => ProtoLog::disabled(),
    };
    let session = Arc::new(Mutex::new(Session::new(conn_id, log)));
    let (mut sink, mut stream) = ws.split();

    // Greet first: the server speaks before the client does.
    let hello = session.lock().await.hello();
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
                            Ok(v) => match Message::decode(&v) {
                                Ok(msg) => to_send = session.lock().await.handle(msg),
                                // Malformed but parseable: log and carry on rather
                                // than dropping a session over one bad frame.
                                Err(e) => eprintln!("smnld: undecodable frame: {e}"),
                            },
                            Err(e) => eprintln!("smnld: non-JSON frame: {e}"),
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
                        to_send = session.lock().await.on_motion(ev, tokio::time::Instant::now().into_std());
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
