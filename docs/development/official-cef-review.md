# Official CEF verification status

Status: the pinned inputs, platform CI matrix, and official-archive audit are
implemented. The real audit runs `51975157656` and `51977498715`, and their
Checks API mirrors, were inspected; stable-release gates remain open. This
document does **not** claim codec absence, codec capability, legal/patent
clearance, corresponding-source compliance, or manual platform compatibility.

## Pinned inputs

- **Magnetite:** CEF `156.0.31-21`, Chromium `156.0.8078.147`, with
  Magnetite's patches and proprietary software codecs. The published `v0.1.0`
  prerelease belongs to this flavour and is not rebuilt or changed by this
  review. Upstream `magnetite-cef` has since published newer M156 builds
  (`156.0.31-22` to `-25`, 2026-12-09 to 2026-12-11; the last M156 build,
  `-25`, is based on Chromium `156.0.8078.152`) and a Chromium 160 line
  (`160.1.0-9`, 2026-12-26: CEF `160.1.0+g2ac1e63`, Chromium `160.0.8195.86`).
  None is adopted here: the Doxaiz pin stays `156.0.31-21`, and moving would be
  a separately reviewed new CEF/bindings pair (for the 160 line, a new major
  version), including revalidation of Magnetite's patches, archives, and the
  security/backport gates below. Upstream Magnetite's own `main` already
  pins `160.1.0-9` in `scripts/cef.sh` (since 2026-12-26), so the 160
  migration is upstream's current state; Doxaiz stays on the 156 pin pending
  its own reviewed decision. Chromium milestone 160 (`160.0.8195.x`) is not
  the M156 tag `.160` (`156.0.8078.160`) discussed in the security delta.
- **Official:** CEF `156.0.31+ge603d97+chromium-156.0.8078.100`, selected by
  `scripts/cef-official.sh` for future official-flavour builds. The full
  archive names and SHA-256 values are pinned in that script.

The two inputs are not interchangeable. In particular, the official Chromium
`.100` is older than the Magnetite `.147` pin.

## Automated evidence

The `cef-archive-audit` job in `.github/workflows/ci.yml` runs on Ubuntu and
invokes `tools/cef_archive_audit.py`. For each of the five pinned official
archives it:

1. downloads the archive and compares its locally computed SHA-256 with the
   pin;
2. inventories the tar members and checks the platform-specific layout and
   CEF version header;
3. preserves the archive's `CREDITS.html` and records its hash and raw string
   mentions;
4. scans extracted ELF, Mach-O, and PE files for H.264, AAC, HEVC, H.264
   encoder, FFmpeg, Widevine, and platform-media-framework strings; and
5. uploads `report.json`, `REPORT.md`, inventories, CREDITS copies, and capped
   string-match details as `cef-official-archive-audit-<run>-<attempt>`.

The job also makes a best-effort attempt to mirror a bounded JSON/Markdown copy
into its Checks API output through `tools/cef_audit_check.py`. This helps when
a local client cannot follow the artifact's Azure Storage redirect. The mirror
never changes the check conclusion, and the uploaded artifact remains the
complete evidence; a missing or truncated mirror is not a passed manual review.

A green audit job means that these technical checks completed. It does not
prove that a codec is usable or absent: a string can occur without the
corresponding capability, and a missing string does not exclude an operating-
system decoder, Widevine, or another external component. The artifact is
evidence for manual review, not a legal or patent verdict.

### Real audit evidence inspected (runs `51975157656` and `51977498715`)

The audit job `160698742848` completed successfully. Artifact `17921944805`
(`cef-official-archive-audit-51975157656-1`) is 3,130,497 bytes with SHA-256
`d4fd6f6918665e456ad2169066c4a8614cfeaa820a6c9fd2aa3c6d6fd47600c4`.
The Checks API mirror was inspected because this sandbox cannot follow the
artifact's Azure Blob Storage redirect. It contains compact JSON (samples
removed) and the Markdown report with samples; it is not represented here as
the complete ZIP or as a full `CREDITS.html` review.

The later run `51977498715` for commit
`6bbc97ca8ae7d9cac1326d862ba2f8c66de36d7f` also succeeded. Its audit check/job
`160706123842` succeeded, and artifact `17923099321`
(`cef-official-archive-audit-51977498715-1`) is unexpired, 3,130,499 bytes, with
digest `sha256:c1f8a70efae689de9fc63645303e654ccf90733ca1e79936bbbf4837d436c4d9`.
Its complete ZIP was not downloaded or reviewed in this sandbox. A comparison
with the earlier mirror matched after removing `generated_at`; the Markdown was
byte-identical. This bounded mirror supplements the artifact and does not
replace review of the complete ZIP and `CREDITS.html` copies.

All five archives had `status=completed`, matching expected/actual SHA-256,
no errors, no missing required paths, `version_match=true`, and no Magnetite
patch markers:

| Platform | Archive bytes / tar members | Native files scanned | H.264 / AAC / HEVC / H.264-encoder string matches | FFmpeg / Widevine / platform-framework matches |
|---|---:|---:|---:|---:|
| macOS ARM64 | 134,916,866 / 1,216 | 4 | 72 / 93 / 40 / 11 | 4 / 11 / 13 |
| macOS x86_64 | 141,698,452 / 1,216 | 4 | 77 / 96 / 41 / 11 | 4 / 11 / 12 |
| Linux x86_64 | 333,321,290 / 987 | 4 | 641 / 208 / 48 / 19 | 322 / 14 / 7 |
| Linux ARM64 | 431,212,107 / 987 | 4 | 755 / 295 / 52 / 20 | 571 / 14 / 9 |
| Windows x86_64 | 175,156,160 / 1,000 | 8 | 86 / 96 / 45 / 19 | 4 / 9 / 16 |

The four non-Windows `CREDITS.html` copies were 5,299,626 bytes with SHA-256
`8de6e17eb43cce00aea049179433608219423bb2bf41d34c6e651015a88e6d6a`;
Windows was 5,398,776 bytes with SHA-256
`13cbdb584882d6f8a356e46db986f86b660fe1a357e2ab05d4e6a37aec437e69`.
Every archive's `CREDITS.html` scan reported nonzero mentions of FFmpeg (39),
H.264 (7), AAC (1), LGPL/GPL (101), MPL (68), and proprietary (28). These are
raw mentions, not licence or patent conclusions.

In particular, codec-related native strings—including H.264-encoder-related
strings—were found on every platform. The intended codec omission is therefore
**not confirmed** by this audit. Conversely, a string match does not prove that
a software codec is usable. Manual capability tests and legal/source review
remain open.

The normal CI matrix also builds and tests both CEF flavours on macOS, Linux,
and Windows. Those builds do not replace manual codec, extension, Wayland,
container, or Windows installation checks.

### Source identity evidence (not corresponding-source review)

Read-only checks for this review verified the public source identifiers:

- [CEF commit `e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5`](https://github.com/chromiumembedded/cef/commit/e603d97dd5cb8b0e37d8f1daa2bc5c7eab1aa7a5)
  exists; its message names Chromium `156.0.8078.100`, and its diff sets
  `CHROMIUM_BUILD_COMPATIBILITY.txt` to `refs/tags/156.0.8078.100`.
- [Chromium tag `156.0.8078.100`](https://github.com/chromium/chromium/commit/46876a0c2df3492ed67a8846950ba6d37170b58c)
  resolves to commit `46876a0c2df3492ed67a8846950ba6d37170b58c`.
- The CDN [source-archive SHA-256 sidecar](https://cef-builds.spotifycdn.com/chromium-156.0.8078.100.tar.xz.sha256)
  returns `ec557cdd082118113f5afcabc0edb6219ccd98a61250bc1fe07a5ed74bc442d4`,
  matching `THIRD_PARTY_NOTICES.md`.

These are identifier and sidecar-metadata checks, not verification of the
source tarball or of the binary's source correspondence. The tarball itself
was not downloaded or hashed here; corresponding-source access, archive
contents, notices, and legal/patent review remain open.

## Security delta

The detailed source-history map is in
[`official-cef-security-delta.md`](official-cef-security-delta.md). The official
`.100...147` comparison reports **449 commits ahead and 0 behind**; the broader
`.100...159` comparison reports **623 ahead and 0 behind**. The official
Extended Stable `.159` post lists 17 security fixes, and 16 of their bug IDs
have candidate public-commit mappings in that Chromium range. For the remaining
bug, the M156 `.159`/`.160` and Stable `.107` Dawn source pins contain verified
cherry-picks of the candidate; CEF-binary inclusion and completeness of the CVE
fix remain unverified.

These facts establish that the official `.100` is **not security-equivalent**
to the later pins/release bounds. They are not proof that a candidate commit
is a complete CVE fix or that a particular CEF binary contains it. The 17
branch/original patch sets were also reconstructed against their exact parent
contents: all branch patch context checks passed, and applying both sets
reproduced the fetched commit files. Additional source review tied the old
canvas2d filter call to M156 cherry-pick `9c37eeeb427827…` of the earlier
`568831763` fix; the later `61f0cbd93dd2…` origin-tainting hardening is a
separate item. The fetched `.159` sources retain the pre-resolution taint and
style/layout ordering described by that commit, while its specific separated
style-update helper and post-layout taint reapplication are absent. Its raw
patch passed the exact-parent control 6/6 but only 1/6 independent file context
checks on `.159`. For WebAPK,
the core typed-extra changes align, but M156 retains the old bundle-based
verified-share-data design. The upstream `cf922418c2f1` description identifies
that design as vulnerable and uses process-local UUID tokens for bug
`586074650`; that commit is not an ancestor of M156 `.147`/`.159`/`.160`, and
the fetched `.159` handler still has no token/read-grant implementation.
These are separate open security gates, not proof that the current canvas or
WebAPK CVE patch is incomplete. A seven-file manual M156 `.159` working copy
of `686644055d8269` now has static syntax and call-site checks, but it is not
compiled or runtime-tested and does not port the later ClipData/URI-grant
behavior. A comparable manual canvas2d working copy for `61f0cbd93dd2…`
(seven files, including `canvas_rendering_context_2d_state.h`) resolves its
three-way merge conflicts statically, but is likewise uncompiled and
unexecuted. No full build or candidate regression test was run. Before a stable
official-flavour release, complete the full
changelog/CVE and CEF-patch review, then backport equivalent fixes with their
own tests or move to a separately reviewed newer CEF/bindings pair. The archive
audit does not close this gate. The newest `.160` tag also contains a revert
and needs separate review; it is not treated as a drop-in security upgrade.

## Open gates

- [ ] **Archive and codec review:** the Checks API mirrors from runs
      `51975157656` and `51977498715` have been inspected, but the complete ZIP
      artifacts—including artifact `17923099321` from run `51977498715`—and
      complete `CREDITS.html` copies still need review. Manually test H.264, AAC,
      and HEVC decoding and H.264 encoding on each supported platform. Record
      the actual result, including
      platform decoders and Widevine; never infer capability from strings alone.
- [ ] **Legal/source review:** review each shipped archive's `CREDITS.html`,
      notices, corresponding-source access, and legal/patent terms. The public
      source identifiers and sidecar hash above have been checked, but the
      source tarball itself still needs download/hash verification and
      corresponding-source review. Automated string mentions are not legal
      clearance; do not treat the public source link as a completed
      corresponding-source review.
- [ ] **Security review:** complete the full Chromium `.100` to current
      release-bound security/backport review. The remaining bug's M156
      `.159`/`.160` and Stable `.107` Dawn source pins contain verified
      cherry-picks; still verify whether that workaround is the complete CVE
      fix and whether Dawn is built into each CEF archive. The canvas2d core
      pointer/state fix and WebAPK typed-extra fix have aligned core changes,
      but the separate canvas origin-tainting hardening and WebAPK UUID/read-grant
      hardening are not established in M156. A raw `cf922418c2f1` patch also
      fails file-level context checks on M156 (3/7 files on `.147`, 2/7 on
      `.159`, and 3/7 on `.160`; the exact main parent control passed 7/7), so
      it needs manual combined adaptation rather than a drop-in backport. The
      separate `686644055d8269` commit is an `[M159]` cherry-pick, not an M156
      backport; its patch passed production-only context checks 4/4 on `.147`
      and `.160`, but 2/4 on `.159`, with all test-file checks failing. A
      manual seven-file M156 `.159` working copy now resolves the production
      and test conflicts and passes Java syntax/static call-site checks, but
      remains uncompiled and unexecuted. The canvas origin-tainting item has a
      comparable seven-file static-only manual working copy (three-way merge
      conflicts resolved, helper bodies matching the reference); a Blink build
      and the new FilterReentrancy tests are still required. The exact M159
      patch leaves the
      `launchNewIntent(... filteredData)` call unchanged, so that branch's lack
      of verified-write-flag forwarding is inherited reference behavior, not a
      missing manual hunk; no extra forwarding behavior is claimed. Static
      reference comparison is complete for the scoped patch, but applicable
      Android builds, Robolectric tests, and cross-UID runtime tests remain
      required, including the `NAVIGATE_NEW` file-handling flow; exact-parent
      patch checks and syntax checks are not build proof. Review the actual CEF build
      arguments and Magnetite patches, and recheck `.159`/`.160` before release; do not
      assume the newest tag is a security upgrade. The common
      `win_sandbox_3210` CEF patch has an unsandboxed fallback when Windows
      broker services are absent, and CEF sets `no_sandbox` when bootstrap
      sandbox info is missing. This is not proof of a release bypass, but the
      packaged Windows renderer/GPU sandbox state needs an explicit runtime
      check; a plain `cargo build` Windows launch is not equivalent to the
      packaged bootstrap launch.
- [ ] **Manual platform checks:** test extension loading/activation, tab and
      window behaviour, pop-ups, pinning, and private profiles; test native
      Wayland and XWayland separately, including a session without XWayland;
      run the container/Wayland smoke checks; test the Magnetite-only Manifest
      V2/extension behavior, Touch ID/WebAuthn keychain group, and macOS screen
      capture separately; verify the actual Windows renderer/GPU sandbox state
      in the packaged bootstrap launch; and validate installation, upgrade,
      uninstall, profiles, sites, and extensions on Windows 10 x64. The official
      flavour's missing Magnetite patches remain a compatibility limitation,
      not a passed test.
- [ ] **Release decision:** recalculate stable-release readiness only after the
      applicable gates are closed; the historical `v0.1.0` assets remain
      unchanged.
