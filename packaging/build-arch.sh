#!/bin/sh
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(grep '^version' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)
STAGE="$ROOT/packaging/arch/stage"
rm -rf "$STAGE"; mkdir -p "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/doc/rustx"
for s in 256 128 64 48 32; do mkdir -p "$STAGE/usr/share/icons/hicolor/${s}x${s}/apps"; done
install -m755 "$ROOT/target/release/rustx" "$STAGE/usr/bin/rustx"
for s in 256 128 64 48 32; do install -m644 "$ROOT/packaging/icon/icon$s.png" "$STAGE/usr/share/icons/hicolor/${s}x${s}/apps/rustx.png"; done
cp "$ROOT/packaging/rustx.desktop" "$STAGE/usr/share/applications/rustx.desktop"
cp "$ROOT/README.md" "$ROOT/EXTENSIONS.md" "$STAGE/usr/share/doc/rustx/"
SIZE=$(du -sb "$STAGE" | cut -f1)
cat > "$STAGE/.PKGINFO" <<PKG
pkgname = rustx
pkgver = ${VERSION}-1
pkgdesc = A lightweight Rust IDE with live preview and Agent sidebar
url = https://github.com/yg/Rust-X
builddate = $(date +%s)
packager = YG <yg@localhost>
size = $SIZE
arch = x86_64
license = MIT
depend = glibc
depend = libx11
depend = libxkbcommon
optdepend = cargo: build integration
optdepend = android-sdk: Android targets
PKG
cd "$STAGE" && tar --zstd -cf "$ROOT/rustx-${VERSION}-1-x86_64.pkg.tar.zst" .PKGINFO usr
echo "arch ok"
