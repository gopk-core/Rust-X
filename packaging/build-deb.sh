#!/bin/sh
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd)
VERSION=$(grep '^version' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)
P="$ROOT/packaging/rustx"
rm -rf "$P"
mkdir -p "$P/DEBIAN" "$P/usr/bin" "$P/usr/share/applications" "$P/usr/share/doc/rustx"
for s in 512 256 128 64 48 32; do mkdir -p "$P/usr/share/icons/hicolor/${s}x${s}/apps"; done
install -Dm755 "$ROOT/target/release/rustx" "$P/usr/bin/rustx"
for s in 512 256 128 64 48 32; do
  install -Dm644 "$ROOT/packaging/icon/icon$s.png" "$P/usr/share/icons/hicolor/${s}x${s}/apps/rustx.png"
done
cp "$ROOT/packaging/rustx.desktop" "$P/usr/share/applications/rustx.desktop"
cp "$ROOT/README.md" "$ROOT/EXTENSIONS.md" "$P/usr/share/doc/rustx/"
printf 'RustX (RX)\nCopyright (c) 2026 YG — MIT License\n' > "$P/usr/share/doc/rustx/copyright"
SIZE=$(du -sk "$P/usr" | cut -f1)
cat > "$P/DEBIAN/control" <<CTL
Package: rustx
Version: $VERSION
Section: editors
Priority: optional
Architecture: amd64
Maintainer: YG <yg@localhost>
Installed-Size: $SIZE
Depends: libc6 (>= 2.34), libx11-6, libxcursor1, libxrandr2, libxi6, libxkbcommon0, libgl1
Recommends: cargo | rustc, fonts-noto-cjk | fonts-wqy-microhei
Suggests: android-sdk, rust-analyzer, mingw-w64
Description: RustX (RX) - a lightweight Rust IDE
 A featherweight native IDE written in Rust with egui: project tree,
 multi-tab editing, syntax highlighting for 15+ languages, live preview
 for images/SVG/HTML/Markdown, an Agent sidebar with OpenAI/Anthropic
 support and permission modes, and a build-environment matrix covering
 Linux distributions, Windows 10/11 and Android SDK/API/ABI targets.
CTL
cat > "$P/DEBIAN/postinst" <<'POST'
#!/bin/sh
set -e
[ -x /usr/bin/update-desktop-database ] && update-desktop-database -q /usr/share/applications || true
[ -x /usr/bin/gtk-update-icon-cache ] && gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
exit 0
POST
cp "$P/DEBIAN/postinst" "$P/DEBIAN/postrm"
chmod 755 "$P/DEBIAN/postinst" "$P/DEBIAN/postrm"
find "$P" -type d -exec chmod 755 {} \;
dpkg-deb --build --root-owner-group "$P" "$ROOT/rustx_${VERSION}_amd64.deb"
echo "deb ok"
