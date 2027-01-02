# Licence compatibility of Magnetite

- Checked: 2026-11-07 (CEF 156.0.15, Chromium 156.0.8078.80, lockfiles as
  committed then).
- Scope: everything Magnetite ships or depends on, checked against Magnetite's
  own licence, the EUPL-1.2 (`LICENSE`, decision in `docs/adr/0006-license.md`).
- Generated inventory: `THIRD_PARTY_NOTICES.md`
  (`python3 tools/third-party-notices.py`; CI runs it with `--check`).

This is an engineering review, not legal advice.

Verification status: the real CI `cef-archive-audit` run `51975157656`
downloaded all five pinned official binary archives, verified their SHA-256
values and layouts, preserved each `CREDITS.html`, and recorded native
codec-related strings. It found H.264/AAC/HEVC and H.264-encoder-related
strings on every platform, so the intended omission is **not confirmed**. The
API mirror was inspected; the full artifact ZIP could not be fetched in this
sandbox because its Azure redirect is blocked. String matches are evidence for
review, not proof of codec capability or absence. The Chromium source archive
and corresponding-source access have not been downloaded or verified here.
Legal/patent review and manual codec tests remain open. `CEF-BUILD.txt`
identifies the selected input; it does not prove its codec set. See
[`docs/development/official-cef-review.md`](../development/official-cef-review.md).

## CEF flavours and the 2026-12-24 distribution policy

There are now two explicitly supported CEF inputs; they are not interchangeable:

- **Magnetite** (`scripts/cef.sh`): CEF 156.0.31 / Chromium 156.0.8078.147,
  with `proprietary_codecs=true`, `ffmpeg_branding=Chrome` and Magnetite's
  patches. The already published `v0.1.0` prerelease belongs to this flavour.
- **Official** (`scripts/cef-official.sh`, and the `official` CI/release
  mode): the pinned official CEF 156.0.31 / Chromium 156.0.8078.100
  distribution, selected as the unpatched fallback intended to omit the
  bundled H.264/AAC/HEVC software decoders and H.264 encoder. The full archive
  names and SHA-256 values are in the script. The real CI audit found
  codec-related native strings and `CREDITS.html` mentions, so it does not
  confirm omission; manual capability and legal review remain necessary. This
  policy is intended to avoid those specific proprietary components in future
  Doxaiz packages. It is an
  engineering decision, **not legal or patent clearance** and not a determination
  of distribution or licensing obligations; it does not change the already
  published `v0.1.0` assets. The historical `v0.1.0` source record is preserved
  separately in `THIRD_PARTY_NOTICES.md`.

The official and Magnetite archives have the same CEF short version and CEF
commit, but different Chromium patch versions and different functionality.
In particular, official Chromium is older than the Magnetite pin; it
is **not security-equivalent**. Before a stable official-flavour release,
review the missing Chromium fixes and either update to a separately reviewed
newer CEF/bindings pair or provide equivalent fixes. `scripts/cef-pin.sh`
updates only the Magnetite pin, not the official one.
The pinned `cef-rs` bindings are expected to match the CEF C API; CI must build
and test both flavours. The official flavour is a reduced-compatibility
fallback, not a drop-in replacement for Magnetite's patched CEF: extension
Manifest V2 and tab/window behaviour, native Wayland, and other patch-dependent
functions need separate checks. Linux falls back to XWayland when the official
CEF is used.

For every package, `CEF-BUILD.txt` (written by `scripts/build.sh`) records the
actual archive, full version and patch presence. `CREDITS.html` must be the one
from that same archive. The licence and corresponding-source duties below apply
to both flavours; removing H.264/AAC/HEVC does not remove LGPL, MPL, notice or
source obligations, and it does not make every other codec patent-free.

## Verdict

For the Magnetite flavour described below, nothing found is incompatible with
publishing Magnetite's source and binaries under the EUPL-1.2. Everything
compiled into our own binaries is permissive, except the ad blocker's `adblock`
crate (MPL-2.0, copyleft per file only; the notices say where its source is).
The other copyleft code we ship (LGPL, MPL, APSL) lives inside the CEF library,
which keeps its own licences, and in one data file of the ad blocker
(GPL-3.0, "Ad blocker's scriptlets"). That flavour uses Magnetite's CEF build,
with public changes ("CEF and Chromium"). This is not a verdict for
every possible CEF binary or a substitute for legal review of the official
flavour's exact archive.

Compatible does not mean free of duties. Two things must be done before the
first binary release:

1. **Ship the notice files in every package** (checklist below).
   `THIRD_PARTY_NOTICES.md` contains the full MIT, BSD, ISC, Apache and MPL
   texts with their copyright lines. `CEF-BUILD.txt` identifies the exact CEF
   input; `CREDITS.html` must come from that same input.
2. **Corresponding source for the LGPL and MPL code in the CEF library**
   (FFmpeg, Blink's WebKit code, libusb, symphonia, Eigen, hunspell and
   others).
   `THIRD_PARTY_NOTICES.md` names the exact upstream source and makes a
   three-year written offer. To honour that offer, keep a copy of that source
   (see "CEF source"). Hosting it next to the downloads is cleaner, and
   FFmpeg asks for it.

## The rules we apply

- **Permissive code may go into an EUPL work.** The Commission's EUPL FAQ:
  "All permissive licences are inbound compatible (Apache, MIT, BSD)". Their
  conditions (keep the notices, include the licence text) stay with that code.
  The Joinup compatibility matrix marks MIT, BSD and Apache as OK to
  incorporate and to link statically or dynamically.
- **Copyleft clause** (EUPL Art. 5): copies and derivative works go out under
  the EUPL, and we may not add terms that restrict it. Respecting a
  dependency's own notice and patent terms does not restrict the EUPL. The
  Commission says these conditions "are not 'added' by the EUPL licensor and
  are in line with the EUPL requirements" (compatibility matrix).
- **Compatibility clause** (Art. 5 and its appendix): a derivative work that
  combines EUPL code with code under a listed licence may go out under that
  licence: GPL-2.0/3.0, AGPL-3.0, OSL-2.1/3.0, EPL-1.0, CeCILL-2.0/2.1,
  MPL-2.0, LGPL-2.1/3.0, CC BY-SA 3.0 (not software), EUPL-1.1, LiLiQ-R/R+.
  This is why `deny.toml` keeps GPL, LGPL and AGPL out of our own binaries:
  one such crate would push the whole combined binary towards that licence.
  We do not need the clause today, because no copyleft code is compiled into
  our binaries.
- **Linking is not merging.** The EUPL leaves the derivative-work threshold to
  national copyright law (Art. 1, "Derivative Works"). The Commission's FAQ
  says "linking two independent works for ensuring their interoperability is
  authorised regardless of their licence". The FAQ also says "the simple action
  of 'linking' does not merge functional codes". The CEF library is loaded at
  run time and keeps its own licences. That also holds though we build it
  ourselves: the library stays a separate work,
  and, for the Magnetite flavour, our changes to it are public in
  magnetite-cef.
- **Source and notices** (Art. 3, 5 and 11): with every copy we include the
  EUPL text and the notices. With binaries we give the source or "indicate
  a repository where the Source Code is easily and freely accessible", in a
  notice after the copyright notice. The download page carries the legally
  required information about the licensor (Art. 11).

## Rust crates

Licence expressions come from `cargo metadata`. Shipped crates come from
`cargo tree -e normal,no-proc-macro` for macOS, Windows and Linux on x86-64
and arm64 (`TARGETS` in the script). `cargo deny check licenses` passes.

| Binary | Crates | Licences |
|---|---|---|
| `magnetite` and `magnetite-helper` (one crate, same dependencies) | 185 | 112 MIT/Apache dual, 22 MIT, 15 Unicode-3.0 (ICU4X), 3 BSD-3-Clause, 3 ISC, 3 CC0-1.0, 2 Apache-2.0, 2 BSD-3-Clause/Apache dual, 1 Zlib, 1 MPL-2.0 (`adblock`), 1 CDLA-Permissive-2.0 (`webpki-roots`), 2 AND expressions of ISC, Apache-2.0, MIT and BSD-3-Clause (`aws-lc-rs`, `aws-lc-sys`), 1 `(MIT OR Apache-2.0) AND Unicode-3.0`, 17 others offering MIT |
| `magnetite-import` (not distributed today) | 23 | all MIT or MIT/Apache dual; a subset of the app's crates |

Platform-only crates: `objc2*`, `block2` and `libloading` on macOS;
`windows-sys` and friends on Windows. Their licences are in the same table.

**OR expressions.** Where MIT is one of the options, we use MIT. It has the
shortest notice duty, and the notices file copies only the MIT text. That
covers `MIT OR Apache-2.0`, `Zlib OR Apache-2.0 OR MIT`, `0BSD OR …`,
`Unlicense OR MIT`, `Apache-2.0 OR ISC OR MIT` (`rustls`) and, for build tools,
`… OR LGPL-2.1-or-later` (`r-efi`) and `Apache-2.0 WITH LLVM-exception OR …`.
`moxcms` and `pxfm` (`BSD-3-Clause OR Apache-2.0`) ship both texts; either
option works. AND expressions ship every text.

**Verdicts.**

| Licence | Verdict | Duty |
|---|---|---|
| MIT, ISC, BSD-3-Clause, Zlib | compatible with obligations | keep copyright line and licence text with binaries |
| Apache-2.0 (`flatbuffers`, `gethostname`, AWS-LC code in `aws-lc-sys`) | compatible with obligations | licence copy; keep notices; ship NOTICE files (none of our crates has one). The patent clause only ends the patent licence of someone who sues over patents in that code. That is a condition on the recipient, not a restriction on the EUPL. |
| Unicode-3.0 (ICU4X, `unicode-normalization`) | compatible with obligations | notice "with all copies … or in associated Documentation" |
| CDLA-Permissive-2.0 (`webpki-roots`, Mozilla's CA list) | compatible with obligations | data licence: share "the text of this agreement with the shared Data" (§2.1); results of using the data are unrestricted (§3.1) |
| CC0-1.0 (`bip39`, `bitcoin_hashes`, `hex-conservative`) | compatible | none |
| MPL-2.0 (`adblock`) | compatible with obligations | name where its source is (crates.io), MPL-2.0 §3.2; `THIRD_PARTY_NOTICES.md` does |
| GPL, LGPL, AGPL | denied by `deny.toml` | policy confirmed; no change needed |

**Rust standard library.** It is compiled into every Rust binary: MIT OR
Apache-2.0, plus a few bundled crates under permissive licences. Its own
notice file, `COPYRIGHT-library.html`, comes with the `rustc` toolchain
component and must ship with our binaries.

**CEF's C++ wrapper.** `cef-dll-sys` compiles CEF's `libcef_dll_wrapper`
(BSD-3-Clause) into our binaries. The CEF notice is therefore needed for our
own binaries too. `THIRD_PARTY_NOTICES.md` has it.

**Apple SDK bindings.** The `objc2-*` framework crates are generated from
Apple's SDK headers. Their maintainer notes that the Xcode licence is unclear
about this. Every Rust macOS app has the same situation, and the crates carry
only interface declarations. Low risk, no action.

**Not distributed.** Build scripts and tools (`cc`, `cmake`, `download-cef`,
`tar`, `bzip2`/`libbz2-rs-sys` under bzip2-1.0.6, `zlib-rs`, `indicatif`),
proc macros (`serde_derive`, `syn`, `thiserror-impl`, …), dev-dependencies
(`tower`, `http-body-util`, tokio `test-util`) and `bundle-cef-app`. They
carry MIT, Apache-2.0, BSD-3-Clause, Zlib, Unicode-3.0 and bzip2-1.0.6, all
permissive. Proc macros only run at compile time. The code they generate is
boilerplate, and those crates are permissive anyway. No duties.

## npm packages (`crates/ui/web`)

Vite builds the sidebar into `dist/`. `scripts/bundle.sh` copies it into the
app.

| Package | Licence | In the bundle | Verdict |
|---|---|---|---|
| react, react-dom, scheduler | MIT (Meta) | yes | compatible with obligations |
| lucide-react (icons) | ISC; icons derived from Feather are MIT (Cole Bemis) | yes | compatible with obligations; both texts are in its licence file, copied into the notices |
| tailwindcss | MIT | generated CSS (preflight and utilities) | compatible with obligations |
| vite | MIT | the module preload polyfill | compatible with obligations; only Vite's own MIT part applies, not the bundled-dependency list in its `LICENSE.md` |
| @types/react, csstype | MIT | no, types only | listed because pnpm counts them as production |
| typescript, baseline-browser-mapping, detect-libc | Apache-2.0 | no | build only |
| lightningcss | MPL-2.0 | no | build only; the CSS it produces is not MPL code |
| caniuse-lite | CC-BY-4.0 | no | build-time data for browserslist |
| ~70 others (Babel, Rollup, esbuild, PostCSS, …) | MIT, ISC, BSD-3-Clause | no | build only |

The bundle keeps short `@license` comments (React, Lucide, Tailwind). They
are not enough on their own. The full texts ship in `THIRD_PARTY_NOTICES.md`.

## CEF and Chromium

We ship a CEF binary distribution: the CEF library and its files next to it.
On Windows these are `libcef.dll`, `chrome_elf.dll`, `d3dcompiler_47.dll`,
`dxcompiler.dll`, `vk_swiftshader.dll` and `vulkan-1.dll`. On Linux they are
`libcef.so`, `libvk_swiftshader.so` and `libvulkan.so.1`. On macOS they are
inside `Chromium Embedded Framework.framework`. Every platform also ships the
`.pak` files, `icudtl.dat` and the V8 snapshot. `CEF-BUILD.txt` identifies
which of the two inputs was used; the `CREDITS.html` shipped with the package
must be from that same archive.

The **Magnetite** input is built from the official sources in
[magnetite-cef](https://github.com/magnetite-browser/magnetite-cef). It differs
from the official build in two ways, both public there with the build script:
the H.264, AAC and HEVC decoders and the H.264 encoder are on
(`proprietary_codecs`, `ffmpeg_branding=Chrome`), and CEF carries Magnetite's
patches (`patches/`). The **Official** input is the unmodified official CEF
archive pinned by `scripts/cef-official.sh`; it is intended to have neither
those proprietary software codecs nor Magnetite's patches. The real CI archive
audit found codec-related native strings and preserves `CREDITS.html` evidence,
but does not confirm omission or capability; manual codec-capability and legal
review must still confirm the shipped result. This is a technical distribution
choice, not a claim that all patent or licence questions are settled.

For the licences this changes two things:

- The Magnetite CEF library is not "unmodified": we built and changed it, so
  its corresponding source includes the magnetite-cef commit, build arguments
  and patches. The official CEF library is unmodified, but its exact
  Chromium/CEF source versions still have to be supplied as described below.
- In the Magnetite flavour FFmpeg is built with more decoders. Its licence
  stays LGPL-2.1-or-later: Chromium's FFmpeg configuration has no GPL parts
  with either branding. **Open for that flavour: patents.** H.264, AAC and
  HEVC are covered by patent pools whose terms are separate from any copyright
  licence. Whether Magnetite needs licences from them is not decided here.
  The official flavour is intended to omit those bundled software components,
  but the real audit found codec-related strings, so verify the actual archive
  rather than assuming omission. It does not decide the status of
  operating-system decoders, Widevine or other codecs.

- **CEF**: BSD-3-Clause. CEF's licence is not in `CREDITS.html`, and
  `export-cef-dir` does not copy `LICENSE.txt`. Our notices file carries it,
  checked against upstream `LICENSE.txt`.
- **Chromium**: BSD-3-Clause, plus 492 third-party components in
  `CREDITS.html`. Chromium lists only components whose `Shipped` field is
  "yes" there. The file covers all platforms. Chromium's own policy allows
  permissive and "reciprocal" (MPL-1.1, APSL-2.0) code. "Restricted" code
  (LGPL, GPL) needs case-by-case approval.

What `CREDITS.html` (the macOS arm64 **Magnetite** distribution inspected in
the earlier review) contains, by licence type. "Compiled in" was checked with
`strings` on the macOS framework. This table is not a substitute for scanning
the official 156.0.8078.100 archive: each official package must carry and be
checked against its own `CREDITS.html`.

| Component | Licence | Where | Verdict |
|---|---|---|---|
| ~470 components (V8, Skia, ICU, ANGLE, SwiftShader, Vulkan loader, libvpx, dav1d, …) | BSD, MIT, Apache-2.0, ISC, Unicode, zlib and similar | compiled in | compatible with obligations: notices (`CREDITS.html`) |
| FFmpeg | LGPL-2.1-or-later. Chromium's `README.chromium` for its FFmpeg lists LGPL-2.1 and permissive licences, no GPL | compiled into the CEF library (`FFmpegDemuxer`, `Lavf` strings) | compatible with obligations (below) |
| WebKit code in Blink | LGPL-2.0-or-later / LGPL-2.1, and BSD | compiled in | compatible with obligations (below) |
| libusbx | LGPL-2.1-or-later | compiled in on macOS (`org.libusb.device-hotplug`) | compatible with obligations (below) |
| symphonia (Rust audio decoders) | MPL-2.0 | compiled in (`symphonia_audio_decoder.cc`) | compatible with obligations: source availability |
| Eigen, axe-core, NSPR, Mozilla Windows cert code | MPL-2.0 | inside CEF, some on one platform only | compatible with obligations: source availability |
| hunspell, Mozilla PSM, `url_parse` | MPL-1.1, or MPL/GPL/LGPL tri-licence | inside CEF (hunspell seen in the macOS framework) | compatible with obligations: source availability |
| CF, Darwin, xnu (`apple_apsl`) | APSL-2.0 | macOS | compatible with obligations: licence copy; Apple's and Google's changes are public |
| JSZip | MIT or GPL-3.0, MIT applies | inside CEF | compatible with obligations |
| GTK, libsecret, speech-dispatcher, brlapi, v4l-utils, plasma-wayland-protocols | LGPL | Linux: headers and run-time loading of the user's system libraries, not copies | compatible |
| liblouis (Braille), Android NDK, hyphenation patterns | LGPL-3.0 / various | ChromeOS or Android only | not relevant |
| ScreenAI | various | downloaded by Chromium on demand, like Widevine | not distributed by us |
| UnRAR | freeware: free use and redistribution, but its source may not be used to re-create RAR compression | not found in the macOS framework | **unclear, low risk.** Not open source, but its restriction binds only someone who reuses the UnRAR source. It does not touch our code. Re-check on Windows and Linux. |

**What redistributing the unmodified official CEF library requires** (and what
still applies to the modified Magnetite library, with its patches added to the
source set).

1. Ship CEF's licence (in `THIRD_PARTY_NOTICES.md`) and `CREDITS.html`, which
   holds every component's licence text, including LGPL, MPL and APSL.
2. **LGPL.** The CEF library is "a work that uses the Library", with FFmpeg,
   the WebKit code and libusb linked into it (LGPL-2.1 §5–6). Distributing it
   needs:
   - prominent notice that the library is used and is under the LGPL, plus a
     copy of the licence;
   - terms that permit modification and reverse engineering. The EUPL and
     the BSD licences of CEF and Chromium do;
   - the corresponding source, by one of: shipping it with the binary
     (§6a), a written offer valid at least three years (§6c), or "equivalent
     access to copy" from the place that offers the binary (§6d). FFmpeg's
     checklist asks for the last one: "Host the FFmpeg source code on the
     same webserver as the binary you are distributing". It also asks for a
     line in the About box: "This software uses libraries from the FFmpeg
     project under the LGPLv2.1".

   Relinking is not a problem. All of CEF and Chromium is open source, so a
   user can rebuild the library with a changed FFmpeg. FFmpeg is
   LGPL-2.1-or-later, so we use 2.1, which has no "installation information"
   rule (LGPLv3 has one). Code signing and notarisation are therefore fine.
3. **MPL** (1.1 and 2.0): tell recipients how to get the source of the MPL
   files "by reasonable means", for no more than the cost of distribution
   (MPL-2.0 §3.2). The upstream links plus the offer cover this.
4. **APSL-2.0**: include the licence (in `CREDITS.html`). We make no changes.

**CEF source — select it using `CEF-BUILD.txt`, not by assumption.**

- **Official flavour:** the CDN names Chromium 156.0.8078.100 source at
  <https://cef-builds.spotifycdn.com/chromium-156.0.8078.100.tar.xz>; its
  `.sha256` sidecar reports
  `ec557cdd082118113f5afcabc0edb6219ccd98a61250bc1fe07a5ed74bc442d4`.
  This checkout checked the sidecar, not the downloaded source archive, so the
  archive still needs verification before it is used as a corresponding-source
  copy. The CEF commit is
  `e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5`
  (<https://github.com/chromiumembedded/cef/tree/e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5>).
  The official binary has no Magnetite patches. Keep the complete source
  checkout (including the dependencies needed to rebuild it) or provide
  equivalent stable access for at least three years after the last
  distribution; the public links and hash identify the source but do not by
  themselves provide that access.
- **Magnetite flavour:** Chromium 156.0.8078.147
  (<https://chromium.googlesource.com/chromium/src/+/refs/tags/156.0.8078.147>),
  the same CEF commit, and magnetite-cef commit
  `9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d` for release `156.0.31-21`,
  including its build script, arguments and patches. Google's official
  tarballs were checked for `commondatastorage.googleapis.com/chromium-browser-official/`,
  but none was available for this Chromium version (checked 2026-12-09). For a
  version without one, pack a full checkout of the tag (`gclient sync`, with
  all of its DEPS) ourselves. GitHub release files must stay under 2 GiB, so
  the full tarball cannot be a release asset.

For either flavour, the corresponding source must include what turns that
source into the shipped library. Options, simplest first:

- **A. Written offer plus a private archive.** Already in
  `THIRD_PARTY_NOTICES.md`. For each CEF version we ship, keep the Chromium
  tarball and a CEF source archive (`git archive e603d97`) for at least
  three years after we last ship that version. For the Magnetite CEF, keep
  with them the magnetite-cef commit (its build script and changes to CEF).
- **B. Host the source next to the downloads.** Put the same files on the
  download host. Use EU object storage, or split them into GitHub release
  assets under 2 GiB. This meets §6(d) and FFmpeg's checklist. The offer can
  stay.

Recommendation: use the public official source links for the official
flavour; use A now and B once a release pipeline exists for the Magnetite
flavour. Update the version, commit and links in `THIRD_PARTY_NOTICES.md`
with every CEF update.

**Windows extras.** `d3dcompiler_47.dll` is Microsoft's. Microsoft's Windows
SDK REDIST list allows redistributing it. It is not open source and not in
`CREDITS.html`. Chromium loads it as a separate system component, so the EUPL
does not reach it. `dxcompiler.dll` is the DirectX Shader Compiler (NCSA, in
`CREDITS.html`). Not checked locally: whether the Windows distribution also
contains `dxil.dll` (a Microsoft binary). Check when unpacking it.
`magnetite.exe` itself needs the MSVC runtime. Prefer
`-C target-feature=+crt-static` over shipping `vcruntime140.dll`. That DLL
would be Microsoft "Distributable Code" with its own terms.

**Linux packaging.** CEF ships no LGPL system libraries. Chromium loads GTK,
NSS and similar from the user's system. Keep it that way: use `.deb`, `.rpm`
or Flatpak with declared dependencies or a runtime. An AppImage that bundles
system libraries would take on each library's notice and source duties, so
ours holds the tarball's files and nothing more.

**AppImage runtime.** Every AppImage starts with AppImage's runtime
(`AppImage/type2-runtime`, MIT), a separate program that mounts the rest of
the file. We ship its release binary unchanged, pinned by SHA-256 in
`scripts/linux-appimage.sh`. It is statically linked with a patched libfuse
(LGPL-2.1) and with squashfuse, zstd, zlib, mimalloc and musl (BSD, Zlib,
MIT). It is not linked with Magnetite, so the LGPL reaches the runtime
alone. Its duties are met by `APPIMAGE_RUNTIME.md` in the AppImage
(`packaging/linux/appimage-runtime.md`): the notices, the source at the
pinned tag with the libfuse patch, and how to replace the runtime. The
LGPL's text is in `CREDITS.html`. Check that file when the pin changes.

## Sync server

The sync server (`magnetite-sync`) and its container image are released from
their own repository, magnetite-browser/magnetite-sync, with their own
`LICENSE`, `THIRD_PARTY_NOTICES.md` and image licence files. The analysis
there follows the same policy (`deny.toml`): no GPL or LGPL code.

## Assets

- **Lucide icons**: in the JS bundle through `lucide-react`. ISC, plus MIT for
  icons derived from Feather. Covered by the generated texts.
- **Fonts**: none shipped. The UI uses system fonts (`-apple-system`,
  `system-ui`).
- **App icon and logo** (master `packaging/icons/doxaiz-1024.png`, rendered
  into `crates/app/resources/mac/doxaiz.icns` and the other platform icons):
  original Doxaiz artwork supplied for this project. It replaces the inherited
  Magnetite iron-ring icon; no Magnetite logo or wordmark is used. The source
  and rendered assets are part of this EUPL-1.2 repository; the EUPL grants no
  trademark rights in the Doxaiz name or mark.
- **`InfoPlist.strings`**, `devtools_menu.js`, `media_hook.js`: our own code.

## Ad blocker's scriptlets

Every package carries a folder `scriptlets/` with three files
(`scripts/scriptlets.sh` makes it):

- `scriptlets.json`: the scriptlets of
  [uBlock Origin](https://github.com/gorhill/uBlock), GPL-3.0, from the
  release pinned in the script. Each scriptlet is one JavaScript function,
  taken unchanged as text.
- `LICENSE.txt`: the GPL-3.0, uBlock Origin's own copy.
- `README.txt`: what the file is, the repository and commit it is from, the
  copyright holders.

Why this does not make Magnetite a GPL work:

- Nothing of the file is compiled into our binaries or linked with them.
  The ad blocker reads it at run time as data and hands the scriptlets a
  filter list asks for to Chromium, which runs them in the web page, next
  to the page's own scripts. Magnetite runs without the file (a run from
  the checkout has none); the file works with any program that reads
  adblock-rust's resource format.
- The two are separate works distributed together. The GPL calls that an
  aggregate and leaves the other works' licences alone (GPL-3.0 section 5,
  last paragraph); the EUPL's copyleft covers derivative works of
  Magnetite, which the file is not.
- `deny.toml` still keeps GPL code out of what is compiled: the file is not
  a crate and never passes through cargo.

Duties, met by the folder itself: the licence text goes along (section 4),
the file is the source in its preferred form (section 6: JavaScript
functions as text, with the commit they are from), and no term of ours
restricts it.

This reading has not been checked by a lawyer.

The filter lists are not distributed by us: each user's copy is downloaded
from its publisher.

## CI and tools (used, not distributed)

No duties, because none of these is distributed:
`actions/checkout`, `dtolnay/rust-toolchain`, `pnpm/action-setup`,
`actions/setup-node` (MIT), `Swatinem/rust-cache` (LGPL-3.0),
`EmbarkStudios/cargo-deny-action` and cargo-deny (Apache-2.0 / MIT OR
Apache-2.0), `bundle-cef-app` (Apache-2.0 OR MIT), plus cargo, rustc, Node,
pnpm and Python.

## Obligations checklist per artefact

Source files for packaging:

| File | Where it comes from |
|---|---|
| `LICENSE` | repository root (EUPL-1.2 text) |
| `THIRD_PARTY_NOTICES.md` | repository root. Run `python3 tools/third-party-notices.py --check` first. |
| `CREDITS.html` | `$CEF_PATH/CREDITS.html` of the CEF distribution for **that platform and architecture** (`download-cef` or `scripts/cef-official.sh` moves it there) |
| `COPYRIGHT-library.html` | `$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html` of the toolchain that built the binary (part of the `rustc` component, also in the `rust` Docker image) |
| `CEF-BUILD.txt` | generated by `scripts/build.sh` from the actual `archive.json` and `include/cef_version.h`; records archive, versions and patch presence |

**macOS app** (`Doxaiz.app`, DMG or zip):

- [ ] `Contents/Resources/LICENSE`
- [ ] `Contents/Resources/THIRD_PARTY_NOTICES.md`
- [ ] `Contents/Resources/CREDITS.html`
- [ ] `Contents/Resources/COPYRIGHT-library.html`
- [ ] `Contents/Resources/CEF-BUILD.txt`
- [ ] `Contents/Resources/scriptlets/` with `scriptlets.json`, `LICENSE.txt`
      and `README.txt` ("Ad blocker's scriptlets")
- [ ] CEF framework as its actual archive has it (re-signing is fine): the
      Magnetite release pinned in `scripts/cef.sh`, or the official archive
      pinned in `scripts/cef-official.sh`, as `CEF-BUILD.txt` records
- [ ] Legal/patent review for the shipped CEF flavour, including H.264, AAC
      and HEVC where present; the official flavour's omission is not clearance
- [ ] `NSHumanReadableCopyright` (`English.lproj/InfoPlist.strings`):
      "© 2026 the Magnetite contributors. Licensed under the EUPL-1.2."
- [ ] An About or licences page in the app. It shows the copyright line,
      "Licensed under the EUPL", the source repository URL (EUPL Art. 3), and
      "This software uses libraries from the FFmpeg project under the
      LGPLv2.1". It links to the notice files above, or to `chrome://credits`
      and `chrome://license`.

**Windows build** (installer or zip):

- [ ] Next to `magnetite.exe`: `LICENSE.txt` (copy of `LICENSE`),
      `THIRD_PARTY_NOTICES.md`, `CREDITS.html` (Windows CEF distribution),
      `COPYRIGHT-library.html`, `CEF-BUILD.txt`
- [ ] The folder `scriptlets` next to `magnetite.exe`, with its three files
- [ ] CEF files as their actual archive has them, including `d3dcompiler_47.dll`
      and `dxcompiler.dll`. If `dxil.dll` is present, add it to the notices.
- [ ] CEF from the flavour recorded in `CEF-BUILD.txt`: the Magnetite release
      pinned in `scripts/cef.sh` (`magnetite-patches.txt` next to `libcef.dll`)
      or the official archive pinned in `scripts/cef-official.sh`
- [ ] MSVC runtime: static (`+crt-static`), or Microsoft's redistribution terms
      for `vcruntime140.dll`
- [ ] Version resource `LegalCopyright`: "© 2026 the Magnetite contributors,
      EUPL-1.2"
- [ ] Same About page as macOS

**Linux build**:

- [ ] Tarball: the five files at the top level, next to the binary, and the
      folder `scriptlets` with its three files (the `.deb` and `.rpm` carry
      it in `/opt/magnetite/`)
- [ ] `.deb`/`.rpm`: the five files in `/usr/share/doc/magnetite/`. For
      `.deb`, also a `copyright` file there that names EUPL-1.2 and points to
      the notices.
- [ ] AppImage: the five files and `scriptlets` at the top level, as in the
      tarball, plus `APPIMAGE_RUNTIME.md` for its runtime
- [ ] Flatpak: the five files in `/app/share/licenses/<app-id>/`
- [ ] No bundled system libraries (GTK, NSS, …). If any are bundled, add
      their notices and sources.
- [ ] CEF from the flavour recorded in `CEF-BUILD.txt`: the Magnetite release
      pinned in `scripts/cef.sh` (`magnetite-patches.txt` next to `libcef.so`)
      or the official archive pinned in `scripts/cef-official.sh`
- [ ] Same About page as macOS

**Source repository (GitHub)**:

- [x] `LICENSE` (EUPL-1.2), `THIRD_PARTY_NOTICES.md`, this document
- [x] Files adapted from cef-rs and CEF keep their notices (table in
      `THIRD_PARTY_NOTICES.md`)
- [x] Real repository URL in `Cargo.toml`
      (`https://github.com/magnetite-browser/magnetite`)
- [x] CI runs `python3 tools/third-party-notices.py --check` next to
      `cargo deny check` (`scripts/test.sh notices`, macOS job)
- [x] `scripts/cef-official.sh` pins the official CEF archive and SHA-256;
      this is a reproducibility check, not a legal clearance
- [ ] `SPDX-License-Identifier: EUPL-1.2` headers (ADR-0006 follow-up,
      helpful, not required)
- The repository does not contain crates, npm packages or CEF; users fetch
  them. So the repository carries no third-party binary duties.

**Release / download page** (every app release):

- [ ] Licensor information as the applicable law requires (EUPL Art. 11),
      for example an imprint
- [ ] Licence (EUPL-1.2) and a link to the source at the release tag
- [ ] FFmpeg line: "This software uses code of FFmpeg licensed under the
      LGPLv2.1", with a link to the CEF/Chromium source (FFmpeg checklist)
- [ ] The exact CEF flavour/version and the corresponding source links are
      stated; `CEF-BUILD.txt` is present in the package
- [ ] The CEF source archive for the shipped CEF version is kept (option A),
      hosted (option B), or provided through stable equivalent public access
- [ ] Legal/patent review remains open until separately completed; an
      official-codec build is not represented as cleared

## Adding or updating dependencies

- `cargo deny check` must pass. GPL, LGPL and AGPL stay out of our binaries.
- Run `python3 tools/third-party-notices.py`. If it stops with "ships no
  licence file", add the crate to `NO_LICENCE_FILE` with the copyright line
  and text from its repository.
- A shipped MPL-2.0 crate also needs a line in `THIRD_PARTY_NOTICES.md` saying
  where its source is.
- A new npm production dependency ends up in the bundle. Check that its
  licence is permissive.
- A CEF update changes `CREDITS.html`. Re-run the licence scan on the actual
  archive (look for new LGPL, GPL or non-open-source entries) and update the
  version, commit, archive hashes and source links. Review `cef-rs` bindings
  and Magnetite patches together (ADR-0001); update both CEF pin scripts when
  the supported flavour changes.

## Sources

- EUPL-1.2 text (`LICENSE`): Art. 1, 3, 5, 11 and the appendix. Commission
  Implementing Decision (EU) 2017/863.
- EUPL FAQ, Interoperable Europe portal:
  <https://interoperable-europe.ec.europa.eu/collection/eupl/faqs>
- Matrix of EUPL compatible open source licences:
  <https://interoperable-europe.ec.europa.eu/collection/eupl/matrix-eupl-compatible-open-source-licences>
- GNU LGPL v2.1: <https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html>
- FFmpeg licence and compliance checklist: <https://ffmpeg.org/legal.html>
- Mozilla Public License 2.0, §3.2–3.3: <https://www.mozilla.org/MPL/2.0/>
- Apache License 2.0, §4: <https://www.apache.org/licenses/LICENSE-2.0>
- CDLA-Permissive-2.0: <https://cdla.dev/permissive-2-0/>
- Unicode License v3: <https://www.unicode.org/license.txt>
- CEF licence: <https://bitbucket.org/chromiumembedded/cef/raw/master/LICENSE.txt>
- Official CEF archive index and checksum sidecars (the exact archive names
  and hashes are pinned in `scripts/cef-official.sh`):
  <https://cef-builds.spotifycdn.com/index.json> and
  <https://cef-builds.spotifycdn.com/cef_binary_156.0.31%2Bge603d97%2Bchromium-156.0.8078.100_linux64_minimal.tar.bz2.sha256>
- CEF's explanation of proprietary codecs and patent portfolio licensing:
  <https://github.com/chromiumembedded/cef/issues/3559>
- Official Chromium 156.0.8078.100 source archive and its checksum sidecar
  (the archive itself was not downloaded during this review):
  <https://cef-builds.spotifycdn.com/chromium-156.0.8078.100.tar.xz> and
  <https://cef-builds.spotifycdn.com/chromium-156.0.8078.100.tar.xz.sha256>
- CEF redistribution lists:
  <https://github.com/chromiumembedded/cef/blob/master/tools/distrib/win/README.redistrib.txt>,
  <https://github.com/chromiumembedded/cef/blob/master/tools/distrib/linux/README.redistrib.txt>
- Chromium third-party licence policy:
  <https://chromium.googlesource.com/chromium/src/+/main/docs/adding_to_third_party.md>
- Chromium `CREDITS.html` from
  `cef_binary_156.0.15+gcf671c0+chromium-156.0.8078.80_macosarm64_minimal`
- Microsoft Windows SDK redistributable files:
  <https://learn.microsoft.com/en-us/legal/windows-sdk/redist>
- Docker `debian` image licence note:
  <https://github.com/docker-library/docs/blob/master/debian/README.md>; package
  list and licences:
  <https://github.com/docker-library/repo-info/blob/master/repos/debian/local/bookworm-slim.md>
- Chromium's FFmpeg metadata:
  <https://chromium.googlesource.com/chromium/third_party/ffmpeg/+/refs/heads/master/README.chromium>
- GitHub release limits:
  <https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases>
- objc2 licensing note: <https://github.com/madsmtm/objc2/blob/main/LICENSE.md>
