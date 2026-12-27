#!/usr/bin/env bash
set -euo pipefail

RS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$RS_DIR/.." && pwd)"
PKG_NAME="clipit-win"
VERSION="2.1.0"
BIN_PATH="$RS_DIR/target/release/clipit-win"

# 1. Build .deb (Debian / Ubuntu / Linux Mint / Pop!_OS)
rm -f "$ROOT_DIR"/clipit-win_*.deb "$ROOT_DIR"/clipit-win-*.pkg.tar.zst "$ROOT_DIR"/clipit-win-*.tar.xz
"$RS_DIR/build-deb.sh"

# 2. Build Arch Linux / Manjaro package (.pkg.tar.zst)
ARCH_PKG="$ROOT_DIR/${PKG_NAME}-${VERSION}-1-x86_64.pkg.tar.zst"
ARCH_STAGE="$(mktemp -d)"
trap 'rm -rf "$ARCH_STAGE"' EXIT

mkdir -p \
  "$ARCH_STAGE/usr/bin" \
  "$ARCH_STAGE/usr/share/applications" \
  "$ARCH_STAGE/usr/share/icons/hicolor/scalable/apps" \
  "$ARCH_STAGE/etc/xdg/autostart"

cp "$BIN_PATH" "$ARCH_STAGE/usr/bin/$PKG_NAME"
chmod 0755 "$ARCH_STAGE/usr/bin/$PKG_NAME"
cp "$ROOT_DIR/assets/clipit-win.svg" "$ARCH_STAGE/usr/share/icons/hicolor/scalable/apps/clipit-win.svg"
chmod 0644 "$ARCH_STAGE/usr/share/icons/hicolor/scalable/apps/clipit-win.svg"

cat > "$ARCH_STAGE/usr/share/applications/clipit-win.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust) with Win+V history
Exec=/usr/bin/clipit-win --toggle
Icon=clipit-win
Terminal=false
StartupNotify=false
Categories=Utility;
EOF

cat > "$ARCH_STAGE/etc/xdg/autostart/clipit-win.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=/usr/bin/clipit-win
Icon=clipit-win
Terminal=false
StartupNotify=false
X-GNOME-Autostart-enabled=true
EOF

INST_SIZE="$(du -sb "$ARCH_STAGE" | awk '{print $1}')"
BUILD_DATE="$(date +%s)"

cat > "$ARCH_STAGE/.PKGINFO" <<EOF
pkgname = $PKG_NAME
pkgbase = $PKG_NAME
pkgver = ${VERSION}-1
pkgdesc = Rusty Clipper - Fast Windows 10 style clipboard manager (Rust) - Made with Love from Pakistan
url = https://github.com/Ahmad-Ali-AK/Rusty-Clipper
builddate = $BUILD_DATE
packager = Ahmad Ali <https://github.com/Ahmad-Ali-AK/Rusty-Clipper>
size = $INST_SIZE
arch = x86_64
license = MIT
depend = gtk3
depend = sqlite
depend = libx11
depend = libxtst
depend = keybinder3
depend = xapp
EOF

tar --zstd -cf "$ARCH_PKG" -C "$ARCH_STAGE" .PKGINFO usr etc
echo "Created: $ARCH_PKG"

# 3. Build Universal Linux Tarball (.tar.xz) for Fedora / openSUSE / Void / Any Distro
UNI_NAME="${PKG_NAME}-${VERSION}-linux-x86_64"
UNI_PKG="$ROOT_DIR/${UNI_NAME}.tar.xz"
UNI_STAGE="$(mktemp -d)"
mkdir -p "$UNI_STAGE/$UNI_NAME"

cp "$BIN_PATH" "$UNI_STAGE/$UNI_NAME/clipit-win"
cp "$ROOT_DIR/assets/clipit-win.svg" "$UNI_STAGE/$UNI_NAME/clipit-win.svg"

cat > "$UNI_STAGE/$UNI_NAME/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
mkdir -p "$PREFIX/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps" "$HOME/.config/autostart"
install -m 0755 "$DIR/clipit-win" "$PREFIX/bin/clipit-win"
install -m 0644 "$DIR/clipit-win.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/clipit-win.svg"

cat > "$HOME/.local/share/applications/clipit-win.desktop" <<EOD
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=$PREFIX/bin/clipit-win --toggle
Icon=clipit-win
Terminal=false
StartupNotify=false
Categories=Utility;
EOD

cat > "$HOME/.config/autostart/clipit-win.desktop" <<EOD
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=$PREFIX/bin/clipit-win
Icon=clipit-win
Terminal=false
StartupNotify=false
X-GNOME-Autostart-enabled=true
EOD

echo "Installed Rusty Clipper to $PREFIX/bin/clipit-win"
echo "Run: $PREFIX/bin/clipit-win &"
EOF
chmod 0755 "$UNI_STAGE/$UNI_NAME/install.sh"

tar -cJf "$UNI_PKG" -C "$UNI_STAGE" "$UNI_NAME"
rm -rf "$UNI_STAGE"
echo "Created: $UNI_PKG"

ls -lh "$ROOT_DIR"/clipit-win_* "$ROOT_DIR"/clipit-win-*
