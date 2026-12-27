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
| `156.0.8078.147...156.0.8078.160` | 176 | 0 | 176 |

Thus the official `.100` is not security-equivalent to either the Magnetite
`.147` pin or the later `.159` release bound. These counts are not counts of
security fixes.

## Method and limits

I fetched the public compare commits for `.100...159` (623 commits) and matched
the 17 bug IDs listed by the official `.159` post against `Bug:`/`Fixed:`
trailers in their messages. A match below is a **candidate source mapping**:
it shows that a commit in the compare range mentions the same bug ID. It does
not by itself prove that the commit is the complete CVE fix, that all related
patches are present, or that a particular CEF archive contains the change.

One bug, `591811902` / `CVE-2026-153232`, had no matching public commit message
in this range. It remains unmapped rather than being assumed fixed. Some
commits mention more than one bug and therefore appear in more than one row.

### Official metadata for the unmapped bug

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
version and is not used as fix evidence.

A second read-only check compared the public GitHub tags
`159.0.8154.59...159.0.8154.107`: 845 unique commits were retrieved, and
neither `591811902` nor `CVE-2026-153232` occurs in their commit messages.
This is another negative search result, not proof that the fix is absent:
restricted bug IDs and cherry-picks can omit identifiers, and a source tag
comparison does not inspect a CEF binary. The bug remains unmapped.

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
| 591811902 | High | CVE-2026-153232 | No public commit-message match |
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

Sixteen of the 17 bug IDs have at least one candidate in this public source
map. This is not a claim that 16 CVEs are fixed in CEF.

Candidate-link verification: all 18 bug/commit pairs in the table (17 unique
SHAs) were retrieved from the GitHub commit API, each commit message contains
its associated bug ID, and every SHA is present in the 623-commit
`.100...159` comparison. Each branch commit also names one original commit;
all 17 original SHAs were retrieved, with matching subjects after removing the
branch `[M156]` prefix and with the associated bug IDs present. This verifies
candidate links, trailers, range membership, and cherry-pick linkage only. It
does not review the complete diffs, CEF build arguments, or binary contents;
the full candidate and backport review remains open.

A file-list comparison (not patch equivalence) found 15 of 17 branch/original
pairs with identical file lists. Two differences need manual diff review:

- [`f83c1d99615a`](https://github.com/chromium/chromium/commit/f83c1d99615a2df415592f95813f826ef99e2fab)
  versus original [`f207b6aff045`](https://github.com/chromium/chromium/commit/f207b6aff04553429fb64b38276169d199bdfaae):
  the branch file list omits
  `third_party/blink/renderer/core/layout/layout_object.cc`. The omitted
  original hunk adds mask/clip-path checks to
  `InvisibleBeforeAndAfterStyleChange`; the branch has a related but not
  identical condition in `object_paint_invalidator.cc`, so equivalent coverage
  must be checked rather than assumed.
- [`cabfd9f86d24`](https://github.com/chromium/chromium/commit/cabfd9f86d24cac5d80b14fe5922086df8517f4d)
  versus original [`bb1f9e3c8bbd`](https://github.com/chromium/chromium/commit/bb1f9e3c8bbddc6d0ad0eabeaa283f8adac88a86):
  the branch file list omits
  `chrome/android/javatests/src/org/chromium/chrome/browser/webapps/WebApkIntegrationTest.java`;
  `cabfd9f86d24` is also the commit reverted in `.160`.

These observations do not prove incomplete fixes; they identify the related
changes that must be inspected before a backport or release decision.

## Why `.160` needs separate review

The `.159...160` comparison contains two commits. One is the version increment;
the other, [`2fcb6338200f`](https://github.com/chromium/chromium/commit/2fcb6338200f6a8568a7ab4ed96717b5f9ea7531),
reverts [`cabfd9f86d24`](https://github.com/chromium/chromium/commit/cabfd9f86d24cac5d80b14fe5922086df8517f4d)
for potential build failures. The reverted commit is the candidate associated
with bug `595879738` / `CVE-2026-155255` in the `.159` map. Therefore `.160`
is not a drop-in security upgrade: its final source state and the corresponding
release/CEF contents must be reviewed separately.

## Required follow-up

- [ ] Verify every candidate against the actual Chromium change, related
      cherry-picks, and the official `.159` release log; resolve the unmapped
      `591811902` bug without guessing.
- [ ] Determine the actual CEF build arguments and whether each relevant change
      is present in each pinned official archive. Do not infer this from a tag
      comparison or native strings.
- [ ] Review Magnetite's patches and backports independently; do not change
      either pin as part of this evidence collection.
- [ ] Repeat the release-bound check before a stable official-flavour release,
      because newer tags and Chrome Releases posts can appear later.
