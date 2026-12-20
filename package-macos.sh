#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
app="Moonridge Arcade.app/Contents"
icons=target/Moonridge.iconset
mkdir -p "$app/MacOS" "$app/Resources" "$icons"
cp target/release/moonridge "$app/MacOS/moonridge"
cp assets/*OFL.txt "$app/Resources/"
cp CREDITS.md LICENSE THIRD-PARTY.txt "$app/Resources/"
target/release/moonridge --icon target/Moonridge.png
for size in 16 32 128 256 512
do
    sips -z "$size" "$size" target/Moonridge.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    twice=$((size*2))
    sips -z "$twice" "$twice" target/Moonridge.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns -o "$app/Resources/Moonridge.icns" "$icons"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>NSHumanReadableCopyright</key><string>© 2026 Matt Pyne. GNU GPL v3 or later.</string>
  <key>CFBundleExecutable</key><string>moonridge</string>
  <key>CFBundleName</key><string>Moonridge Arcade</string>
  <key>CFBundleIdentifier</key><string>local.moonridge.arcade</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>Moonridge</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "Moonridge Arcade.app"
codesign --verify --strict "Moonridge Arcade.app"
