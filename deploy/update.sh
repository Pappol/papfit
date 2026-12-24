#!/usr/bin/env bash
# Updates Papfit to a given version, and goes back to the current one if the new one fails.
#
# Usage: deploy/update.sh 0.2.0
#        deploy/update.sh --resume    finishes an update that a power cut interrupted, if there is one
#
# Exits with 2 if the new version was tried and failed, and with 1 if something else went wrong.
set -euo pipefail
cd "$(dirname "$0")/.."

# Where an update has got to, until it is over: the step, both versions and the backup.
progress=.update-progress

exec 9>.update.lock
if ! flock --nonblock 9; then
	echo "Another update is running." >&2
	exit 1
fi

# Replaces a file in one go, so that a power cut leaves either the old or the new one.
replace() {
	cat >"$1.new"
	sync "$1.new"
	mv "$1.new" "$1"
	sync .
}

save_step() {
	step=$1
	echo "$step $current $new $backup" | replace "$progress"
}

use_version() {
	sed "s/^PAPFIT_VERSION=.*/PAPFIT_VERSION=$1/" .env | replace .env
}

if [[ -s $progress ]]; then
	read -r step current new backup <"$progress"
	echo "Finishing the interrupted update from $current to $new."
elif [[ ${1:-} == --resume ]]; then
	exit 0
else
	new=${1:?Usage: deploy/update.sh VERSION}
	new=${new#v}
	current=$(sed -n 's/^PAPFIT_VERSION=//p' .env)
	if [[ $new == "$current" ]]; then
		echo "Papfit $current is already the chosen version."
		exit 0
	fi

	# Download first, so that a wrong version number or a network problem changes nothing.
	PAPFIT_VERSION=$new timeout 30m docker compose pull --quiet

	# The path is in the last line. The second way also works when the current version keeps crashing,
	# which is when an update is needed most.
	backup=$(docker compose exec -T papfit papfit backup | tail -1) ||
		backup=$(docker compose run --rm -T papfit backup | tail -1)
	if [[ $backup != /data/backups/*.db ]]; then
		echo "The backup did not work, so nothing was changed." >&2
		exit 1
	fi
	echo "Backed up to $backup"
	save_step install
fi

if [[ $step == install ]]; then
	use_version "$new"
	if docker compose up --detach --wait --wait-timeout 120; then
		rm -f "$progress" .failed-version
		echo "Papfit is now version $new."
		# Old images would slowly fill the card. Going back to one downloads it again.
		docker image prune --all --force \
			--filter label=org.opencontainers.image.source=https://github.com/Pappol/papfit >/dev/null || true
		exit 0
	fi
	echo "Version $new did not start. Going back to $current." >&2
	docker compose logs --tail 30 >&2 || true
	# Without this, automatic updates would install the broken version again and again.
	echo "$new" | replace .failed-version
	save_step restore
fi

if [[ $step == restore ]]; then
	docker compose down
	use_version "$current"
	docker compose run --rm -T papfit restore "$backup" ||
		echo "Could not restore $backup. Trying with the data as it is." >&2
	# From here on there can be new entries, so the backup must not be restored again.
	save_step start
fi

status=0
docker compose up --detach --wait --wait-timeout 120 || status=$?
# Also when it failed, so that this cannot stand in the way of a later release.
rm -f "$progress"
if [[ $status != 0 ]]; then
	echo "Version $current does not start either." >&2
	exit 1
fi
echo "Papfit is back on version $current, with the data from before the update." >&2
exit 2
