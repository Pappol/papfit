#!/usr/bin/env bash
# Sets up a timer that installs new Papfit releases by itself. Run it as your normal user; it asks for
# your password to add the timer.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $EUID == 0 ]]; then
	echo "Run this as your normal user, without sudo." >&2
	exit 1
fi

sudo tee /etc/systemd/system/papfit-update.service >/dev/null <<UNIT
[Unit]
Description=Install the newest Papfit release
After=docker.service network-online.target
Wants=network-online.target

[Service]
Type=oneshot
User=$USER
ExecStart="$PWD/deploy/auto-update.sh"
UNIT

sudo tee /etc/systemd/system/papfit-update.timer >/dev/null <<'UNIT'
[Unit]
Description=Look for a new Papfit release every 3 minutes

[Timer]
OnBootSec=2min
OnUnitInactiveSec=3min

[Install]
WantedBy=timers.target
UNIT

sudo systemctl daemon-reload
sudo systemctl enable papfit-update.timer
# Restart it, so that running this script again also applies a changed timer.
sudo systemctl restart papfit-update.timer
echo "Papfit now updates itself. See what it did with: journalctl -u papfit-update"
