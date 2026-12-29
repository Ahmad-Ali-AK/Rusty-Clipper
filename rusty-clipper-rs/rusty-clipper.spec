Name:           rusty-clipper
Version:        3.9.3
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
cd rusty-clipper-rs
RUSTFLAGS="-C link-arg=-Wl,--gc-sections -C link-arg=-Wl,--as-needed -C link-arg=-Wl,-O1" cargo build --release

%install
install -Dm755 rusty-clipper-rs/target/release/rusty-clipper %{buildroot}%{_bindir}/rusty-clipper
install -Dm644 assets/rusty-clipper.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rusty-clipper.svg

%files
%{_bindir}/rusty-clipper
%{_datadir}/icons/hicolor/scalable/apps/rusty-clipper.svg
