#!/bin/sh
set -eu
cd "$(dirname "$0")"
target=wasm32-unknown-unknown
out=target/web
# The CLI and the Rust crate must agree on the bindgen schema version.
version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/"/, "", $3); print $3; exit}' Cargo.lock)
bindgen=wasm-bindgen
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
    bindgen=target/web-tools/bin/wasm-bindgen
    if [ "$("$bindgen" --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
        cargo install --locked --root target/web-tools --version "=$version" wasm-bindgen-cli
    fi
fi
cargo build --locked --release --target "$target" --target-dir target
mkdir -p "$out/store"
cp packaging/COPYRIGHT.txt "$out/store/"
"$bindgen" --target web --no-typescript --out-dir "$out" "target/$target/release/tinyarcade.wasm"
cp web/index.html web/privacy.html web/controls.js web/controls.css assets/DMSans.ttf assets/TinyArcade.ico CREDITS.md LICENSE COPYING THIRD-PARTY.txt assets/*OFL.txt "$out/"
echo "Serve with python3 -m http.server 8080 --bind 127.0.0.1 --directory target/web"
