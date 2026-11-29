<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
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
local dry run:

1. This change lands as a commit on `main` with the local gates
   green (YAML parse, the commit gate, the prebuilt parity lane).
2. Tag `v80.5.0-simple.1` — a fresh pre-release channel suffix per
   the tag contract — is pushed pointing at that commit, so the
   release run builds from the exact tree the simplification lives
   in.
3. The Dragon Guard - Release pipeline runs its full path: validate,
   both musl build legs, the asset inventory tripwire, draft create,
   un-draft publish.
4. The published release is then verified from the GitHub API, not
   from hope: `isDraft: false`, `isPrerelease: true`, the release
   name equal to the bare tag, the body carrying GitHub's own
   "What's Changed" + "Full Changelog" auto-notes shape (and NOT
   the retired generator's callout sections), and the asset set
   complete (2 tarballs, 6 checksum siblings, 2 GPG signatures).
5. The branch CI of the commit itself is watched to full green.

A green run with an asset-less or custom-styled page would be a
gimmick by the house definition — the API assertions in step 4 are
what separate the two.

## 6. What the owner gets afterwards

Publishing the next real release is now zero-maintenance: push a tag
in the shape the validate job already enforces, and the release page
renders GitHub's default style with the standard "What's Changed"
list — the pre-release lane (`v80.5.0-simple.1`) exists precisely so
the first real release finds the machinery already proven end to end.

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
