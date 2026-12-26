#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
if [ "${TINYARCADE_PRODUCTION:-}" != 1 ] && [ -n "${TINYARCADE_VERSION:-}" ]; then
    # The bundle's short version accepts only the numeric part of SemVer.
    version=${TINYARCADE_VERSION%%[-+]*}
fi
app="Tiny Arcade.app/Contents"
icons=target/tinyarcade.iconset
mkdir -p "$app/MacOS" "$app/Resources" "$icons"
cp target/release/tinyarcade "$app/MacOS/tinyarcade"
cp assets/*OFL.txt "$app/Resources/"
cp CREDITS.md LICENSE COPYING THIRD-PARTY.txt "$app/Resources/"
mkdir -p "$app/Resources/store"
cp packaging/COPYRIGHT.txt "$app/Resources/store/"
target/release/tinyarcade --icon target/tinyarcade.png
for size in 16 32 128 256 512
do
    sips -z "$size" "$size" target/tinyarcade.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    twice=$((size*2))
    sips -z "$twice" "$twice" target/tinyarcade.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns -o "$app/Resources/tinyarcade.icns" "$icons"
cat > "$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>NSHumanReadableCopyright</key><string>© 2026 Matt Pyne. Code under GPL v3 or later. Branding reserved.</string>
  <key>CFBundleExecutable</key><string>tinyarcade</string>
  <key>CFBundleName</key><string>Tiny Arcade</string>
  <key>CFBundleIdentifier</key><string>${MAS_APP_ID:-local.tinyarcade}</string>
  <key>CFBundleDisplayName</key><string>Tiny Arcade</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.arcade-games</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>tinyarcade</string>
  <key>CFBundleVersion</key><string>${MAS_BUILD_VERSION:-1}</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Info.plist"
codesign --force --sign - "Tiny Arcade.app"
codesign --verify --strict "Tiny Arcade.app"
