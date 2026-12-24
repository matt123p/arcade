#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts="$PWD/packaging"
app="$PWD/Tiny Arcade.app"
for key in CSC_LINK CSC_KEY_PASSWORD APPLE_ID APPLE_TEAM_ID APPLE_APP_SPECIFIC_PASSWORD; do
    [[ -n ${!key:-} ]] || { echo "Missing $key" >&2; exit 1; }
done
work=$(mktemp -d "$RUNNER_TEMP/notarize.XXXXXXXX")
cd "$work"
source "$scripts/mac-keychain.sh"
identity=$(awk -F'"' -v team="($APPLE_TEAM_ID)" '$2 ~ /^Developer ID Application:/ && index($2, team) {print $2; exit}' identities.txt)
[[ -n $identity ]] || { echo "Missing Developer ID Application identity"; exit 1; }
codesign --force --options runtime --timestamp --sign "$identity" "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" submit.zip
xcrun notarytool submit submit.zip --wait --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --password "$APPLE_APP_SPECIFIC_PASSWORD"
xcrun stapler staple "$app"
xcrun stapler validate "$app"
