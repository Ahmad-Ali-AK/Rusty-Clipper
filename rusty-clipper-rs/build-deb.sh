#!/usr/bin/env bash
set -euo pipefail

RS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$RS_DIR/.." && pwd)"
PKG_NAME="rusty-clipper"
VERSION="3.9.3"
ARCH="$(dpkg --print-architecture)"
BIN_PATH="$RS_DIR/target/release/rusty-clipper"
BUILD_ROOT="$(mktemp -d)"
STAGE="$BUILD_ROOT/${PKG_NAME}_${VERSION}_${ARCH}"
OUT_DEB="$ROOT_DIR/${PKG_NAME}_${VERSION}_${ARCH}.deb"

trap 'rm -rf "$BUILD_ROOT"' EXIT

echo "Building size-optimized release binary..."
CARGO_BIN="${CARGO:-$(command -v cargo || echo "$HOME/.cargo/bin/cargo")}"
RUSTFLAGS="-C link-arg=-Wl,--gc-sections -C link-arg=-Wl,--as-needed -C link-arg=-Wl,-O1" \
  "$CARGO_BIN" build --release --manifest-path "$RS_DIR/Cargo.toml"

strip --strip-all --remove-section=.comment --remove-section=.note --remove-section=.note.ABI-tag --remove-section=.note.gnu.build-id "$BIN_PATH" 2>/dev/null || strip --strip-all "$BIN_PATH"

mkdir -p \
  "$STAGE/DEBIAN" \
  "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/icons/hicolor/scalable/apps" \
  "$STAGE/etc/xdg/autostart"

cp "$BIN_PATH" "$STAGE/usr/bin/$PKG_NAME"
chmod 0755 "$STAGE/usr/bin/$PKG_NAME"

cp "$ROOT_DIR/assets/rusty-clipper.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"
chmod 0644 "$STAGE/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"

cat > "$STAGE/usr/share/applications/rusty-clipper.desktop" <<'EOF'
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
chmod 0644 "$STAGE/usr/share/applications/rusty-clipper.desktop"

cat > "$STAGE/etc/xdg/autostart/rusty-clipper.desktop" <<'EOF'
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
chmod 0644 "$STAGE/etc/xdg/autostart/rusty-clipper.desktop"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG_NAME
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCH
Maintainer: Ahmad Ali <https://github.com/Ahmad-Ali-AK/Rusty-Clipper>
Homepage: https://github.com/Ahmad-Ali-AK/Rusty-Clipper
Depends: libgtk-3-0, libsqlite3-0, libx11-6, libxtst6, libkeybinder-3.0-0, libxapp1
Description: Rusty Clipper - Fast Windows 10 style clipboard manager (Rust)
 Native Rust clipboard history manager with dark/light Fluent popup,
 pinned items, instant live search, auto-paste (Ctrl+Shift+V for terminals),
 Win+V (Super+V) global shortcut, and About section.
 Made with Love from Pakistan.
EOF
chmod 0644 "$STAGE/DEBIAN/control"

cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi

TARGET_USER="${SUDO_USER:-}"
TARGET_UID=""
if [ -n "$TARGET_USER" ] && [ "$TARGET_USER" != "root" ]; then
    TARGET_UID="$(id -u "$TARGET_USER" 2>/dev/null || true)"
elif [ -n "${PKEXEC_UID:-}" ] && [ "$PKEXEC_UID" != "0" ]; then
    TARGET_UID="$PKEXEC_UID"
    TARGET_USER="$(id -nu "$PKEXEC_UID" 2>/dev/null || true)"
fi

if [ -n "$TARGET_USER" ] && [ -n "$TARGET_UID" ] && [ -S "/run/user/${TARGET_UID}/bus" ] && command -v gsettings >/dev/null 2>&1; then
    BUS_ADDR="unix:path=/run/user/${TARGET_UID}/bus"
    # Register <Super>v in Cinnamon if schema exists
    su - "$TARGET_USER" -c "DBUS_SESSION_BUS_ADDRESS='$BUS_ADDR' sh -s" <<'EOSH' >/dev/null 2>&1 || true
if gsettings list-schemas 2>/dev/null | grep -qx "org.cinnamon.desktop.keybindings"; then
    BASE="org.cinnamon.desktop.keybindings"
    SLOT="org.cinnamon.desktop.keybindings.custom-keybinding:/org/cinnamon/desktop/keybindings/custom-keybindings/rusty-clipper/"
    LIST=$(gsettings get "$BASE" custom-list 2>/dev/null || echo "@as []")
    case "$LIST" in
        *rusty-clipper*) ;;
        *@as*|*"[]"*) gsettings set "$BASE" custom-list "['rusty-clipper']" ;;
        *) gsettings set "$BASE" custom-list "$(printf '%s' "$LIST" | sed "s/]/, 'rusty-clipper']/")" ;;
    esac
    gsettings set "$SLOT" name "Rusty Clipper Clipboard History"
    gsettings set "$SLOT" command "/usr/bin/rusty-clipper --toggle"
    gsettings set "$SLOT" binding "['<Super>v']"
fi
if gsettings list-schemas 2>/dev/null | grep -qx "org.gnome.settings-daemon.plugins.media-keys"; then
    BASE="org.gnome.settings-daemon.plugins.media-keys"
    SLOT_PATH="/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/rusty-clipper/"
    SLOT="org.gnome.settings-daemon.plugins.media-keys.custom-keybinding:${SLOT_PATH}"
    LIST=$(gsettings get "$BASE" custom-keybindings 2>/dev/null || echo "@as []")
    case "$LIST" in
        *rusty-clipper*) ;;
        *@as*|*"[]"*) gsettings set "$BASE" custom-keybindings "['${SLOT_PATH}']" ;;
        *) gsettings set "$BASE" custom-keybindings "$(printf '%s' "$LIST" | sed "s|]|, '${SLOT_PATH}']|")" ;;
    esac
    gsettings set "$SLOT" name "Rusty Clipper Clipboard History"
    gsettings set "$SLOT" command "/usr/bin/rusty-clipper --toggle"
    gsettings set "$SLOT" binding "<Super>v"
fi
EOSH
fi

if [ -n "$TARGET_USER" ] && [ "$TARGET_USER" != "root" ]; then
    TARGET_HOME="$(eval echo "~$TARGET_USER")"
    USER_AUTO="$TARGET_HOME/.config/autostart/rusty-clipper.desktop"
    if [ -f "$USER_AUTO" ] && grep -q ".local/bin/rusty-clipper" "$USER_AUTO" 2>/dev/null && [ ! -e "$TARGET_HOME/.local/bin/rusty-clipper" ]; then
        rm -f "$USER_AUTO" || true
    fi
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/postinst"

cat > "$STAGE/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] && command -v rusty-clipper >/dev/null 2>&1; then
    rusty-clipper --quit >/dev/null 2>&1 || true
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/prerm"

chmod 0755 "$STAGE" "$STAGE/DEBIAN" "$STAGE/etc" "$STAGE/etc/xdg" "$STAGE/etc/xdg/autostart"
find "$STAGE/usr" -type d -exec chmod 0755 {} +

dpkg-deb -Zxz -z9 --build --root-owner-group "$STAGE" "$OUT_DEB"
echo "Created: $OUT_DEB"
ls -lh "$OUT_DEB" "$BIN_PATH"
