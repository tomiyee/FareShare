#!/usr/bin/env bash
# Point adb in WSL2 at the adb server that runs on Windows, so WSL tools
# (adb, Maestro, mobile-mcp) can see the Android emulator or USB device.
#
# On Windows (PowerShell), start the server so it listens on all interfaces:
#   adb kill-server; adb -a nodaemon server start
#
# Then in WSL:
#   source scripts/adb-wsl.sh   # exports ADB_SERVER_SOCKET for this shell
#   adb devices
# Strict mode only when executed: when sourced it would leak into the user's
# interactive shell (a failing command would then close the terminal).
(return 0 2>/dev/null) || set -euo pipefail

port="${ADB_PORT:-5037}"

# With networkingMode=mirrored, Windows is reachable on localhost.
# Otherwise (NAT mode) use the default gateway, which is the Windows host.
if [[ "$(wslinfo --networking-mode 2>/dev/null || true)" == "mirrored" ]]; then
  host="127.0.0.1"
else
  host="$(ip route show default | awk '{print $3; exit}')"
fi

export ADB_SERVER_SOCKET="tcp:${host}:${port}"
echo "ADB_SERVER_SOCKET=${ADB_SERVER_SOCKET}"

if ! timeout 10 adb devices; then
  echo "Cannot reach the adb server at ${host}:${port}." >&2
  echo "On Windows run: adb kill-server; adb -a nodaemon server start" >&2
  echo "and allow adb.exe through Windows Firewall." >&2
  return 1 2>/dev/null || exit 1
fi
