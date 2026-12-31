#!/usr/bin/env bash
# Fetch the pinned official CEF binary distribution for the fallback. The
# route is intended to omit the proprietary H.264/AAC/HEVC software codecs and
# Magnetite's CEF patches; inspect the real archive to confirm its codec set.
#
#   scripts/cef-official.sh DIR
#
# The result has the same layout as scripts/cef.sh and can be used as
# CEF_PATH. The archive stays in DIR/archive so a cached build does not
# download it again. This is a technical codec choice, not a legal clearance:
# CEF/Chromium notices and corresponding-source duties still apply.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# Keep this full version and the hashes together. A CEF update also requires
# reviewing the pinned cef-rs bindings (ADR-0001); do not replace this with
# the newest archive from the CDN.
CEF_VERSION='156.0.31+ge603d97+chromium-156.0.8078.100'
NAME="cef_binary_${CEF_VERSION}"
BASE_URL='https://cef-builds.spotifycdn.com'

case ${1:-} in
  "" | -h | --help) sed -n '/^set -euo/q; 2,$p' "$0"; exit 0 ;;
esac
case "$(host_os)-$(host_arch)" in
  macos-aarch64)
    ARCHIVE="${NAME}_macosarm64_minimal.tar.bz2"
    SHA256=1bd39ff38db20baa5b52768919d6599aafb4aacbc7fd192458496749a0630ee8
    ;;
  macos-x86_64)
    ARCHIVE="${NAME}_macosx64_minimal.tar.bz2"
    SHA256=58ffeec9beff9f0f57cca19fa950674f9756c1b28ba595129ba613806633b6fa
    ;;
  linux-x86_64)
    ARCHIVE="${NAME}_linux64_minimal.tar.bz2"
    SHA256=a6c3452c47f344f9f125c71dfc9d8965149bac7c8df1e23ffd80442a28ce1b62
    ;;
  linux-aarch64)
    ARCHIVE="${NAME}_linuxarm64_minimal.tar.bz2"
    SHA256=6c6898a58a11733ba097b5b850aff38287d0df17e4d9b9209ceff47eba087cd3
    ;;
  windows-x86_64)
    ARCHIVE="${NAME}_windows64_minimal.tar.bz2"
    SHA256=c691636862b5f6bab05e76d77bd1b57799659552a25a5bc8b7eaa365de6e63fd
    ;;
  *) die "the pinned official CEF archives cover macOS, Linux on x86_64 and arm64, and Windows on x86_64 only" ;;
esac

# The CEF version the Rust bindings are made for: "156.7.0+156.0.31" ->
# 156.0.31. The full official version is pinned above, rather than selecting
# whatever happens to be first for that short version in the CDN index.
wanted="$(grep -A1 '^name = "cef-dll-sys"$' "$ROOT/Cargo.lock" | sed -n 's/^version = ".*+\(.*\)"$/\1/p')"
[[ ${ARCHIVE#cef_binary_} == "$wanted+"* ]] ||
  die "Cargo.lock wants CEF $wanted, the official pin is $CEF_VERSION: review the bindings and this script together"

mkdir -p "$1/archive"
dir="$(cd "$1" && pwd)"
archive="$dir/archive/$ARCHIVE"

if [[ ! -f $archive || $(sha256_of "$archive") != "$SHA256" ]]; then
  log "downloading official CEF $CEF_VERSION"
  # In a URL the "+" of the archive name must be escaped. The SHA-256 is
  # pinned here; the sidecar is only a way to obtain it, not a trust anchor.
  curl -fsSL --retry 5 -o "$archive" "$BASE_URL/${ARCHIVE//+/%2B}" >&2
  [[ $(sha256_of "$archive") == "$SHA256" ]] || die "the downloaded official CEF archive has the wrong SHA-256"
fi

check_layout() {
  # Fail closed on an incomplete layout or a Magnetite patch marker. The
  # archive hash was checked above; codec contents still need inspection.
  [[ ! -e $dir/magnetite-patches.txt ]] || die "the official CEF archive unexpectedly contains Magnetite patches"
  grep -qF "#define CEF_VERSION \"$CEF_VERSION\"" "$dir/include/cef_version.h" ||
    die "the unpacked CEF version does not match $CEF_VERSION"
  [[ -f $dir/CREDITS.html && -f $dir/CMakeLists.txt && -d $dir/cmake && -d $dir/libcef_dll ]] ||
    die "the official CEF layout is incomplete (notices or wrapper files are missing)"
  case $(host_os) in
    macos)
      [[ -d "$dir/Chromium Embedded Framework.framework" ]] ||
        die "the official macOS CEF framework is missing"
      # cef-dll-sys keeps macOS resources inside the framework. Only
      # Linux and Windows have a separate Resources directory to flatten.
      [[ -d "$dir/Chromium Embedded Framework.framework/Resources" ]] ||
        die "the official macOS CEF framework Resources directory is missing"
      ;;
    linux | windows)
      [[ -d $dir/locales ]] ||
        die "the official CEF layout is incomplete (locales are missing)"
      ;;
  esac
  case $(host_os) in
    linux) [[ -f $dir/libcef.so ]] || die "the official Linux CEF library is missing" ;;
    windows) [[ -f $dir/libcef.dll ]] || die "the official Windows CEF library is missing" ;;
  esac
}

# Unpacked already, from this very archive and name?
if grep -qF "\"$SHA256\"" "$dir/archive.json" 2>/dev/null &&
  grep -qF "\"name\": \"$ARCHIVE\"" "$dir/archive.json" 2>/dev/null; then
  check_layout
  printf '%s\n' "$dir"
  exit 0
fi

log "unpacking official CEF $CEF_VERSION"
unpacked="$dir/archive/${ARCHIVE%.tar.bz2}"
rm -rf "$unpacked"
tar -xjf "$archive" -C "$dir/archive"
# Match the layout cef-dll-sys makes of a download: the runtime next to the
# files the C++ wrapper library is built from. On macOS the runtime is the
# framework; on Linux and Windows it is Release plus Resources.
if [[ $(host_os) == macos ]]; then
  runtime=("$unpacked/Release/Chromium Embedded Framework.framework")
else
  runtime=("$unpacked"/Release/* "$unpacked"/Resources/*)
fi
for item in "${runtime[@]}" "$unpacked"/{CMakeLists.txt,cmake,include,libcef_dll,CREDITS.html}; do
  rm -rf "${dir:?}/$(basename "$item")"
  mv "$item" "$dir/"
done
rm -rf "$unpacked"

check_layout

# What cef-dll-sys writes for a download (it reads the version from the name
# and wants all three fields), plus the hash this script knows the archive by.
cat >"$dir/archive.json" <<EOF
{
  "type": "minimal",
  "name": "$ARCHIVE",
  "sha1": "$(sha1_of "$archive")",
  "sha256": "$SHA256"
}
EOF
printf '%s\n' "$dir"
