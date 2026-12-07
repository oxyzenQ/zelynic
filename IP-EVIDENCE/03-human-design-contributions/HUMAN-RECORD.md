<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Human record — authorship of the identity lineage

## The author is one person, continuously

Every artwork commit in the master identity's history carries the same
author email, `130107241+oxyzenQ@users.noreply.github.com`, across
three display-name evolutions the owner used over the project's life:

- `oxyzenQ <130107241+oxyzenQ@users.noreply.github.com>` (2026-05-30,
  the original artwork commit `bf0f4583`)
- `rezky_nightky <130107241+oxyzenQ@users.noreply.github.com>`
  (2026-06-22, the logo-master pass `f5919b20`)
- `rezky_nightky (oxyzenQ) <130107241+oxyzenQ@users.noreply.github.com>`
  (2026-11-28, the candidate, rounded, peak, and freeze commits)

One human — the project owner, rezky_nightky (oxyzenQ) — authored and
approved every committed state of the identity, from the first
original artwork through the frozen master. The display-name changes
are recorded here so the history reads honestly instead of looking
like three contributors.

## What the commits prove, and what they do not

The git history proves authorship identity (the author email chain),
chronology (commit dates), and byte-exact content (blob SHAs, now
double-pinned by the vault manifests and the production sidecars). It
does not carry per-commit GPG signatures on the artwork commits —
`git log --format='%G?'` reports `N` (no signature) on the freeze
commit `b9a7766`, and this record states that plainly rather than
claiming cryptography that is not there. The cryptographic pinning of
the master bytes rides the three-lane evidence standard instead: the
production sidecars and this vault's manifests, both enforceable on
every push. The maintainer identity for the runtime signature system
is pinned separately by the D5 trust anchor
(`assets/gpg/pinned-maintainer-fpr.txt`), a distinct lane with its own
purpose.

## The private creative layer

The work that preceded the first commit — raw design sources, prompt
history, the tool parameters behind the published passes — lives in
the owner's private vault by policy. The boundary is deliberate: the
repository carries every committed byte-state and the verifiable trail
between them; the private vault carries the deeper creative record.
This split keeps the public evidence reproducible by anyone with the
repository, while the owner retains the full original archive.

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
