# Security policy

Security fixes land on the main branch and ship with the next release.
Doxaiz does not publish signed releases or an auto-update channel yet: while
the release hold in
[`docs/upstream/adoption-decision.md`](docs/upstream/adoption-decision.md)
is in force, there are no binaries to patch — run a build you made yourself
from main, and rebuild when a fix lands.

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
  [CEF](https://github.com/chromiumembedded/cef/issues)). Doxaiz pins a CEF
  version, so upstream fixes reach Doxaiz when CEF is updated. How soon
  that happens, and where to see the Chromium version:
  `docs/design/security.md`, "Chromium's security fixes". Tell us if a
  version we pin is affected.
- Out of scope: issues that need a development-only switch, such as
  `MAGNETITE_DEVTOOLS_PORT` or `--mock-keychain` (the inherited names; both
  are meant for test builds only).

The rules Doxaiz's own code follows are in `docs/design/security.md`.
