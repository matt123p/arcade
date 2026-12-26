#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
if [[ ${1:-} != --snap && -n ${TINYARCADE_VERSION:-} ]]; then
    version=$TINYARCADE_VERSION
fi
arch=$(dpkg --print-architecture)
root=$(mktemp -d "$PWD/target/linux.XXXXXXXX")
out="$PWD/target/packages"
mkdir -p "$out"
payload="$root/payload"
install -Dm755 target/release/tinyarcade "$payload/usr/bin/tinyarcade"
docs="$payload/usr/share/doc/tinyarcade"
mkdir -p "$docs"
install -m644 LICENSE COPYING CREDITS.md THIRD-PARTY.txt assets/*OFL.txt "$docs/"
icon="$payload/usr/share/icons/hicolor/1024x1024/apps/tinyarcade.png"
mkdir -p "$(dirname "$icon")"
"$payload/usr/bin/tinyarcade" --icon "$icon"
desktop="$payload/usr/share/applications/tinyarcade.desktop"
install -Dm644 packaging/tinyarcade.desktop "$desktop"
desktop-file-validate "$desktop"
if [[ "${1:-}" == --snap ]]; then
    [[ $arch == amd64 || $arch == arm64 ]] || { echo "Unsupported Snap architecture: $arch" >&2; exit 1; }
    version="v${version}"
    # Only stage listing images. The local export can also contain a trailer.
    media="$root/store/snap"
    mkdir -p "$media"
    install -m644 packaging/COPYRIGHT.txt store/snap/{icon,banner}.png \
        store/snap/{01-Ten-games,02-Volt-Vixen,03-Puddle-Dash,04-Reef-Sweep,05-Solitaire}.png "$media/"
    mkdir -p "$root/snap/gui"
    cp "$icon" "$root/snap/gui/tiny-arcade.png"
    sed -e 's|^Exec=.*|Exec=tiny-arcade|' -e 's|^Icon=.*|Icon=${SNAP}/meta/gui/tiny-arcade.png|' "$desktop" > "$root/snap/gui/tiny-arcade.desktop"
    sed "s/@VERSION@/$version/" packaging/snapcraft.yaml > "$root/snap/snapcraft.yaml"
    cd "$root"
    snap_file="tiny-arcade_${version}_${arch}.snap"
    sudo /snap/bin/snapcraft pack --destructive-mode --output "$snap_file"
    mv "$snap_file" "$out/"
    mkdir -p "$out/snap-media"
    cp "$media"/* "$out/snap-media/"
    exit 0
fi

install -Dm644 packaging/COPYRIGHT.txt "$docs/store/COPYRIGHT.txt"
mkdir "$root/deb"
cp -a "$payload/usr" "$root/deb/"
# Some desktop themes omit the 1024px hicolor directory.
mkdir -p "$root/deb/usr/share/pixmaps"
ln -s ../icons/hicolor/1024x1024/apps/tinyarcade.png "$root/deb/usr/share/pixmaps/tinyarcade.png"
mkdir "$root/deb/DEBIAN"
cat > "$root/deb/DEBIAN/control" <<EOF
Package: tinyarcade
Version: $version
Architecture: $arch
Maintainer: Tiny Arcade <matt123p@users.noreply.github.com>
Section: games
Priority: optional
Homepage: https://github.com/matt123p/tiny-arcade
Depends: libc6 (>= 2.39), libgcc-s1, libasound2t64, libudev1, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libvulkan1, libegl1
Recommends: libopenxr-loader1
Description: Tiny Arcade collection of ten games
 Play arcade games, Reef Sweep and Solitaire offline with optional seated VR.
EOF
deb="$out/tinyarcade_${version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$root/deb" "$deb"
dpkg-deb --contents "$deb"
