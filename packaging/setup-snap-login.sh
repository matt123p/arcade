#!/usr/bin/env bash
# Run interactively in WSL or Linux. Never print the export or put it on the clipboard.
set -euo pipefail
set +x
umask 077
repo=matt123p/tiny-arcade
if command -v gh.exe >/dev/null; then
    gh=gh.exe
else
    gh=gh
fi
"$gh" auth status --hostname github.com >/dev/null
unset SNAPCRAFT_STORE_CREDENTIALS
work=$(mktemp -d)
trap 'rm -f "$work/login"; rmdir "$work"' EXIT
snapcraft export-login --snaps=tiny-arcade --channels=stable \
    --acls=package_access,package_push,package_update,package_release \
    --expires="$(date -u -d '+1 year' +%F)" "$work/login"
test -s "$work/login"
SNAPCRAFT_STORE_CREDENTIALS="$(cat "$work/login")" snapcraft whoami >/dev/null
"$gh" secret set SNAPCRAFT_STORE_CREDENTIALS --repo "$repo" < "$work/login"
echo "Updated SNAPCRAFT_STORE_CREDENTIALS for $repo. No package has been uploaded."
