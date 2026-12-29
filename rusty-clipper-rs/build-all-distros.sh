#!/usr/bin/env bash
set -euo pipefail

RS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$RS_DIR/.." && pwd)"
PKG_NAME="rusty-clipper"
VERSION="3.9.3"
BIN_PATH="$RS_DIR/target/release/rusty-clipper"

# 1. Build .deb (Debian / Ubuntu / Linux Mint / Pop!_OS)
rm -f "$ROOT_DIR"/rusty-clipper_*.deb "$ROOT_DIR"/rusty-clipper-*.pkg.tar.zst "$ROOT_DIR"/rusty-clipper-*.tar.xz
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
cp "$ROOT_DIR/assets/rusty-clipper.svg" "$ARCH_STAGE/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"
chmod 0644 "$ARCH_STAGE/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"

cat > "$ARCH_STAGE/usr/share/applications/rusty-clipper.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust) with Win+V history
Exec=/usr/bin/rusty-clipper --toggle
Icon=rusty-clipper
Terminal=false
StartupNotify=false
Categories=Utility;
EOF

cat > "$ARCH_STAGE/etc/xdg/autostart/rusty-clipper.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=/usr/bin/rusty-clipper
Icon=rusty-clipper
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

cp "$BIN_PATH" "$UNI_STAGE/$UNI_NAME/rusty-clipper"
cp "$ROOT_DIR/assets/rusty-clipper.svg" "$UNI_STAGE/$UNI_NAME/rusty-clipper.svg"

cat > "$UNI_STAGE/$UNI_NAME/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
mkdir -p "$PREFIX/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps" "$HOME/.config/autostart"
install -m 0755 "$DIR/rusty-clipper" "$PREFIX/bin/rusty-clipper"
install -m 0644 "$DIR/rusty-clipper.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/rusty-clipper.svg"

cat > "$HOME/.local/share/applications/rusty-clipper.desktop" <<EOD
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=$PREFIX/bin/rusty-clipper --toggle
Icon=rusty-clipper
Terminal=false
StartupNotify=false
Categories=Utility;
EOD

cat > "$HOME/.config/autostart/rusty-clipper.desktop" <<EOD
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust)
Exec=$PREFIX/bin/rusty-clipper
Icon=rusty-clipper
Terminal=false
StartupNotify=false
X-GNOME-Autostart-enabled=true
EOD

echo "Installed Rusty Clipper to $PREFIX/bin/rusty-clipper"
echo "Run: $PREFIX/bin/rusty-clipper &"
EOF
chmod 0755 "$UNI_STAGE/$UNI_NAME/install.sh"

tar -cJf "$UNI_PKG" -C "$UNI_STAGE" "$UNI_NAME"
rm -rf "$UNI_STAGE"
echo "Created: $UNI_PKG"

ls -lh "$ROOT_DIR"/rusty-clipper_* "$ROOT_DIR"/rusty-clipper-*
