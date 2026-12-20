# Doxaiz Browser for Linux

Doxaiz is a desktop browser with sidebar tabs and spaces, built on Chromium
(CEF). Keep the files in this folder together. The archive and AppImage are
named Doxaiz; the browser executable is still called `magnetite` internally
because this adaptation has not renamed every upstream binary identity.

RPM and DEB packages are currently paused. Do not use the inherited
Magnetite packages or repository for Doxaiz: they share Magnetite's package
identity and can conflict with an existing Magnetite installation. The
AppImage's built-in updater is unavailable until Doxaiz has its own reviewed
signing and update channel.

## Start

```sh
./doxaiz
```

Your Doxaiz profile lives in `~/.local/share/doxaiz` (or
`$XDG_DATA_HOME/doxaiz`). It is separate from Magnetite's profile; this
archive does not import or overwrite Magnetite profile data.

Doxaiz needs the usual Chromium libraries (GTK 3 or 4, NSS, ALSA, libdrm,
GBM, X11/XKB). Most desktops have them. On Debian or Ubuntu:

```sh
sudo apt install libgtk-3-0 libnss3 libasound2 libgbm1 libxkbcommon0 libdrm2
```

(On Ubuntu 24.04 and later the ALSA package is `libasound2t64`.)

## The sandbox

Chromium isolates web pages in a sandbox. It needs one of the two options
below; without either it stops at start-up with "No usable sandbox".

1. **User namespaces** (most distributions): nothing to do. Ubuntu 23.10 and
   later restrict them through AppArmor; allow them for Doxaiz with a
   profile (adjust the path to where you put this folder):

   ```sh
   sudo tee /etc/apparmor.d/doxaiz >/dev/null <<'EOF'
   abi <abi/4.0>,
   include <tunables/global>
   profile doxaiz /opt/doxaiz/{doxaiz,magnetite,magnetite-helper} flags=(unconfined) {
     userns,
     include if exists <local/doxaiz>
   }
   EOF
   sudo apparmor_parser -r /etc/apparmor.d/doxaiz
   ```

2. **The setuid helper**: make `chrome-sandbox` owned by root with the
   setuid bit. Archives and AppImages cannot carry this. For an archive
   installed in `/opt/doxaiz`, do it once after unpacking:

   ```sh
   sudo chown root:root /opt/doxaiz/chrome-sandbox
   sudo chmod 4755 /opt/doxaiz/chrome-sandbox
   ```

## Menu entry

For a folder installed at `/opt/doxaiz`, make the Doxaiz command available
to the desktop entry and install the Doxaiz menu entry and icon. This uses a
separate command name and does not shadow a `magnetite` command already on
the system:

```sh
sudo ln -s /opt/doxaiz/doxaiz /usr/local/bin/doxaiz
mkdir -p ~/.local/share/applications
cp /opt/doxaiz/doxaiz.desktop ~/.local/share/applications/
mkdir -p ~/.local/share/icons/hicolor/512x512/apps
cp /opt/doxaiz/doxaiz.png ~/.local/share/icons/hicolor/512x512/apps/
```

## Licences

Doxaiz is derived from Magnetite, licensed under EUPL-1.2 (`LICENSE`).
Third-party code keeps its own licence: `THIRD_PARTY_NOTICES.md` for the
browser's dependencies and `CREDITS.html` for Chromium and CEF.
