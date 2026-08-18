#!/usr/bin/env bash
# Installs the SpaceMouse Enterprise driver as a per-user application.
# No sudo, nothing outside $HOME:
#
#   ~/.local/bin/smnld                                   the daemon
#   ~/.local/bin/smconf                                  the configurator
#   ~/.local/share/applications/smconf.desktop           launcher entry
#   ~/.local/share/icons/hicolor/scalable/apps/smconf.svg
#   ~/.config/systemd/user/smnld.service                 starts smnld at login
#
# Usage:
#   scripts/install.sh              build --release, install, enable and start
#   scripts/install.sh --no-service install binaries only, no autostart
#   scripts/install.sh --uninstall  remove everything above
#   scripts/install.sh --help
set -euo pipefail

MODE=install
SERVICE=yes
case "${1-}" in
  --uninstall) MODE=uninstall ;;
  --no-service) SERVICE=no ;;
  --help|-h) sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  "") ;;
  *) echo "install.sh: unknown argument: $1" >&2; exit 1 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"
UNITS="$HOME/.config/systemd/user"

if [ "$MODE" = uninstall ]; then
  if command -v systemctl >/dev/null 2>&1; then
    systemctl --user disable --now smnld.service 2>/dev/null || true
  fi
  for f in "$BIN/smnld" "$BIN/smconf" "$APPS/smconf.desktop" "$ICONS/smconf.svg" "$UNITS/smnld.service"; do
    if [ -e "$f" ]; then rm -f "$f"; echo "removed $f"; else echo "already absent: $f"; fi
  done
  command -v systemctl >/dev/null 2>&1 && systemctl --user daemon-reload || true
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true
  echo
  echo "Uninstalled. The local CA is separate — remove it with:"
  echo "  smnld setup --uninstall --stores nss,system   (before you delete the binary)"
  exit 0
fi

echo "Building release binaries..."
cargo build --release -p nlserver -p smconf --manifest-path "$ROOT/Cargo.toml"

mkdir -p "$BIN" "$APPS" "$ICONS" "$UNITS"
install -m 0755 "$ROOT/target/release/smnld"  "$BIN/smnld";  echo "installed $BIN/smnld"
install -m 0755 "$ROOT/target/release/smconf" "$BIN/smconf"; echo "installed $BIN/smconf"
install -m 0644 "$ROOT/crates/smconf/smconf.desktop" "$APPS/smconf.desktop"
install -m 0644 "$ROOT/crates/smconf/smconf.svg" "$ICONS/smconf.svg"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true
echo "installed the configurator's launcher entry and icon"

if [ "$SERVICE" = yes ] && command -v systemctl >/dev/null 2>&1; then
  install -m 0644 "$ROOT/crates/nlserver/smnld.service" "$UNITS/smnld.service"
  systemctl --user daemon-reload
  systemctl --user enable --now smnld.service
  echo "installed and started $UNITS/smnld.service"
  sleep 2
  systemctl --user --no-pager --lines=0 status smnld.service | sed -n '1,3p' || true
else
  echo "skipped the systemd service (use: smnld serve)"
fi

case ":$PATH:" in *":$BIN:"*) ;; *) echo; echo "Note: $BIN is not on PATH in this shell." ;; esac
echo
echo "Done. Next:"
echo "  smnld status        # ports, trust state, device"
echo "  smnld apps          # focused app and its profile"
echo "  systemctl --user status smnld    # the daemon"
