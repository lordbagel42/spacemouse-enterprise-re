# smconf — the native button configurator

A native `eframe`/`egui` GUI for binding Onshape commands to the twelve function keys on a
SpaceMouse Enterprise, with a live preview of the device's physical 640×150 LCD. The
preview calls the exact same [`lcd::render`](../lcd/README.md) the daemon (`smnld`) uses to
drive the real panel, so what you see in the window is what the hardware shows — not a
close approximation that could drift as either tool changes.

`smconf` never touches USB and never requires `smnld` to be running. It edits
`bindings.toml` directly; a running daemon picks up the change within about a second via
its own mtime poll.

## What it does

- **ActionSet selector** — Onshape's `Default`/`Assembly`/... modes, each with its own
  bindings and command catalogue.
- **A 6×2 slot grid** for the twelve function keys, showing each slot's current binding
  (or `unbound`). Keys 11 and 12 are marked with a small `*` and a hover tooltip: they
  reach the daemon only via report `0x1C` scan codes, whose mapping to these two slots is
  an unverified default (see [the nlserver README](../nlserver/README.md)). They are fully
  bindable — the hint just explains why one might not fire on your unit.
- **A searchable, icon-illustrated command browser**, filterable by Onshape context group
  (e.g. narrowing an `Assembly` ActionSet's browser to just the `Assembly` group — the fix
  for a real footgun: an ActionSet's catalogue also contains `Sketch`/`Part Studio`
  commands that silently do nothing while that ActionSet is active).
- **Fill defaults** — populates every empty slot of the selected ActionSet from Onshape's
  own commands (`nlserver::defaults::populate_missing`), preferring commands with icon
  artwork. Never touches an ActionSet that already has even one binding — that's the
  hand-tuned case, and it's left alone on purpose.
- **A theme picker** (dark/light, the two themes `lcd::Theme` ships) that changes the live
  preview immediately and persists the choice — see below.
- **Empty states that explain themselves**: no catalogue yet, a catalogue with no
  commands, and no search/filter matches are each their own message rather than a blank
  list, so a first run tells you to start `smnld` and open an Onshape document instead of
  looking broken.
- **A live preview** of the 640×150 panel at 2×, pixel-identical to the hardware by
  construction (see [Why a separate crate](../lcd/README.md#why-a-separate-crate) in the
  `lcd` README).

## Where its files live

| What | Path |
|---|---|
| Bindings | `$XDG_CONFIG_HOME/smnld/bindings.toml` (`~/.config/smnld/bindings.toml`) |
| Theme choice | `$XDG_CONFIG_HOME/smnld/theme.toml` (`~/.config/smnld/theme.toml`) |
| Catalogue + icons | `$XDG_DATA_HOME/smnld/catalogue` (`~/.local/share/smnld/catalogue`) |

`smconf` and `smnld` share the bindings and catalogue locations — that's the whole point,
one file the daemon hot-reloads. The theme choice is a separate file next to
`bindings.toml` rather than a table inside it, since every top-level table in
`bindings.toml` is otherwise taken as an ActionSet name; keeping it out avoids a "theme"
ActionSet ever leaking into the selector or needing special-case stripping the way
`smnld`'s own `[extended-keys]` table does.

## Building and running

```sh
cargo build -p smconf --release
cargo run -p smconf --release
```

Pin: `eframe = "0.32"` in `crates/smconf/Cargo.toml`. Do not bump it without checking the
rustc version this is built on — `eframe` 0.36 requires rustc 1.95, and 0.32 is the newest
release that builds and links against 1.89.

## Installing as a desktop application

No `just`, no package manager, no sudo — one script, three files, all under your home
directory:

```sh
scripts/install-smconf.sh              # build --release and install
scripts/install-smconf.sh --uninstall  # remove exactly what was installed
```

It installs:

- the binary to `~/.local/bin/smconf`
- [`smconf.desktop`](smconf.desktop) to `~/.local/share/applications/smconf.desktop`
- [`smconf.svg`](smconf.svg) to `~/.local/share/icons/hicolor/scalable/apps/smconf.svg`

then runs `update-desktop-database` on the applications directory if it's installed.
Running it again (install or uninstall) is safe — it's idempotent — and it prints every
file it touches. "SpaceMouse Configurator" then shows up in any freedesktop-compliant
application launcher (GNOME, KDE, Xfce, ...).

## Testing

```sh
cargo test -p smconf
cargo clippy -p smconf --all-targets -- -D warnings
```

Every rule above the widget layer — slot selection, binding/clearing, ActionSet
switching, the group filter's safe default, theme persistence, empty-state
classification, and filling defaults — lives in `src/state.rs` as plain data and pure
functions, and is exercised there with no egui context, no GPU and no window. `src/app.rs`
is the thin `eframe::App` half: it draws widgets and turns clicks into calls on that state.
