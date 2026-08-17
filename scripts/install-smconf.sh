#!/usr/bin/env bash
# Installs (or uninstalls) smconf, the SpaceMouse Enterprise button configurator, as a
# per-user desktop application. No `just`, no package manager, no sudo — three files
# copied into the standard XDG per-user locations, which every freedesktop-compliant
# application launcher (GNOME, KDE, Xfce, ...) already scans:
#
#   ~/.local/bin/smconf
#   ~/.local/share/applications/smconf.desktop
#   ~/.local/share/icons/hicolor/scalable/apps/smconf.svg
#
# Usage:
#   scripts/install-smconf.sh              build --release and install
#   scripts/install-smconf.sh --uninstall  remove exactly what was installed
#   scripts/install-smconf.sh --help       this text
#
# Idempotent: running install (or uninstall) twice in a row does the same thing and
# leaves the same end state, with no error on the second run.

set -euo pipefail

usage() {
    cat <<'EOF'
Usage: install-smconf.sh [--uninstall|--help]

Builds smconf --release and installs it as a per-user desktop application:
  ~/.local/bin/smconf
  ~/.local/share/applications/smconf.desktop
  ~/.local/share/icons/hicolor/scalable/apps/smconf.svg

Never uses sudo and never touches anything outside your home directory.

  --uninstall   remove exactly the three files above, then exit
  --help        show this text
EOF
}

MODE="install"
case "${1-}" in
    --uninstall)
        MODE="uninstall"
        ;;
    --help|-h)
        usage
        exit 0
        ;;
    "")
        ;;
    *)
        echo "install-smconf.sh: unknown argument: $1" >&2
        usage >&2
        exit 1
        ;;
esac

# Resolve the repo root from this script's own location, so it works no matter what
# directory it's invoked from.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

BIN_SRC="$REPO_ROOT/target/release/smconf"
DESKTOP_SRC="$REPO_ROOT/crates/smconf/smconf.desktop"
ICON_SRC="$REPO_ROOT/crates/smconf/smconf.svg"

BIN_DST_DIR="$HOME/.local/bin"
DESKTOP_DST_DIR="$HOME/.local/share/applications"
ICON_DST_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

BIN_DST="$BIN_DST_DIR/smconf"
DESKTOP_DST="$DESKTOP_DST_DIR/smconf.desktop"
ICON_DST="$ICON_DST_DIR/smconf.svg"

refresh_desktop_database() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$DESKTOP_DST_DIR" >/dev/null 2>&1 || true
        echo "Refreshed the desktop database: $DESKTOP_DST_DIR"
    else
        echo "update-desktop-database not found; skipped (harmless — most launchers rescan anyway)"
    fi
}

if [ "$MODE" = "uninstall" ]; then
    removed_any=0
    for f in "$BIN_DST" "$DESKTOP_DST" "$ICON_DST"; do
        if [ -e "$f" ]; then
            rm -f "$f"
            echo "Removed $f"
            removed_any=1
        else
            echo "Already absent: $f"
        fi
    done

    if [ "$removed_any" -eq 1 ]; then
        refresh_desktop_database
    fi

    echo "smconf uninstalled."
    exit 0
fi

echo "Building smconf --release ..."
cargo build --release -p smconf --manifest-path "$REPO_ROOT/Cargo.toml"

if [ ! -x "$BIN_SRC" ]; then
    echo "install-smconf.sh: build did not produce $BIN_SRC" >&2
    exit 1
fi

mkdir -p "$BIN_DST_DIR" "$DESKTOP_DST_DIR" "$ICON_DST_DIR"

install -m 0755 "$BIN_SRC" "$BIN_DST"
echo "Installed binary: $BIN_DST"

install -m 0644 "$DESKTOP_SRC" "$DESKTOP_DST"
echo "Installed desktop entry: $DESKTOP_DST"

install -m 0644 "$ICON_SRC" "$ICON_DST"
echo "Installed icon: $ICON_DST"

refresh_desktop_database

case ":$PATH:" in
    *":$BIN_DST_DIR:"*)
        ;;
    *)
        echo
        echo "Note: $BIN_DST_DIR is not on your PATH in this shell."
        echo "The desktop entry launches 'smconf' by name, which needs it on PATH for"
        echo "whatever launches your session (usually already true on Arch via"
        echo "/etc/profile — restart your session if the launcher can't find it)."
        ;;
esac

echo
echo "smconf installed. Find \"SpaceMouse Configurator\" in your application launcher,"
echo "or run: $BIN_DST"
