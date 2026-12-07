<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-simple-1 — the release page returns to GitHub's default

## 1. The ask and the honest scale of it

The owner's call: the release page setup had grown complex — a
purpose-built release-body generator with its own classifier, battery,
and body-shape contracts — and the maintenance cost no longer earns
its keep. The page should be GitHub's own default release style: the
standard "What's Changed" list and the Full Changelog compare link,
derived by the platform itself, with nothing custom to maintain. The
proof standard stays the house standard: not "looks right", but a real
pre-release published through the real pipeline, verified from the
outside.

## 2. What was removed

- `scripts/release/generate-release-notes.sh` — the 778-line release
  body generator: the classifier (stability callout, commit counts,
  the categorized collapsible changelog, the compare link, the GPG
  verification section), its `--self-test` classifier battery, and
  the CLI parse contract.
- The workflow's `Generate release body` step (118 lines of
  `.github/workflows/release.yml`): the tag-list and compare-API
  reads with their bounded retry, the PREV_TAG / LAST_STABLE
  boundary math, the generator invocation, the title plumbing, and
  the NIGHT-hunt-Z11 body-cap tripwire (the cap belonged to the
  custom body's budget policy; GitHub's own auto-notes bodies are
  short by construction, so the platform-truncation class retires
  with the generator).
- The sparse-checkout cone's `scripts/release` leg — the release job
  checked out that directory only because the generator script lived
  there; the cone keeps the harden-dns composite it actually needs.

## 3. What replaced it

One line on the publish step:

```yaml
generate_release_notes: true
```

The release title defaults to the bare tag (the workflow's explicit
`name:` plumbing went with the body). Everything that guards the
ship path is untouched: the tag-shape channel contract (stable
`vX.Y.Z`, pre-release `vX.Y.Z-<suffix>`), the validate job's fail-fast
semver gate, the draft-then-un-draft immutable-release fix, the
asset-inventory tripwire (2 tarballs + checksums + all-or-nothing
GPG), `fail_on_unmatched_files`, and the prerelease/`make_latest`
law (pre-releases never take the latest pointer).

## 4. The docs sync

- `CONTRIBUTING.md` — the `scripts/release/` tree block now describes
  release-support machinery and names the default-page decision.
- `docs/BRANDING.md` — the voice-fragments aside now marks the
  generator retired (the fragments themselves stay).
- `docs/README.md` — the audit index carries this record.
- Historical audit records that describe the generator
  (`NIGHT_HUNT_Z11`, `RELEASE_PARSER_EMPTY_VALUE`, `RELEASE_ASSET_
  REGRESSION`, `NIGHT_HUNT_32`) stay as dated history — they say
  what was true then, and this doc is the boundary.

## 5. The proof protocol (the 100 percent part)

The proof is a real pre-release through the real pipeline, not a
local dry run — and it took the honest two attempts the version
contract demands:

1. The change landed as `d385782` on `main` with the local gates
   green and branch CI fully green (75 success, 1 skipped, zero
   failures).
2. The first tag (`v80.5.0-simple.1` at `d385782`) died RED, at the
   right place: the build job's version contract refused it —
   `Cargo.toml version '80.5.0-dragon.3' != tag '80.5.0-simple.1'`,
   the error naming its own fix. The never-published tag was
   deleted (no release existed; no moved-tag class), and the proof
   version bump went through the one writer,
   `scripts/dev/version-to.sh v80.5.0-simple.1`: all four Cargo
   manifests and locks, the CHANGELOG entry, and the ebpf-prebuilt
   lane regenerated in parity — `cb2ce56`, branch CI fully green
   again (75 + 1 skipped).
3. Tag `v80.5.0-simple.1` re-pushed at `cb2ce56`; the Dragon Guard -
   Release pipeline ran its full path green: validate, both musl
   build legs (the version contract passing this time), the asset
   inventory tripwire, draft create, un-draft publish — all four
   jobs success, and the tag CI lanes landed 99 success + 1 skipped
   with zero failures across the whole commit.
4. The published release verified from the GitHub API: `isDraft:
   false`, `isPrerelease: true`, the name equal to the bare tag,
   the body being GitHub's own default auto-notes (the Full
   Changelog compare link — the "What's Changed" section appears
   when the span carries PRs; this repo's commit-only history
   renders the compare link alone), zero retired-generator callout
   sections, and the asset set complete: 2 tarballs, 6 checksum
   siblings (b3sum, sha512sum, shake256), 2 GPG signatures.

One honest note GitHub owns: its default-notes pointer chose
`v2.7.0` as the compare base rather than `v80.4.0` — the platform's
own previous-release heuristic on a repo whose versions crossed a
major boundary. That is exactly the trade the owner accepted: the
default page means GitHub's quirks come with it, and no custom
logic exists to fight them. (Investigated and verdicted in
section 7: GitHub's heuristic misfire, healed on this release with
GitHub's own pinned-base endpoint.)

A green run with an asset-less or custom-styled page would be a
gimmick by the house definition — the API assertions in step 4 are
what separate the two.

## 6. What the owner gets afterwards

Publishing the next real release is now zero-maintenance: push a tag
in the shape the validate job already enforces, and the release page
renders GitHub's default style with the standard "What's Changed"
list — the pre-release lane (`v80.5.0-simple.1`) exists precisely so
the first real release finds the machinery already proven end to end.

## 7. The compare-base verdict (the v2.7.0 mystery, investigated)

The proof release's auto-generated notes compared against `v2.7.0` —
a June 2026 release — instead of anything recent. The owner flagged
it; the investigation, with evidence:

- The 49-release dump (`created_at`, `prerelease`, `published_at`)
  shows `v2.7.0` is nothing the rules predict: not the semver
  previous (`v80.5.0-dragon.3`), not the previous stable
  (`v80.4.0`), not the oldest (`v2.0.0-stable-snapshot`), not the
  latest-stable pointer (`v80.4.0`).
- GitHub staff on the known-issue thread
  ([community discussion 5975](https://github.com/orgs/community/discussions/5975))
  state the algorithm "looks for previous valid semver associated
  with a release" and — the key design fact — **"does not look at
  RCs as a previous release"**: pre-releases are never base
  candidates, by design, so `dragon.3` could never have been picked.
  The exact algorithm is undocumented
  ([community discussion 149281](https://github.com/orgs/community/discussions/149281)),
  and the same thread records the bug class the owner hit: the
  generator "picks a much older release", with reported root causes
  from semver-parse quirks to naming-format changes and multi-tag
  commits (this repo has 99 tags and June-era releases carry
  human titles in the old format — the capitalized brand prefix
  plus the version — instead of today's bare-tag names).
- **Verdict: GitHub's heuristic misfire, not a pipeline bug.** By
  GitHub's own stated rule the base should have been `v80.4.0`;
  the pick broke even that. The pipeline only asserted
  `generate_release_notes: true` — the base choice is entirely
  GitHub's engine. This is the accepted trade of the default page,
  and it is the owner's call to keep accepting it.

**The official remedy, demonstrated — zero custom logic back:** the
REST endpoint `POST /releases/generate-notes` runs GitHub's own
generator with an explicitly pinned base. Called with
`previous_tag_name: v80.5.0-dragon.3`, it produced the same
default-shape body with the correct compare
(`v80.5.0-dragon.3...v80.5.0-simple.1`), and that body was PATCHed
onto the proof release (notes stay editable on an immutable release;
`isPrerelease` and asset immutability untouched) and verified via
GET. The standing playbook for every future release: if the
auto-notes base looks wrong, open the release, pick the right
"Previous tag" in the notes editor (GitHub's own dropdown, available
to all customers since Oct 2022), or one PATCH with the pinned base
— seconds, no code, no machinery.

<!-- ZELYNIC-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
