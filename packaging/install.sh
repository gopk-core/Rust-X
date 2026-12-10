#!/bin/sh
# 本地安装：./install.sh [--prefix /usr/local]
PREFIX=/usr/local
[ "$1" = "--prefix" ] && PREFIX="$2"
D=$(cd "$(dirname "$0")" && pwd)
install -Dm755 "$D/bin/rustx" "$PREFIX/bin/rustx"
install -Dm644 "$D/share/applications/rustx.desktop" "$PREFIX/share/applications/rustx.desktop"
install -Dm644 "$D/share/icons/hicolor/256x256/apps/rustx.png" "$PREFIX/share/icons/hicolor/256x256/apps/rustx.png"
echo "installed to $PREFIX/bin/rustx"
