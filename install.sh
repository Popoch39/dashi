#!/bin/sh
# Downloads Dashi from its GitHub releases, checks it and installs it, or updates it:
#   curl -fsSL https://raw.githubusercontent.com/Popoch39/dashi/main/install.sh | sh
# To remove it:
#   curl -fsSL https://raw.githubusercontent.com/Popoch39/dashi/main/install.sh | sh -s -- --uninstall
# DASHI_VERSION=0.1.0 installs that version instead of the latest one. On Linux, PREFIX is where to
# install it, ~/.local by default.
set -eu

releases=https://github.com/Popoch39/dashi/releases

fail() {
  echo "$*" >&2
  exit 1
}

# GitHub redirects releases/latest to the page of the latest release, which ends with its tag.
latest_version() {
  latest_url=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$releases/latest") ||
    fail "Could not reach $releases."
  case $latest_url in
    */tag/v*) echo "${latest_url##*/tag/v}" ;;
    *) fail "Dashi has no release yet: see $releases." ;;
  esac
}

# The end of the name of the package for this computer.
package_suffix() {
  case $(uname -s)/$(uname -m) in
    Linux/x86_64) echo x86_64-unknown-linux-gnu.tar.gz ;;
    Linux/aarch64 | Linux/arm64) echo aarch64-unknown-linux-gnu.tar.gz ;;
    Darwin/*) echo macos-universal.dmg ;;
    *) fail "This script has no package for $(uname -s) on $(uname -m): see $releases." ;;
  esac
}

sha256() {
  if command -v sha256sum > /dev/null; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi | cut -d ' ' -f 1
}

# Downloads a package to the work folder, and checks it against the checksums of its release.
download() {
  echo "Downloading $2..."
  curl -fL --progress-bar -o "$work/$2" "$releases/download/v$1/$2" ||
    fail "Could not download $2."
  curl -fsSL -o "$work/SHA256SUMS" "$releases/download/v$1/SHA256SUMS" ||
    fail "Could not download the checksums of Dashi $1."
  expected=$(awk -v name="$2" '$2 == name || $2 == "*" name { print $1 }' "$work/SHA256SUMS")
  [ -n "$expected" ] || fail "SHA256SUMS has no line for $2."
  [ "$(sha256 "$work/$2")" = "$expected" ] ||
    fail "$2 does not match its checksum: nothing was installed."
}

# The package has its own install script, which also removes Dashi.
run_linux_package() {
  package=$1
  shift
  tar -xzf "$work/$package" -C "$work"
  "$work/${package%.tar.gz}/install.sh" "$@"
}

# Only administrators can write to /Applications.
macos_applications() {
  if [ -w /Applications ]; then
    echo /Applications
  else
    echo "$HOME/Applications"
  fi
}

install_macos_package() {
  applications=$(macos_applications)
  mkdir -p "$applications"
  mount="$work/mount"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$mount" "$work/$1"
  # Copied next to its place first, so that a failed copy leaves the installed version alone.
  rm -rf "$applications/.Dashi.app.new"
  ditto "$mount/Dashi.app" "$applications/.Dashi.app.new"
  rm -rf "$applications/Dashi.app"
  mv "$applications/.Dashi.app.new" "$applications/Dashi.app"
  echo "Dashi is installed in $applications/Dashi.app."
}

remove_macos_app() {
  applications=$(macos_applications)
  rm -rf "$applications/Dashi.app"
  echo "Dashi is removed from $applications."
}

clean_up() {
  if [ -n "$mount" ]; then
    hdiutil detach -quiet "$mount" 2> /dev/null || true
  fi
  rm -rf "$work"
}

# Everything runs from here, so that a script cut short by the network does nothing.
main() {
  case ${1:-} in
    "" | --uninstall) ;;
    *) fail "Usage: install.sh [--uninstall]" ;;
  esac
  suffix=$(package_suffix)
  if [ "$suffix" = macos-universal.dmg ] && [ "${1:-}" = --uninstall ]; then
    remove_macos_app
    return
  fi

  version=${DASHI_VERSION:-$(latest_version)}
  version=${version#v}
  package="dashi-$version-$suffix"
  mount=
  work=$(mktemp -d)
  trap clean_up EXIT
  trap 'exit 1' HUP INT TERM

  download "$version" "$package"
  case $suffix in
    *.dmg) install_macos_package "$package" ;;
    *) run_linux_package "$package" "$@" ;;
  esac
}

main "$@"
