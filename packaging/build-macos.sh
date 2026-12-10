#!/bin/sh
# 只能在 macOS 上执行（需要 Xcode CLT 与 macOS SDK，无法在 Linux 交叉链接）
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(grep '^version' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)
APP="$ROOT/packaging/macos/build/RustX.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/packaging/macos/RustX.app/Contents/Info.plist" "$APP/Contents/"
# 通用二进制：同时支持 Apple Silicon 与 Intel
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
lipo -create \
  "$ROOT/target/aarch64-apple-darwin/release/rustx" \
  "$ROOT/target/x86_64-apple-darwin/release/rustx" \
  -output "$APP/Contents/MacOS/rustx"
chmod +x "$APP/Contents/MacOS/rustx"
# 图标
if command -v iconutil >/dev/null 2>&1; then
  ICONSET="$ROOT/packaging/macos/build/rustx.iconset"
  mkdir -p "$ICONSET"
  for s in 16 32 64 128 256 512; do
    sips -z $s $s "$ROOT/packaging/icon/icon512.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/rustx.icns"
fi
codesign --force --deep --sign - "$APP" 2>/dev/null || true
hdiutil create -volname "RustX $VERSION" -srcfolder "$APP" -ov -format UDZO \
  "$ROOT/packaging/macos/build/RustX-${VERSION}.dmg"
echo "dmg: $ROOT/packaging/macos/build/RustX-${VERSION}.dmg"
