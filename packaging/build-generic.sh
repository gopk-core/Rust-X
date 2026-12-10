#!/bin/sh
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(grep '^version' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)
OUT="$ROOT/packaging/generic/rustx-${VERSION}-linux-x86_64"
rm -rf "$OUT"; mkdir -p "$OUT/bin" "$OUT/share/applications" "$OUT/share/icons/hicolor/256x256/apps"
cp "$ROOT/target/release/rustx" "$OUT/bin/rustx"
cp "$ROOT/packaging/rustx.desktop" "$OUT/share/applications/"
cp "$ROOT/packaging/icon/icon256.png" "$OUT/share/icons/hicolor/256x256/apps/rustx.png"
cp "$ROOT/README.md" "$ROOT/EXTENSIONS.md" "$OUT/"
cp "$ROOT/packaging/install.sh" "$OUT/" 2>/dev/null || true
tar -C "$ROOT/packaging/generic" -czf "$ROOT/rustx-${VERSION}-linux-x86_64.tar.gz" "rustx-${VERSION}-linux-x86_64"
echo "generic ok"
