# Dashi

A native desktop client for Linux, macOS and Windows that shows the analytics of a self-hosted
[Umami](https://umami.is) server. Give it the URL of your server and an API key once: from then on
it opens on all your websites.

![Home: a card for each website, with its visitors and their curve over the last 7 days](docs/screenshots/home.png)

![The page of a website: its key figures compared to the previous period, above a chart of its visitors and views](docs/screenshots/website.png)

- **Every website at a glance**: yours and those of your teams, each with its visitors and their
  curve over the last 7 days.
- **The page of a website**: visitors, visits, views, bounce rate and visit duration, compared to
  the previous period, and a chart of visitors and views, over 24 hours, 7 days or 30 days.
- **Always fresh**: the numbers refresh every minute while the window is active, and whenever you
  ask.
- **Light and dark**: follows your system, unless you choose.
- **Read-only**: Dashi never creates, changes or deletes anything in Umami. No analytics are kept
  on your disk.

## Requirements

A self-hosted **Umami v3.4.0 or later**, the first version with API keys. Umami Cloud is not
supported.

## Installation

On Linux and macOS, this installs the latest version, or updates Dashi to it:

```sh
curl -fsSL https://raw.githubusercontent.com/Popoch39/dashi/main/install.sh | sh
```

It checks the download against the checksums of the release, then installs it in `~/.local` on
Linux (see [what Dashi needs](#linux)), and in Applications on macOS. To remove Dashi, run it with
`| sh -s -- --uninstall` at the end; for another version, with `| DASHI_VERSION=0.1.0 sh`.

On Windows, or to install it by hand, each release on the
[Releases page](https://github.com/Popoch39/dashi/releases) has one package per platform:

| Platform | Package |
| --- | --- |
| Linux, x86_64 | `dashi-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux, arm64 | `dashi-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS 12 or later, Apple silicon and Intel | `dashi-<version>-macos-universal.dmg` |
| Windows 10 or later, x86_64 | `dashi-<version>-x86_64-pc-windows-msvc.zip` |

To update Dashi, install the new version over the old one. Your connection is kept.

### Linux

Unpack the archive and run its install script:

```sh
tar -xzf dashi-*-linux-gnu.tar.gz
./dashi-*-linux-gnu/install.sh
```

It installs Dashi for you alone, in `~/.local`, and adds it to your applications.
`./install.sh --uninstall` removes it. To install it for every user, run
`sudo env PREFIX=/usr/local ./install.sh`.

Dashi needs glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36 or newer), Wayland or X11, and
a Vulkan driver. If it does not start, install the libraries it uses:

```sh
sudo apt install libvulkan1 libxkbcommon-x11-0 libwayland-client0 libfontconfig1     # Debian, Ubuntu
sudo dnf install vulkan-loader libxkbcommon-x11 libwayland-client fontconfig         # Fedora
sudo pacman -S --needed vulkan-icd-loader libxkbcommon-x11 wayland fontconfig        # Arch
```

### macOS

1. Open the disk image and drag **Dashi** to **Applications**.
2. Open Dashi. The first time, macOS refuses: it says that it could not verify the app, because
   Dashi is not signed with a paid Apple certificate.
3. Go to **System Settings › Privacy & Security**, scroll down to the message about Dashi and
   choose **Open Anyway**. macOS does not ask again.

From a terminal, this does the same as step 3:

```sh
xattr -dr com.apple.quarantine /Applications/Dashi.app
```

### Windows

1. Right-click the archive, choose **Extract All…** and pick a folder to keep Dashi in, such as
   `%LOCALAPPDATA%\Programs`.
2. Open **Dashi.exe**. The first time, SmartScreen may say that it protected your PC, because Dashi
   is not signed with a paid certificate. Choose **More info**, then **Run anyway**.
3. To find Dashi in the Start menu, right-click **Dashi.exe** and choose **Pin to Start**.

To remove Dashi, delete its folder.

### Check a download

Each release has a `SHA256SUMS` file. Next to it and the package, run
`sha256sum --check --ignore-missing SHA256SUMS` on Linux, or
`shasum -a 256 --check --ignore-missing SHA256SUMS` on macOS. On Windows, compare its line with
what `Get-FileHash` prints in PowerShell.

## Connecting to your server

1. In Umami, open **Settings › API keys** and choose **Create API key**. Copy the key right away:
   Umami shows it only once.
2. In Dashi, enter the URL of your server, with its path if it has one, and paste the key.

Dashi keeps the key in the keyring of your system: the Secret Service on Linux (GNOME Keyring,
KWallet…), the Keychain on macOS, the Credential Manager on Windows. It is written nowhere else.
Without a keyring, Dashi works but asks for the key again at each launch.

Over plain `http`, the key travels unencrypted. Use `https` unless you trust the network.

### What the key can do

Dashi only reads, but that is a promise of Dashi, not a limit of the key. Umami has no read-only
keys: **an API key has all the rights of the user who created it**, so whoever holds it can change
or delete what that user can. Treat it like a password, and create one for Dashi alone, so that you
can revoke it without disturbing anything else. For a key that can do less, create it with an Umami
user who has fewer rights.

### Revoking the key

In Umami, open **Settings › API keys** and delete the key. It stops working at once, and Dashi asks
for a new one.

To only remove it from your computer, choose **Disconnect** in the menu at the top right of the
list of websites. Dashi then erases it from the keyring, but the key still works until you delete
it in Umami. Do this before you uninstall Dashi.

## Building from source

You need [rustup](https://rustup.rs), which installs the Rust version of `rust-toolchain.toml` by
itself. On macOS you also need Xcode, and on Windows the C++ build tools of Visual Studio. On Debian
or Ubuntu, `script/install-linux-dependencies` installs the libraries of the build.

```sh
git clone https://github.com/Popoch39/dashi
cd dashi
cargo build --release --locked
```

The executable is `target/release/dashi`. On Linux, `script/package-linux local target/release/dashi`
then makes an archive with the install script, in `dist`.

## Development

You need Docker too, for the local Umami.

| Command | What it does |
| --- | --- |
| `make umami` | Starts Umami v3.5.1 with sample data on http://localhost:3300 and prints an API key to connect with. Run it again to refresh the data. |
| `make umami-stop` | Stops it and deletes its data. |
| `make run` | Starts Dashi. |
| `make check` | Checks the format, the types, the lints and the tests: `make fmt`, `make typecheck`, `make lint` and `make test`. |
| `make screenshots` | Draws every screen, in the light and the dark theme, to `target/screenshots`, without opening a window. Needs a GPU. |

The code is a Cargo workspace:

- `crates/umami`: a read-only client for the API of Umami.
- `crates/dashi`: the app, built with [gpui-kit](https://gpui-kit.com). Its tests start the whole
  app in a window that is never shown, against a simulated Umami.

The vocabulary is in [GLOSSARY.md](GLOSSARY.md) and the decisions are in [docs/adr](docs/adr).

### Releasing

Write what changes for users under Unreleased in [CHANGELOG.md](CHANGELOG.md) as you go: it becomes
the notes of the release. If the screens changed, run `make screenshots` and copy
`readme-home-light.png` and `readme-website-light.png` to `docs/screenshots`, as `home.png` and
`website.png`. Then, from an up-to-date `main`:

```sh
make release VERSION=minor     # or patch, major, or a version such as 0.1.0
```

It shows the notes and asks before it goes on. It then sets the version in `Cargo.toml` and
`Cargo.lock`, names the Unreleased section after it, commits, and pushes `main` with the tag.

The [Release workflow](.github/workflows/release.yml) then builds every package and publishes them
together, or publishes nothing if one fails. To try the packages without publishing, run it by hand:
`gh workflow run release.yml` keeps them as artifacts of the run.

The icons of the packages come from the SVGs of `packaging/icons`; `script/render-icons` draws them
again.

## License

[MIT](LICENSE). The fonts in `crates/dashi/assets/fonts` are under the SIL Open Font License, next
to them.
