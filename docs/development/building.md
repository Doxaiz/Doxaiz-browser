# Building and testing

How to build Doxaiz from source, run it, and run the checks CI runs.

One script builds the sidebar UI and the Rust binaries and packages them for
the system you are on, into `dist/`:

```sh
scripts/build.sh              # debug build
scripts/build.sh --release    # optimised build, as released
scripts/build.sh --help       # --no-archive, --skip-ui, --out DIR
```

The first build downloads CEF (Chromium Embedded Framework): 350 MB and more,
several GB unpacked. Set `CEF_PATH` to a folder outside the checkout to keep
one copy for all builds and checkouts. There are two explicit, pinned CEF
flavours; do not silently mix them:

- **Magnetite** keeps the patched upstream build with the proprietary
  H.264/AAC/HEVC software codecs. It is used for the already published
  `v0.1.0` prerelease and for upstream compatibility tests:

  ```sh
  export CEF_PATH="$(scripts/cef.sh "$HOME/.local/share/magnetite-cef")"
  ```

- **Official** is the Doxaiz fallback for future public builds. It uses the
  exact official CEF `156.0.31+ge603d97+chromium-156.0.8078.100` archive and
  verifies its pinned SHA-256. The route is intended to omit Magnetite's
  patches and the bundled proprietary software codecs; the real CI audit found
  codec-related strings and does not confirm that codec set, so inspect the
  actual archive and test capability rather than assuming omission:

  ```sh
  export CEF_PATH="$(scripts/cef-official.sh "$HOME/.local/share/cef-official")"
  ```

If `CEF_PATH` is unset, `scripts/build.sh` and the Rust `clippy`/`test` stages
of `scripts/test.sh` resolve the official pin automatically in the user cache.
Set `CEF_FLAVOR=magnetite` to opt into the patched input, or set `CEF_PATH` to
the output of one of the scripts above. An explicitly supplied `CEF_PATH` is
used as provided; it must identify the intended distribution rather than a
cache root. The pin scripts check the CEF version against `Cargo.lock`; a CEF
update also requires reviewing the pinned `cef-rs` bindings (ADR-0001). The
official and Magnetite archives have the same CEF commit but different
Chromium patch versions. CI builds and tests both flavours on macOS, Linux and
Windows.
Official CEF is not a drop-in replacement for Magnetite's patches: extension
Manifest V2 and some tab/window behaviour, native Wayland and other
patch-dependent functions need manual checks. The official build also does
not remove CEF/Chromium notices or corresponding-source duties, and this
codec choice is not legal or patent clearance. See
[`docs/legal/license-compatibility.md`](../legal/license-compatibility.md).

All systems need [Rust](https://rustup.rs) (`rust-toolchain.toml` picks the
version), CMake, Ninja, git, Node 22 and pnpm 10 (`corepack enable`, or
`npm install -g pnpm@10`). Besides CEF, a build fetches uBlock Origin's
source at a pinned commit once, for the ad blocker's scriptlets
(`scripts/scriptlets.sh`).

## macOS

Xcode command line tools, then:

```sh
brew install cmake ninja
scripts/bundle.sh             # dev build -> target/bundle/Doxaiz.app
open target/bundle/Doxaiz.app --args --mock-keychain
```

`scripts/bundle.sh [--release]` is `scripts/build.sh` without the zip and
the disk image, into
`target/bundle`. `--mock-keychain` avoids the macOS keychain prompt that
unsigned dev builds trigger on every rebuild (cookies are then stored
unencrypted in the dev profile). Other useful flags: `--load-extension <dir>`
(unpacked Chrome extension), `--ui-url http://localhost:5173` (Vite dev server
with hot reload: `pnpm dev` in `crates/ui/web`), `--data-dir <dir>`,
`--import-arc`.

Builds are signed ad hoc: they run on the computer that built them. Release
signing and notarization: `docs/development/release.md`.

## Linux

On Debian or Ubuntu (24.04 and later add `t64` to the names of `libasound2`,
`libatk1.0-0`, `libatk-bridge2.0-0`, `libcups2`, `libglib2.0-0` and
`libgtk-3-0`):

```sh
sudo apt install cmake ninja-build pkg-config patchelf \
  libnss3 libnspr4 libatk1.0-0 libatk-bridge2.0-0 libcups2 libdrm2 \
  libxkbcommon0 libxcomposite1 libxdamage1 libxfixes3 libxrandr2 libgbm1 \
  libpango-1.0-0 libcairo2 libasound2 libglib2.0-0 libdbus-1-3 libx11-6 \
  libxcb1 libxext6 libexpat1 libgtk-3-0
scripts/build.sh
```

On Fedora:

```sh
sudo dnf install cmake ninja-build patchelf nss atk at-spi2-atk cups-libs \
  libdrm libxkbcommon libXcomposite libXdamage libXrandr mesa-libgbm pango \
  alsa-lib gtk3
scripts/build.sh
```

The Linux build stages to `dist/Doxaiz-<version>/` and archives it as
`Doxaiz-<version>-linux-<arch>.tar.gz`. The internal browser executable is
still `magnetite`; a `doxaiz` launcher symlink and `doxaiz.desktop` provide
Doxaiz's separate user-facing command/menu identity.

`scripts/linux-packages.sh` intentionally fails closed: RPM/DEB packaging is
suspended until package IDs, install paths, repository and signing are
separated from Magnetite (ADR-0011). `scripts/linux-appimage.sh dist/Doxaiz-<version>`
makes the AppImage (needs `squashfs-tools`); its self-updater is not
configured for Doxaiz.

Chromium's sandbox needs unprivileged user namespaces or a setuid
`chrome-sandbox`; see `packaging/linux/README.md`, which ships in the archive.
Never run with `--no-sandbox`.

From macOS (or anywhere with Podman or Docker), build and test for Linux in a
container: `scripts/linux-container.sh build` or `scripts/linux-container.sh test`.
The container uses the official pin by default and keeps its CEF cache in the
`magnetite-linux-cef` volume; use `CEF_FLAVOR=magnetite` for the compatibility
flavour. It does not pass an unresolved host `CEF_PATH` into the container.

In a Wayland session Magnetite runs as a Wayland client if its CEF has
Magnetite's Wayland patch (`docs/adr/0012-wayland.md`): the package then
holds `magnetite-patches.txt`, from Magnetite's CEF build, which names it.
The Magnetite Linux builds have it. With the official CEF pinned by
`scripts/cef-official.sh` there is no such patch file: the app runs as an X11
client through XWayland, and `--ozone-platform=wayland` stops it at the first
page; a session without XWayland therefore needs Magnetite's CEF. This is a
known compatibility limitation of the official fallback, not a hidden
behaviour change.
`--ozone-platform=x11` or `=wayland` picks one by hand. To test
either without a desktop, `scripts/wayland-test.sh` runs a container build in
a headless Wayland session:

```sh
scripts/linux-container.sh build --no-archive
scripts/wayland-test.sh dist/Doxaiz-<version>        # the smoke test
scripts/wayland-test.sh --help                        # steps files, results
```

## Windows

Visual Studio 2022 Build Tools with "Desktop development with C++" (brings
CMake and Ninja), Rust for MSVC, Node 22, pnpm 10 and Git for Windows. Run
the script in Git Bash started from the "x64 Native Tools Command Prompt"
(`"C:\Program Files\Git\bin\bash.exe"`), so `cl`, `cmake` and `ninja` are on
`PATH`:

```sh
scripts/build.sh              # dist/Doxaiz-<version>/, a zip and the installer
```

Start `dist/Doxaiz-<version>/magnetite.exe`. That file is CEF's
`bootstrap.exe` under our name: it loads Magnetite from `magnetite.dll`
(`crates/windows`) and makes the sandbox information Chromium needs on
Windows. `cargo build` alone also makes a plain `target/debug/magnetite.exe`,
but that entry point does not pass CEF's bootstrap sandbox information. CEF
then sets `no_sandbox`; this is a development-only path, not a substitute for
the packaged launch or a valid sandbox test. The GPU process may also fail,
so pages can be drawn without the graphics card.

The installer (`Doxaiz-<version>-windows-<arch>-setup.exe`) is made when
[Inno Setup 6](https://jrsoftware.org/isinfo.php) is installed
(`winget install JRSoftware.InnoSetup`), from `packaging/windows/magnetite.iss`.
It asks whether to install for all users (the default: administrator rights,
`Program Files`) or for the current user only (no rights needed,
`%LOCALAPPDATA%\Programs`), and then for the folder. Without questions:
`/VERYSILENT` with `/ALLUSERS` or `/CURRENTUSER`, and `/DIR=<folder>`.

CI builds and tests the Windows target. A successful CI build is not a
manual Windows 10 x64 validation: installation, upgrade, uninstall, profiles,
sites and extensions still need a real-machine smoke test. The window's
buttons (minimise, maximise, close) are at the top right, in a row above the
page area (`crates/engine/src/caption.rs`), or in the top bar when that is on.
Still missing: a signature for `magnetite.exe` and the installer.

## Testing

```sh
scripts/test.sh               # everything CI runs
scripts/test.sh --no-cef      # skip the crates that need CEF
scripts/test.sh clippy test   # chosen stages: fmt clippy test ui deny notices
scripts/test.sh ui            # sidebar UI only: unit tests, typecheck, build
```

Crates that do not touch CEF (`core`, `importer`) build and test without any
of the above: `cargo test -p magnetite-core -p magnetite-importer`.

## Importer CLI

```sh
cargo run -p magnetite-importer -- --summary --format html --output arc-bookmarks.html
cargo run -p magnetite-importer -- --list                 # browsers found on this computer
cargo run -p magnetite-importer -- --from chrome --summary
```

## Layout

```
crates/core      engine-independent domain model (profiles, spaces, tabs, folders, split view, smart folders)
crates/engine    CEF integration via cef-rs
crates/ui/web    the sidebar and Doxaiz's own pages (React, TypeScript, Tailwind)
crates/importer  importers (Arc, Chromium-based, Firefox, Zen), also a CLI
crates/app       the binary: app state, archive, sync, updates
scripts/         build, test and release scripts
tools/           development tools (testing the running app, licence notices)
packaging/       macOS bundle files, Linux and Windows extras, Homebrew cask
docs/adr         architecture decisions
docs/spec        how each feature behaves
docs/design      security rules
docs/legal       licence compatibility
docs/development building and testing, releases, upstream issues
```
