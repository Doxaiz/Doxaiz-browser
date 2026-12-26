# Security policy

Security fixes land on the main branch and ship with the next release.
Doxaiz currently publishes unsigned Windows x64 **prereleases** (including
`v0.1.0`) and does not have an auto-update channel. A prerelease is not a
stable browser: its installer and remaining release gates are listed in the
release notes and in [`docs/development/readiness.md`](docs/development/readiness.md).
Report a vulnerability against the affected version or commit so the fix can
be tested and shipped with the next prerelease.

## Reporting a vulnerability

Report it privately, not in a public issue:

- the repository's **"Report a vulnerability"** page (Security tab,
  Advisories): <https://github.com/Doxaiz/Doxaiz-browser/security/advisories/new>

Please include the affected part (browser UI, importer, sync client), the
version or commit you tested, steps to reproduce, and the impact. We will
acknowledge the report, keep you updated, and credit you in the fix unless
you prefer not to be named. Please give us a reasonable time to fix the
issue before you disclose it.

## Scope

- In scope: this repository's code: the app, the importers, and the sync
  client with its protocol and cryptography. The upstream sync server
  project lives separately
  ([magnetite-browser/magnetite-sync](https://github.com/magnetite-browser/magnetite-sync));
  issues that only affect that upstream service belong there.
- Chromium and CEF bugs: report them upstream
  ([Chromium](https://issues.chromium.org),
  [CEF](https://github.com/chromiumembedded/cef/issues)). Doxaiz pins its CEF
  inputs, so upstream fixes reach Doxaiz when the relevant CEF input is
  updated. The official fallback currently has an older Chromium than the
  Magnetite pin and needs a separate security review. How soon that happens,
  and where to see the Chromium version: `docs/design/security.md`,
  "Chromium's security fixes". Tell us if a version we pin is affected.
- Out of scope: issues that need a development-only switch, such as
  `MAGNETITE_DEVTOOLS_PORT` or `--mock-keychain` (the inherited names; both
  are meant for test builds only).

The rules Doxaiz's own code follows are in `docs/design/security.md`.
