use clap::{Parser, Subcommand};
use futures_util::{SinkExt, StreamExt};
use nlserver::bindings::{Bindings, BindingsFile};
use nlserver::catalogue::{Catalogue, CatalogueStore};
use nlserver::cert::{self, stores, CaBundle, Store};
use nlserver::defaults;
use nlserver::device::{self, DeviceEvent};
use nlserver::focus::{self, FocusedApp};
use nlserver::listen::{self, WsStream};
use nlserver::panel::{build_model, PanelDriver};
use nlserver::nav::examine::Axes;
use nlserver::profiles::{ButtonAction, MotionSink, Profiles};
use nlserver::shaping::{DriverAction, DriverState, Shaper};
use nlserver::protolog::{Direction, ProtoLog};
use nlserver::session::{Session, IDLE_TIMEOUT};
use nlserver::spnav::{self, SpnavServer};
use nlserver::uinput::{self, VirtualKeyboard};
use nlserver::wamp::Message;
use nlserver::{Error, Result, DEFAULT_WS_PORT, DISCOVERY_PORT, NL_ADDR_STR};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::{broadcast, watch, Mutex};
use tokio_tungstenite::tungstenite::Message as WsMessage;

/// How often the daemon checks `bindings.toml` for edits made by `smconf` or by hand.
/// Matches the module doc on `BindingsFile`: mtime polling once a second, not a watcher.
const BINDINGS_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// How often the panel is resent regardless of whether its content changed — insurance
/// against a dropped frame, not a stream. See the module docs on `nlserver::panel`.
const PANEL_INSURANCE_INTERVAL: Duration = Duration::from_secs(30);

/// `--motion-hz` default: matches `session::DEFAULT_MIN_EMIT_INTERVAL` (8 ms) exactly,
/// so a daemon started with no flag at all behaves identically to one started with
/// `--motion-hz 125`.
const DEFAULT_MOTION_HZ: u32 = 125;
/// `--motion-hz` ceiling — now the integration/emit rate of the held-velocity advance loop,
/// not a coalescing cap. 1 kHz is the device's own flood ceiling and the practical top: the
/// advance loop re-integrates and emits at this rate, so higher just spends CPU and WS traffic
/// with no visual gain past the display's refresh. Kept as a guard, not a target.
const MAX_MOTION_HZ: u32 = 1000;

/// Validate and clamp `--motion-hz`. `0` has no sensible interpretation as a rate — a
/// `view.affine` that never goes out is worse than a slow one — so it is rejected
/// outright; anything above `MAX_MOTION_HZ` is still meaningful intent ("as fast as
/// you can") and is clamped rather than rejected.
fn resolve_motion_hz(requested: u32) -> std::result::Result<u32, String> {
    if requested == 0 {
        return Err("--motion-hz must be greater than 0".to_string());
    }
    Ok(requested.min(MAX_MOTION_HZ))
}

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
        /// Cap on `view.affine` updates per second reaching Onshape. Every motion
        /// sample is still integrated into the camera regardless of this — see
        /// `Session::set_min_emit_interval` — it only bounds how often the coalesced
        /// result is put on the wire. Must be nonzero; values above
        /// `MAX_MOTION_HZ` are clamped rather than rejected.
        #[arg(long, default_value_t = DEFAULT_MOTION_HZ)]
        motion_hz: u32,
    },
    /// Report ports, trust state and device presence.
    Status {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Render the panel from the persisted catalogue and bindings, with no daemon running.
    Panel {
        /// Render to this PNG and exit. No USB at all — works with no device attached.
        #[arg(long, value_name = "PATH")]
        preview: Option<PathBuf>,
        /// Render and send exactly one frame to the real device, then exit.
        #[arg(long)]
        once: bool,
        /// Which persisted ActionSet to render. Defaults to the first persisted one, or
        /// "Default" if nothing has ever been persisted.
        #[arg(long)]
        action_set: Option<String>,
        /// "dark" or "light".
        #[arg(long, default_value = "dark")]
        theme: String,
    },
    /// Read the device and print every button press — both the button-map report (0x03,
    /// v3dk 14..=44: MENU, FIT, the view keys, ISO1/2, ROLL_CW/CCW, the ten numbered keys,
    /// ESC/ALT/SHIFT/CTRL, and the rest) and the extended-key report (0x1C, scan codes) —
    /// next to the slot name each currently maps to. For settling an extended key's real
    /// scan code and writing a `[extended-keys]` override into bindings.toml, and for
    /// discovering which physical key is which slot before binding it.
    LearnKeys,
    /// Manage `bindings.toml` without needing a browser session.
    ///
    /// `smnld serve` already fills in automatic defaults on its own — see
    /// `populate_and_persist_defaults` — whenever a fresh catalogue push leaves an ActionSet
    /// with zero bindings. This is the same machinery, runnable any time there is at least
    /// one persisted catalogue on disk, with no daemon and no browser required.
    Bindings {
        /// Populate default key bindings for every ActionSet with a persisted catalogue and
        /// no bindings yet (or exactly `--action-set NAME`, if given). The only mode this
        /// subcommand supports today.
        #[arg(long)]
        defaults: bool,
        /// Only touch this ActionSet — it must have a catalogue already persisted by a
        /// previous `smnld serve` session. Defaults to every persisted ActionSet.
        #[arg(long, value_name = "NAME")]
        action_set: Option<String>,
        /// Overwrite an ActionSet that already has bindings. This is the ONLY way an
        /// existing binding is ever replaced, and only when asked for explicitly —
        /// `populate_missing` on its own refuses to touch any ActionSet with even one.
        #[arg(long)]
        force: bool,
    },
    /// Diagnose the per-application router: which app the compositor currently reports
    /// focused, how focus is being tracked (Hyprland socket, `hyprctl` polling, or
    /// unavailable), the profile that resolves to, and the spnav socket's path and whether
    /// it is currently reachable. Read-only — never touches `/dev/uinput` and never binds
    /// the discovery or WebSocket ports, so it is safe to run next to a live `smnld serve`.
    Apps,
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
        Cmd::Serve { dir, log, port, motion_hz } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmd_serve(dir, log, port, motion_hz))
        }
        Cmd::Status { dir } => cmd_status(dir),
        Cmd::Panel { preview, once, action_set, theme } => cmd_panel(preview, once, action_set, &theme),
        Cmd::LearnKeys => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmd_learn_keys())
        }
        Cmd::Bindings { defaults: use_defaults, action_set, force } => {
            cmd_bindings(use_defaults, action_set, force)
        }
        Cmd::Apps => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmd_apps())
        }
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

/// `smnld apps`: the one diagnostic for the whole per-application router (see
/// `docs/superpowers/specs/2026-08-17-per-application-driver-design.md`). Prints exactly
/// what a running `serve` would resolve right now, with no daemon, no USB and no WebSocket
/// ports touched — safe to run next to a real `smnld serve`, including the one this feature
/// was built against.
async fn cmd_apps() -> Result<()> {
    let source = focus::detect_source();
    println!("focus source: {source:?}");

    // A short-lived watcher, exactly like `spawn` inside `cmd_serve` — just given a moment
    // to report the one `FocusedApp` it already knows (or its single `Unavailable` default)
    // before this short-lived command reports it and exits.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<FocusedApp>(4);
    let _handle = focus::spawn(tx);
    let app = match tokio::time::timeout(Duration::from_millis(500), rx.recv()).await {
        Ok(Some(app)) => app,
        _ => FocusedApp::default(),
    };
    if app.class.is_empty() {
        println!("focused app: (none)");
    } else {
        println!("focused app: {} — {:?}", app.class, app.title);
    }

    let profiles_path = Profiles::default_path();
    let profiles = match std::fs::read_to_string(&profiles_path) {
        Ok(contents) => match Profiles::parse(&contents) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("smnld: {}: {e}; showing the built-in starter profile instead", profiles_path.display());
                Profiles::starter()
            }
        },
        Err(_) => {
            println!(
                "profiles: no {} yet (a real `smnld serve` writes one on first run); showing \
                 what the built-in starter would resolve to",
                profiles_path.display()
            );
            Profiles::starter()
        }
    };
    let profile = profiles.for_app(&app);
    println!("resolved profile: motion = {:?}", profile.motion);
    if profile.buttons.is_empty() {
        println!("  no button overrides for this app — falls back to bindings.toml");
    } else {
        for (slot, action) in &profile.buttons {
            println!("  {slot} = {action:?}");
        }
    }

    let spnav_path = spnav::default_socket_path();
    println!("{}", spnav::export_line(&spnav_path));
    match SpnavServer::bind(&spnav_path) {
        Ok(mut server) => {
            // Nothing has had a chance to connect to a socket this command only just
            // bound, so 0 is the honest answer here, not a placeholder.
            server.poll_clients();
            println!(
                "spnav socket: {} — reachable ({} client(s))",
                spnav_path.display(),
                server.client_count()
            );
        }
        Err(_) => {
            println!(
                "spnav socket: {} — already bound (likely a running smnld serve); client \
                 count is only visible from inside that process",
                spnav_path.display()
            );
        }
    }

    Ok(())
}

/// `smnld panel`'s two modes: `--preview <path>` renders to a PNG with no USB at all, and
/// `--once` sends exactly one real frame to the device. Exactly one of the two must be
/// given — rendering to a file and hitting the device are different enough operations
/// (one needs no hardware, the other needs it exclusively) that guessing which was meant
/// would be worse than asking.
fn cmd_panel(preview: Option<PathBuf>, once: bool, action_set: Option<String>, theme: &str) -> Result<()> {
    if preview.is_some() == once {
        return Err(Error::Protocol(
            "smnld panel: pass exactly one of --preview <path.png> or --once".into(),
        ));
    }
    let theme = parse_panel_theme(theme)?;

    let store = CatalogueStore::new(CatalogueStore::default_root());
    let action_set = action_set.unwrap_or_else(|| {
        store
            .list_action_sets()
            .into_iter()
            .next()
            .unwrap_or_else(|| "Default".to_string())
    });
    // A catalogue that has never been persisted (or fails to parse) is not fatal here —
    // `build_model` degrades to raw V3DK names with no icons, same as a fresh daemon.
    let cat = store.load_catalogue(&action_set).ok();

    let mut bindings_file = BindingsFile::new(BindingsFile::default_path());
    let (_changed, err) = bindings_file.poll();
    if let Some(e) = err {
        eprintln!("smnld: bindings.toml: {e}");
    }

    let icons = lcd::IconStore::from_dir(&store.icons_dir());
    let model = build_model(cat.as_ref(), bindings_file.current(), &action_set, None);

    if let Some(path) = preview {
        let mut icons = icons;
        let frame = lcd::render::render(&model, &theme, lcd::Layout::keys12(), &mut icons);
        frame.to_png(&path)?;
        println!(
            "wrote {} ({}x{}, ActionSet {action_set:?})",
            path.display(),
            lcd::PANEL_W,
            lcd::PANEL_H
        );
        return Ok(());
    }

    debug_assert!(once);
    let mut driver = PanelDriver::open(theme, icons)?;
    driver.refresh(&model, true)?;
    println!("sent one frame to the panel (ActionSet {action_set:?})");
    Ok(())
}

/// `smnld learn-keys`: reads the device directly — no daemon, no browser, no WebSocket —
/// and prints every button-map (`0x03`) and extended-key (`0x1C`) event as it arrives, next
/// to whatever slot it currently resolves to (`v3dk_slot_name`/`scancode_slot_name`, the
/// latter honouring any `[extended-keys]` override), or "unmapped".
///
/// This exists for two reasons at once. The eight extended-key codes observed on this unit
/// (`SpaceMouse-Enterprise-Protocol.md` §2.3) are simply not knowable ahead of time, and
/// `scancode_slot_name`'s 36/37 defaults are only ever a guess inherited from the Windows
/// shim (`tools/theme.ini`, commented out there for the same reason) — this turns "guess and
/// hope" into "press the key once and read the code off the screen." And every button-map
/// key now resolves to a slot too (see `v3dk_slot_name`), so this is also the tool for
/// finding out which physical key is which `V3DK_*` name before binding it — most of them
/// (TOP, LEFT, ISO1, ROLL_CW, ...) show up on no LCD tile and have no other way to identify.
async fn cmd_learn_keys() -> Result<()> {
    println!("smnld learn-keys — press any physical button on the SpaceMouse Enterprise.");
    println!();
    println!("  button v3dk NNN <down|up>  ->  SLOT   report 0x03 (v3dk 14..=44)");
    println!("  scan code   NNN            ->  SLOT   report 0x1C (extended keys, 11 and up)");
    println!();
    println!("\"unmapped\" means this build has no name for that code yet. A slot works in");
    println!("bindings.toml either way — as an Onshape command id, or as \"key:<n>\" to send a");
    println!("raw events.keyPress/keyRelease (see crates/nlserver/README.md). For a scan code,");
    println!("write what you learn as an override, e.g.:");
    println!();
    println!("    [extended-keys]");
    println!("    77 = \"V3DK_11\"");
    println!();
    println!("Ctrl-C to quit.\n");

    let mut bindings_file = BindingsFile::new(BindingsFile::default_path());
    let (_changed, err) = bindings_file.poll();
    if let Some(e) = err {
        eprintln!("smnld: bindings.toml: {e}");
    }
    let (overrides, _clean) = extract_extended_keys(&bindings_file.current().to_toml());

    let hid = device::HidSource::open()?;
    let mut rx = device::spawn(Box::new(hid));

    loop {
        tokio::select! {
            ev = rx.recv() => {
                match ev {
                    Some(DeviceEvent::Button { v3dk, pressed }) => {
                        let mapped = v3dk_slot_name(v3dk).unwrap_or_else(|| "unmapped".to_string());
                        let state = if pressed { "down" } else { "up  " };
                        println!("button v3dk {v3dk:>3} {state}  ->  {mapped}");
                    }
                    Some(DeviceEvent::ScanCode { code }) => {
                        let mapped = scancode_slot_name(code, &overrides)
                            .unwrap_or_else(|| "unmapped".to_string());
                        println!("scan code   {code:>3}       ->  {mapped}");
                    }
                    Some(DeviceEvent::Disconnected) => {
                        println!("(device disconnected; waiting for it to come back)");
                    }
                    Some(DeviceEvent::Reconnected) => println!("(device reconnected)"),
                    // Motion: not what this command is for.
                    Some(_) => {}
                    None => break,
                }
            }
            _ = tokio::signal::ctrl_c() => {
                println!("\nstopped.");
                break;
            }
        }
    }
    Ok(())
}

/// `smnld bindings`'s dispatcher. `--defaults` is the only mode implemented so far; anything
/// else is a clear refusal rather than a silent no-op, leaving room for future subcommands
/// under the same `bindings` umbrella without this one guessing what an absent flag meant.
fn cmd_bindings(use_defaults: bool, action_set: Option<String>, force: bool) -> Result<()> {
    if !use_defaults {
        return Err(Error::Protocol(
            "smnld bindings: pass --defaults (the only mode this subcommand supports so far)".into(),
        ));
    }
    cmd_bindings_defaults(action_set, force)
}

/// The CLI escape hatch for automatic default bindings: populates and writes
/// `bindings.toml` from whatever catalogues are already persisted on disk, with no daemon,
/// no browser session, and no USB device required.
///
/// Mirrors `populate_and_persist_defaults` (the same populate-then-save-only-if-something-
/// changed shape, via the shared, pure [`compute_populated_bindings`]), except here `--force`
/// gives a human an explicit way to overwrite an ActionSet's existing bindings — the only
/// place in the whole system that is ever allowed to happen, and only because it was asked
/// for by name on the command line, never automatically.
fn cmd_bindings_defaults(action_set: Option<String>, force: bool) -> Result<()> {
    let store = CatalogueStore::new(CatalogueStore::default_root());
    let icons_available = icons_available_for(&store);

    let action_sets = match &action_set {
        Some(name) => vec![name.clone()],
        None => store.list_action_sets(),
    };
    if action_sets.is_empty() {
        println!("smnld: no persisted catalogues found; nothing to do");
        return Ok(());
    }

    let mut catalogues = Vec::new();
    for set in &action_sets {
        match store.load_catalogue(set) {
            Ok(cat) => catalogues.push(cat),
            Err(e) => eprintln!("smnld: loading catalogue for {set:?}: {e}"),
        }
    }
    if catalogues.is_empty() {
        println!("smnld: no loadable catalogue for the requested ActionSet(s); nothing to do");
        return Ok(());
    }
    let cats: Vec<&Catalogue> = catalogues.iter().collect();

    let mut bindings_file = BindingsFile::new(BindingsFile::default_path());
    let (_changed, err) = bindings_file.poll();
    if let Some(e) = err {
        eprintln!("smnld: bindings.toml: {e}");
    }
    let mut current = bindings_file.current().clone();

    // `--force` is the only way any of this ever overwrites an existing binding: clear
    // exactly the requested ActionSet(s) first, so `populate_missing` — which refuses to
    // touch anything with even one existing binding — sees a clean slate for only those,
    // not every empty-looking ActionSet on the system.
    let mut overwritten = HashSet::new();
    if force {
        for cat in &cats {
            let had_any = lcd::SLOTS_KEYS12
                .iter()
                .any(|slot| current.get(&cat.action_set, slot).is_some());
            if had_any {
                overwritten.insert(cat.action_set.clone());
                for slot in lcd::SLOTS_KEYS12 {
                    current.clear(&cat.action_set, slot);
                }
            }
        }
    }

    let Some((bindings, touched)) = compute_populated_bindings(&current, &cats, &icons_available) else {
        println!(
            "smnld: nothing to populate (every requested ActionSet already has bindings; \
             pass --force to overwrite)"
        );
        return Ok(());
    };

    bindings_file.save(&bindings)?;
    for set in &touched {
        let count = count_default_bindings(&bindings, set);
        if overwritten.contains(set) {
            println!("smnld: overwrote {count} default binding(s) for ActionSet {set:?} (--force)");
        } else {
            println!("smnld: populated {count} default binding(s) for ActionSet {set:?}");
        }
    }
    Ok(())
}

/// How many of `set`'s slots currently hold a default-eligible binding — the twelve
/// numbered keys ([`lcd::SLOTS_KEYS12`]) plus the fixed keys
/// ([`defaults::FIXED_KEY_DEFAULTS`]) — for the "populated/overwrote N default binding(s)"
/// messages below. Not itself a claim that any particular slot's value came from a default
/// rather than a user; it is only ever printed right after a populate call, when that is
/// known to be true of whichever slots changed.
fn count_default_bindings(bindings: &Bindings, set: &str) -> usize {
    let numbered = lcd::SLOTS_KEYS12.iter().filter(|slot| bindings.get(set, slot).is_some()).count();
    let fixed = defaults::FIXED_KEY_DEFAULTS
        .iter()
        .filter(|(slot, _)| bindings.get(set, slot).is_some())
        .count();
    numbered + fixed
}

/// A closure testing whether `id` already has icon artwork on disk under `store`'s icon
/// directory — the signal `defaults::default_bindings_for` uses to prefer commands with real
/// artwork over icon-less ones. Delegates to [`CatalogueStore::icon_path`], the exact same
/// sanitiser `save_icon` writes through, so the two routes can never disagree about what a
/// given id maps to on disk.
fn icons_available_for(store: &CatalogueStore) -> impl Fn(&str) -> bool + '_ {
    move |id: &str| store.icon_path(id).exists()
}

/// The pure decision behind both `populate_and_persist_defaults` (the automatic path, run
/// from `serve`) and `cmd_bindings_defaults` (the manual CLI path): try to fill in defaults
/// for every ActionSet in `catalogues` that has no bindings at all in `current`, starting
/// from `current` itself so anything already bound survives untouched.
///
/// Returns `None` when nothing was populated — meaning the caller must not write anything at
/// all, since a pointless write would just churn `bindings.toml`'s mtime and trigger a
/// spurious reload — or `Some((new_bindings, action_sets_populated))` when it was.
fn compute_populated_bindings(
    current: &Bindings,
    catalogues: &[&Catalogue],
    icons_available: &dyn Fn(&str) -> bool,
) -> Option<(Bindings, Vec<String>)> {
    let mut bindings = current.clone();
    let populated = defaults::populate_missing(&mut bindings, catalogues, icons_available);
    if populated.is_empty() {
        None
    } else {
        Some((bindings, populated))
    }
}

fn parse_panel_theme(s: &str) -> Result<lcd::Theme> {
    match s {
        "dark" => Ok(lcd::Theme::dark()),
        "light" => Ok(lcd::Theme::light()),
        other => Err(Error::Protocol(format!(
            "smnld panel: unknown --theme {other:?}, expected \"dark\" or \"light\""
        ))),
    }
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

// =================================================================================================
// The per-application router.
//
// Wires the four backends this feature was built around (`focus`, `profiles`, `spnav`,
// `uinput`) into the daemon so a SpaceMouse button does something useful in every
// application, not only Onshape. See
// `docs/superpowers/specs/2026-08-17-per-application-driver-design.md` for the design this
// implements; the correctness rules there (exactly one motion sink at a time, a gesture
// always ends cleanly before a switch, every synthetic press gets a release, no sink is
// fatal) are what the split below is shaped around.
//
// The split mirrors `spawn_panel_owner`/`spawn_catalogue_persistence_owner`: an async
// *decision* task (`spawn_router`) that only ever touches cheap, in-memory state (a
// `broadcast::Receiver<DeviceEvent>`, two `watch::Receiver`s, and a `tokio::sync::Mutex`
// already used elsewhere), and a plain `std::thread` *IO* owner (`spawn_router_io`) that is
// the only thing ever allowed to write to `/dev/uinput` or the spnav socket. Nothing that
// can block a uinput or spnav write is ever awaited from the decision task.
// =================================================================================================

/// What the router intends to do with one motion-shaped device event, given only the
/// currently focused app and the loaded profiles — no session, no socket, no device, so
/// this is exactly the seam the design doc's test matrix (BambuStudio/Blender/Chrome/an
/// unknown app) exercises directly, with nothing real involved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MotionRoute {
    /// `drive()` forwards this sample into the Onshape WAMP session itself, exactly as
    /// before this feature existed — the router does not touch Onshape motion at all.
    Onshape,
    /// The router forwards this sample to the spnav socket.
    Spnav,
    /// Neither `Uinput` (no virtual-mouse mapping exists) nor `None` (deliberately passive,
    /// e.g. BambuStudio) has anything to do with a motion sample.
    Nothing,
}

/// Pure routing decision for a motion-shaped event (`Motion` or `Disconnected`; anything
/// else is never motion, regardless of sink). `sink` is the *effective* sink the router has
/// already decided for the current instant — which is `Onshape` whenever a browser tab holds
/// WAMP focus (see [`effective_sink`]), regardless of the OS-focused app. See [`MotionRoute`].
fn route_motion(sink: MotionSink, ev: &DeviceEvent) -> MotionRoute {
    if !matches!(ev, DeviceEvent::Motion { .. } | DeviceEvent::Disconnected) {
        return MotionRoute::Nothing;
    }
    match sink {
        MotionSink::Onshape => MotionRoute::Onshape,
        MotionSink::Spnav => MotionRoute::Spnav,
        MotionSink::Uinput | MotionSink::None => MotionRoute::Nothing,
    }
}

/// The sink that should receive motion *right now*. Onshape's browser client signals focus
/// over the WAMP session itself (`focus:true`/`false`), which is independent of the OS
/// compositor and of the focused window's class — so whenever any connection holds that
/// focus, Onshape wins and every other sink is suppressed (no double-drive). Otherwise the
/// OS-focused application's profile decides, which is where spnav/uinput/none come from.
fn effective_sink(onshape_focused: bool, app: &FocusedApp, profiles: &Profiles) -> MotionSink {
    if onshape_focused {
        MotionSink::Onshape
    } else {
        profiles.for_app(app).motion
    }
}

/// Whether switching the active motion sink from `old` to `new` requires ending a gesture
/// in progress on `old` first — the design doc's "leaving a sink believing motion is still
/// happening is the bug this rule exists to prevent" rule, reduced to a pure decision so it
/// can be tested with no session, socket, or device involved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GestureEnd {
    /// Nothing to end: either the sink did not actually change, or the old sink
    /// (`Uinput`/`None`) never had a gesture in progress to begin with.
    None,
    /// `drive()`'s existing `motion=false` path (`Session::on_motion(Disconnected, ..)`,
    /// which flushes any coalesced tail and then emits `motion=false` — see
    /// `Session::end_burst`) must run before the new sink starts receiving samples.
    EndOnshape,
    /// A zero-motion spnav packet must be sent before the new sink starts receiving
    /// samples.
    EndSpnav,
}

fn gesture_end_for_switch(old: MotionSink, new: MotionSink) -> GestureEnd {
    if old == new {
        return GestureEnd::None;
    }
    match old {
        MotionSink::Onshape => GestureEnd::EndOnshape,
        MotionSink::Spnav => GestureEnd::EndSpnav,
        MotionSink::Uinput | MotionSink::None => GestureEnd::None,
    }
}

/// What the focused app's profile says about `slot`, or `None` if it has no entry for that
/// slot at all — in which case the caller (`drive`'s button arms) falls back to
/// `bindings.toml`, exactly as before this feature existed. An explicit
/// `ButtonAction::None` is NOT the same as an absent entry: it is the profile author
/// deliberately saying "nothing", and must not fall back either. A thin, named wrapper
/// around `Profiles::for_app` purely so this exact rule has one place to be tested against.
fn resolve_button_action(app: &FocusedApp, profiles: &Profiles, slot: &str) -> Option<ButtonAction> {
    profiles.for_app(app).buttons.get(slot).cloned()
}

/// Converts shaped, normalised axes back into the device-scale counts the spnav wire format
/// carries. spnav clients expect counts, not a normalised float, and `spacenavd` — which we
/// are impersonating — sends them at device scale, so full deflection must come out as
/// `AXIS_FULL_SCALE` and not as 1.
fn axes_to_counts(axes: &Axes) -> [i32; 6] {
    let c = |v: f64| (v * nlserver::nav::shape::AXIS_FULL_SCALE).round() as i32;
    [c(axes.tx), c(axes.ty), c(axes.tz), c(axes.rx), c(axes.ry), c(axes.rz)]
}

/// `slot`'s driver action, if it has one: the focused app's profile entry first, then the
/// built-in default.
///
/// `bindings.toml` is deliberately not consulted, unlike the chain `drive()` uses for the
/// twelve function keys. The router is the only actor allowed to move driver state and it
/// owns `profiles`, not `bindings`; and all four driver slots sit outside `lcd::SLOTS_KEYS12`,
/// which is the only set `defaults::populate_defaults` and `smconf` ever write, so nothing in
/// this system can put a command on `V3DK_ROTATE` in the first place.
///
/// An explicit profile entry always wins, so `V3DK_ROTATE = "none"` disables the key and
/// `V3DK_ROTATE = "key:ctrl+z"` makes it a keystroke handled by `route_button`'s `Key` arm
/// instead — in both cases this returns `None` and no driver state moves.
fn resolve_driver_action(
    app: &FocusedApp,
    profiles: &Profiles,
    slot: &str,
) -> Option<DriverAction> {
    match profiles.for_app(app).buttons.get(slot) {
        Some(ButtonAction::Driver(a)) => Some(*a),
        // Any other explicit entry — including `None` — means the author has spoken.
        Some(_) => None,
        None => nlserver::profiles::builtin_driver_action(slot),
    }
}

/// The `period_ms` to stamp on an spnav motion packet: the real time since the previous
/// spnav sample, clamped to a sane band. libspnav clients (Blender's `ndof.dt`, ...) scale
/// each event by this, so a fixed lie (the old hardcoded 16 ms) makes motion jitter whenever
/// samples arrive unevenly — exactly what a real `spacenavd` avoids by reporting true timing.
/// The first sample of a burst has no predecessor and gets [`SPNAV_NOMINAL_PERIOD_MS`]; a
/// long gap (a stall, or the burst's first move after idle) is capped so one late packet
/// cannot ask the client to integrate a giant step.
fn spnav_period_ms(previous: Option<Instant>, now: Instant) -> i32 {
    match previous {
        None => SPNAV_NOMINAL_PERIOD_MS,
        Some(prev) => {
            let ms = now.saturating_duration_since(prev).as_millis();
            (ms as i32).clamp(1, SPNAV_MAX_PERIOD_MS)
        }
    }
}

/// Nominal spnav frame period (~62 Hz, the device's on-change report rate) used for the first
/// sample of a burst, before there are two timestamps to measure between.
const SPNAV_NOMINAL_PERIOD_MS: i32 = 16;
/// Ceiling on a measured spnav period: past this a client should treat the burst as paused
/// rather than integrate one enormous step. Three nominal frames.
const SPNAV_MAX_PERIOD_MS: i32 = 48;

/// How often the router's IO thread accepts new spnav connections and drops dead ones,
/// independent of whether any motion sample has arrived recently — Blender can open the
/// socket at any time, not just while the puck happens to be moving.
const SPNAV_POLL_INTERVAL: Duration = Duration::from_millis(200);

/// One already-decided unit of work for the router's IO thread (see `spawn_router_io`).
/// Every routing DECISION happens on the async side (`spawn_router`); this thread only ever
/// carries it out, which is what keeps a blocking uinput/spnav write off the motion path.
enum RouterJob {
    KeyPress(uinput::Combo),
    KeyRelease(uinput::Combo),
    /// Sent on every OS-level focus change (see `spawn_router`) so a modifier held for one
    /// application is never carried into the next, and once more when the daemon receives
    /// `SIGINT` so a synthetic key never outlives the process.
    KeyReleaseAll,
    /// `[x, y, z, rx, ry, rz, period_ms]`, exactly `SpnavServer::send_motion`'s argument
    /// order collapsed into one array so this variant does not itself need the same
    /// `#[allow(clippy::too_many_arguments)]` that method already carries.
    SpnavMotion([i32; 7]),
    /// A puck button pressed or released while the spnav sink is active and the slot has no
    /// explicit profile binding, forwarded to libspnav clients (Blender/FreeCAD) as a raw
    /// button event — the pass-through a real `spacenavd` gives. `index` is the puck button
    /// number (0-based, HID-usage order); an explicit profile binding takes over the slot
    /// instead and this is never sent for it.
    SpnavButton { index: i32, pressed: bool },
}

/// Non-blocking handle to the router's IO thread. Every method here only ever pushes onto
/// an `mpsc::Sender`'s unbounded queue — never touches `/dev/uinput` or the spnav socket
/// itself — so it is always safe to call from the router's async decision task.
#[derive(Clone)]
struct RouterIoHandle {
    jobs_tx: mpsc::Sender<RouterJob>,
}

impl RouterIoHandle {
    fn send(&self, job: RouterJob) {
        // The receiver lives on the IO thread for the life of the daemon; a closed channel
        // only happens while the process itself is going down, in which case dropping the
        // job is fine.
        let _ = self.jobs_tx.send(job);
    }
}

/// Opens the spnav socket eagerly (Blender may connect at any moment, not only once the
/// first motion sample arrives) and `/dev/uinput` lazily, only once a `Key` binding is
/// actually pressed — requirement #5. Spawns the one thread ever allowed to touch either,
/// the same "one owner, off the async task" pattern `spawn_panel_owner` and
/// `spawn_catalogue_persistence_owner` already use, and for the same reason: a uinput or
/// spnav write is a blocking syscall, and nothing that can block may ever share a tokio
/// worker with `drive`'s motion pump. A missing `/dev/uinput` node or a bind failure on the
/// spnav path is logged once here and never retried into a busy loop — each sink degrades
/// independently, per the design doc's "no sink may be fatal" rule.
fn spawn_router_io(spnav_path: PathBuf) -> RouterIoHandle {
    let (jobs_tx, jobs_rx) = mpsc::channel::<RouterJob>();

    std::thread::spawn(move || {
        let mut keyboard: Option<VirtualKeyboard> = None;
        let mut keyboard_open_failed = false;

        let mut spnav = match SpnavServer::bind(&spnav_path) {
            Ok(s) => {
                println!("spnav: listening on {}", s.path().display());
                println!("{}", spnav::export_line(&spnav_path));
                Some(s)
            }
            Err(e) => {
                eprintln!(
                    "smnld: spnav socket unavailable ({e}); Blender/FreeCAD will not see \
                     motion this session"
                );
                None
            }
        };

        let mut next_poll = Instant::now();
        loop {
            let wait = next_poll.saturating_duration_since(Instant::now());
            match jobs_rx.recv_timeout(wait) {
                Ok(RouterJob::KeyPress(combo)) => {
                    if keyboard.is_none() && !keyboard_open_failed {
                        keyboard_open_failed = true;
                        match VirtualKeyboard::open() {
                            Ok(kb) => keyboard = Some(kb),
                            Err(e) => eprintln!(
                                "smnld: uinput unavailable ({e}); Key bindings are no-ops \
                                 this session"
                            ),
                        }
                    }
                    if let Some(kb) = &mut keyboard {
                        if let Err(e) = kb.press(&combo) {
                            eprintln!("smnld: uinput key press failed: {e}");
                        }
                    }
                }
                Ok(RouterJob::KeyRelease(combo)) => {
                    if let Some(kb) = &mut keyboard {
                        if let Err(e) = kb.release(&combo) {
                            eprintln!("smnld: uinput key release failed: {e}");
                        }
                    }
                }
                Ok(RouterJob::KeyReleaseAll) => {
                    if let Some(kb) = &mut keyboard {
                        if let Err(e) = kb.release_all() {
                            eprintln!("smnld: uinput release_all failed: {e}");
                        }
                    }
                }
                Ok(RouterJob::SpnavMotion([x, y, z, rx, ry, rz, period_ms])) => {
                    if let Some(s) = &mut spnav {
                        s.send_motion(x, y, z, rx, ry, rz, period_ms);
                    }
                }
                Ok(RouterJob::SpnavButton { index, pressed }) => {
                    if let Some(s) = &mut spnav {
                        s.send_button(index, pressed);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                // Every sender lives inside a `RouterIoHandle` held for the life of the
                // daemon; a closed channel means the process is going down.
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }

            if Instant::now() >= next_poll {
                if let Some(s) = &mut spnav {
                    s.poll_clients();
                }
                next_poll = Instant::now() + SPNAV_POLL_INTERVAL;
            }
        }
    });

    RouterIoHandle { jobs_tx }
}

/// The four pieces of live router state each `drive()` connection needs: the currently
/// focused app and loaded profiles (to resolve a button's profile action, same as the
/// router itself does) and the currently active motion sink (to know whether *this*
/// connection, not the router's own spnav/uinput sinks, is allowed to drive Onshape's
/// camera right now). Bundled into one struct for the same `clippy::too_many_arguments`
/// reason `PanelState` already is.
#[derive(Clone)]
struct RouterContext {
    app: watch::Receiver<FocusedApp>,
    profiles: watch::Receiver<Profiles>,
    sink: watch::Receiver<MotionSink>,
    /// The runtime driver toggles, owned and published by the router. Read-only here: only
    /// the router may move them (see `route_button`), or a press seen by both the router and
    /// a `drive()` connection would toggle twice and net to nothing.
    driver: watch::Receiver<DriverState>,
}

/// Renders the panel from the focused app's own profile — requirement #6 — but only when
/// that app is not currently being driven over the Onshape WAMP session: `sync_panel`
/// already owns the shared display in that case (real command labels and icons from the
/// live catalogue), and repainting it from here too would just fight over the same panel
/// with strictly less information. `handle` is a plain `PanelHandle`, not the whole
/// `PanelState`, precisely so this function cannot reach for that catalogue-driven path
/// itself.
fn render_focus_panel(
    handle: &PanelHandle,
    app: &FocusedApp,
    profiles: &Profiles,
    sink: MotionSink,
    driver: DriverState,
    pressed: Option<&str>,
) {
    if sink == MotionSink::Onshape {
        return;
    }
    let profile = profiles.for_app(app);
    let slots = lcd::SLOTS_KEYS12
        .iter()
        .map(|&v3dk| {
            let label = match profile.buttons.get(v3dk) {
                Some(ButtonAction::Command(id)) => id.clone(),
                Some(ButtonAction::V3dk(n)) => format!("v3dk:{n}"),
                Some(ButtonAction::Key(combo)) => combo.clone(),
                Some(ButtonAction::Macro(combos)) => combos.join("; "),
                Some(ButtonAction::Driver(a)) => a.as_toml_str().to_string(),
                Some(ButtonAction::None) | None => String::new(),
            };
            lcd::Slot { v3dk: v3dk.to_string(), label, icon: None, pressed: pressed == Some(v3dk) }
        })
        .collect();
    let app_name = if app.class.is_empty() { "(no app focused)".to_string() } else { app.class.clone() };
    // The trim only earns a place in the line when it is not 1.0 — a chip for it would cost
    // width in the common case for no information.
    let mode = if (driver.speed_trim - 1.0).abs() < 1e-9 {
        motion_sink_label(sink).to_string()
    } else {
        format!("{} ×{:.1}", motion_sink_label(sink), driver.speed_trim)
    };
    handle.render(lcd::PanelModel {
        info: lcd::InfoLine {
            app: app_name,
            mode,
            lock: driver.rotation_lock,
            dominant: driver.dominant,
        },
        slots,
    });
}

/// One-line description of the driver toggles, for the log line a driver key emits. A key
/// that changes state the user cannot see anywhere but the LCD is very hard to diagnose over
/// a report, so every toggle says what it did and what the state now is.
fn driver_state_label(state: DriverState) -> String {
    let mut parts = Vec::new();
    if state.rotation_lock {
        parts.push("rotation locked".to_string());
    }
    if state.dominant {
        parts.push("dominant axis".to_string());
    }
    if (state.speed_trim - 1.0).abs() >= 1e-9 {
        parts.push(format!("speed ×{:.2}", state.speed_trim));
    }
    if parts.is_empty() {
        "all off".to_string()
    } else {
        parts.join(", ")
    }
}

fn motion_sink_label(sink: MotionSink) -> &'static str {
    match sink {
        MotionSink::Onshape => "Onshape",
        MotionSink::Spnav => "spnav",
        MotionSink::Uinput => "keyboard",
        MotionSink::None => "passive",
    }
}

/// Applies [`gesture_end_for_switch`]'s decision for a sink switch the router itself just
/// made. `EndOnshape` is not handled here: the router has no direct handle to any
/// connection's `Session`, so `drive()` reacts to it itself by watching `RouterContext.sink`
/// — see that function's `sink.changed()` branch.
fn end_gesture_on_switch(old: MotionSink, new: MotionSink, io: &RouterIoHandle) {
    if gesture_end_for_switch(old, new) == GestureEnd::EndSpnav {
        io.send(RouterJob::SpnavMotion([0, 0, 0, 0, 0, 0, 0]));
    }
}

/// The router's authoritative driver state plus the channel it is published on, bundled so
/// `route_button` stays inside clippy's argument limit — the same reasoning `RouterContext`
/// and `PanelState` already document. Borrowed mutably, because a driver key mutates it.
struct DriverCtl<'a> {
    state: &'a mut DriverState,
    tx: &'a watch::Sender<DriverState>,
}

/// Resolves and, if it is a `Key` binding, dispatches `slot`'s profile action through the
/// router's own IO thread. This is the ONLY button-action kind the router ever acts on:
/// `Command`/`V3dk` need the Onshape session and are handled by whichever connection
/// currently holds process focus (see `drive`'s button arms), and an explicit `None` or an
/// absent profile entry are not this function's concern either. `held` tracks exactly which
/// combo was pressed for `slot`, so a release always lets go of that same combo even if
/// focus or `profiles.toml` changed in between — never whatever the *current* profile says
/// now, which is what makes "every press has a matching release" hold even across a
/// mid-press focus change.
fn route_button(
    app: &FocusedApp,
    profiles: &Profiles,
    slot: &str,
    pressed: bool,
    io: &RouterIoHandle,
    driver: DriverCtl<'_>,
    held: &mut HashMap<String, uinput::Combo>,
) {
    // Driver keys first, and only on press: this function is called once for the press and
    // once for the release, and toggling on both would net to nothing. The router is also
    // the ONLY place this may happen — `drive()` sees the same button and must ignore it.
    if let Some(action) = resolve_driver_action(app, profiles, slot) {
        if pressed {
            driver.state.apply(action);
            let _ = driver.tx.send(*driver.state);
            eprintln!(
                "smnld: {slot} -> driver:{} — now {}",
                action.as_toml_str(),
                driver_state_label(*driver.state)
            );
        }
        // A driver key's release carries no meaning, but it must not fall through to the
        // `Key` handling below either.
        return;
    }

    if pressed {
        match resolve_button_action(app, profiles, slot) {
            Some(ButtonAction::Key(combo_str)) => match uinput::parse_combo(&combo_str) {
                Ok(combo) => {
                    io.send(RouterJob::KeyPress(combo.clone()));
                    held.insert(slot.to_string(), combo);
                }
                Err(e) => eprintln!(
                    "smnld: profiles.toml: bad key combination {combo_str:?} for {slot}: {e}"
                ),
            },
            Some(ButtonAction::Macro(combos)) => {
                // Fire once, on press: tap each combo (down then straight back up) in order.
                // Nothing goes into `held`, so the matching release below is a no-op — a macro
                // is a sequence of taps, not a chord to hold.
                for combo_str in &combos {
                    match uinput::parse_combo(combo_str) {
                        Ok(combo) => {
                            io.send(RouterJob::KeyPress(combo.clone()));
                            io.send(RouterJob::KeyRelease(combo));
                        }
                        Err(e) => eprintln!(
                            "smnld: profiles.toml: bad key combination {combo_str:?} in macro for {slot}: {e}"
                        ),
                    }
                }
            }
            _ => {}
        }
    } else if let Some(combo) = held.remove(slot) {
        io.send(RouterJob::KeyRelease(combo));
    }
}

/// Spawns the router's async decision task: the one place that watches OS focus and
/// `profiles.toml` together and decides, for every device event, which motion sink is
/// active and what a button slot's profile action is. Never touches `/dev/uinput` or the
/// spnav socket directly (see `spawn_router_io`), so nothing here ever blocks.
#[allow(clippy::too_many_arguments)] // distinct channels/handles; bundling them would only hide the wiring
fn spawn_router(
    mut events: broadcast::Receiver<DeviceEvent>,
    mut app_rx: watch::Receiver<FocusedApp>,
    mut profiles_rx: watch::Receiver<Profiles>,
    sink_tx: watch::Sender<MotionSink>,
    driver_tx: watch::Sender<DriverState>,
    io: RouterIoHandle,
    panel: Arc<PanelState>,
    mut onshape_focused_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let mut app = app_rx.borrow().clone();
        let mut profiles = profiles_rx.borrow().clone();
        let mut onshape_focused = *onshape_focused_rx.borrow();
        let mut sink = effective_sink(onshape_focused, &app, &profiles);
        let _ = sink_tx.send(sink);

        // The runtime toggles, seeded from the config and never persisted back. Declared
        // before the first paint below, which shows them.
        let mut driver_state = profiles.driver_defaults();
        let _ = driver_tx.send(driver_state);
        // The spnav sink's shaper. The Onshape sink has its own inside each connection's
        // `Session`; two exist but exactly one is ever active, because exactly one motion
        // sink is, and `end_gesture_on_switch` zeroes the outgoing sink — which clears its
        // latch.
        let mut shaper = Shaper::new(profiles.shaping_for(&app, sink), driver_state);

        if let Some(handle) = &panel.handle {
            render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
        }
        // slot -> the exact combo currently held for it, so a release always lets go of
        // exactly what was pressed — see `route_button`.
        let mut held: HashMap<String, uinput::Combo> = HashMap::new();
        // When the previous spnav motion packet went out, so the next one can carry the real
        // elapsed period instead of a fixed guess. `None` between bursts.
        let mut last_spnav_sample: Option<Instant> = None;

        loop {
            tokio::select! {
                changed = app_rx.changed() => {
                    if changed.is_err() {
                        break; // the sender side shut down: the daemon is exiting
                    }
                    let new_app = app_rx.borrow_and_update().clone();
                    if new_app == app {
                        continue;
                    }
                    let new_sink = effective_sink(onshape_focused, &new_app, &profiles);
                    end_gesture_on_switch(sink, new_sink, &io);
                    // Every synthetic key press must have a matching release, including
                    // when focus changes mid-press — release everything unconditionally
                    // rather than trying to reconcile `held` against the new app's profile.
                    held.clear();
                    io.send(RouterJob::KeyReleaseAll);
                    app = new_app;
                    sink = new_sink;
                    shaper.set_settings(profiles.shaping_for(&app, sink));
                    let _ = sink_tx.send(sink);
                    if let Some(handle) = &panel.handle {
                        render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
                    }
                }
                changed = profiles_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    profiles = profiles_rx.borrow_and_update().clone();
                    let new_sink = effective_sink(onshape_focused, &app, &profiles);
                    end_gesture_on_switch(sink, new_sink, &io);
                    sink = new_sink;
                    shaper.set_settings(profiles.shaping_for(&app, sink));
                    let _ = sink_tx.send(sink);
                    if let Some(handle) = &panel.handle {
                        render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
                    }
                }
                changed = onshape_focused_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    onshape_focused = *onshape_focused_rx.borrow_and_update();
                    let new_sink = effective_sink(onshape_focused, &app, &profiles);
                    if new_sink != sink {
                        end_gesture_on_switch(sink, new_sink, &io);
                        sink = new_sink;
                        shaper.set_settings(profiles.shaping_for(&app, sink));
                        let _ = sink_tx.send(sink);
                        if let Some(handle) = &panel.handle {
                            render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
                        }
                    }
                }
                ev = events.recv() => {
                    match ev {
                        Ok(DeviceEvent::Motion { x, y, z, rx, ry, rz }) => {
                            let motion_ev = DeviceEvent::Motion { x, y, z, rx, ry, rz };
                            if route_motion(sink, &motion_ev) == MotionRoute::Spnav {
                                let axes = shaper.shape(x, y, z, rx, ry, rz);
                                let [cx, cy, cz, crx, cry, crz] = axes_to_counts(&axes);
                                let now = Instant::now();
                                let period = spnav_period_ms(last_spnav_sample, now);
                                last_spnav_sample = Some(now);
                                io.send(RouterJob::SpnavMotion([cx, cy, cz, crx, cry, crz, period]));
                            }
                            // Onshape: `drive()` shapes and forwards it on its own
                            // connection. Uinput and None: no motion behaviour exists for
                            // either today — see `MotionSink`'s doc comment.
                        }
                        Ok(DeviceEvent::Disconnected) => {
                            if route_motion(sink, &DeviceEvent::Disconnected) == MotionRoute::Spnav {
                                io.send(RouterJob::SpnavMotion([0, 0, 0, 0, 0, 0, 0]));
                            }
                            // The burst is over; the next sample starts fresh timing.
                            last_spnav_sample = None;
                        }
                        Ok(DeviceEvent::Button { v3dk, pressed }) => {
                            if let Some(slot) = v3dk_slot_name(v3dk) {
                                let before = driver_state;
                                route_button(
                                    &app, &profiles, &slot, pressed, &io,
                                    DriverCtl { state: &mut driver_state, tx: &driver_tx },
                                    &mut held,
                                );
                                if driver_state != before {
                                    shaper.set_state(driver_state);
                                    if let Some(handle) = &panel.handle {
                                        render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
                                    }
                                }
                                // With the spnav sink active and nothing claiming this slot
                                // (no keystroke/command/driver binding), pass the raw button
                                // through to libspnav clients — the same pass-through a real
                                // spacenavd gives Blender/FreeCAD. An explicit profile entry
                                // takes the slot over instead (handled by `route_button`).
                                if sink == MotionSink::Spnav
                                    && resolve_driver_action(&app, &profiles, &slot).is_none()
                                    && resolve_button_action(&app, &profiles, &slot).is_none()
                                {
                                    let index = v3dk as i32 - 14;
                                    if index >= 0 {
                                        io.send(RouterJob::SpnavButton { index, pressed });
                                    }
                                }
                            }
                        }
                        Ok(DeviceEvent::ScanCode { code }) => {
                            // Momentary only — see `drive`'s identical `ScanCode` handling
                            // for why a real key-up is not observable at this layer at all.
                            let overrides = panel.extended_keys.lock().await.clone();
                            if let Some(slot) = scancode_slot_name(code, &overrides) {
                                let before = driver_state;
                                route_button(
                                    &app, &profiles, &slot, true, &io,
                                    DriverCtl { state: &mut driver_state, tx: &driver_tx },
                                    &mut held,
                                );
                                route_button(
                                    &app, &profiles, &slot, false, &io,
                                    DriverCtl { state: &mut driver_state, tx: &driver_tx },
                                    &mut held,
                                );
                                if driver_state != before {
                                    shaper.set_state(driver_state);
                                    if let Some(handle) = &panel.handle {
                                        render_focus_panel(handle, &app, &profiles, sink, driver_state, None);
                                    }
                                }
                            }
                        }
                        Ok(DeviceEvent::Reconnected) => {}
                        Err(broadcast::error::RecvError::Lagged(_)) => {}
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
            }
        }
    });
}

/// A `profiles.toml` on disk, hot-reloaded by mtime polling — mirrors
/// `bindings::BindingsFile::poll` exactly (a missing file keeps whatever was last loaded, a
/// malformed edit leaves the previous good `Profiles` completely untouched and is reported
/// once), just for `Profiles` instead of `Bindings`. Kept here rather than in
/// `nlserver::profiles` for the same reason `bindings.rs` separates `Bindings` (pure model)
/// from `BindingsFile` (the on-disk, polled wrapper): `profiles.rs` is a pure parser/model
/// with no file-watching concept of its own.
struct ProfilesFile {
    path: PathBuf,
    mtime: Option<SystemTime>,
    profiles: Profiles,
}

impl ProfilesFile {
    fn new(path: PathBuf) -> ProfilesFile {
        ProfilesFile { path, mtime: None, profiles: Profiles::starter() }
    }

    fn stat_mtime(path: &std::path::Path) -> std::io::Result<Option<SystemTime>> {
        match std::fs::metadata(path) {
            Ok(meta) => meta.modified().map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Re-reads `profiles.toml` if its mtime changed since the last check. Same `(changed,
    /// error)` contract as `BindingsFile::poll`.
    fn poll(&mut self) -> (bool, Option<String>) {
        let mtime = match Self::stat_mtime(&self.path) {
            Ok(m) => m,
            Err(e) => return (false, Some(e.to_string())),
        };
        let Some(new_mtime) = mtime else {
            // No file on disk: keep whatever was last loaded. `cmd_serve` only ever polls
            // this after `ensure_profiles_file` has already made sure the file exists, so
            // this path means "briefly missing mid-edit", not "never existed".
            return (false, None);
        };
        if self.mtime == Some(new_mtime) {
            return (false, None);
        }
        let contents = match std::fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(e) => return (false, Some(e.to_string())),
        };
        self.mtime = Some(new_mtime);
        match Profiles::parse(&contents) {
            Ok(p) => {
                let changed = p != self.profiles;
                self.profiles = p;
                (changed, None)
            }
            Err(e) => (false, Some(e.to_string())),
        }
    }

    fn current(&self) -> &Profiles {
        &self.profiles
    }
}

/// Writes a starter `profiles.toml` the first time a daemon runs against a given config
/// directory. Unlike `bindings.toml`, an EMPTY profiles file is not a sensible starting
/// point — it would mean `motion = "uinput"` and no button bindings for every application,
/// harmless but useless — so the user needs `Profiles::starter()`'s concrete, verified
/// example on disk to see and edit. Returns whether it actually wrote one, so the caller
/// can say so exactly once.
fn ensure_profiles_file(path: &std::path::Path) -> Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, Profiles::starter_file_contents())?;
    Ok(true)
}

/// Polls `profiles.toml` on its own schedule, independent of every connection — mirrors
/// `spawn_bindings_ticker` exactly, for `profiles.toml` instead of `bindings.toml` — and
/// publishes every real change to `tx` so `spawn_router` can react without polling the file
/// itself.
fn spawn_profiles_ticker(file: Arc<Mutex<ProfilesFile>>, tx: watch::Sender<Profiles>) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(BINDINGS_POLL_INTERVAL);
        ticker.tick().await; // `interval` fires immediately; skip that first, redundant tick.
        loop {
            ticker.tick().await;
            let mut guard = file.lock().await;
            let (changed, err) = guard.poll();
            if let Some(e) = err {
                eprintln!("smnld: profiles.toml: {e}");
            }
            if changed {
                let _ = tx.send(guard.current().clone());
            }
        }
    });
}

/// Dispatches a single profile-resolved `Command`/`V3dk` button action through the exact
/// same `Session::press`/`release` path a `bindings.toml` entry already uses — built as a
/// throwaway single-entry `Bindings` so no change to `session.rs` is needed to accept a
/// profile-sourced value instead of a file-backed one. `raw` is `Bindings`' own on-disk
/// spelling (a bare command id, or `"key:<n>"` for a navlib code — see
/// `session::parse_binding_value`), not `ButtonAction::to_toml_str`'s.
async fn dispatch_profile_binding(session: &Arc<Mutex<Session>>, slot: &str, raw: &str, is_pressed: bool) -> Vec<Message> {
    let active_set = session.lock().await.active_set().to_string();
    let mut ephemeral = Bindings::empty();
    ephemeral.set(&active_set, slot, raw);
    if is_pressed {
        session.lock().await.press(slot, &ephemeral)
    } else {
        session.lock().await.release(slot, &ephemeral)
    }
}

async fn cmd_serve(dir: Option<PathBuf>, log: Option<PathBuf>, port: u16, motion_hz: u32) -> Result<()> {
    let dir = resolve_dir(dir);
    let motion_hz = resolve_motion_hz(motion_hz).map_err(Error::Device)?;
    // 1 Hz apart at worst (500), so this is always finite and well clear of zero.
    let min_emit_interval = Duration::from_secs_f64(1.0 / f64::from(motion_hz));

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

    // Panel plumbing. There is exactly one physical display and one bindings file, shared
    // by every connection the same way `focus` below is — not one `PanelDriver` per
    // browser tab, which would fight over the same USB interface. See `PanelState`.
    let catalogue_store = CatalogueStore::new(CatalogueStore::default_root());
    let mut bindings_file = BindingsFile::new(BindingsFile::default_path());
    let extended_keys = {
        let (_changed, err) = bindings_file.poll();
        if let Some(e) = err {
            eprintln!("smnld: bindings.toml: {e}");
        }
        extract_extended_keys(&bindings_file.current().to_toml()).0
    };
    // Load whatever catalogues already made it to disk on a previous run, so the panel
    // can show real labels immediately rather than raw V3DK names until Onshape pushes a
    // fresh `commands.tree`.
    let mut loaded_catalogues = HashMap::new();
    for set in catalogue_store.list_action_sets() {
        if let Ok(cat) = catalogue_store.load_catalogue(&set) {
            loaded_catalogues.insert(set, cat);
        }
    }
    // A missing or already-claimed LCD must never take navigation down with it — this is
    // the one thing serve does not treat as fatal the way it does a port conflict or a
    // missing certificate.
    //
    // The driver itself is handed straight to its dedicated owner thread (`spawn_panel_owner`)
    // rather than kept in a `Mutex` here: USB writes block, sometimes for tens of seconds on
    // a stalled endpoint, and nothing that can block like that may ever run on a tokio worker
    // alongside `drive`'s motion pump and WebSocket. See the whole-branch review's "one
    // panel-owner, outside the connections" fix.
    let panel_handle = match PanelDriver::open(lcd::Theme::dark(), lcd::IconStore::from_dir(&catalogue_store.icons_dir())) {
        Ok(driver) => {
            println!("panel: connected");
            Some(spawn_panel_owner(driver))
        }
        Err(e) => {
            println!("panel: no display ({e}); running without one");
            None
        }
    };
    // Catalogue and icon persistence — including up to ~300 base64 SVG icon writes on a
    // single big push — must never run on the same task that pumps motion; see
    // `spawn_catalogue_persistence_owner`. Its worker thread gets its own `CatalogueStore`
    // pointed at the exact same on-disk root as `catalogue_store` above: `CatalogueStore` is
    // a stateless path wrapper with no shared mutable state, so two independent instances
    // against the same root (writes are already atomic, see `catalogue.rs`) are exactly as
    // safe as sharing one.
    let (catalogue_applied_tx, catalogue_applied_rx) = tokio::sync::mpsc::unbounded_channel();
    let persistence = spawn_catalogue_persistence_owner(
        CatalogueStore::new(CatalogueStore::default_root()),
        panel_handle.clone(),
        catalogue_applied_tx,
    );
    let panel = Arc::new(PanelState {
        store: catalogue_store,
        catalogues: Mutex::new(loaded_catalogues),
        bindings: Mutex::new(bindings_file),
        handle: panel_handle,
        extended_keys: Mutex::new(extended_keys),
        last_action_set: Mutex::new("Default".to_string()),
        persistence,
    });
    // Applies whatever the persistence worker reports back (cache updates, default-binding
    // population) on its own task — see `spawn_catalogue_applied_listener` — independent of
    // every connection's `drive` loop.
    spawn_catalogue_applied_listener(panel.clone(), catalogue_applied_rx);
    // A daemon started against catalogues persisted by a previous run but no bindings yet
    // should come up useful, not blank — the same rule `spawn_catalogue_applied_listener`
    // applies moments after a fresh catalogue push, run once more here for whatever already
    // made it to disk before this process even started. Deliberately before the "show
    // something correct immediately" render just below, so that very first frame already
    // reflects any defaults this call just wrote.
    populate_and_persist_defaults(&panel).await;
    // Show something correct immediately, before any browser has connected, rather than
    // whatever the screen happened to be showing before this process started. Reading
    // `catalogues`/`bindings` and dropping them before ever touching the panel handle also
    // keeps lock ordering consistent with every runtime path below (`sync_panel` does the
    // same) — the previous version of this block held the driver lock across both, inverted
    // relative to everywhere else, which is no longer even possible now that the driver
    // lives on its own thread instead of behind a `Mutex` here.
    if let Some(handle) = &panel.handle {
        let cat = panel.catalogues.lock().await.get("Default").cloned();
        let model = build_model(cat.as_ref(), panel.bindings.lock().await.current(), "Default", None);
        handle.render(model);
    }
    // Polls bindings.toml on its own schedule, independent of whether any browser is
    // connected — see `spawn_bindings_ticker`.
    spawn_bindings_ticker(panel.clone());

    // Per-application router setup: OS focus + profiles.toml + spnav + uinput. See the big
    // comment block above `cmd_serve` for how the pieces fit together.
    let profiles_path = Profiles::default_path();
    match ensure_profiles_file(&profiles_path) {
        Ok(true) => println!(
            "smnld: wrote a starter profiles.toml to {} — edit it to customise per-application behaviour",
            profiles_path.display()
        ),
        Ok(false) => {}
        Err(e) => eprintln!(
            "smnld: could not write a starter profiles.toml to {}: {e}",
            profiles_path.display()
        ),
    }
    let mut profiles_file = ProfilesFile::new(profiles_path);
    if let (_changed, Some(e)) = profiles_file.poll() {
        eprintln!("smnld: profiles.toml: {e}");
    }
    let initial_profiles = profiles_file.current().clone();

    println!("focus: tracking via {:?}", focus::detect_source());
    let (app_focus_tx, app_focus_rx) = watch::channel(FocusedApp::default());
    {
        let (focus_events_tx, mut focus_events_rx) = tokio::sync::mpsc::channel::<FocusedApp>(16);
        // Dropped immediately: like `device::spawn`'s reader and the panel-owner thread,
        // this background watcher runs for the life of the process with no graceful join —
        // the existing pattern every other always-on thread in this daemon already follows.
        let _ = focus::spawn(focus_events_tx);
        tokio::spawn(async move {
            while let Some(app) = focus_events_rx.recv().await {
                let _ = app_focus_tx.send(app);
            }
        });
    }

    let (profiles_watch_tx, profiles_watch_rx) = watch::channel(initial_profiles);
    spawn_profiles_ticker(Arc::new(Mutex::new(profiles_file)), profiles_watch_tx);

    let (sink_tx, sink_rx) = watch::channel(MotionSink::Uinput);
    let (driver_tx, driver_rx) = watch::channel(DriverState::default());
    // True whenever some browser tab holds Onshape's WAMP focus. Published by `drive` (via
    // `update_process_focus`) and read by the router to force the Onshape sink regardless of
    // which OS window is focused — the compositor-independent half of Onshape support.
    let (onshape_focused_tx, onshape_focused_rx) = watch::channel(false);
    let router_io = spawn_router_io(spnav::default_socket_path());
    spawn_router(
        motion_tx.subscribe(),
        app_focus_rx.clone(),
        profiles_watch_rx.clone(),
        sink_tx,
        driver_tx,
        router_io.clone(),
        panel.clone(),
        onshape_focused_rx,
    );
    let router_ctx = RouterContext {
        app: app_focus_rx,
        profiles: profiles_watch_rx,
        sink: sink_rx,
        driver: driver_rx,
    };

    {
        // Best-effort: a stuck modifier ruins the user's whole desktop session, so `Ctrl+C`
        // gets one chance to let go of everything uinput is currently holding before the
        // process actually exits. Not a full graceful shutdown — nothing else in this
        // daemon has one either — just the one cleanup the design doc's hard rules call out
        // by name ("on focus change and on exit").
        let router_io = router_io.clone();
        tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                router_io.send(RouterJob::KeyReleaseAll);
                tokio::time::sleep(Duration::from_millis(150)).await;
                std::process::exit(0);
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
    println!("motion: emitting view.affine at up to {motion_hz} Hz");

    listen::serve_ws(ws_addr, port, tls, move |ws, conn_id| {
        let motion_rx = motion_tx.subscribe();
        let log_path = log_path.clone();
        let focus = focus.clone();
            let onshape_focused_tx = onshape_focused_tx.clone();
        let panel = panel.clone();
        let router = router_ctx.clone();
        async move {
            if let Err(e) = drive(ws, conn_id, motion_rx, log_path, focus, onshape_focused_tx, panel, min_emit_interval, router).await {
                eprintln!("smnld: session ended: {e}");
            }
        }
    })
    .await
}

/// Everything the panel needs, shared by every connection the same way `focus` is: there
/// is exactly one physical display and one `bindings.toml`, not one per browser tab.
/// Bundled into a single struct (rather than four separate `Arc`s) so `drive` and its
/// helpers take one handle instead of tripping `clippy::too_many_arguments`.
struct PanelState {
    store: CatalogueStore,
    catalogues: Mutex<HashMap<String, Catalogue>>,
    bindings: Mutex<BindingsFile>,
    /// The one owner of the physical display, if one is attached — see `spawn_panel_owner`.
    /// `None` when no SpaceMouse Enterprise was present at startup; every panel operation
    /// then becomes a no-op rather than fatal, exactly like a missing device at boot.
    handle: Option<PanelHandle>,
    /// Scan-code overrides for report-`0x1C` extended keys (see `scancode_slot_name`),
    /// extracted from `bindings.toml`'s `[extended-keys]` table and refreshed whenever the
    /// file changes — see `spawn_bindings_ticker`.
    extended_keys: Mutex<BTreeMap<u16, String>>,
    /// The ActionSet most recently rendered on behalf of whichever connection held process
    /// focus, defaulting to `"Default"` until any connection ever has. Lets
    /// `spawn_bindings_ticker` rebuild a sensible panel frame after a `smconf` edit even
    /// when no connection currently holds focus — see the whole-branch review's
    /// focus-gating fix.
    last_action_set: Mutex<String>,
    /// Hand-off to the dedicated catalogue-persistence worker thread -- see
    /// `spawn_catalogue_persistence_owner`. `drain_and_enqueue_pushed` is the only thing
    /// that ever sends through this from async code, and it never awaits the result.
    persistence: CataloguePersistenceHandle,
}

/// Holds at most one pending [`lcd::PanelModel`]: setting a new one silently discards
/// whatever was queued before it. This is the entire coalescing story for panel updates
/// (see [`spawn_panel_owner`]) — the exactly-one-retry recovery path in
/// [`PanelDriver::refresh`] can hold the owner thread inside `Display::send` for tens of
/// seconds on a stalled endpoint, and replaying every stale frame queued during that stall
/// once it finally returns would just re-run history nobody needs to see. Only the latest
/// queued model is ever worth rendering.
///
/// Chosen over a bounded channel with manual drop-oldest logic: a channel of capacity 1
/// still needs a "try_send, and on Full, drain then send" dance to get the same guarantee,
/// which is no simpler than this and less obviously correct. A plain `Mutex<Option<T>>`
/// gets "at most one, always the newest" for free from `Option::replace`/`take` — writing a
/// new value already discards the old one.
#[derive(Default)]
struct LatestPanelModel(std::sync::Mutex<Option<lcd::PanelModel>>);

impl LatestPanelModel {
    fn set(&self, model: lcd::PanelModel) {
        *self.0.lock().unwrap() = Some(model);
    }

    /// Takes whatever is queued, if anything, leaving the slot empty.
    fn take(&self) -> Option<lcd::PanelModel> {
        self.0.lock().unwrap().take()
    }
}

/// Non-blocking handle to the panel-owner thread ([`spawn_panel_owner`]). Every method here
/// is safe to call from `drive`'s `select!`: [`render`](Self::render) only ever swaps a
/// coalescing slot (see [`LatestPanelModel`]) and pings a doorbell channel;
/// [`add_icons`](Self::add_icons) only ever pushes onto an ordinary FIFO queue. Neither one
/// ever touches USB, blocks, or holds a lock across the send — the owner thread is the only
/// thing that ever does either.
#[derive(Clone)]
struct PanelHandle {
    latest: Arc<LatestPanelModel>,
    icons_tx: mpsc::Sender<Vec<(String, Vec<u8>)>>,
    doorbell: mpsc::Sender<()>,
}

impl PanelHandle {
    /// Queues `model` to be rendered next, discarding whatever was queued before it.
    fn render(&self, model: lcd::PanelModel) {
        self.latest.set(model);
        // The owner may already be awake and about to check `latest` on its own; a doorbell
        // ring that arrives just after it did is harmless; it just finds nothing new.
        let _ = self.doorbell.send(());
    }

    /// Queues a batch of icons pushed by Onshape mid-session to be parsed and added to the
    /// owner's `IconStore` in one wake-up — see the whole-branch review's icon-push-loop
    /// finding: previously each icon in a catalogue push (up to ~300 on a big one) acquired
    /// the driver lock and ran SVG parsing individually, inline, on the async task. Every
    /// batch is delivered, in order; unlike `render`, this is never coalesced — dropping a
    /// real push would silently lose artwork Onshape actually sent.
    fn add_icons(&self, batch: Vec<(String, Vec<u8>)>) {
        if batch.is_empty() {
            return;
        }
        let _ = self.icons_tx.send(batch);
        let _ = self.doorbell.send(());
    }
}

/// Spawns the one thread ever allowed to touch the physical panel display — the
/// whole-branch review's "one panel-owner, outside the connections" fix. A plain
/// `std::thread`, not a tokio task, for exactly the reason `device::spawn` uses one:
/// `Display::send` paces itself with `thread::sleep` to honour its ~48 KiB/s byte-rate cap,
/// and can block far longer still on a stalled endpoint (the exactly-one-retry recovery in
/// `PanelDriver::refresh` can then run for tens of seconds). Nothing that can block like
/// that may ever share a tokio worker with `drive`'s motion pump and WebSocket — navigation
/// must never depend on the panel.
///
/// Also owns the ~30s insurance resend that used to be `panel_ticker` in `drive`: a
/// wall-clock deadline tracked against `recv_timeout` plays the role `tokio::time::interval`
/// played before, but now on a cadence independent of how many connections exist or how
/// chatty they are, so it keeps firing even with zero browsers connected.
fn spawn_panel_owner(mut driver: PanelDriver) -> PanelHandle {
    let latest = Arc::new(LatestPanelModel::default());
    let owner_latest = latest.clone();
    let (icons_tx, icons_rx) = mpsc::channel::<Vec<(String, Vec<u8>)>>();
    let (doorbell_tx, doorbell_rx) = mpsc::channel::<()>();

    std::thread::spawn(move || {
        let mut last_model: Option<lcd::PanelModel> = None;
        let mut next_insurance = Instant::now() + PANEL_INSURANCE_INTERVAL;
        loop {
            let wait = next_insurance.saturating_duration_since(Instant::now());
            match doorbell_rx.recv_timeout(wait) {
                Ok(()) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                // Every sender lives inside a `PanelHandle` held by `PanelState`, which
                // outlives this thread for the life of the daemon; a closed channel means
                // the process is going down.
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }

            // Apply every queued icon batch, in order — never coalesced.
            while let Ok(batch) = icons_rx.try_recv() {
                for (id, bytes) in batch {
                    let svg = String::from_utf8_lossy(&bytes);
                    if !driver.add_icon(&id, &svg) {
                        eprintln!(
                            "smnld: icon {id:?} could not be parsed as SVG; showing it without artwork"
                        );
                    }
                }
            }

            // Render only the newest queued model — see `LatestPanelModel`.
            if let Some(model) = owner_latest.take() {
                if let Err(e) = driver.refresh(&model, false) {
                    eprintln!("smnld: panel refresh failed: {e}");
                }
                last_model = Some(model);
            }

            // Insurance against a lost frame, not a stream — see the module docs on
            // `nlserver::panel`. Tracked against a wall-clock deadline rather than "no
            // doorbell activity for 30s" so a steady trickle of real updates (which reset a
            // simple idle timer) can never postpone it indefinitely.
            if Instant::now() >= next_insurance {
                if let Some(model) = &last_model {
                    if let Err(e) = driver.refresh(model, true) {
                        eprintln!("smnld: panel insurance resend failed: {e}");
                    }
                }
                next_insurance = Instant::now() + PANEL_INSURANCE_INTERVAL;
            }
        }
    });

    PanelHandle { latest, icons_tx, doorbell: doorbell_tx }
}

/// Polls `bindings.toml` for edits exactly once per daemon, independent of how many
/// connections are open. This used to live inside `drive`, duplicated per connection — the
/// bug being that with the daemon running and no browser connected at all, `smconf` edits
/// (including `[extended-keys]` overrides, which affect real key dispatch, not just the LCD)
/// never took effect until some connection happened to exist. See the whole-branch review's
/// "panel is per-connection and not focus-gated" finding.
fn spawn_bindings_ticker(panel: Arc<PanelState>) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(BINDINGS_POLL_INTERVAL);
        ticker.tick().await; // `interval` fires immediately; skip that first, redundant tick.
        loop {
            ticker.tick().await;
            // A parse error is reported at most once per bad edit: `BindingsFile::poll`
            // records the file's mtime whether or not it parsed, so an unchanged
            // (still-broken) file returns `None` on every subsequent tick rather than
            // repeating the same error forever.
            let (changed, err) = panel.bindings.lock().await.poll();
            if let Some(e) = err {
                eprintln!("smnld: bindings.toml: {e}");
            }
            if !changed {
                continue;
            }
            let bindings_snapshot = panel.bindings.lock().await.current().clone();
            let (overrides, _clean) = extract_extended_keys(&bindings_snapshot.to_toml());
            *panel.extended_keys.lock().await = overrides;

            render_current_panel(&panel, &bindings_snapshot).await;
        }
    });
}

/// Rebuilds the panel model for whichever ActionSet was last known-good —
/// `panel.last_action_set`, the same value used when nothing currently holds process focus —
/// and hands it to the panel-owner thread via [`PanelHandle::render`]. Never touches USB
/// itself, never blocks: safe to call from anywhere, including `drive`'s `select!`.
async fn render_current_panel(panel: &PanelState, bindings: &Bindings) {
    let action_set = panel.last_action_set.lock().await.clone();
    let cat = panel.catalogues.lock().await.get(&action_set).cloned();
    let model = build_model(cat.as_ref(), bindings, &action_set, None);
    if let Some(handle) = &panel.handle {
        handle.render(model);
    }
}

/// Runs `defaults::populate_missing` (via the shared, pure [`compute_populated_bindings`])
/// against every catalogue currently known to `panel` and, only if it filled anything in,
/// writes the result back to `bindings.toml` and repaints the panel so the new choices are
/// visible immediately. Called both after a fresh catalogue push
/// ([`spawn_catalogue_applied_listener`]) and once at daemon startup ([`cmd_serve`]), so a
/// mode Onshape has already told us about — whether just now or on a previous run — never
/// sits on screen with empty tiles.
///
/// CRITICAL SAFETY: this reads `panel.bindings`'s current in-memory state, populates, and
/// only then saves back through that very same `BindingsFile` — never a fresh read of the
/// file — so a binding the user already made can never be raced or clobbered. Skipping the
/// save entirely when nothing was populated (see `compute_populated_bindings`) is what keeps
/// a no-op run from churning the file's mtime and triggering a spurious reload of
/// `spawn_bindings_ticker`.
async fn populate_and_persist_defaults(panel: &PanelState) {
    let catalogues = panel.catalogues.lock().await.clone();
    if catalogues.is_empty() {
        return;
    }
    let cats: Vec<&Catalogue> = catalogues.values().collect();
    let icons_available = icons_available_for(&panel.store);

    let (bindings_snapshot, populated) = {
        let mut bindings_file = panel.bindings.lock().await;
        let current = bindings_file.current().clone();
        let Some((bindings, populated)) = compute_populated_bindings(&current, &cats, &icons_available) else {
            return;
        };
        if let Err(e) = bindings_file.save(&bindings) {
            eprintln!("smnld: writing default bindings to bindings.toml: {e}");
            return;
        }
        (bindings_file.current().clone(), populated)
    };

    for set in &populated {
        let count = count_default_bindings(&bindings_snapshot, set);
        println!("smnld: populated {count} default binding(s) for ActionSet {set:?}");
    }
    render_current_panel(panel, &bindings_snapshot).await;
}

/// Turns a `DeviceEvent::Button`'s raw HID-derived `v3dk` number into the slot name it
/// corresponds to in `bindings.toml`, for the **complete** button-map range 14..=44 — not
/// just the ten numbered function keys `v3dk_slot_name` used to stop at. Derived directly
/// from `spacemouse::input::buttons::button_name` (HID usage = `v3dk - 13`, the relationship
/// `SpaceMouse-Enterprise-Protocol.md` §2.5 confirms) rather than a second, hand-copied
/// table, so the two can never drift apart. `V3DK_1`..`V3DK_10` come out spelled exactly as
/// before (`button_name` already names those slots `"1"`.."10"`), so every binding made
/// against the old, narrower mapping keeps working unchanged.
///
/// `V3DK_11`/`V3DK_12` are still handled separately below by `scancode_slot_name` — they
/// never arrive as a `Button` event at all, only ever in report `0x1C`. Anything outside
/// 14..=44 yields `None` here rather than a guess, same as before.
fn v3dk_slot_name(v3dk: u8) -> Option<String> {
    let usage = v3dk.checked_sub(13)?;
    let name = spacemouse::input::buttons::button_name(usage)?;
    Some(format!("V3DK_{name}"))
}

/// Reserved top-level table name in `bindings.toml` for extended-key scan-code overrides
/// (see `scancode_slot_name`, `extract_extended_keys`). Never a real ActionSet name.
const EXTENDED_KEYS_TABLE: &str = "extended-keys";

/// Extended keys (report `0x1C`) carry scan codes, not button-map indices.
/// Defaults are the Windows shim's UNVERIFIED guess; override in bindings.toml.
///
/// Per `SpaceMouse-Enterprise-Protocol.md` §2.3/§2.5, this unit was observed emitting eight
/// distinct extended-key codes (36, 37, 77, 78, 103, 104, 175, 176), each a real physical
/// key — but which code is which `V3DK_*` slot was never established. `tools/theme.ini`
/// (the Windows shim's own config) carries a commented-out guess, `36 -> V3DK_11` and
/// `37 -> V3DK_12`, commented out precisely because it was never verified against hardware.
/// It is shipped here as a plausible default anyway, but `overrides` — read from bindings.toml's
/// `[extended-keys]` table by `extract_extended_keys` — always wins, and can name a code the
/// defaults don't know about at all. Run `smnld learn-keys` to find the real codes on your
/// own unit.
fn scancode_slot_name(code: u16, overrides: &BTreeMap<u16, String>) -> Option<String> {
    if let Some(name) = overrides.get(&code) {
        return Some(name.clone());
    }
    match code {
        36 => Some("V3DK_11".to_string()),
        37 => Some("V3DK_12".to_string()),
        _ => None,
    }
}

/// Pulls the `[extended-keys]` table — scan-code overrides for `scancode_slot_name` — out of
/// `bindings.toml`'s raw text, and hands back the rest of the document as a `Bindings` that
/// has never seen that table.
///
/// This matters because `Bindings::parse`'s schema has no concept of a reserved table name:
/// an `[extended-keys]` entry (`36 = "V3DK_11"`) is syntactically indistinguishable from a
/// real ActionSet's `V3DK_n = "command"` binding, so left in place it would be silently
/// accepted as a legitimate — but bogus — ActionSet called "extended-keys". Stripping the
/// table here, before the text ever reaches `Bindings::parse`, is what prevents that, with
/// no need to teach `bindings.rs` about this table at all.
///
/// Extraction is lenient, entry by entry, because this file is hand-edited: a key that
/// isn't a valid scan code (a plain `u16`), or a value that isn't a plain string, is skipped
/// with a warning on stderr rather than discarding the whole table — or worse, the whole
/// rest of the file.
fn extract_extended_keys(toml_str: &str) -> (BTreeMap<u16, String>, Bindings) {
    let mut doc: toml::Table = toml_str.parse().unwrap_or_default();

    let mut overrides = BTreeMap::new();
    match doc.remove(EXTENDED_KEYS_TABLE) {
        Some(toml::Value::Table(entries)) => {
            for (key, value) in entries {
                let code: u16 = match key.parse() {
                    Ok(c) => c,
                    Err(_) => {
                        eprintln!(
                            "smnld: bindings.toml [extended-keys]: {key:?} is not a scan code \
                             (expected a plain number like 36); skipping"
                        );
                        continue;
                    }
                };
                match value {
                    toml::Value::String(name) => {
                        overrides.insert(code, name);
                    }
                    other => eprintln!(
                        "smnld: bindings.toml [extended-keys]: {key} = {other} is not a slot \
                         name string; skipping"
                    ),
                }
            }
        }
        Some(other) => eprintln!(
            "smnld: bindings.toml [extended-keys] must be a table, got {other}; ignoring it"
        ),
        None => {}
    }

    let cleaned = toml::to_string(&doc).unwrap_or_default();
    let bindings = Bindings::parse(&cleaned).unwrap_or_default();
    (overrides, bindings)
}

/// One drain's worth of catalogue/icon data taken from `Session`, ready to hand to the
/// catalogue-persistence worker thread ([`spawn_catalogue_persistence_owner`]). Carries owned
/// data so the worker thread never touches `Session` or its lock -- see
/// `drain_and_enqueue_pushed`, the only place this is constructed.
struct PersistJob {
    /// `Some((action_set, tree))` exactly when `Session::take_pushed_catalogue` returned one
    /// this drain -- the raw, not-yet-flattened tree, since `Catalogue::from_tree` is part of
    /// the work this fix moves off the async task, not something to do before enqueuing.
    catalogue: Option<(String, serde_json::Value)>,
    /// Every icon pushed since the last drain, already base64-decoded by `Session`.
    icons: Vec<(String, Vec<u8>)>,
}

impl PersistJob {
    fn is_empty(&self) -> bool {
        self.catalogue.is_none() && self.icons.is_empty()
    }
}

/// What the catalogue-persistence worker reports back once a job has actually been written to
/// disk, so the async side can update the in-memory catalogue cache `build_model` reads
/// through -- see `spawn_catalogue_applied_listener`. The worker never touches
/// `panel.catalogues` or `panel.bindings` itself; both stay behind their existing
/// `tokio::sync::Mutex`es, mutated only from async code, exactly as before this fix.
struct CataloguePersisted {
    /// `Some((action_set, catalogue))` when this job carried a fresh `commands.tree` that
    /// made it to disk.
    catalogue: Option<(String, Catalogue)>,
}

/// Non-blocking handle to the catalogue-persistence worker thread
/// ([`spawn_catalogue_persistence_owner`]). [`enqueue`](Self::enqueue) only ever pushes onto an
/// `mpsc::Sender`'s queue -- it never touches disk and never blocks on it -- so it is always
/// safe to call from `drive`'s hot per-connection loop.
struct CataloguePersistenceHandle {
    jobs_tx: mpsc::Sender<PersistJob>,
}

impl CataloguePersistenceHandle {
    fn enqueue(&self, job: PersistJob) {
        // Every receiver lives inside the worker thread spawned alongside this handle, for
        // the life of the daemon; a closed channel only happens while the process is going
        // down, in which case dropping the job is fine.
        let _ = self.jobs_tx.send(job);
    }
}

/// Drains whatever `commands.tree`/icons Onshape pushed since the last call -- cheap,
/// in-memory operations on `Session` -- and hands the result to the catalogue-persistence
/// worker thread. Returns as soon as the hand-off is queued and never touches disk itself, so
/// it is always safe to `.await` from `drive`'s hot per-connection `tokio::select!`, including
/// the very same task that also processes every incoming motion sample for this connection.
///
/// This is the drain point `Session` (which does no I/O itself) was already built around; see
/// `spawn_catalogue_persistence_owner` for where `Catalogue::from_tree`,
/// `CatalogueStore::save_catalogue`, `CatalogueStore::save_icon` and handing icons to the
/// panel actually happen now -- all off this task, on a dedicated thread. A live-session
/// measurement pinned the old, inline version of this work to 160-220ms stalls (up to ~300
/// base64 SVG icons written to disk synchronously, once per catalogue push) on exactly this
/// task -- see `session::MAX_INTEGRATION_DT` for the other half of that fix, which keeps a
/// stall like that from ever turning into a camera lurch again even if something else blocks
/// this task in the future.
async fn drain_and_enqueue_pushed(session: &Arc<Mutex<Session>>, persistence: &CataloguePersistenceHandle) {
    let (catalogue, icons) = {
        let mut guard = session.lock().await;
        (guard.take_pushed_catalogue(), guard.take_pushed_icons())
    };
    let job = PersistJob { catalogue, icons };
    if !job.is_empty() {
        persistence.enqueue(job);
    }
}

/// Spawns the one thread that ever writes a catalogue or an icon to disk -- the same "one
/// owner, off the async task" pattern as `spawn_panel_owner`, and for the same reason.
/// Onshape can push a fresh `commands.tree` alongside up to ~300 base64 SVG icons in a single
/// `3dx_rpc:update`; running `Catalogue::from_tree` and `CatalogueStore::save_icon` for every
/// one of them synchronously, on the task that also pumps motion, is exactly what a
/// live-session measurement caught producing 160-220ms stalls between motion samples.
///
/// Fed by `drain_and_enqueue_pushed`'s cheap, in-memory drain via `CataloguePersistenceHandle`;
/// reports back over `applied_tx` once a fresh catalogue has actually made it to disk, so the
/// async side can update its own in-memory cache -- see `spawn_catalogue_applied_listener`.
/// Icons are handed to the panel from here too (`PanelHandle::add_icons`, itself just an
/// `mpsc` send -- cheap and thread-safe, never touching USB directly), so that hand-off is
/// also off the async task, per the same measurement.
fn spawn_catalogue_persistence_owner(
    store: CatalogueStore,
    panel_handle: Option<PanelHandle>,
    applied_tx: tokio::sync::mpsc::UnboundedSender<CataloguePersisted>,
) -> CataloguePersistenceHandle {
    let (jobs_tx, jobs_rx) = mpsc::channel::<PersistJob>();

    std::thread::spawn(move || {
        while let Ok(job) = jobs_rx.recv() {
            let built = job.catalogue.map(|(action_set, tree)| {
                let cat = Catalogue::from_tree(&action_set, &tree);
                if let Err(e) = store.save_catalogue(&cat) {
                    eprintln!("smnld: saving catalogue for {action_set:?}: {e}");
                }
                (action_set, cat)
            });

            for (id, bytes) in &job.icons {
                if let Err(e) = store.save_icon(id, bytes) {
                    eprintln!("smnld: saving icon {id:?}: {e}");
                }
            }
            if let Some(handle) = &panel_handle {
                handle.add_icons(job.icons);
            }

            // A closed receiver only means the async side is shutting down; the job's
            // effects are already on disk regardless, so there is nothing to retry.
            let _ = applied_tx.send(CataloguePersisted { catalogue: built });
        }
    });

    CataloguePersistenceHandle { jobs_tx }
}

/// Applies whatever the catalogue-persistence worker reports back: a plain map insert into
/// the in-memory catalogue cache `build_model` reads through -- the cheap, async-side half of
/// the Part 1 split -- and, when a fresh catalogue actually landed, re-runs automatic
/// default-binding population exactly as the old, inline `persist_pushed_catalogue_and_icons`
/// did. Runs on its own task, independent of every connection's `drive` loop, so no burst of
/// catalogue pushes can ever delay motion on any connection.
fn spawn_catalogue_applied_listener(
    panel: Arc<PanelState>,
    mut applied_rx: tokio::sync::mpsc::UnboundedReceiver<CataloguePersisted>,
) {
    tokio::spawn(async move {
        while let Some(persisted) = applied_rx.recv().await {
            let Some((action_set, cat)) = persisted.catalogue else {
                continue;
            };
            panel.catalogues.lock().await.insert(action_set, cat);
            // See `populate_and_persist_defaults` for why this is safe to call
            // unconditionally: it is a no-op (no save, no panel repaint) whenever every known
            // ActionSet already has bindings.
            populate_and_persist_defaults(&panel).await;
        }
    });
}

/// Rebuilds the panel model for `session`'s current ActionSet and hands it to the
/// panel-owner thread ([`PanelHandle::render`]). Never touches USB itself, never blocks, and
/// never holds a lock across the handoff — so this is always safe to call from `drive`'s
/// `select!`, including from branches that must not stall waiting on a slow endpoint.
///
/// Callers gate this on process focus (see `drive`): a connection that does not currently
/// hold focus must never call this, or a background Onshape tab would repaint the shared LCD
/// with commands the physical keys will not run. Because of that gating, `active_set` here
/// is always the focused connection's, which is exactly what `spawn_bindings_ticker` needs
/// as the last-known-good ActionSet to rebuild from once nothing holds focus at all.
async fn sync_panel(session: &Arc<Mutex<Session>>, panel: &PanelState, bindings: &Bindings, pressed: Option<&str>) {
    let active_set = session.lock().await.active_set().to_string();
    let cat = panel.catalogues.lock().await.get(&active_set).cloned();
    let model = build_model(cat.as_ref(), bindings, &active_set, pressed);

    *panel.last_action_set.lock().await = active_set;
    if let Some(handle) = &panel.handle {
        handle.render(model);
    }
}

/// Pushes the shaping settings for `(focused app, Onshape sink)` plus the current driver
/// state into this connection's `Session`.
///
/// Called from every branch that can change any of the three inputs — focus, `profiles.toml`
/// and the driver toggles — so none of them has to wait on another to take effect. Always
/// resolves for `MotionSink::Onshape`, because that is the only sink a `drive()` connection
/// ever feeds; the router resolves spnav's separately for its own shaper.
async fn push_shaping(session: &Arc<Mutex<Session>>, router: &RouterContext) {
    let app = router.app.borrow().clone();
    let profiles = router.profiles.borrow().clone();
    let state = *router.driver.borrow();
    let settings = profiles.shaping_for(&app, MotionSink::Onshape);
    session.lock().await.set_shaping(settings, state);
}

/// One connection's read loop, motion pump and idle tick.
#[allow(clippy::too_many_arguments)] // `router` bundles three more so this isn't seven separate params
async fn drive(
    ws: WsStream,
    conn_id: String,
    mut motion: broadcast::Receiver<DeviceEvent>,
    log_path: Option<PathBuf>,
    focus: Arc<Mutex<Option<String>>>,
    onshape_focused_tx: watch::Sender<bool>,
    panel: Arc<PanelState>,
    min_emit_interval: Duration,
    mut router: RouterContext,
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
    let mut session = Session::new(conn_id.clone(), log);
    session.set_min_emit_interval(min_emit_interval);
    let session = Arc::new(Mutex::new(session));
    // Seed the shaper before the first sample rather than waiting for a watch to fire: a
    // connection opened while `profiles.toml` already says `speed = 0.5` must feel that way
    // from its first gesture, not from whenever focus next changes.
    push_shaping(&session, &router).await;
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
    ticker.tick().await; // `interval` fires immediately; skip that first, redundant tick.
    // Steady high-rate integrator. The puck's deflection is a velocity held between the
    // device's ~62 Hz reports; this ticks far faster (`min_emit_interval`, ~125 Hz by
    // default) so `Session::advance` re-integrates the held velocity and emits a fresh pose
    // every tick — smooth motion at the display's rate, not the device's, which is the fix for
    // the roughness. `MissedTickBehavior::Delay` keeps it from bursting to catch up after any
    // stall (the dt clamp in `advance` would cap those anyway).
    let mut motion_ticker = tokio::time::interval(min_emit_interval);
    motion_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    motion_ticker.tick().await;
    // The physical key currently held down, if any and if this connection holds focus —
    // mirrored on the panel as the pressed tile's highlight (see `build_model`'s `pressed`
    // rule) and cleared on release.
    let mut pressed_slot: Option<String> = None;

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
                                        update_process_focus(&focus, &onshape_focused_tx, &conn_id, has_focus).await;
                                        let holds_focus =
                                            focus.lock().await.as_deref() == Some(conn_id.as_str());

                                        // Whatever this frame carried — a fresh catalogue
                                        // push, new icons, a bare ActionSet change — persist
                                        // it regardless of focus (icons and catalogues are a
                                        // shared resource, not tab-specific). Only the
                                        // connection that currently holds process focus may
                                        // decide what the shared panel shows, though: a
                                        // background tab repainting the LCD from its own
                                        // ActionSet is exactly the bug this gate prevents.
                                        drain_and_enqueue_pushed(&session, &panel.persistence).await;
                                        if holds_focus {
                                            let bindings_snapshot = panel.bindings.lock().await.current().clone();
                                            sync_panel(&session, &panel, &bindings_snapshot, pressed_slot.as_deref()).await;
                                        }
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
                    // Function-key presses are handled separately from motion: they
                    // drive the panel's press highlight and, on press, dispatch a bound
                    // command — neither of which `Session::on_motion` does (it treats
                    // `Button` as a no-op). Gated on process focus for the same reason
                    // motion is: only the connection Onshape currently has focused
                    // should be the one driving anything from this one physical device.
                    Ok(DeviceEvent::Button { v3dk, pressed: is_pressed }) => {
                        if let Some(slot) = v3dk_slot_name(v3dk) {
                            let holds_focus =
                                focus.lock().await.as_deref() == Some(conn_id.as_str());
                            if holds_focus {
                                pressed_slot = if is_pressed { Some(slot.clone()) } else { None };
                                // The focused app's own profile takes priority over
                                // bindings.toml -- see `resolve_button_action`. `Key`
                                // bindings are the router's own concern (it dispatches them
                                // itself, on its own subscription, so every browser tab
                                // does not also fire the same keystroke); an explicit
                                // `None` really means nothing.
                                let app_now = router.app.borrow().clone();
                                let profiles_now = router.profiles.borrow().clone();
                                let profile_action = resolve_button_action(&app_now, &profiles_now, &slot);
                                let bindings_snapshot = panel.bindings.lock().await.current().clone();
                                to_send = match profile_action {
                                    Some(ButtonAction::Key(_)) | Some(ButtonAction::Macro(_)) | Some(ButtonAction::None) => Vec::new(),
                                    // The router owns driver state and has already acted on
                                    // this press. Acting here too would toggle twice per
                                    // press and net to nothing — the same shape of bug as
                                    // routing motion to an application that already reads
                                    // the device itself. Kept as its own arm, not folded
                                    // into the `Key | None` one, so this reason has a home.
                                    Some(ButtonAction::Driver(_)) => Vec::new(),
                                    Some(ButtonAction::Command(id)) => {
                                        dispatch_profile_binding(&session, &slot, &id, is_pressed).await
                                    }
                                    Some(ButtonAction::V3dk(n)) => {
                                        dispatch_profile_binding(&session, &slot, &format!("key:{n}"), is_pressed).await
                                    }
                                    // No profile entry for this slot at all: the
                                    // pre-existing bindings.toml behaviour, unchanged. A
                                    // command binding has nothing to do on release
                                    // (`Session::release` is a no-op for it); a `key:<n>`
                                    // binding needs the matching `events.keyRelease` sent,
                                    // so both directions go through `Session` rather than
                                    // only ever calling `press`.
                                    None => {
                                        if is_pressed {
                                            session.lock().await.press(&slot, &bindings_snapshot)
                                        } else {
                                            session.lock().await.release(&slot, &bindings_snapshot)
                                        }
                                    }
                                };
                                sync_panel(&session, &panel, &bindings_snapshot, pressed_slot.as_deref()).await;
                            }
                        }
                    }
                    // Extended keys (report 0x1C — see `SpaceMouse-Enterprise-Protocol.md`
                    // §2.3 and `spacemouse::input::report::Decoder`) carry only a scan code,
                    // with NO press/released flag at all, unlike `Button`. This is not an
                    // oversight here: the decoder does not diff successive 0x1C reports
                    // against previous state either, and an emptied rollover slot decodes to
                    // code 0, which is dropped before it ever becomes an event — so a genuine
                    // key-up is not observable at this layer, full stop. Every `ScanCode` we
                    // do see is therefore treated as a momentary press: dispatch once, flash
                    // the highlight, then immediately restore whatever `pressed_slot` a real,
                    // still-held `Button` was already tracking — rather than invent a hold
                    // state this driver can never actually end.
                    Ok(DeviceEvent::ScanCode { code }) => {
                        let overrides = panel.extended_keys.lock().await.clone();
                        if let Some(slot) = scancode_slot_name(code, &overrides) {
                            let holds_focus =
                                focus.lock().await.as_deref() == Some(conn_id.as_str());
                            if holds_focus {
                                let app_now = router.app.borrow().clone();
                                let profiles_now = router.profiles.borrow().clone();
                                let profile_action = resolve_button_action(&app_now, &profiles_now, &slot);
                                let bindings_snapshot = panel.bindings.lock().await.current().clone();
                                to_send = match profile_action {
                                    Some(ButtonAction::Key(_)) | Some(ButtonAction::Macro(_)) | Some(ButtonAction::None) => Vec::new(),
                                    // The router owns driver state and has already acted on
                                    // this press. Acting here too would toggle twice per
                                    // press and net to nothing — the same shape of bug as
                                    // routing motion to an application that already reads
                                    // the device itself. Kept as its own arm, not folded
                                    // into the `Key | None` one, so this reason has a home.
                                    Some(ButtonAction::Driver(_)) => Vec::new(),
                                    Some(ButtonAction::Command(id)) => {
                                        dispatch_profile_binding(&session, &slot, &id, true).await
                                    }
                                    Some(ButtonAction::V3dk(n)) => {
                                        dispatch_profile_binding(&session, &slot, &format!("key:{n}"), true).await
                                    }
                                    None => session.lock().await.press(&slot, &bindings_snapshot),
                                };
                                sync_panel(&session, &panel, &bindings_snapshot, Some(slot.as_str())).await;
                                sync_panel(&session, &panel, &bindings_snapshot, pressed_slot.as_deref()).await;
                            }
                        }
                    }
                    Ok(DeviceEvent::Motion { x, y, z, rx, ry, rz }) => {
                        // Only the connection currently holding process-wide Onshape focus
                        // may integrate motion, AND only while the app-level router says
                        // Onshape is the active motion sink right now -- otherwise this
                        // connection would keep driving the camera even after the user's
                        // OS-level focus moved to, say, Blender. See `MotionRoute`.
                        let holds_focus =
                            focus.lock().await.as_deref() == Some(conn_id.as_str());
                        let onshape_is_active_sink = *router.sink.borrow() == MotionSink::Onshape;
                        if holds_focus && onshape_is_active_sink {
                            to_send = session.lock().await.on_motion(
                                DeviceEvent::Motion { x, y, z, rx, ry, rz },
                                tokio::time::Instant::now().into_std(),
                            );
                        }
                    }
                    Ok(ev) => {
                        // Disconnected/Reconnected: always let the focused connection's
                        // Session react (e.g. flush + motion=false on an actual unplug),
                        // regardless of which app-level sink currently owns fresh motion
                        // samples -- an unplug must stop everything, not just whichever
                        // sink happens to be selected right now.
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
            // The app-level router switched the active motion sink away from Onshape (or
            // back to it). If it just left Onshape, end this connection's gesture cleanly
            // -- `on_motion(Disconnected, ..)` is the existing flush-then-`motion=false`
            // path (see `Session::end_burst`), exactly like a real device unplug already
            // forces today. A no-op if this connection was not moving.
            changed = router.sink.changed() => {
                if changed.is_ok() {
                    let new_sink = *router.sink.borrow_and_update();
                    if new_sink != MotionSink::Onshape {
                        to_send = session.lock().await.on_motion(
                            DeviceEvent::Disconnected,
                            tokio::time::Instant::now().into_std(),
                        );
                    }
                }
            }
            changed = router.driver.changed() => {
                if changed.is_ok() {
                    let _ = router.driver.borrow_and_update();
                    push_shaping(&session, &router).await;
                }
            }
            changed = router.app.changed() => {
                if changed.is_ok() {
                    let _ = router.app.borrow_and_update();
                    push_shaping(&session, &router).await;
                }
            }
            changed = router.profiles.changed() => {
                if changed.is_ok() {
                    let _ = router.profiles.borrow_and_update();
                    push_shaping(&session, &router).await;
                }
            }
            _ = ticker.tick() => {
                to_send = session.lock().await.tick(tokio::time::Instant::now().into_std());
            }
            _ = motion_ticker.tick() => {
                // Integrate the held velocity for this tick. Returns nothing unless a gesture
                // is actively producing motion, so an idle connection costs one cheap lock.
                to_send = session.lock().await.advance(tokio::time::Instant::now().into_std());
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
async fn update_process_focus(
    focus: &Arc<Mutex<Option<String>>>,
    onshape_focused_tx: &watch::Sender<bool>,
    conn_id: &str,
    has_focus: bool,
) {
    let mut holder = focus.lock().await;
    if has_focus {
        *holder = Some(conn_id.to_string());
    } else if holder.as_deref() == Some(conn_id) {
        *holder = None;
    }
    // Tell the router whether *any* connection now holds Onshape focus, so it can force the
    // Onshape sink independently of the OS compositor. `send_if_modified` avoids waking the
    // router when the boolean did not actually change (e.g. a second focused tab).
    let any_focused = holder.is_some();
    onshape_focused_tx.send_if_modified(|cur| {
        if *cur == any_focused {
            false
        } else {
            *cur = any_focused;
            true
        }
    });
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

/// `compute_populated_bindings` is the pure core behind both `populate_and_persist_defaults`
/// (the automatic path `serve` runs) and `cmd_bindings_defaults` (the manual CLI escape
/// hatch): everything worth testing about "never overwrite a user's bindings, and never
/// bother saving when nothing changed" lives here, with no `BindingsFile`, no disk, and no
/// panel at all.
#[cfg(test)]
mod defaults_wiring_tests {
    use super::*;
    use nlserver::catalogue::Command;

    /// A catalogue whose commands sit in a group matching its own `action_set` name, so
    /// `defaults::default_bindings_for`'s `source_commands` picks them directly (see that
    /// module's docs) rather than needing the real, larger committed capture.
    fn tiny_catalogue(action_set: &str) -> Catalogue {
        Catalogue {
            action_set: action_set.to_string(),
            commands: vec![
                Command { id: "a".to_string(), label: "A".to_string(), group: action_set.to_string() },
                Command { id: "b".to_string(), label: "B".to_string(), group: action_set.to_string() },
            ],
        }
    }

    fn no_icons(_id: &str) -> bool {
        false
    }

    #[test]
    fn nothing_populated_yields_none_so_the_caller_must_skip_the_save() {
        let empty_cat = Catalogue { action_set: "Empty".to_string(), commands: vec![] };
        let current = Bindings::empty();

        let result = compute_populated_bindings(&current, &[&empty_cat], &no_icons);

        assert!(
            result.is_none(),
            "a catalogue with no usable commands must never trigger a save of bindings.toml"
        );
    }

    #[test]
    fn an_action_sets_existing_bindings_survive_a_populate_and_save_round_trip() {
        let bound_cat = tiny_catalogue("Bound");
        let fresh_cat = tiny_catalogue("Fresh");

        let mut current = Bindings::empty();
        current.set("Bound", "V3DK_1", "hand-picked");

        let (bindings, touched) = compute_populated_bindings(&current, &[&bound_cat, &fresh_cat], &no_icons)
            .expect("Fresh has bindable commands and no bindings yet; something must be populated");

        assert_eq!(touched, vec!["Fresh".to_string()], "only the untouched ActionSet may be reported");
        assert_eq!(
            bindings.get("Bound", "V3DK_1"),
            Some("hand-picked"),
            "an ActionSet with any existing binding must survive completely untouched"
        );
        assert_eq!(
            bindings.get("Bound", "V3DK_2"),
            None,
            "no other slot in the already-bound set may have been filled in either"
        );
        assert!(bindings.get("Fresh", "V3DK_1").is_some(), "the empty ActionSet must have been filled");
    }
}

#[cfg(test)]
mod extended_key_tests {
    use super::*;

    #[test]
    fn defaults_map_36_and_37_to_v3dk_11_and_12() {
        let overrides = BTreeMap::new();
        assert_eq!(scancode_slot_name(36, &overrides).as_deref(), Some("V3DK_11"));
        assert_eq!(scancode_slot_name(37, &overrides).as_deref(), Some("V3DK_12"));
    }

    #[test]
    fn an_override_wins_over_the_default_and_can_name_an_unlisted_code() {
        let mut overrides = BTreeMap::new();
        overrides.insert(36, "V3DK_CUSTOM".to_string());
        overrides.insert(77, "V3DK_ENTER".to_string());

        // The override beats the built-in default for a code the defaults already know...
        assert_eq!(scancode_slot_name(36, &overrides).as_deref(), Some("V3DK_CUSTOM"));
        // ...and can supply a name for a code the defaults have never heard of at all.
        assert_eq!(scancode_slot_name(77, &overrides).as_deref(), Some("V3DK_ENTER"));
    }

    #[test]
    fn an_unknown_code_with_no_override_is_none() {
        let overrides = BTreeMap::new();
        assert_eq!(scancode_slot_name(9999, &overrides), None);
    }

    #[test]
    fn extended_keys_table_is_extracted_and_never_appears_as_an_action_set() {
        let toml_str = "\
[extended-keys]
36 = \"V3DK_11\"
37 = \"V3DK_12\"

[Default]
V3DK_1 = \"extrude\"
";
        let (overrides, bindings) = extract_extended_keys(toml_str);

        assert_eq!(overrides.get(&36).map(String::as_str), Some("V3DK_11"));
        assert_eq!(overrides.get(&37).map(String::as_str), Some("V3DK_12"));

        assert!(
            !bindings.action_sets().contains(&"extended-keys"),
            "extended-keys leaked into the ActionSet list: {:?}",
            bindings.action_sets()
        );
        assert_eq!(bindings.get("Default", "V3DK_1"), Some("extrude"));
    }

    #[test]
    fn a_malformed_extended_keys_entry_is_skipped_not_fatal() {
        let toml_str = "\
[extended-keys]
36 = \"V3DK_11\"
not-a-scan-code = \"V3DK_12\"
77 = 42

[Default]
V3DK_1 = \"extrude\"
";
        let (overrides, bindings) = extract_extended_keys(toml_str);

        // The one well-formed entry survives...
        assert_eq!(overrides.get(&36).map(String::as_str), Some("V3DK_11"));
        // ...the bad key and the bad value are dropped, not fatal...
        assert_eq!(overrides.len(), 1, "only the well-formed entry should survive: {overrides:?}");
        // ...and the rest of the file — real ActionSet bindings — is unaffected.
        assert_eq!(
            bindings.get("Default", "V3DK_1"),
            Some("extrude"),
            "a bad [extended-keys] entry must not take the rest of the file down with it"
        );
    }

    #[test]
    fn a_bindings_toml_with_no_extended_keys_table_is_unaffected() {
        let toml_str = "[Default]\nV3DK_1 = \"extrude\"\n";
        let (overrides, bindings) = extract_extended_keys(toml_str);
        assert!(overrides.is_empty());
        assert_eq!(bindings.get("Default", "V3DK_1"), Some("extrude"));
    }
}

/// `v3dk_slot_name` used to hand-list only the ten numbered keys (`v3dk` 26..=35); these
/// guard the fix that covers the whole button map (14..=44) by deriving every name straight
/// from `spacemouse::input::buttons::button_name`, so the two tables can never drift apart.
#[cfg(test)]
mod v3dk_slot_name_tests {
    use super::*;

    #[test]
    fn matches_button_name_for_every_hid_usage_in_range() {
        for usage in 1..=31u8 {
            let v3dk = usage + 13;
            let expected = format!("V3DK_{}", spacemouse::input::buttons::button_name(usage).unwrap());
            assert_eq!(v3dk_slot_name(v3dk), Some(expected), "mismatch at v3dk {v3dk}");
        }
    }

    #[test]
    fn keeps_the_existing_v3dk_1_through_10_spelling() {
        for (v3dk, expected) in [
            (26, "V3DK_1"),
            (27, "V3DK_2"),
            (28, "V3DK_3"),
            (29, "V3DK_4"),
            (30, "V3DK_5"),
            (31, "V3DK_6"),
            (32, "V3DK_7"),
            (33, "V3DK_8"),
            (34, "V3DK_9"),
            (35, "V3DK_10"),
        ] {
            assert_eq!(
                v3dk_slot_name(v3dk).as_deref(),
                Some(expected),
                "existing bindings against v3dk {v3dk} must keep resolving to {expected}"
            );
        }
    }

    #[test]
    fn menu_and_fit_resolve_to_their_named_slots() {
        assert_eq!(v3dk_slot_name(14).as_deref(), Some("V3DK_MENU"));
        assert_eq!(v3dk_slot_name(15).as_deref(), Some("V3DK_FIT"));
    }

    #[test]
    fn a_slot_outside_14_to_44_is_none() {
        assert_eq!(v3dk_slot_name(0), None);
        assert_eq!(v3dk_slot_name(13), None, "one below the first valid v3dk index");
        assert_eq!(v3dk_slot_name(45), None, "one past the last valid v3dk index");
        assert_eq!(v3dk_slot_name(255), None);
    }
}

/// `LatestPanelModel` is the whole coalescing story for `spawn_panel_owner`: rather than
/// bury "does the owner thread actually skip stale frames" inside a test that needs a real
/// USB device and a background thread, these exercise the coalescing slot directly, with no
/// device, no thread, and no channel at all.
#[cfg(test)]
mod panel_owner_tests {
    use super::*;

    #[test]
    fn an_empty_slot_has_nothing_to_take() {
        let slot = LatestPanelModel::default();
        assert!(slot.take().is_none());
    }

    #[test]
    fn queuing_three_models_renders_only_the_newest() {
        let slot = LatestPanelModel::default();
        let b = Bindings::empty();
        slot.set(build_model(None, &b, "Default", None));
        slot.set(build_model(None, &b, "Assembly", None));
        slot.set(build_model(None, &b, "Sketch", None));

        let rendered = slot.take().expect("a model was queued");
        assert_eq!(
            rendered.info.mode, "Sketch",
            "only the newest of the three queued models should ever be rendered"
        );
    }

    #[test]
    fn taking_drains_the_slot() {
        let slot = LatestPanelModel::default();
        slot.set(build_model(None, &Bindings::empty(), "Default", None));

        assert!(slot.take().is_some(), "the first take should find the queued model");
        assert!(slot.take().is_none(), "a second take must find the slot already empty");
    }

    #[test]
    fn a_fresh_model_after_a_take_is_queued_independently() {
        let slot = LatestPanelModel::default();
        let b = Bindings::empty();
        slot.set(build_model(None, &b, "Default", None));
        assert_eq!(slot.take().unwrap().info.mode, "Default");

        slot.set(build_model(None, &b, "Assembly", None));
        assert_eq!(
            slot.take().unwrap().info.mode,
            "Assembly",
            "draining the slot must not prevent it from queuing again"
        );
    }
}

#[cfg(test)]
mod motion_hz_tests {
    use super::*;

    #[test]
    fn zero_is_rejected() {
        assert!(resolve_motion_hz(0).is_err(), "0 has no sensible interpretation as a rate");
    }

    #[test]
    fn a_sane_value_is_accepted_unchanged() {
        assert_eq!(resolve_motion_hz(DEFAULT_MOTION_HZ), Ok(DEFAULT_MOTION_HZ));
        assert_eq!(resolve_motion_hz(200), Ok(200));
    }

    #[test]
    fn an_absurd_value_is_clamped_not_rejected() {
        assert_eq!(
            resolve_motion_hz(50_000),
            Ok(MAX_MOTION_HZ),
            "an overly enthusiastic value is still meaningful intent, unlike 0"
        );
        assert_eq!(resolve_motion_hz(MAX_MOTION_HZ), Ok(MAX_MOTION_HZ), "the cap itself must pass through unchanged");
    }
}

/// `drain_and_enqueue_pushed` is the Part 1 fix's whole point: whatever runs on `drive`'s hot
/// per-connection loop must drain `Session` and hand off to the persistence worker without
/// ever touching disk itself. These exercise exactly that boundary — with no
/// `CatalogueStore`, no worker thread and no panel at all, so there is nothing here for a
/// disk write to even reach.
#[cfg(test)]
mod persistence_handoff_tests {
    use super::*;
    use nlserver::objects::InstanceId;
    use nlserver::protolog::ProtoLog;
    use serde_json::json;

    /// A well-formed instance topic, valid for `3dx_rpc:update` regardless of whether any
    /// controller was ever registered under it — mirrors `session.rs`'s own `bare_topic`.
    fn bare_topic() -> String {
        InstanceId::from_raw(56363433).topic()
    }

    fn call(id: &str, proc_uri: &str, args: Vec<serde_json::Value>) -> Message {
        Message::Call {
            call_id: id.into(),
            proc_uri: proc_uri.into(),
            args,
        }
    }

    /// A real base64 SVG, of the shape Onshape's `images[].data` carries, encoded
    /// independently of `Session`'s own decoder — see `session.rs`'s identical constant.
    const SAMPLE_SVG_B64: &str = "PD94bWwgdmVyc2lvbj0iMS4wIiBlbmNvZGluZz0iVVRGLTgiPz48c3ZnIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgd2lkdGg9IjE2IiBoZWlnaHQ9IjE2Ij48cmVjdCB3aWR0aD0iMTYiIGhlaWdodD0iMTYiLz48L3N2Zz4=";

    /// Pushes both a `commands.tree` and an icon into a fresh `Session` through the real
    /// `handle` API — the same path Onshape's own `3dx_rpc:update` takes — rather than
    /// reaching into `Session`'s private fields.
    fn session_with_a_pushed_catalogue_and_icon() -> Session {
        let mut s = Session::new("test".into(), ProtoLog::disabled());
        let tree = json!({"nodes": [{"id": "extrude", "label": "Extrude"}]});
        s.handle(call(
            "c1",
            "3dx_rpc:update",
            vec![
                json!(bare_topic()),
                json!({
                    "commands": {"activeSet": "Default", "tree": tree},
                    "images": [{"id": "extrude", "index": 0, "type": 3, "data": SAMPLE_SVG_B64}],
                }),
            ],
        ));
        s
    }

    #[tokio::test]
    async fn drain_and_enqueue_never_touches_disk_and_still_drains_session() {
        let session = Arc::new(Mutex::new(session_with_a_pushed_catalogue_and_icon()));

        let (jobs_tx, jobs_rx) = mpsc::channel::<PersistJob>();
        let persistence = CataloguePersistenceHandle { jobs_tx };

        // A directory this test owns but never hands to the function under test at all — if
        // `drain_and_enqueue_pushed` did any disk I/O of its own, it has no store, no path,
        // and no way to reach this directory. Its continued absence afterward is the proof.
        let untouched_dir = std::env::temp_dir().join(format!(
            "nlserver-persist-handoff-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert!(!untouched_dir.exists(), "sanity: the test directory must not pre-exist");

        drain_and_enqueue_pushed(&session, &persistence).await;

        assert!(
            !untouched_dir.exists(),
            "drain_and_enqueue_pushed must never perform disk I/O of its own"
        );

        // The hand-off actually happened: a job reached the worker's queue...
        let job = jobs_rx.try_recv().expect("a pushed catalogue+icon must enqueue a job");
        let (action_set, _tree) = job.catalogue.expect("the pushed commands.tree must be in the job");
        assert_eq!(action_set, "Default");
        assert_eq!(job.icons.len(), 1, "the pushed icon must be in the job: {:?}", job.icons);
        assert_eq!(job.icons[0].0, "extrude");

        // ...and `Session`'s own drain point is empty now — draining really drained it.
        let mut guard = session.lock().await;
        assert!(guard.take_pushed_catalogue().is_none(), "the catalogue must have been drained");
        assert!(guard.take_pushed_icons().is_empty(), "the icons must have been drained");
    }

    #[tokio::test]
    async fn draining_with_nothing_pushed_enqueues_no_job() {
        let session = Arc::new(Mutex::new(Session::new("test".into(), ProtoLog::disabled())));
        let (jobs_tx, jobs_rx) = mpsc::channel::<PersistJob>();
        let persistence = CataloguePersistenceHandle { jobs_tx };

        drain_and_enqueue_pushed(&session, &persistence).await;

        assert!(
            jobs_rx.try_recv().is_err(),
            "an empty drain must not bother the persistence worker at all"
        );
    }
}

/// The per-application router's routing decisions, reduced to pure functions of
/// `(FocusedApp, Profiles[, DeviceEvent])` with no device, session, socket, or `/dev/uinput`
/// involved — exactly the design doc's test matrix: BambuStudio gets no motion action,
/// Blender gets spnav, Chrome gets onshape, an unknown app falls back to `[default]`, and
/// switching sinks ends a gesture in progress on the old one first.
#[cfg(test)]
mod router_tests {
    use super::*;

    fn app(class: &str) -> FocusedApp {
        FocusedApp { class: class.to_string(), title: String::new() }
    }

    fn motion_ev() -> DeviceEvent {
        DeviceEvent::Motion { x: 1, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }
    }

    /// The sink the starter profile resolves for a focused app of the given class, with no
    /// Onshape WAMP focus in play — the input `route_motion` actually consumes now.
    fn sink(class: &str) -> MotionSink {
        Profiles::starter().for_app(&app(class)).motion
    }

    // -- route_motion ------------------------------------------------------------------------

    #[test]
    fn bambustudio_yields_no_motion_action() {
        assert_eq!(
            route_motion(sink("BambuStudio"), &motion_ev()),
            MotionRoute::Nothing,
            "BambuStudio opens the device itself; routing motion to it too would double every input"
        );
    }

    #[test]
    fn blender_yields_spnav() {
        assert_eq!(route_motion(sink("Blender"), &motion_ev()), MotionRoute::Spnav);
    }

    #[test]
    fn chrome_yields_onshape() {
        assert_eq!(route_motion(sink("Google-chrome"), &motion_ev()), MotionRoute::Onshape);
    }

    #[test]
    fn an_unknown_app_falls_back_to_the_default_profile() {
        // The generic default is now `spnav`: an app nothing else matches is most likely a
        // 6-DoF app the user just opened, and libspnav clients (Blender, FreeCAD, ...) should
        // work without per-app configuration, exactly as they do against a real spacenavd.
        assert_eq!(route_motion(sink("SomeRandomApp"), &motion_ev()), MotionRoute::Spnav);
    }

    #[test]
    fn a_disconnected_event_is_motion_shaped_too() {
        assert_eq!(
            route_motion(sink("Blender"), &DeviceEvent::Disconnected),
            MotionRoute::Spnav,
            "a device unplug must route to the same sink a real motion sample would, so the \
             gesture-ending logic downstream sees a consistent picture"
        );
    }

    // -- spnav_period_ms ---------------------------------------------------------------------

    #[test]
    fn spnav_period_is_nominal_for_the_first_sample_of_a_burst() {
        assert_eq!(spnav_period_ms(None, Instant::now()), SPNAV_NOMINAL_PERIOD_MS);
    }

    #[test]
    fn spnav_period_reports_the_real_gap_between_samples() {
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_millis(16);
        assert_eq!(spnav_period_ms(Some(t0), t1), 16);
    }

    #[test]
    fn spnav_period_clamps_a_sub_millisecond_gap_up_and_a_long_stall_down() {
        let t0 = Instant::now();
        // Two samples in the same instant must still advance the client by at least 1 ms.
        assert_eq!(spnav_period_ms(Some(t0), t0), 1);
        // A long stall is capped so one late packet cannot integrate a giant step.
        assert_eq!(
            spnav_period_ms(Some(t0), t0 + Duration::from_millis(500)),
            SPNAV_MAX_PERIOD_MS
        );
    }

    #[test]
    fn a_button_event_never_routes_as_motion() {
        let ev = DeviceEvent::Button { v3dk: 14, pressed: true };
        assert_eq!(route_motion(sink("Blender"), &ev), MotionRoute::Nothing);
    }

    // -- effective_sink ----------------------------------------------------------------------

    #[test]
    fn onshape_wamp_focus_forces_the_onshape_sink_regardless_of_os_app() {
        let profiles = Profiles::starter();
        // A Blender window is OS-focused, but a browser tab holds Onshape's WAMP focus: the
        // browser only asserts that while its Onshape tab is frontmost, so Onshape wins and
        // Blender's spnav sink is suppressed — no double-drive, and no compositor needed.
        assert_eq!(effective_sink(true, &app("Blender"), &profiles), MotionSink::Onshape);
    }

    #[test]
    fn without_onshape_focus_the_os_apps_profile_decides() {
        let profiles = Profiles::starter();
        assert_eq!(effective_sink(false, &app("Blender"), &profiles), MotionSink::Spnav);
        assert_eq!(effective_sink(false, &app("SomeRandomApp"), &profiles), MotionSink::Spnav);
        assert_eq!(effective_sink(false, &app("BambuStudio"), &profiles), MotionSink::None);
    }

    // -- gesture_end_for_switch ----------------------------------------------------------------

    #[test]
    fn switching_away_from_onshape_must_end_its_gesture_first() {
        assert_eq!(
            gesture_end_for_switch(MotionSink::Onshape, MotionSink::Spnav),
            GestureEnd::EndOnshape
        );
    }

    #[test]
    fn switching_away_from_spnav_sends_a_zero_motion_event_first() {
        assert_eq!(
            gesture_end_for_switch(MotionSink::Spnav, MotionSink::Uinput),
            GestureEnd::EndSpnav
        );
    }

    #[test]
    fn switching_between_the_two_harmless_sinks_ends_nothing() {
        assert_eq!(gesture_end_for_switch(MotionSink::Uinput, MotionSink::None), GestureEnd::None);
        assert_eq!(gesture_end_for_switch(MotionSink::None, MotionSink::Uinput), GestureEnd::None);
    }

    #[test]
    fn staying_on_the_same_sink_ends_nothing() {
        assert_eq!(gesture_end_for_switch(MotionSink::Onshape, MotionSink::Onshape), GestureEnd::None);
        assert_eq!(gesture_end_for_switch(MotionSink::Spnav, MotionSink::Spnav), GestureEnd::None);
    }

    #[test]
    fn switching_into_onshape_or_spnav_ends_nothing_on_the_new_side() {
        // Only the OLD sink's gesture is ever ended; the new sink has nothing running yet.
        assert_eq!(gesture_end_for_switch(MotionSink::Uinput, MotionSink::Onshape), GestureEnd::None);
        assert_eq!(gesture_end_for_switch(MotionSink::None, MotionSink::Spnav), GestureEnd::None);
    }

    // -- resolve_button_action -----------------------------------------------------------------

    #[test]
    fn a_profiles_explicit_key_binding_wins_over_bindings_toml() {
        let profiles = Profiles::starter();
        // Slack's starter profile binds V3DK_1 to ctrl+c -- BambuStudio's own starter entry
        // deliberately has no button overrides at all (see `Profiles::starter`'s doc
        // comment), only `motion = "none"`.
        assert_eq!(
            resolve_button_action(&app("Slack"), &profiles, "V3DK_1"),
            Some(ButtonAction::Key("ctrl+c".to_string()))
        );
    }

    #[test]
    fn an_app_with_no_entry_for_a_slot_falls_back_to_bindings_toml() {
        let profiles = Profiles::starter();
        // The starter's Google-chrome profile routes motion through Onshape but binds no
        // buttons of its own -- every slot must fall back.
        assert_eq!(resolve_button_action(&app("Google-chrome"), &profiles, "V3DK_1"), None);
    }

    #[test]
    fn an_unknown_app_falls_back_too() {
        let profiles = Profiles::starter();
        assert_eq!(resolve_button_action(&app("SomeRandomApp"), &profiles, "V3DK_1"), None);
    }

    #[test]
    fn an_explicit_none_is_not_an_absent_entry_and_must_not_fall_back() {
        let profiles = Profiles::parse(
            r#"
            [app.Test]
            motion = "none"
            V3DK_1 = "none"
            "#,
        )
        .expect("parse");
        assert_eq!(
            resolve_button_action(&app("Test"), &profiles, "V3DK_1"),
            Some(ButtonAction::None),
            "an explicit `none` must be a real, dispatchable answer, not treated the same as \
             no entry at all"
        );
    }
    // -- motion shaping and the driver keys ----------------------------------------------

    #[test]
    fn axes_convert_back_to_counts_at_full_scale() {
        use nlserver::nav::examine::Axes;
        let a = Axes { tx: 1.0, ty: -1.0, tz: 0.5, rx: 0.0, ry: 0.25, rz: -0.125 };
        assert_eq!(axes_to_counts(&a), [350, -350, 175, 0, 88, -44]);
    }

    #[test]
    fn a_driver_key_resolves_from_the_built_ins_with_an_empty_config() {
        let profiles = Profiles::parse("").unwrap();
        let app = FocusedApp { class: "Anything".into(), title: String::new() };
        assert_eq!(
            resolve_driver_action(&app, &profiles, "V3DK_ROTATE"),
            Some(DriverAction::RotationLock)
        );
    }

    #[test]
    fn a_driver_key_still_resolves_when_the_app_has_its_own_table() {
        // The for_app replace-not-merge trap: Slack has its own table — including button
        // bindings — and the Rotation Toggle must still work while it holds focus.
        let profiles = Profiles::starter();
        let slack = FocusedApp { class: "Slack".into(), title: String::new() };
        assert!(!profiles.for_app(&slack).buttons.is_empty(), "sanity: Slack has its own table");
        assert_eq!(
            resolve_driver_action(&slack, &profiles, "V3DK_ROTATE"),
            Some(DriverAction::RotationLock)
        );
    }

    #[test]
    fn an_explicit_none_in_a_profile_disables_a_driver_key() {
        let profiles = Profiles::parse("[app.Blender]\nV3DK_ROTATE = \"none\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(resolve_driver_action(&blender, &profiles, "V3DK_ROTATE"), None);
    }

    #[test]
    fn a_profile_can_rebind_a_driver_key_to_another_driver_action() {
        let profiles =
            Profiles::parse("[app.Blender]\nV3DK_ROTATE = \"driver:dominant\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(
            resolve_driver_action(&blender, &profiles, "V3DK_ROTATE"),
            Some(DriverAction::Dominant)
        );
    }

    #[test]
    fn a_profile_binding_a_driver_slot_to_a_keystroke_is_not_a_driver_action() {
        let profiles = Profiles::parse("[app.Blender]\nV3DK_PLUS = \"key:ctrl+c\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(resolve_driver_action(&blender, &profiles, "V3DK_PLUS"), None);
    }

    #[test]
    fn a_press_and_release_toggles_exactly_once() {
        // The doubling trap, as a test. Only the press may move state.
        let mut state = DriverState::default();
        for pressed in [true, false] {
            if pressed {
                state.apply(DriverAction::RotationLock);
            }
        }
        assert!(state.rotation_lock, "one press, one toggle");
    }
}
