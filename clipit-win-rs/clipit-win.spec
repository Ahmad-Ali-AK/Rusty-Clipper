Name:           clipit-win
Version:        2.1.0
Release:        1%{?dist}
Summary:        Rusty Clipper - Fast Windows 10 style clipboard manager (Rust)

License:        MIT
URL:            https://github.com/Ahmad-Ali-AK/Rusty-Clipper
Requires:       gtk3 sqlite libX11 libXtst keybinder3 xapp

%description
Fast, lightweight Windows 10 style clipboard manager with history for Linux,
written in pure Rust. Made with Love from Pakistan.

%prep
%build
cd clipit-win-rs
RUSTFLAGS="-C link-arg=-Wl,--gc-sections -C link-arg=-Wl,--as-needed -C link-arg=-Wl,-O1" cargo build --release

%install
install -Dm755 clipit-win-rs/target/release/clipit-win %{buildroot}%{_bindir}/clipit-win
install -Dm644 assets/clipit-win.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/clipit-win.svg

%files
%{_bindir}/clipit-win
%{_datadir}/icons/hicolor/scalable/apps/clipit-win.svg
