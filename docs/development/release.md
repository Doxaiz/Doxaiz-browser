# Releases

## Current Doxaiz process

Doxaiz publishes **prereleases**, not stable browsers. The current public
release is [`v0.1.0`](https://github.com/Doxaiz/Doxaiz-browser/releases/tag/v0.1.0).
It contains a Windows x64 portable ZIP, an **unsigned** installer and
`SHA256SUMS`.

[`.github/workflows/release.yml`](../../.github/workflows/release.yml) is the
only public release workflow in this checkout. It runs on a `v*` tag, checks
the tagged commit, builds Windows x64 and creates a prerelease. GitHub does
not treat prereleases as `releases/latest`; do not promote one to stable until
the gates below are closed.

The older upstream documentation for update manifests, Apple signing,
Linux package repositories, Homebrew and the Magnetite sync service is not
part of the current Doxaiz release process. Those features are not configured
here; see [`docs/adr/0011-linux-packages.md`](../adr/0011-linux-packages.md)
and [`docs/legal/license-compatibility.md`](../legal/license-compatibility.md).

## Version and tag

The source of truth is `version` in `[workspace.package]` of the root
`Cargo.toml`. The tag is `v` followed by that exact version. The workflow
calls `scripts/release/check-release.sh`, which rejects a tag/version
mismatch and a repository URL that does not match `Cargo.toml`.

Prepare a version change on the working branch, update `Cargo.lock` with
Cargo, and merge the change to `main`:

```sh
# In an environment with Rust and the other build tools installed:
cargo check --locked
scripts/test.sh fmt
scripts/test.sh clippy
scripts/test.sh test
scripts/test.sh ui
scripts/test.sh deny
scripts/test.sh notices
```

A local environment without `cargo` cannot perform the Rust stages. Use the
CI result instead of claiming a local Rust build. After CI is green on the
merged `main` commit, tag that commit (replace the placeholder with its full
SHA):

```sh
git tag -a v0.1.0 <merged-main-commit> -m "Doxaiz Browser v0.1.0 (public prerelease)"
git push origin v0.1.0
```

Do not tag an unmerged working branch and call it a Doxaiz release. The
release must be built from the tagged commit on `main`.

## What the workflow checks

The `check` job runs on Windows x64:

- `scripts/test.sh fmt`;
- `scripts/test.sh clippy`;
- `scripts/test.sh test`;
- `scripts/test.sh ui` (unit tests, TypeScript and production UI build);
- `scripts/test.sh notices`.

A separate `deny` job runs `cargo-deny`. The `release` job starts only after
both jobs pass. It then:

1. checks that the tag matches the workspace version;
2. runs `scripts/build.sh --release --out <temporary-directory>`;
3. requires the Windows ZIP and Inno Setup installer to exist and be non-empty;
4. writes `SHA256SUMS` using relative asset names and verifies it with
   `sha256sum -c`;
5. creates a prerelease with the ZIP, installer and checksum file, and checks
   that the release and its three assets exist.

The normal CI workflow additionally runs Rust tests on macOS and Linux and a
Linux sync integration test. A green release workflow does not replace those
checks or a manual browser test.

## Verify an artifact

After the workflow finishes, inspect the release and download its assets:

```sh
gh release view v0.1.0 --json tagName,isPrerelease,isDraft,assets
gh release download v0.1.0 --dir /tmp/doxaiz-release
cd /tmp/doxaiz-release
sha256sum -c SHA256SUMS
```

The checksum file must contain names such as
`Doxaiz-0.1.0-windows-x86_64.zip`, not paths from a CI runner. Test both the
portable ZIP and the installer on a real Windows 10 x64 machine before making
a stable release. CI proves that the build ran; it does not prove installation,
profiles, extensions, codecs or the user experience.

## Open gates for a stable release

A prerelease may be published with these limitations only when they are
stated in its release notes:

- internal executable names and some resources are still upstream
  (`magnetite.exe`/`magnetite.dll`);
- the Windows installer is unsigned, so SmartScreen can warn;
- manual Windows 10 x64 installation/upgrade/uninstall/profile/extension
  testing is still required;
- there is no Doxaiz update channel or sync server; auto-update is disabled;
- the legal/licence and FFmpeg codec patent review is not complete;
- macOS and Linux public packages are not published.

Before a **stable** (non-prerelease) release, close all of these gates and the
remaining branding and legal checks in
[`docs/upstream/adoption-decision.md`](../upstream/adoption-decision.md).
Until then, do not call Doxaiz a stable browser. The current readiness
estimate and its calculation are in
[`docs/development/readiness.md`](readiness.md).

## Internal test drafts

For a private Windows review build, manually dispatch `.github/workflows/ci.yml`
on an `arena/*` branch with `confirm_private_draft=true`. That job runs only
after the same workflow's Rust, UI and dependency checks pass, and creates a
**collaborator-only draft** release. It never publishes a public prerelease.
Do not use an internal draft as a substitute for the release gates above.

## Release notes

The workflow generates notes from the current Doxaiz status and known
limitations. When changing the workflow, also review the notes of the next
release: they must list the actual assets, the open gates and the source
commit. Do not describe an unsigned installer as signed, an untested Windows
build as manually validated, or a prerelease as a stable browser.
