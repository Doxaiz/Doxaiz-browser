# Official CEF Chromium security delta

Evidence date: 2026-12-24 UTC. This is a source-history triage, not a
vulnerability scan of a CEF binary and not a release approval.

## Pins and release bounds

The repository pins remain independent and unchanged:

- Official CEF: `156.0.31+ge603d97+chromium-156.0.8078.100`.
- Magnetite CEF: `156.0.31-21`, Chromium `156.0.8078.147`.

The [Chrome Releases Extended Stable post from December 17, 2026](https://chromereleases.googleblog.com/2026/12/extended-stable-update-for-desktop_01884818848.html)
says that Extended Stable Windows/Mac was updated to `156.0.8078.159` and lists
17 security fixes. That is the official release bound used for this map. The
Chromium repository also has newer tags through `156.0.8078.160`; a tag is not
proof that a corresponding Chrome or CEF release was published.

Read-only GitHub comparisons report:

| Comparison | Ahead | Behind | Total commits |
|---|---:|---:|---:|
| `156.0.8078.100...156.0.8078.147` | 449 | 0 | 449 |
| `156.0.8078.100...156.0.8078.159` | 623 | 0 | 623 |
| `156.0.8078.100...156.0.8078.160` | 625 | 0 | 625 |
| `156.0.8078.147...156.0.8078.159` | 174 | 0 | 174 |
| `156.0.8078.147...156.0.8078.160` | 176 | 0 | 176 |

Thus the official `.100` is not security-equivalent to either the Magnetite
`.147` pin or the later `.159` release bound. These counts are not counts of
security fixes. In a separate membership check, all 18 bug/commit pairs (17
unique branch SHAs) occur in `.147...159`, and none occurs in `.100...147`.
Thus the candidate branch commits are in the `.147...159` comparison rather
than the `.100...147` comparison; this does not rule out an independent CEF
backport or prove anything about archive contents.

## Magnetite build and patch evidence

The public [Magnetite release `156.0.31-21`](https://github.com/magnetite-browser/magnetite-cef/releases/tag/156.0.31-21)
is built from commit [`9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d`](https://github.com/magnetite-browser/magnetite-cef/commit/9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d)
and its release body names Chromium `156.0.8078.147`. Its five `args.gn`
blocks each contain `proprietary_codecs=true`, `ffmpeg_branding="Chrome"`, and
`enable_widevine=true`. These are upstream build metadata, not independent
proof of archive contents, usable codec capability, or patent clearance.

GitHub API asset digest values for all five `.tar.bz2` archives match the
SHA-256 pins in `scripts/cef.sh`. This verifies metadata consistency only; no
archive bytes were downloaded or attestations reverified in this review. The
base [`CHROMIUM_BUILD_COMPATIBILITY.txt`](https://github.com/magnetite-browser/magnetite-cef/blob/9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d/CHROMIUM_BUILD_COMPATIBILITY.txt)
still names Chromium `.100`, while the release build metadata names `.147`;
these source inputs must be reviewed together rather than treated as equivalent.
Newer upstream releases (`156.0.31-22` to `-25`, the last based on Chromium
`156.0.8078.152`, and the Chromium 160 line `160.1.0-9`) exist but are outside
this review and are not adopted; pin updates
would need their own patch, archive, and security revalidation. The M156 tag
`.160` below is `156.0.8078.160`, not Chromium milestone 160.

At that commit, [`patch/patch.cfg`](https://github.com/magnetite-browser/magnetite-cef/blob/9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d/patch/patch.cfg)
contains 131 patch entries, including 13 with a `magnetite_` prefix (for
example extension, window, Wayland, and X11 changes). A read-only comparison
with CEF commit `e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5` found:

- all 118 CEF configuration entries are retained with identical name, path,
  and condition fields, and Magnetite adds 13 entries;
- all 119 patch files common to the two source trees have identical Git blob
  IDs, while Magnetite has 13 additional `magnetite_*.patch` files;
- `chrome_browser_privacy_1119417.patch` is present in both trees with the
  same blob (`48aea7d36123833f9f3b4382e4b0abe36e28f1a9`), and neither
  `patch.cfg` names that entry. It is therefore not a Magnetite-only delta;
  this wording does not claim that an unconfigured file was applied.

A separate syntax-only check ran `git apply -p0 --stat` on each of the 132
patch files; all 132 parsed. The default `-p1` parsed 127 and rejected five
path-relative patches, so `-p0` is the relevant check for this CEF patch
format. This did not check patch context against Chromium sources or apply
anything; a full source tree and build are still required.

This is a source-tree comparison, not a complete security/backport review or
proof of what is in a binary archive. The 13 custom patches were inspected at
source level; security-relevant behavior changes include extension Manifest
V2 handling, screen capture, WebAuthn keychain grouping, conditional
cross-build CDM/RLZ args, and extension window/tab APIs. In particular,
`magnetite_cross_host_args` is conditioned on `MAGNETITE_TARGET_PLATFORM` and
changes `media/media_options.gni` and `rlz/buildflags/buildflags.gni`; it is
not a global CDM change. These changes are not mapped to the candidate CVE
fixes by this comparison, and the full review remains open. In particular,
`magnetite_extension_manifest_v2` explicitly keeps legacy extensions enabled
(and optionally unpacked extensions enabled), while the extension tab/window
patches change extension-visible window and tab behavior. The WebAuthn patch
selects a keychain access group from the running app's signed identity, and
`magnetite_window_share` changes the macOS capture path. These behaviors need
targeted extension, Touch ID/WebAuthn, and screen-recording tests; they are
not candidate CVE fixes and are not safety proof by themselves.

The common Windows sandbox patch also needs an explicit runtime gate. At both
source pins, the configured [`win_sandbox_3210`](https://github.com/chromiumembedded/cef/blob/e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5/patch/patches/win_sandbox_3210.patch)
patch is byte-identical; it is not a Magnetite-only addition. Its
`SandboxWin::StartSandboxedProcess` path calls `LaunchWithoutSandbox` and
returns `SBOX_ALL_OK` when `g_broker_services` is null. CEF's
[`CefMainRunner::ContentMainInitialize`](https://github.com/chromiumembedded/cef/blob/e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5/libcef/browser/main_runner.cc)
sets `no_sandbox=true` when the Windows sandbox-info pointer is null. This is
an intentional disabled-sandbox path, not proof of a bypass in a correctly
initialized package. It does mean that missing broker initialization must not
be treated as a successful sandbox check.

Doxaiz's normal Rust configuration enables the `sandbox` feature, and its
Windows package uses CEF `bootstrap.exe` with `magnetite.dll`
(`crates/engine/Cargo.toml`, `crates/windows/src/lib.rs`, and
`scripts/build.sh`). A plain Windows `cargo build` entry point does not pass
that bootstrap information. Packaged and plain development launches therefore
need separate treatment; no Windows runtime test was performed in this review.

The X11 commit [`9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d`](https://github.com/magnetite-browser/magnetite-cef/commit/9832ab133e9a95e7bb9c5d6bea4a6ee7ee3f264d)
adds `magnetite_x11_keep_mapped.patch`, a `patch.cfg` entry, a CEF
`window_view.cc` hook, and a `BUILD.gn` dependency. The old blob IDs of the
patch's three Chromium target files match the corresponding files at Chromium
`.100`, `.147`, and `.159`, and `git apply --check -p0` succeeded against the
fetched source files for each of those tags. This verifies patch context for
those files only. Magnetite's `window_view.cc` and `BUILD.gn` also differ from
upstream CEF `e603d97`, so their context is not identical; this does not
establish that the X11 change is present in an official CEF archive or that a
full build succeeds.

## Method and limits

I fetched the public compare commits for `.100...159` (623 commits) and matched
the 17 bug IDs listed by the official `.159` post against `Bug:`/`Fixed:`
trailers in their messages. A match below is a **candidate source mapping**:
it shows that a commit in the compare range mentions the same bug ID. It does
not by itself prove that the commit is the complete CVE fix, that all related
patches are present, or that a particular CEF archive contains the change.

One bug, `591811902` / `CVE-2026-153232`, had no matching public commit message
in this Chromium range. A separate Dawn submodule-history search found a
candidate and exact cherry-picks described below. Those establish source-pin
inclusion for the later M156 and Stable `.107` tags, not CEF-archive contents
or completeness of the CVE fix. Some commits mention more than one bug and
therefore appear in more than one row.

### Official metadata for `591811902`

The [official CVE record for CVE-2026-153232](https://www.cve.org/CVERecord?id=CVE-2026-153232)
(Chrome CNA, updated 2026-12-15) describes a Tint buffer overflow in Google
Chrome prior to `159.0.8154.107`, with CWE-122 and High Chromium severity. It
references Chromium bug `591811902`. The [Chrome Stable post from December 15,
2026](https://chromereleases.googleblog.com/2026/12/stable-channel-update-for-desktop_0515809033.html)
announces `159.0.8154.107/.108` for Windows/macOS and `159.0.8154.107` for
Linux, with 236 security fixes, and lists this bug/CVE as a High buffer overflow
in Tint. Its linked changelog range begins at `159.0.8154.59`.

These sources provide Chrome release context, not a Chromium commit mapping or
a CEF patch/backport. They do not prove whether either pinned CEF archive
contains the vulnerable code or its fix. The bug tracker page was not publicly
accessible without sign-in. The unreviewed
[GHSA-hc4h-7r9g-rhgj](https://github.com/advisories/GHSA-hc4h-7r9g-rhgj)
record likewise supplies no known source-code mapping or affected/patched
version and is not used as fix evidence. The separate Dawn section below
provides source-pin evidence, not CEF-binary verification.

A second read-only check compared the public GitHub tags
`159.0.8154.59...159.0.8154.107`: 845 unique commits were retrieved, and
neither `591811902` nor `CVE-2026-153232` occurs in their commit messages.
This is another negative search result, not proof that the fix is absent:
restricted bug IDs and cherry-picks can omit identifiers, and a source tag
comparison does not inspect a CEF binary. The Chromium-only scan therefore
remains negative; the Dawn source pins are checked separately below.

### Dawn/Tint candidate for `591811902`

The public [`google/dawn` commit `572233b5c523f6ffd9c0062029f8ebb2be2af0cb`](https://dawn.googlesource.com/dawn/+/572233b5c523f6ffd9c0062029f8ebb2be2af0cb)
(December 4, 2026) has the trailer `Fixed: 591811902`. Its 22-file diff adds an
optional Tint SPIR-V transform and a Vulkan/Mesa driver workaround for matrix
multiplication. This is a **candidate source mapping in Dawn**, not a
Chromium commit in the 845-commit scan and not proof of a complete CVE fix.

The authoritative Dawn Gitiles history and the Chromium DEPS pins provide
exact backport evidence, not just dates. The DEPS values were read from the
Chromium tag contents; the Dawn commit, tree, and log pages are linked below.

| Chromium reference | Pinned Dawn revision | Source result |
|---|---|---|
| M156 `.100` | `8bc8ddaf2862f417b8b4e3ffc016adcc8f37ac04` | The `src/tint/lang/spirv/writer/raise/` listing omits the transform files; the `.100`→`.147` log has twelve commits and no subject for this fix. |
| M156 `.147` | `7a16c1cf6ddce2569e1db8efee7db9cf9269aff3` | The same directory listing omits the transform files. |
| M156 `.159` and `.160` | [`6987b361e971a3bb1af25b2c6580192ad5944204`](https://dawn.googlesource.com/dawn/+/6987b361e971a3bb1af25b2c6580192ad5944204) | This is the M156 cherry-pick of `572233b5c523…`, names `Fixed: 591811902`, and contains the transform source/header with the main candidate's blob IDs (`1711f713e8be…` and `10bfdd508ac7…`). |
| Stable `.59` | `8630c3c627c4b76719efac8be0824cb43b26d1c3` | The directory listing omits the transform files; this pin predates the M159 cherry-pick. |
| Stable `.107` | [`0628d9c29036aa59b0a6a27b9586ae8bf5340719`](https://dawn.googlesource.com/dawn/+/0628d9c29036aa59b0a6a27b9586ae8bf5340719) | The tree contains transform blob `1711f713e8be…`. |

For M156, the Gitiles log from the `.147` Dawn pin `7a16c1cf6ddc…` to
`6987b361e971…` has six commits, with the `6987b361e971…` cherry-pick at the
tip. For Stable, the log from the main candidate to `0628d9c29036…` lists M159
cherry-pick
[`46ad51eec7db9fcff20120fd9c4641c755e8e21a`](https://dawn.googlesource.com/dawn/+/46ad51eec7db9fcff20120fd9c4641c755e8e21a),
which explicitly names `572233b5c523…` and `Fixed: 591811902`. These are
direct **source-pin** results for the later M156 and Stable `.107` tags, through
cherry-picks rather than the original main-branch SHA. They do not prove that
this driver-specific workaround is the complete CVE fix, that CEF builds Dawn
or WebGPU, or that either pinned CEF archive contains an independent backport.

Earlier explicit memory-safety examples in the `.100...147` history include
[`6e4c3363e151`](https://github.com/chromium/chromium/commit/6e4c3363e15139627bfa4a80e9bd1e845f1cd954)
(UAF in `ContextualSearchboxHandler` and `ComposeboxHandler`),
[`40f4ceebfa6f`](https://github.com/chromium/chromium/commit/40f4ceebfa6f7b8b139bc0e133059de5fe454408)
(UAF in `MediaKeySession::OnSessionKeysChange`), and
[`b7901201626c`](https://github.com/chromium/chromium/commit/b7901201626c904f37c640588087cb20e13dbf0a)
(out-of-bounds marker reads). They are examples, not a complete CVE mapping.

## Candidate map for `.100...159`

| Bug | Severity | CVE | Candidate commit(s) with the bug ID |
|---|---|---|---|
| 589815779 | Critical | CVE-2026-155242 | [6b3324ecd7f3](https://github.com/chromium/chromium/commit/6b3324ecd7f315b404bf5f08a662db85942cdc9c) |
| 565681453 | High | CVE-2026-121185 | [f12f9da6cd48](https://github.com/chromium/chromium/commit/f12f9da6cd4809a98eda9b856a8f53787c314e1e) |
| 571284298 | High | CVE-2026-130982 | [792aa348a45e](https://github.com/chromium/chromium/commit/792aa348a45e45d6cec588c9af6438ec6c95d05b) |
| 590484050 | High | CVE-2026-153128 | [2a1c79ea03c5](https://github.com/chromium/chromium/commit/2a1c79ea03c58124799bbcc7cc8de634e35b7423) |
| 591811902 | High | CVE-2026-153232 | No Chromium commit-message match; Dawn [main candidate `572233b5c523`](https://dawn.googlesource.com/dawn/+/572233b5c523f6ffd9c0062029f8ebb2be2af0cb), [M156 backport `6987b361e971`](https://dawn.googlesource.com/dawn/+/6987b361e971a3bb1af25b2c6580192ad5944204), and [Stable `.107` backport `46ad51eec7db`](https://dawn.googlesource.com/dawn/+/46ad51eec7db9fcff20120fd9c4641c755e8e21a) (see above) |
| 590196548 | High | CVE-2026-153233 | [9e066abcbc93](https://github.com/chromium/chromium/commit/9e066abcbc934303c1d0fa4c157010075c73560f) |
| 578678239 | High | CVE-2026-153311 | [f83c1d99615a](https://github.com/chromium/chromium/commit/f83c1d99615a2df415592f95813f826ef99e2fab) |
| 576203568 | High | CVE-2026-155244 | [c63077fadef1](https://github.com/chromium/chromium/commit/c63077fadef13227670cdd4ebb4e7ab47e9697bc) |
| 588924711 | High | CVE-2026-155247 | [4eb6bafd4758](https://github.com/chromium/chromium/commit/4eb6bafd4758e18ef518f2c2451591a16a4712ed) |
| 589455408 | High | CVE-2026-155248 | [1fa1b8b79679](https://github.com/chromium/chromium/commit/1fa1b8b79679016b6c56c89b8c814b784e016257); [32c70caa51b1](https://github.com/chromium/chromium/commit/32c70caa51b140d57b5139445f921a5528651102) |
| 590196187 | High | CVE-2026-155250 | [3467014d7f98](https://github.com/chromium/chromium/commit/3467014d7f98d5aa267d483c110bad3b80ef4140) |
| 590196556 | High | CVE-2026-155251 | [3f0d8d319c4a](https://github.com/chromium/chromium/commit/3f0d8d319c4a2d786fc9a23ad0c852bd4fc0edd0) |
| 590435429 | High | CVE-2026-155252 | [c0255f783696](https://github.com/chromium/chromium/commit/c0255f783696e82c7dc399534f2487d4a6e33d3f); [ea4cc69c2091](https://github.com/chromium/chromium/commit/ea4cc69c2091874b13d1c048cff9fb4de3ce92f2) |
| 595879738 | High | CVE-2026-155255 | [cabfd9f86d24](https://github.com/chromium/chromium/commit/cabfd9f86d24cac5d80b14fe5922086df8517f4d) |
| 593904839 | Medium | CVE-2026-155256 | [3951a35b7584](https://github.com/chromium/chromium/commit/3951a35b7584cbbc90aea58c499cad62c265dd8c) |
| 555547989 | Low | CVE-2026-121189 | [e29e2cf3647d](https://github.com/chromium/chromium/commit/e29e2cf3647da38d0d8fcf5988d4e19dd13cb9e7) |
| 553349383 | Low | CVE-2026-155257 | [ea4cc69c2091](https://github.com/chromium/chromium/commit/ea4cc69c2091874b13d1c048cff9fb4de3ce92f2) |

Sixteen of the 17 bug IDs have at least one Chromium commit candidate in this
public source map; the remaining bug has the separate Dawn candidates and exact
backports described above. This is not a claim that any of these CVEs are fixed
in CEF.

Candidate-link verification: all 18 Chromium bug/commit pairs in the table
(17 unique Chromium SHAs, excluding the separate Dawn candidates/backports) were retrieved
from the GitHub commit API, each commit message contains its associated bug ID,
and every Chromium SHA is present in the 623-commit `.100...159` comparison.
Each branch commit also names one original commit;
all 17 original SHAs were retrieved, with matching subjects after removing the
branch `[M156]` prefix and with the associated bug IDs present. This verifies
candidate links, trailers, range membership, and cherry-pick linkage only. It
does not by itself establish semantic equivalence, CEF build arguments, or
binary contents; the patch comparison below narrows, but does not close, the
review.

### Candidate patch reconstruction and semantic comparison

I fetched the exact parent and commit contents for all 17 branch/original
pairs. Reconstructing each GitHub API diff and applying it to the fetched
parent files succeeded for all 17 branch commits and all 17 original commits.
For the branch commits, `git apply --check` also passed 17/17 against those
exact parent files. Applying the patches reproduced all 60 branch file
instances and all 62 original file instances byte-for-byte against the
fetched GitHub contents. This validates the patch/parent/commit relationship
and source context, not a full Chromium checkout, compilation, or runtime
behavior.

The added/removed-line comparison found 16 differing file instances: seven
production files and nine test files. The production differences are:

| Candidate | Observed difference | Bounded conclusion |
|---|---|---|
| `9e066abcbc93` / `af8d03a73995` (canvas2d) | Both versions stop holding `PaintCanvas` and the state reference across text measurement and re-fetch them afterwards. The M156 cherry-pick uses the older `IsTransformInvertible()`/`IsFilterUnresolved()`/`StateGetFilter()` path; the later original uses `ResolveFilterIfNeeded()`, which also handles `HasCSSFilterWithUrl()`. The history and tag files below explain the old path, but do not make the two surrounding implementations equivalent. | The core pointer/state re-fetch and three regression tests are present in both. The old filter call has a verified M156 backport; later origin-tainting hardening is separate. No build or focused test was run. |
| `c63077fadef1` / `70b45644a66d` (BackgroundFetch) | The non-GET resume/retry guard, final URL-chain/header refresh, and header clearing are present in both. The M156 parent’s `DownloadDriver::ResumeWithFactory` has two arguments, whereas the later original has four (initiator and isolation information); the branch uses the two-argument API. The branch also adds the null-response guard needed by its older `SetResult` implementation. | The signature and null-guard differences are explained by the fetched parent APIs. This is not a runtime equivalence or build result; the regression tests were not executed. |
| `cabfd9f86d24` / `bb1f9e3c8bbd` (WebAPK) | The typed-extra copying, sanitization, missing-URL handling, icon stripping, and fail-closed WebAPK checks are present in both. Both versions also make the share-data source and target alias `launchIntent` and extract the data before stripping it. The fetched M156 `WebAppLaunchHandler.java` nevertheless uses the older bundle-based verified-share-data implementation, while the later original parent already has the separate UUID/read-grant design from `cf922418c2f1` for bug `586074650`. | The core typed-extra fix is aligned, but verified-data storage and URI-grant behavior are not interchangeable. The M156 source does not establish the separate TWA hardening; this remains an independent security/build gate, especially because `.160` reverts the M156 commit. |
| `f83c1d99615a` / `f207b6aff045` (paint invalidation) | The invalidator change matches after `Style()`/`StyleRef()` normalization. The omitted `layout_object.cc` hunk depends on a helper introduced after the M156 branch base, as described above. | This supports an adapted invalidator backport on the older base, not runtime equivalence or proof that the later main-only hunk is needed. |

### Canvas2d history and tag follow-up

The old M156 filter path is explained by an existing backport, not by a
missing method in the cherry-pick. [`9c37eeeb427827d872706c7248b7c4cc29ef24cc`](https://github.com/chromium/chromium/commit/9c37eeeb427827d872706c7248b7c4cc29ef24cc)
is the M156 cherry-pick of main commit
[`6eb62304a89c3eefdf8f9a0d338027411fd7989d`](https://github.com/chromium/chromium/commit/6eb62304a89c3eefdf8f9a0d338027411fd7989d)
for bug `568831763`. That earlier change resolves an unresolved context filter
before acquiring `PaintCanvas` and the state reference. Read-only comparisons
show `9c37eeeb…` as an ancestor of the exact branch parent
`c0255f783696e82c7dc399534f2487d4a6e33d3f`; the comparison
`9c37eeeb…...c0255f783696…` reports `ahead`, with merge base `9c37eeeb…`.
The same commit is also an ancestor of tags `.147` and `.159`, and it occurs
in the `.100...147` history. This verifies the source of the old
`IsTransformInvertible()`/`IsFilterUnresolved()`/`StateGetFilter()` adaptation.

For the candidate file itself, the fetched `.159` and `.160`
`base_rendering_context_2d.cc` blobs are both `ab95b304b1b18a8a0fc633200e9b57a41ca382b4`,
identical to the file in branch commit `9e066abcbc93`; `.147` has blob
`ac508fe5b9570cb2a028cc1e33ae35f0d4efa030`. This is source-level evidence
that the candidate file is in `.159` and remains in `.160`; it is not a build
or test result.

The later main commit
[`61f0cbd93dd2433efb3f029828d0d2e692d0d51b`](https://github.com/chromium/chromium/commit/61f0cbd93dd2433efb3f029828d0d2e692d0d51b)
is separate: it addresses origin tainting across CSS `url()` filter resolution
for bugs `580863819` and `576610811`. It adds `UpdateStyleForFilterIfNeeded()`,
`HasCSSFilterWithUrl()`, and reapplication of taint after the layout update.
It is an ancestor of the original canvas parent `5fd8438b40cc…`, but not of
the M156 branch parent; the comparison with the
branch parent diverged at `c50edc4214d8…`. In the fetched `.147`, `.159`, and
`.160` copies of `canvas_2d_recorder_context.h`,
`canvas_rendering_context_2d.cc`, and `canvas_rendering_context_2d_state.h`,
there are no occurrences of `ResolveFilterIfNeeded`,
`UpdateStyleForFilterIfNeeded`, or `HasCSSFilterWithUrl`. Thus this later
hardening must not be silently assumed to be in M156. It is a separate
security-review item, not proof that the text-measurement fix for bug
`590196548` is incomplete.

Direct inspection of the fetched `.159` sources also confirms the ordering
described in `61f0cbd9…` as the cause of the taint/reset problem:
`drawImage()` and `drawMesh()` call `SetOriginTaintedByContent()` before
`Draw()`; `Draw()` resolves an unresolved filter through `StateGetFilter()`;
and `CanvasRenderingContext2DState::GetFilter()` calls
`Document::UpdateStyleAndLayout()` for a CSS URL before `ReResolveUrl()`.
The similar layer-filter/context-filter ordering exists in
`beginLayerImpl()`. This is source evidence for reviewing the corresponding
fix, not a runtime exploit test or proof of a particular CVE in a CEF binary.

As a patch feasibility control, reconstructing all six `61f0cbd9…` file patches
against its exact main parent passed **6/6**. Against the fetched `.159` files,
only **1/6** passed independently (`canvas_rendering_context_2d.h`, whose
single declaration hunk applies); the other five failed context checks. The
large surrounding API differences require a manual production adaptation,
described next; none of it has been compiled here.

A manual adaptation has now been prepared in a local, uncommitted working copy
rebuilt from the fetched M156 `.159` originals. A three-way merge (`.159` ours,
exact parent base, `61f0cbd9…` theirs) produced eight conflict hunks: recorder
`.cc` 3, recorder `.h` 1, rendering-context `.cc` 1, state `.cc` 1, and test
`.cc` 2. All were resolved following the reference ordering: the style/layout
update split into `UpdateStyleForFilterIfNeeded()`, taint decided before
resolution and re-applied afterwards via
`ResolveFilterAndEnsureOriginTaintedByContent()`, and `beginLayerImpl()`
building its filter effect only after `ResolveFilterIfNeeded()`. Because `.159`
predates the main-line filter refactor — the style update lived in
`CanvasRenderingContext2DState::GetFilter()` and neither
`HasCSSFilterWithUrl()` nor `ResolveFilterIfNeeded()` existed — the adaptation
needs a seventh file (`canvas_rendering_context_2d_state.h`, adding
`HasCSSFilterWithUrl()`) and moves the `UpdateStyleAndLayout()` call out of
`GetFilter()`. Recorded deviations from the reference text: `.159` `Draw()` has
no `resolve_filter` parameter, so its internal resolution routes through
`ResolveFilterIfNeeded()` and `drawImage()`/`drawMesh()` omit the
`/*resolve_filter=*/false` argument (pre-resolution makes the internal check a
no-op); the deferred `beginLayerImpl()` builder uses the `.159`
`FilterEffectBuilder` constructor without `is_in_canvas_subtree`; ported tests
use the `.159` `CreateContext(OpacityMode, …)` signature and add the `mesh_2d_*`
includes the `.159` test file lacks. `GetFilterForOffscreenCanvas()` is
untouched and offscreen contexts keep the default no-op style update. Static
validation passed: no conflict markers remain, symbol/call-site counts were
audited, the two new helper bodies match the reference exactly, brace balance
is preserved in all seven files, and the combined diff (7 files, +357/-35)
applies cleanly to the fetched `.159` originals and reproduces the working copy
exactly. This is still an **uncompiled, unexecuted experimental adaptation**:
no Blink/Chromium build or test run was possible here, so the eight new
`FilterReentrancy` tests and the existing canvas2d tests remain to be run before
this can close the canvas gate.

The cached commit-message histories for `.100...160` (625 commits), `.100...147`
(449), `.147...159` (174), and Stable (845) contain no commit naming bug
`580863819`, bug `576610811`, or the title `Preserve origin tainting across
filter resolution`. The related-looking M156 commit
[`00652a933dbb`](https://github.com/chromium/chromium/commit/00652a933dbbc3ce95104f14dcc0aba4161408b3)
is a different fix for bugs `581885400` and `595017196`, touching box-reflection
files rather than the canvas recorder paths. These bounded history checks do
not exclude an unlabelled equivalent implementation elsewhere.

Both candidate test patches add the same three font-reentrancy regression
tests: `ResizeToZeroDuringMeasurement`, `ResizeToNonZeroDuringMeasurement`,
and `StateRestoreDuringMeasurementCapturesUpdatedTransform`. The branch
adapts the older `URLLoader::LoadAsynchronously` signature and the older
web-frame/context test setup; those are expected base-era differences. The
tests were not executed here.

The other production files with patch-text differences have identical
added/removed lines; their differences are hunk coordinates, context, or
base-era spelling/API context. That is a textual comparison result, not a
proof of runtime equivalence. No full Chromium build or candidate regression
test was run in this review.

A file-list comparison (not patch equivalence) found 15 of 17 branch/original
pairs with identical file lists. Two differences required source and ancestry
review:

- [`f83c1d99615a`](https://github.com/chromium/chromium/commit/f83c1d99615a2df415592f95813f826ef99e2fab)
  versus original [`f207b6aff045`](https://github.com/chromium/chromium/commit/f207b6aff04553429fb64b38276169d199bdfaae):
  the branch file list omits
  `third_party/blink/renderer/core/layout/layout_object.cc`. The omitted
  original hunk adds mask/clip-path checks to
  `InvisibleBeforeAndAfterStyleChange`. Exact parent/commit blobs show that
  the branch `layout_object.cc` is unchanged (`ed6375d80497552f8553061944203bac98cee56d`)
  and has no such helper, while the original parent has it. The helper was
  introduced by [`1e10300698bb`](https://github.com/chromium/chromium/commit/1e10300698bb39303fbdda41151fdeaf0e60fda9)
  after the M156 branch base [`c50edc4214d8`](https://github.com/chromium/chromium/commit/c50edc4214d81e4f944c3415d55104a49e46d214);
  the branch parent diverged at that base. This explains the omitted file and
  means the file-list difference alone is not evidence of an incomplete fix.
  The original and branch invalidator patches are identical after normalizing
  hunk headers and the branch-era `Style()`/`StyleRef()` spelling, and their
  two added regression tests match. This supports an adapted backport of the
  invalidator portion on the older base; it does not establish runtime
  equivalence or prove that the later main-only style-change hunk is needed
  on M156. Build and test execution remain open.
- [`cabfd9f86d24`](https://github.com/chromium/chromium/commit/cabfd9f86d24cac5d80b14fe5922086df8517f4d)
  versus original [`bb1f9e3c8bbd`](https://github.com/chromium/chromium/commit/bb1f9e3c8bbddc6d0ad0eabeaa283f8adac88a86):
  the branch file list omits
  `chrome/android/javatests/src/org/chromium/chrome/browser/webapps/WebApkIntegrationTest.java`.
  Exact parent files show that the original parent has the cross-UID integration-test
  harness, while the branch parent has a different, much smaller test version without
  it; the branch commit adds adapted tests to `WebappLauncherActivityTest.java`.
  The core patches for `WebappIntentUtils.java`, `WebappActivity.java`, and
  `WebApkIntentDataProviderFactory.java` match after hunk-header normalization.
  Other production files differ in verified-share token/read-grant code and
  surrounding APIs; these observed branch differences must be reviewed as
  branch adaptations, not assumed to be equivalent. The omitted integration
  test is a test-design difference, not proof of missing production coverage.
  No Android build or test
  was run here. `cabfd9f86d24` is also the commit reverted in `.160`.

These observations do not prove incomplete fixes or runtime equivalence; they
identify the related changes and branch adaptations that still require build,
test, and release review.

### TWA follow-up and `.160` source state

The separate TWA commit
[`686644055d8269`](https://github.com/chromium/chromium/commit/686644055d82698b5cf9d308832f86582d854715)
addresses bug `586074650`, not the WebAPK candidate's bug `595879738` or the
Tint bug `591811902`. It stores verified share/file data in process memory and
uses UUID tokens. Its main-line counterpart is
[`cf922418c2f1`](https://github.com/chromium/chromium/commit/cf922418c2f10e46f0d9c16a83426445326ecfea),
which also names `Fixed: 586074650`. A read-only comparison reports that
`cf922418c2f1` is an ancestor of the original WebAPK parent
`f02818ad9bea`; this explains why that later parent has the token/read-grant
implementation. The `686644055d8269` commit is explicitly an **`[M159]`
cherry-pick for `refs/branch-heads/8154`**, not an M156 backport. It is not an
ancestor of M156 `.159`/`.160`, while it is an ancestor of Chrome Stable `.107`
(`.107` is two commits ahead). None of these facts maps the TWA change
to the Tint CVE or proves CEF archive contents.

The main commit's own description is security-relevant, not merely a storage
refactor: it says the old `EXTRA_VERIFIED_*` values were trusted solely because
launcher activities removed them, and identifies both a missed-removal path and
Android 10–12L Bundle reserialization as failure modes. Its solution uses
process-local maps, single-use UUID tokens, and fail-closed handling of a token
that is missing from the map. This explains why the later original WebAPK
parent and the M156 parent are not semantically interchangeable.

Read-only comparisons of `cf922418c2f1` with Chromium `.147`, `.159`, and
`.160` all report `diverged`, with merge base `c50edc4214d8…`; the main TWA
commit is therefore not an ancestor of those M156 tags. The fetched `.159`
`WebAppLaunchHandler.java` still contains the bundle extra and has zero
occurrences of `EXTRA_VERIFIED_SHARE_DATA_TOKEN`, `UUID`,
`detachShareUriReadGrants`, or `stashVerifiedShareData`; `.147` and `.160`
have the same old-design markers. This does not exclude an independent
equivalent implementation elsewhere, but no such implementation was found in
the reviewed files. It does establish that the separate TWA fix cannot be
assumed present in these M156 source pins.

For the WebAPK candidate itself, the shared typed-extra changes and the
alias/extract-before-strip adjustment are aligned. The remaining difference is
substantive: M156's `copyShareDataPermissionsForWebApk` returns `void` and
stores a verified bundle, whereas the later original returns whether grants
were attached, stores a token, and can forward `ClipData`/URI read grants with
a retry fallback. That requires Android build and cross-UID runtime review; it
is not a formatting difference and is not, by itself, proof that bug
`595879738` was fixed incorrectly.

As a backport feasibility check, I fetched the seven files changed by
`cf922418c2f1` at its exact main parent and at M156 `.147`, `.159`, and `.160`,
then ran `git apply --check` separately for each file's patch. The exact main
parent control passed **7/7**. The M156 results were **3/7** for `.147`,
**2/7** for `.159`, and **3/7** for `.160`. `WebAppLaunchHandler.java` and the
three related test files failed in every M156 tag; `.159` also failed
`WebappLauncherActivity.java` because the WebAPK candidate has already changed
that file. The first handler failure is an import/context mismatch (the M156
file lacks imports such as `android.os.UserHandle` and
`androidx.browser.customtabs.TrustedWebUtils` expected by the main patch).
These are synthetic, file-level context checks using only the fetched target
files, not a full-tree apply or build. They show that the main TWA patch is not
a drop-in M156 backport and requires a manual, combined adaptation and tests.

The M159 cherry-pick `686644055d8269` is a more relevant adaptation reference.
I fetched its exact parent and commit contents and reconstructed all seven file
patches: the exact-parent apply passed **7/7**, and all seven reconstructed
outputs matched the fetched commit files. This validates the patch/parent
relationship, not compilation. Applying that patch separately to the fetched
M156 target files gave **4/7** total context passes on `.147`, **2/7** on
`.159`, and **4/7** on `.160`. Production-only results were **4/4** on `.147`
and `.160`, but **2/4** on `.159`; all three test files failed in every tag.
On `.159`, the handler and launcher conflicts are expected where the WebAPK
candidate has already changed those files.

A synthetic three-way merge into the `.159` files (M159 parent as base, the
M159 commit as theirs, and the M156 `.159` files as ours) merged the dispatcher,
provider, and launcher without conflicts. The handler had **3** conflicts, and
the handler/launcher test files had **4** and **1** conflicts respectively.
That synthetic result was not used as the final adaptation because it could
select M159-only surrounding behavior.

A separate local manual working copy was instead rebuilt from the seven
fetched **M156 `.159` originals**. The handler and launcher
were manually resolved while preserving their M156 behavior. The three test
files were adapted against their M156 Mockito or
Robolectric setup rather than importing the M159 `TestActivity` harness. The
result preserves M156's `WebappIntentUtils.safeGetStreamUris()`,
extract-before-strip ordering, and the `.159` launcher's `launchIntent` source
alias. It ports the seven-file `686644055d8269` token/map change only; it does
not establish the later `cf922418c2f1`/`bb1f9e3c8bbd` ClipData, URI-read-grant,
or retry behavior, and it is not a complete CVE fix.

Static validation of that working copy passed: all seven original Git blob IDs
match tag `.159`; all seven adapted Java files parse with `java-parser`; there
are no conflict markers, `.rej` files, or qualified legacy
`CustomTabIntentDataProvider.EXTRA_VERIFIED_*` references. Test-method counts
are dispatcher **50→50**, handler **46→56** (ten added token/security tests),
and launcher **20→20**. The launcher’s text-only-share test was renamed to
assert that no verified share data is stashed, so its count stays **20→20**.
The adapted `NAVIGATE_NEW` test helper also checks that
the filtered file bundle is forwarded. The exact M159 patch leaves the
`launchNewIntent(urlToLoad, packageName, filteredData)` call unchanged, and the
manual port preserves it. That branch forwards only `FileHandlingData`, not the
verified write flags; this is inherited reference behavior, not an omitted
hunk in the manual port. No additional write-flag forwarding behavior is
claimed, and the cross-activity permission behavior remains a runtime-review
item rather than a passed test. An API audit of **2,857 Java blobs** in the `.159`
production, JUnit, and javatests `org` source roots found legacy constant
references only in these seven files, with zero API errors. This is a bounded
Java-source call-site audit, not an exhaustive non-Java/native or binary scan.
A follow-up literal-value audit completed after a sequential retry: all **2,857**
scoped `.159` Java blobs were fetched and scanned with zero remaining
errors. The only match for the three fully-qualified legacy extra values was
the declaration in
`CustomTabIntentDataProvider.java`; no additional matches were found in the
other scoped Java blobs. This remains a bounded source audit, not a whole-
repository, non-Java/native, or binary scan. Local validation reports and a
combined diff were generated for this review; the combined diff
applies cleanly to all seven fetched M156 `.159` originals and reproduces the
manual working copy exactly. These local artifacts are not committed.

This is still an **uncompiled, unexecuted experimental backport**, not a
change to either repository pin or to `v0.1.0`. No Android build, Robolectric
run, or cross-UID runtime test was possible in this sandbox because `java`,
`gradle`, `adb`, and `sdkmanager` are unavailable. The fetched M156 `.147`/`.159`
copies of `WebApkIntegrationTest.java`, `CustomTabIntentDataProviderTest.java`,
and `WebappIntentDataProviderTest.java` contain no legacy verified-extra
references, and `WebApkIntegrationTest.testShare` is disabled;
`TwaCujSecurityIntegrationTest.java` returned 404 at both tags. Static
reference comparison is complete for the scoped patch, but applicable Android
builds, Robolectric tests, and cross-UID runtime tests remain required before
it can close the TWA gate.

For the six production files changed by the WebAPK candidate, `.159` and
`cabfd9f86d24` have the same Git blob IDs. `.147`, `.160`, and revert commit
`2fcb6338200f` have the same blob IDs. Across those six files, the searched
`safeGetStreamUris`, `isWebApkTarget`, `sanitizeIntent`, and `safeGetLongExtra`
markers occur in `.159` and are absent in `.160` and the revert. This is
source-level evidence of the revert, not a CEF archive or runtime test. The
revert touches the same nine files with reversed addition/deletion counts and
cites potential build failures; `.160` therefore cannot be treated as a
drop-in security upgrade.

## Why `.160` needs separate review

The `.159...160` comparison contains two commits. One is the version increment;
the other, [`2fcb6338200f`](https://github.com/chromium/chromium/commit/2fcb6338200f6a8568a7ab4ed96717b5f9ea7531),
reverts [`cabfd9f86d24`](https://github.com/chromium/chromium/commit/cabfd9f86d24cac5d80b14fe5922086df8517f4d)
for potential build failures. The reverted commit is the candidate associated
with bug `595879738` / `CVE-2026-155255` in the `.159` map. Therefore `.160`
is not a drop-in security upgrade: its final source state and the corresponding
release/CEF contents must be reviewed separately.

## Required follow-up

- [ ] Decide and test the separate canvas origin-tainting and WebAPK TWA
      hardening items documented above. The current canvas pointer/state fix
      and the WebAPK typed-extra fix have aligned core changes, but the later
      `61f0cbd9…` and `cf922418c2f1` fixes are not established in M156. Do not
      silently backport them or declare the M156 source safe; review their
      dependencies and run the applicable builds/tests. The exact-parent patch
      reconstruction passed, but no full build or candidate regression test was
      run. The manual seven-file `686644055d8269` working copy has only static
      syntax/call-site validation and does not close this item. For
      `591811902`, the M156 `.159`/`.160` and Stable `.107` Dawn source
      pins have verified cherry-picks; still determine whether this
      driver-specific workaround is the complete CVE fix and whether Dawn is
      built into each CEF archive. Do not treat source-pin inclusion as binary
      proof.
- [ ] Determine the actual CEF build arguments and whether each relevant change
      is present in each pinned official archive. Do not infer this from a tag
      comparison or native strings.
- [ ] Review Magnetite's patches and backports independently; do not change
      either pin as part of this evidence collection.
- [ ] Repeat the release-bound check before a stable official-flavour release,
      because newer tags and Chrome Releases posts can appear later.
