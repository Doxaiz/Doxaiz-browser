#!/usr/bin/env bash
# RPM and DEB packaging is intentionally paused for Doxaiz.
#
# The inherited package definitions still use Magnetite's package name,
# install paths, command, repository URL and signing key. Building or
# publishing them could overwrite an existing Magnetite installation or
# trust Magnetite's package feed. Do not re-enable this until Doxaiz has
# isolated package/install identities and its own reviewed signing/update
# infrastructure. See docs/adr/0011-linux-packages.md.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

if [[ ${1:-} == -h || ${1:-} == --help ]]; then
  sed -n '1,10p' "$0"
  exit 0
fi

die "RPM/DEB packaging is paused: the inherited Linux package identities and repository are not safe for Doxaiz releases (see docs/adr/0011-linux-packages.md)"
