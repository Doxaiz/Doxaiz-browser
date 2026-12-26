#!/usr/bin/env bash
# Write the "Install" section of a release's notes from its packages: a table
# with a download link for each package there is, how to install them, and
# the Chromium version and CEF build the release is built on.
#
#   scripts/release/release-notes.sh <version> <folder> >> notes.md
# The default is the official pin for future Doxaiz builds. Set
# CEF_FLAVOR=magnetite for a package built with the patched compatibility input.
#
# <folder> holds the release's packages (Doxaiz-<version>-macos-<arch>.dmg,
# Doxaiz-<version>-linux-<arch>.AppImage, Doxaiz-<version>-windows-<arch>-setup.exe ...). A system without a package gets
# no row. What changed in the release is not written here: the release
# workflow puts GitHub's list of pull requests above this section, and a
# maintainer rewrites that part before publishing (docs/development/release.md).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

version="${1:?usage: release-notes.sh <version> <folder>}"
dir="${2:?usage: release-notes.sh <version> <folder>}"
repo="$(repo_slug)"
base="https://github.com/$repo/releases/download/v$version"
cef_flavor="${CEF_FLAVOR:-official}"

# A table row for one system: row <system> <file name without extension>
# <extension> <label> [<extension> <label>]... Prints nothing when none of
# the files is there.
row() {
  local system="$1" name="$2" links="" file
  shift 2
  while (($#)); do
    file="$name.$1"
    if [[ -f $dir/$file ]]; then links="$links${links:+, }[$2]($base/$file)"; fi
    shift 2
  done
  if [[ -n $links ]]; then printf '| %s | %s |\n' "$system" "$links"; fi
}

mac="$(
  row "macOS 13 or newer, Apple silicon" "Doxaiz-$version-macos-aarch64" dmg "disk image" zip zip
  row "macOS 13 or newer, Intel" "Doxaiz-$version-macos-x86_64" dmg "disk image" zip zip
)"
linux="$(
  row "Linux x86_64" "Doxaiz-$version-linux-x86_64" AppImage AppImage tar.gz tarball
  row "Linux aarch64" "Doxaiz-$version-linux-aarch64" AppImage AppImage tar.gz tarball
)"
# The installer and the zip differ in more than their extension.
windows=""
for arch in x86_64 aarch64; do
  links=""
  if [[ -f $dir/Doxaiz-$version-windows-$arch-setup.exe ]]; then
    links="[installer]($base/Doxaiz-$version-windows-$arch-setup.exe)"
  fi
  if [[ -f $dir/Doxaiz-$version-windows-$arch.zip ]]; then
    links="$links${links:+, }[zip]($base/Doxaiz-$version-windows-$arch.zip)"
  fi
  if [[ -n $links ]]; then
    windows="$windows${windows:+$'\n'}| Windows 10 or newer, $arch | $links |"
  fi
done
[[ -n $mac$linux$windows ]] || die "no packages of version $version in $dir"

# The CEF build used for this package. Read both pins from their scripts so a
# CEF update cannot leave the release notes describing another binary.
if [[ $cef_flavor == official ]]; then
  cef="$(sed -n "s/^CEF_VERSION='\\(.*\\)'$/\\1/p" "$ROOT/scripts/cef-official.sh")"
  cef_release='official'
  [[ $cef == *+chromium-* ]] || die "no CEF build pinned in scripts/cef-official.sh"
elif [[ $cef_flavor == magnetite ]]; then
  cef="$(sed -n 's/^NAME="cef_binary_\(.*\)"$/\1/p' "$ROOT/scripts/cef.sh")"
  cef_release="$(sed -n 's/^RELEASE=//p' "$ROOT/scripts/cef.sh")"
  [[ $cef == *+chromium-* && -n $cef_release ]] || die "no CEF build pinned in scripts/cef.sh"
else
  die "CEF_FLAVOR must be magnetite or official, not $cef_flavor"
fi

printf '## Install\n\n| System | Packages |\n| --- | --- |\n'
if [[ -n $mac ]]; then printf '%s\n' "$mac"; fi
if [[ -n $linux ]]; then printf '%s\n' "$linux"; fi
if [[ -n $windows ]]; then printf '%s\n' "$windows"; fi
echo
if [[ -n $mac ]]; then
  echo "**macOS:** open the disk image and drag Doxaiz to Applications, or unpack the zip and move \`Doxaiz.app\` there. Signed and notarized when Apple release credentials are configured."
fi
if [[ -n $linux ]]; then
  echo "**Linux:** RPM and DEB packages are not currently provided. The AppImage is one file: make it executable and start it (it needs user namespaces for Chromium's sandbox); its built-in updater is inactive until Doxaiz has a signed update channel. Homebrew installs the AppImage with an entry in your app launcher: \`brew install --cask ${repo%%/*}/doxaiz/doxaiz\`. The tarball: unpack it and follow its \`README.md\` for the sandbox setup."
fi
if [[ -n $windows ]]; then
  echo "**Windows:** install Doxaiz for this user or all users. Automatic updates are not configured in this build. The installer is not signed yet, so Windows may show a security warning. The zip is a portable copy: unpack it and start \`magnetite.exe\`."
fi
echo
echo "\`SHA256SUMS\` lists the checksums of all packages."
echo
if [[ $cef_flavor == official ]]; then
  echo "Built on Chromium ${cef#*+chromium-} (CEF ${cef%%+*}, [official CEF distribution](https://cef-builds.spotifycdn.com/index.html)). The official route is selected as the unpatched distribution intended to omit bundled proprietary H.264/AAC/HEVC software codecs and the H.264 encoder; the real CI audit finds codec-related strings and does not confirm omission or capability, so verify the actual archive and CREDITS.html. The official and Magnetite pins are independent; review security fixes through the current release bound before a stable release. This is not legal or patent clearance."
else
  echo "Built on Chromium ${cef#*+chromium-} (CEF ${cef%%+*}, [Magnetite's CEF build $cef_release](https://github.com/magnetite-browser/magnetite-cef/releases/tag/$cef_release))."
fi
