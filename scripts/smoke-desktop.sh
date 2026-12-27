#!/usr/bin/env bash
# Runs only on a disposable macOS or Linux CI runner. No consent or pairing is simulated.
set -euo pipefail
app="$1"
test -x "$app"
export HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$HOME/.config"
export XDG_DATA_HOME="$HOME/.local/share"
export XDG_CACHE_HOME="$HOME/.cache"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME"
log="$HOME/launch.log"
"$app" >"$log" 2>&1 &
pid=$!
cleanup() {
  if kill -0 "$pid" 2>/dev/null; then
    kill "$pid" || true
    wait "$pid" || true
  fi
}
trap cleanup EXIT
for n in {1..12}; do
  if ! kill -0 "$pid" 2>/dev/null; then
    tail -n 50 "$log"
    echo "Application exited during cold start" >&2
    exit 1
  fi
  sleep 1
done
test -s "$XDG_CONFIG_HOME/LanNook/lannook.db"
if grep -Eq 'panicked at|error while running tauri application' "$log"; then
  tail -n 50 "$log"
  exit 1
fi
echo "Cold start passed: the process stayed alive and created a fresh local database."
