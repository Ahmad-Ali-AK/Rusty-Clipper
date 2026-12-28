# Rusty Clipper
A fast, lightweight Windows 10 style clipboard manager for Linux with screenshot history, pinned items, and instant search.

**Version:** v3.4.0  
**GitHub:** https://github.com/Ahmad-Ali-AK/Rusty-Clipper

## Features

- **Exact timestamps** — displays exact local time (e.g. `2:30 PM`, or `Dec 27, 2:30 PM` for older entries) instead of relative times like `3 hours ago`
- **Win+V (Super+V) global hotkey** — toggle clipboard history from anywhere
- **Pinned items** — keep frequently used snippets at the top
- **Instant live search** — quickly filter through clipboard history
- **Auto-paste** — automatically pastes selected items (including `Ctrl+Shift+V` for terminals)
- **Dark & Light Fluent UI** — clean GTK3 popup window
- **Low memory footprint** — SQLite with WAL mode and 512 KB page cache cap
- **Screenshot history**

## Downloads & Installation

Check the [Releases](https://github.com/Ahmad-Ali-AK/Rusty-Clipper/releases) page for pre-built packages.

### Debian / Ubuntu / Linux Mint / Pop!_OS (`.deb`)

```bash
sudo dpkg -i clipit-win_3.4.0_amd64.deb
sudo apt-get install -f
```

### AppImage (`.AppImage`)

Build locally using `clipit-win-rs/build-appimage.sh` (requires `appimagetool`):

```bash
./clipit-win-rs/build-appimage.sh
chmod +x Rusty-Clipper-3.4.0-x86_64.AppImage
./Rusty-Clipper-3.4.0-x86_64.AppImage
```

### Arch Linux / Manjaro (`.pkg.tar.zst`)

```bash
sudo pacman -U clipit-win-3.4.0-1-x86_64.pkg.tar.zst
```

### Other Linux Distros (`.tar.xz`)

```bash
tar -xJf clipit-win-3.4.0-linux-x86_64.tar.xz
cd clipit-win-3.4.0-linux-x86_64
./install.sh
```

### Windows (`.exe`)

> Windows (`.exe`) is not yet supported — Rusty Clipper currently uses Linux-specific APIs (GTK3, X11, `libkeybinder-3.0`, `libxapp1`, and Unix domain sockets).

## Building from Source

```bash
cd clipit-win-rs
cargo build --release
```

To package:

- `.deb`: `./clipit-win-rs/build-deb.sh`
- `.AppImage`: `./clipit-win-rs/build-appimage.sh`
- All Linux distros (`.deb`, `.pkg.tar.zst`, `.tar.xz`): `./clipit-win-rs/build-all-distros.sh`

## Runtime Dependencies (Linux)

- `libgtk-3-0`
- `libsqlite3-0`
- `libx11-6`
- `libxtst6`
- `libkeybinder-3.0-0`
- `libxapp1`

## License

See [LICENSE](LICENSE) and [NOTICE](NOTICE).
