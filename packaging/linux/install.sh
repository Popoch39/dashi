#!/usr/bin/env bash
# Installs Dashi for the current user, from the folder of this script: the executable in
# ~/.local/bin, and a desktop entry and icons that add it to the applications.
#   ./install.sh                                  installs it, or updates it
#   ./install.sh --uninstall                      removes it
#   sudo env PREFIX=/usr/local ./install.sh       installs it for every user
set -euo pipefail

app_id=io.github.popoch39.Dashi
prefix=${PREFIX:-$HOME/.local}
source=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

executable="$prefix/bin/dashi"
desktop_entries="$prefix/share/applications"
icon_theme="$prefix/share/icons/hicolor"
icon_sizes=(16 32 48 64 128 256 512)

install_files() {
  install -Dm755 "$source/dashi" "$executable"

  # Desktops do not read the PATH of the shell, so the entry holds the whole path.
  local entry
  entry=$(< "$source/$app_id.desktop")
  mkdir -p "$desktop_entries"
  printf '%s\n' "${entry//@EXECUTABLE@/"$executable"}" > "$desktop_entries/$app_id.desktop"
  chmod 644 "$desktop_entries/$app_id.desktop"

  install -Dm644 "$source/icons/dashi.svg" "$icon_theme/scalable/apps/$app_id.svg"
  local size
  for size in "${icon_sizes[@]}"; do
    install -Dm644 "$source/icons/dashi-$size.png" "$icon_theme/${size}x$size/apps/$app_id.png"
  done
}

remove_files() {
  rm -f "$executable" "$desktop_entries/$app_id.desktop" "$icon_theme/scalable/apps/$app_id.svg"
  local size
  for size in "${icon_sizes[@]}"; do
    rm -f "$icon_theme/${size}x$size/apps/$app_id.png"
  done
}

# Some desktops read their applications and icons from caches. Without one, nothing to refresh.
refresh_caches() {
  if command -v update-desktop-database > /dev/null; then
    update-desktop-database "$desktop_entries" 2> /dev/null || true
  fi
  if [[ -f $icon_theme/icon-theme.cache ]] && command -v gtk-update-icon-cache > /dev/null; then
    gtk-update-icon-cache -f -t "$icon_theme" > /dev/null 2>&1 || true
  fi
}

case ${1:-} in
  "")
    install_files
    refresh_caches
    echo "Dashi is installed in $executable, and in your applications."
    ;;
  --uninstall)
    remove_files
    refresh_caches
    echo "Dashi is removed from $prefix."
    ;;
  *)
    echo "Usage: $0 [--uninstall]" >&2
    exit 1
    ;;
esac
