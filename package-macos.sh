#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
app="Tiny Arcade.app/Contents"
icons=target/tinyarcade.iconset
mkdir -p "$app/MacOS" "$app/Resources" "$icons"
cp target/release/tinyarcade "$app/MacOS/tinyarcade"
cp assets/*OFL.txt "$app/Resources/"
cp CREDITS.md LICENSE THIRD-PARTY.txt "$app/Resources/"
target/release/tinyarcade --icon target/tinyarcade.png
for size in 16 32 128 256 512
do
    sips -z "$size" "$size" target/tinyarcade.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    twice=$((size*2))
    sips -z "$twice" "$twice" target/tinyarcade.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns -o "$app/Resources/tinyarcade.icns" "$icons"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>NSHumanReadableCopyright</key><string>© 2026 Matt Pyne. GNU GPL v3 or later.</string>
  <key>CFBundleExecutable</key><string>tinyarcade</string>
  <key>CFBundleName</key><string>Tiny Arcade</string>
  <key>CFBundleIdentifier</key><string>local.tinyarcade</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>tinyarcade</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "Tiny Arcade.app"
codesign --verify --strict "Tiny Arcade.app"
