#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts="$PWD/packaging"
app="Tiny Arcade.app"
out="$PWD/target/packages"
mkdir -p "$out"
work=$(mktemp -d "${RUNNER_TEMP:-$TMPDIR}/tinyarcade.XXXXXXXX")
ditto "$app" "$work/$app"
cd "$work"
identity=-
flavor=preview
installer=("$out/tinyarcade-mac-preview.pkg")
if [[ ${1:-} == --store ]]; then
    for key in MAS_TEAM_ID MAS_APP_ID MAS_PROVISIONING_PROFILE CSC_LINK CSC_KEY_PASSWORD; do
        [[ -n ${!key:-} ]] || { echo "Missing $key" >&2; exit 1; }
    done
    [[ $MAS_TEAM_ID =~ ^[A-Z0-9]{10}$ && $MAS_APP_ID =~ ^[a-zA-Z0-9.-]+$ ]]
    profile="$app/Contents/embedded.provisionprofile"
    printf '%s' "$MAS_PROVISIONING_PROFILE" | base64 -D > "$profile"
    security cms -D -i "$profile" > profile.plist
    app_id="$MAS_TEAM_ID.$MAS_APP_ID"
    [[ $(/usr/libexec/PlistBuddy -c 'Print :Entitlements:com.apple.application-identifier' profile.plist) == "$app_id" ]]
    [[ $(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist") == "$MAS_APP_ID" ]]
    python3 -c 'import datetime,plistlib; p=plistlib.load(open("profile.plist","rb")); assert p["ExpirationDate"] > datetime.datetime.utcnow() and "ProvisionedDevices" not in p, "Requires a valid App Store distribution profile"'

    source "$scripts/mac-keychain.sh"
    identity=$(awk -F'"' -v team="($MAS_TEAM_ID)" '$2 ~ /^(Apple Distribution|3rd Party Mac Developer Application):/ && index($2, team) {print $2; exit}' identities.txt)
    signer=$(awk -F'"' -v team="($MAS_TEAM_ID)" '$2 ~ /^(3rd Party Mac Developer Installer|Mac Installer Distribution):/ && index($2, team) {print $2; exit}' identities.txt)
    [[ -n $identity && -n $signer ]] || { echo "Missing Mac App Store application or installer identity"; exit 1; }
    installer=(--sign "$signer" "$out/tinyarcade-mac-store.pkg")
    flavor=store
fi
plutil -create xml1 entitlements.plist
# PlistBuddy treats the periods in entitlement names literally.
/usr/libexec/PlistBuddy -c 'Add :com.apple.security.app-sandbox bool true' entitlements.plist
if [[ $flavor == store ]]; then
    /usr/libexec/PlistBuddy -c "Add :com.apple.application-identifier string $app_id" \
        -c "Add :com.apple.developer.team-identifier string $MAS_TEAM_ID" entitlements.plist
fi
codesign --force --sign "$identity" --entitlements entitlements.plist "$app"
codesign --verify --strict --verbose=2 "$app"
productbuild --component "$app" /Applications "${installer[@]}"
if [[ $flavor == store ]]; then pkgutil --check-signature "$out/tinyarcade-mac-store.pkg"; fi
