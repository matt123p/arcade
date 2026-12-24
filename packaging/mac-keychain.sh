# Sourced from a temporary signing directory on the macOS runner.
keychain="$work/signing.keychain-db"
password=$(openssl rand -hex 32)
echo "::add-mask::$password"
trap 'security delete-keychain "$keychain" >/dev/null 2>&1 || true; rm -f "$work/certificates.p12" "$work/profile.plist"' EXIT
security create-keychain -p "$password" "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf '%s' "$CSC_LINK" | base64 -D > certificates.p12
security import certificates.p12 -k "$keychain" -P "$CSC_KEY_PASSWORD" -T /usr/bin/codesign -T /usr/bin/productbuild
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" "$HOME/Library/Keychains/login.keychain-db"
security find-identity -v "$keychain" > identities.txt
