#!/usr/bin/env bash
# Installs the newest Papfit release if it is newer than the current version. Run by a timer that
# deploy/install-auto-update.sh sets up.
set -euo pipefail
cd "$(dirname "$0")/.."

# A release is created only after its image is published, so its image always exists.
latest=$(curl --fail --silent --show-error --location --max-time 30 \
	https://api.github.com/repos/Pappol/papfit/releases/latest |
	sed -n 's/.*"tag_name": *"v\([0-9.]*\)".*/\1/p')
current=$(sed -n 's/^PAPFIT_VERSION=//p' .env)
if [[ -z $latest ]]; then
	echo "Cannot tell which release is the newest." >&2
	exit 1
fi

newest=$(printf '%s\n' "$current" "$latest" | sort --version-sort | tail -1)
if [[ $latest == "$current" || $newest == "$current" ]]; then
	exit 0
fi
# Without this, a broken release would be installed and undone again every few minutes.
if [[ -f .failed-version && $(<.failed-version) == "$latest" ]]; then
	exit 0
fi

echo "Updating from $current to $latest"
git pull --quiet --ff-only
status=0
deploy/update.sh "$latest" || status=$?
if [[ $status == 2 ]]; then
	echo "$latest" >.failed-version
	echo "Version $latest will not be tried again. Waiting for the next one." >&2
fi
exit "$status"
