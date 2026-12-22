#!/usr/bin/env bash
# Updates Papfit to a given version, and goes back to the current one if the new one fails.
#
# Usage: deploy/update.sh 0.2.0
set -euo pipefail
cd "$(dirname "$0")/.."

new=${1:?Usage: deploy/update.sh VERSION}
new=${new#v}
current=$(sed -n 's/^PAPFIT_VERSION=//p' .env)
if [[ $new == "$current" ]]; then
	echo "Papfit $current is already the chosen version."
	exit 0
fi

use_version() {
	sed -i "s/^PAPFIT_VERSION=.*/PAPFIT_VERSION=$1/" .env
}

# Download first, so that a wrong version number or a network problem changes nothing.
PAPFIT_VERSION=$new docker compose pull --quiet

backup=$(docker compose exec -T papfit papfit backup)
echo "Backed up to $backup"

use_version "$new"
if docker compose up --detach --wait --wait-timeout 120; then
	echo "Papfit is now version $new."
	exit 0
fi

echo "Version $new did not start. Going back to $current." >&2
docker compose logs --tail 30 >&2
docker compose down
use_version "$current"
docker compose run --rm papfit restore "$backup"
docker compose up --detach --wait --wait-timeout 120
echo "Papfit is back on version $current, with the data from before the update." >&2
exit 1
