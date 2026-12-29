#!/usr/bin/env bash
set -euo pipefail

RS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$RS_DIR/.." && pwd)"
PKG_NAME="rusty-clipper"
APP_NAME="Rusty-Clipper"
VERSION="3.9.3"
ARCH="$(uname -m)"
BIN_PATH="$RS_DIR/target/release/rusty-clipper"
BUILD_ROOT="$(mktemp -d)"
APPDIR="$BUILD_ROOT/AppDir"
OUT_APPIMAGE="$ROOT_DIR/${APP_NAME}-${VERSION}-${ARCH}.AppImage"

trap 'rm -rf "$BUILD_ROOT"' EXIT

if [ ! -f "$BIN_PATH" ]; then
    echo "Release binary not found, building..."
    CARGO_BIN="${CARGO:-$(command -v cargo || echo "$HOME/.cargo/bin/cargo")}"
    RUSTFLAGS="-C link-arg=-Wl,--gc-sections -C link-arg=-Wl,--as-needed -C link-arg=-Wl,-O1" \
      "$CARGO_BIN" build --release --manifest-path "$RS_DIR/Cargo.toml"
fi

mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp "$BIN_PATH" "$APPDIR/usr/bin/$PKG_NAME"
chmod 0755 "$APPDIR/usr/bin/$PKG_NAME"

cp "$ROOT_DIR/assets/rusty-clipper.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"
cp "$ROOT_DIR/assets/rusty-clipper.svg" "$APPDIR/rusty-clipper.svg"
ln -sf "rusty-clipper.svg" "$APPDIR/.DirIcon"

cat > "$APPDIR/rusty-clipper.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Rusty Clipper
Comment=Fast Windows 10 style clipboard manager (Rust) with Win+V history
Exec=rusty-clipper --toggle
Icon=rusty-clipper
Terminal=false
StartupNotify=false
Categories=Utility;
EOF
cp "$APPDIR/rusty-clipper.desktop" "$APPDIR/usr/share/applications/rusty-clipper.desktop"

cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
exec "$HERE/usr/bin/rusty-clipper" "$@"
EOF
chmod 0755 "$APPDIR/AppRun"

APPIMAGETOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [ -z "$APPIMAGETOOL" ]; then
    echo "appimagetool not found in PATH."
    echo "Install it from https://github.com/AppImage/appimagetool/releases and re-run this script."
    exit 1
fi

ARCH="$ARCH" "$APPIMAGETOOL" "$APPDIR" "$OUT_APPIMAGE"
echo "Created: $OUT_APPIMAGE"
ls -lh "$OUT_APPIMAGE"
