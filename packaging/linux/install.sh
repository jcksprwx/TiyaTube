#!/bin/sh
# Installs TiyaTube for the current user (no root needed).
# Usage: ./install.sh            install
#        ./install.sh --uninstall remove
set -e
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"

if [ "$1" = "--uninstall" ]; then
    rm -f "$bin/tiyatube" "$apps/tiyatube.desktop" "$icons/tiyatube.png"
    echo "TiyaTube removed. Your data is still in ~/.local/share/TiyaTube"
    exit 0
fi

mkdir -p "$bin" "$apps" "$icons"
install -m 755 "$here/tiyatube" "$bin/tiyatube"
install -m 644 "$here/tiyatube.png" "$icons/tiyatube.png"
sed "s|^Exec=tiyatube|Exec=$bin/tiyatube|" "$here/tiyatube.desktop" > "$apps/tiyatube.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" >/dev/null 2>&1 || true
# tiyatube:// links (the browser userscript) open the app
command -v xdg-mime >/dev/null 2>&1 && xdg-mime default tiyatube.desktop x-scheme-handler/tiyatube >/dev/null 2>&1 || true

echo "TiyaTube installed to $bin/tiyatube"
if ! ldconfig -p 2>/dev/null | grep -q "libmpv\.so"; then
    echo
    echo "TiyaTube plays video through libmpv, which isn't installed yet:"
    echo "  Debian/Ubuntu:  sudo apt install libmpv2   (Ubuntu 22.04: libmpv1)"
    echo "  Fedora:         sudo dnf install mpv-libs"
    echo "  Arch:           sudo pacman -S mpv"
fi
echo "Downloads above 360p use yt-dlp and FFmpeg. Install them with your package manager,"
echo "or let TiyaTube fetch them (Settings -> Downloads)."
