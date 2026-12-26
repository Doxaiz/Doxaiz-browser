# Official CEF verification status

Status: the pinned inputs, platform CI matrix, and official-archive audit are
implemented. Stable-release gates remain open. This document does **not**
claim codec absence, codec capability, legal/patent clearance, corresponding-
source compliance, or manual platform compatibility.

## Pinned inputs

- **Magnetite:** CEF `156.0.31-21`, Chromium `156.0.8078.147`, with
  Magnetite's patches and proprietary software codecs. The published `v0.1.0`
  prerelease belongs to this flavour and is not rebuilt or changed by this
  review.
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

The normal CI matrix also builds and tests both CEF flavours on macOS, Linux,
and Windows. Those builds do not replace manual codec, extension, Wayland,
container, or Windows installation checks.

## Preliminary security delta

A read-only comparison of the Chromium tags
[`156.0.8078.100...156.0.8078.147`](https://github.com/chromium/chromium/compare/156.0.8078.100...156.0.8078.147)
reports **449 commits ahead and 0 behind**. The later history contains
explicit memory-safety fixes, including:

- [`6e4c3363e151`](https://github.com/chromium/chromium/commit/6e4c3363e15139627bfa4a80e9bd1e845f1cd954):
  fix a UAF in `ContextualSearchboxHandler` and `ComposeboxHandler`;
- [`40f4ceebfa6f`](https://github.com/chromium/chromium/commit/40f4ceebfa6f7b8b139bc0e133059de5fe454408):
  fix a UAF in `MediaKeySession::OnSessionKeysChange`; and
- [`b7901201626c`](https://github.com/chromium/chromium/commit/b7901201626c904f37c640588087cb20e13dbf0a):
  prevent out-of-bounds marker reads during highlight painting.

These examples establish that the official `.100` is **not
security-equivalent** to `.147`. They are not a complete CVE mapping or proof
that every relevant fix is present in a particular CEF binary. Before a stable
official-flavour release, complete the full changelog/CVE and CEF-patch
review, then backport equivalent fixes or move to a separately reviewed
newer CEF/bindings pair. The archive audit does not close this gate.

## Open gates

- [ ] Review the current run's audit artifact and manually test H.264, AAC,
      and HEVC decoding and H.264 encoding on each supported platform. Do not
      infer capability from strings alone.
- [ ] Review each shipped archive's `CREDITS.html`, notices, corresponding-
      source access, and legal/patent terms. Automated string mentions are not
      legal clearance.
- [ ] Complete the full Chromium `.100` to `.147` security/backport review,
      including the actual CEF build arguments and Magnetite patches.
- [ ] Perform manual extension, tab/window, native Wayland/XWayland,
      container, and Windows 10 x64 installation/profile/extension checks.
- [ ] Recalculate stable-release readiness only after the applicable gates are
      closed; the historical `v0.1.0` assets remain unchanged.
