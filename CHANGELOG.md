# Changelog

All notable changes to Rusty Clipper will be documented in this file.

## [3.9.3] - 2026-12-29

### Added
- **Cross-desktop `Win+V` (`<Super>v`) shortcut registration**: Automatically detects and registers the open-history shortcut in **Cinnamon**, **GNOME / Ubuntu / Pop!_OS / Budgie / Unity** (including freeing `<Super>v` from GNOME Shell's `toggle-message-tray` if bound), **MATE**, **XFCE**, and **KDE Plasma**, in addition to `keybinder-3.0` on X11.
- **Settings integration**: Replaced the Cinnamon-only button in `Settings → General` with a desktop-aware **Bind shortcut in \<DE\> Settings** button, and saving Settings now updates both `keybinder` and the native desktop shortcut.
- **About tab**: Added a **How it works** overview alongside the GitHub repository link.

### Fixed
- **AppImage shortcut path**: `exec_path()` now resolves the `APPIMAGE` environment variable so registered shortcuts launch the `.AppImage` file rather than a temporary `/tmp/.mount_*` path.

### Changed
- Bumped version from `3.5.0` to `3.9.3` across Cargo, app metadata, packaging scripts, `PKGBUILD`, `rusty-clipper.spec`, and `README.md`.

## [3.5.0] - 2026-12-29

### Fixed
- **Pin / Unpin button**: Fixed clicking the pin/unpin button (`●` / `○`) on clipboard items not working because `button-release-event` propagation blocking prevented GTK3 from emitting the button's `clicked` signal.
- **Delete button**: Fixed clicking the delete button (`✕`) on clipboard items not working for the same reason, while still preventing row activation/pasting when clicking action buttons.

### Changed
- Bumped version from `3.4.5` to `3.5.0` across Cargo, app metadata, packaging scripts (`build-deb.sh`, `build-appimage.sh`, `build-all-distros.sh`), `PKGBUILD`, `rusty-clipper.spec`, and `README.md`.

## [3.4.5] - 2026-12-28

### Added
- **Time to live (TTL)** setting in `General` settings and `config.json` (`ttl_minutes`):
  - Set `0` for infinite retention (never expire, default).
  - Set `1` minute up to `525600` minutes (1 year) to automatically expire unpinned items.
  - Pinned items are never expired by TTL.
  - Expired items are pruned on startup, every 30 seconds in the background, when saving settings, and whenever the popup list refreshes.
- Unit tests for `ttl_minutes` config roundtrip and TTL pruning preserving pinned items.

### Changed
- Bumped version from `3.4.0` to `3.4.5` across Cargo, app metadata, packaging script, and README.
- Confirmed saved items already display exact local timestamps (e.g., `2:30 PM`, or `Dec 27, 2:30 PM` for older entries) rather than relative times like `6 minutes ago`.

## [3.4.0]

### Changed
- Display exact local timestamps instead of relative times.
- Added AppImage build script (`rusty-clipper-rs/build-appimage.sh`).
- Updated README for Rusty Clipper branding and installation instructions.
