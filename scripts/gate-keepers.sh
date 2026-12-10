#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# Pre-commit gatekeeper script for zelynic.
# Runs all non-code linters/checks before allowing a commit.
#
# Usage:
#   ./scripts/gate-keepers.sh           # Run all checks
#   ./scripts/gate-keepers.sh --fix    # Run with auto-fix where possible
#
# Checks performed (exclude Rust core code — use `cargo clippy` via
# ./scripts/build.sh check-all for that):
#   1.  Shell scripts (strict quad):
#         1a. bash -n   — syntax check (fast fail-fast pre-filter)
#         1b. shellcheck — static analysis (default rule set)
#         1c. shfmt -d  — canonical formatting (tabs, function braces
#             on own line, case branches expanded); --fix runs
#             `shfmt -w` to auto-canonicalize
#         1d. source resolution — every `source`/`.` target exists
#             (the literal path, not the directive; NIGHT-blade-14)
#   2.  yamllint on .github YAML (repo .yamllint config)
#   3.  actionlint on .github/workflows/*.yml
#   4.  TOML syntax validation (python3 tomllib)
#   5.  codespell on all text files (repo .codespellrc)
#   5b. markdownlint-cli2 on all .md files (repo .markdownlint.json —
#       docs tidying: MD013 line-length disabled so prose-heavy docs
#       breathe; NIGHT-improve-38)
#   6.  SPDX license header check (scripts/gates/check-headers.sh — dual-line
#       contract across rs/c/h/py/sh/toml/yml/yaml/md; untracked files
#       included so new files fail BEFORE commit)
#   7.  File permission guard (owner rule — git-tracked files 644,
#       tracked executables and directories 755, shebang parity;
#       scripts/gates/check-permissions.sh, --fix chmods)
#   8.  Emoji sweep (owner rule — no emoji-class codepoints in ANY
#       working-tree text file, tracked or not — new files fail before
#       commit; cosmostrix fail blocks, strict detector, exit 1 on hits)
#   9.  Rust source LOC cap (owner rule — scripts/gates/check-loc.sh,
#       NIGHT-improve-44: hard limit 600 lines, tree-wide by file type,
#       no exemptions — over the cap means split, no mercy)
#       + src/ root single-file policy (NIGHT-blade-15: only main.rs at
#       src/ root, every other module in a subsystem dir/mod.rs)
#  10.  Rust toolchain version sync (scripts/gates/check-rust-version-sync.sh —
#       rust-toolchain.toml pin == Cargo.toml MSRV == workflow RUST_VERSION)
#  11.  Documentation disclaimer (scripts/gates/inject-disclaimer.sh --check —
#       every living .md carries the stale-data warning; --fix injects)
#  12.  rustfmt on ebpf/ (the pure-Rust eBPF crate — CI parity with
#       the Gate-keepers workflow, which runs this same command on
#       every push; NIGHT-improve-1 phase 3 replaced the clang-format
#       gate on bpf/*.c when the C objects were deleted)
#  13.  Test-tree discipline (owner rule, NIGHT-hunt-17 — every .rs
#       test file lives under test/, cosmostrix Pattern C: no tests/
#       autodiscovery directory, no *_tests.rs/*_test.rs under src/,
#       every [[test]] target and src/ #[path] wiring resolves under
#       test/)
#  14.  Language discipline (owner rule, NIGHT-hunt-19 —
#       scripts/gates/check-language.sh: non-Latin scripts outside
#       NON_LATIN_FIXTURE-marked coverage files plus an Indonesian
#       vocabulary detector; the repo is English-only, the sibling of
#       the emoji sweep for everything that sweep cannot see)
#  15.  Python lint + format (ruff, NIGHT-improve-13 — cosmostrix
#       gate parity for the scripts/ tree: ruff check (explicit
#       rule set E4/E7/E9/F/I, .ruff.toml) + ruff format --check
#       (line-length 100, the scripts/ house style); --fix runs
#       ruff check --fix + ruff format. The EXE001 shebang parity
#       cosmostrix checks here is already owned by section 7, the
#       permission guard — one contract, one place)
#  16.  Scripts LOC cap (owner rule, NIGHT-lts-2 —
#       scripts/gates/check-scripts-loc.sh, hard limit 1000 lines
#       for every .sh/.py under scripts/; # LOC_EXEMPT: marker =
#       tracked migration debt — the scripts twin of section 9's
#       600-line Rust cap, wider because a one-shot harness
#       legitimately bundles constants + stage table + verdict
#       plumbing, but no script grows unbounded)
#  17.  Release parity (NIGHT-lts-9 —
#       scripts/gates/check-release-parity.sh: the four arch-baseline
#       platforms' -C codegen tokens in .cargo/config.toml's
#       pro-linux-amd64-* aliases must equal the release workflow
#       matrix's rustflags, so a local alias build reproduces the
#       release optimization tier the README documents bit-for-bit;
#       a one-file edit can no longer silently break that contract)
#  18.  Prebuilt eBPF parity (NIGHT-ask-2 —
#       scripts/gates/check-prebuilt-parity.sh: the ebpf-prebuilt/
#       objects that make `cargo install zelynic` full-featured stay
#       sane ELFs, match their manifest.toml rows (blake3 + size,
#       night-dragon-maintenance-0), and pin the live ebpf/ tree
#       hash — any change under ebpf/
#       fails here until scripts/release/refresh-prebuilt.sh
#       regenerates the lane, so the registry tarball can never ship
#       objects that silently fell behind the sources they claim to
#       carry)
#  19.  Name-case rule (owner mandate, NIGHT-dinner-22 —
#       scripts/gates/check-name-case.py: the project name is
#       lowercase zelynic in every context, paths included; the one
#       uppercase survivor is the identifier family BRANDING 3.1
#       codified (ZELYNIC_* environment variables, the
#       ZELYNIC-DISCLAIMER marker, the banner titles heading the
#       scripts/ gate files). Every tracked file is scanned —
#       nothing excluded — and any other casing fails the push)
#
#  20.  Index completeness (NIGHT-total-lts-8 followup, the
#       owner-approved gate — scripts/gates/check-audits-index.sh:
#       every tracked docs/audits/*.md doc must carry a row in the
#       docs/README.md institutional-memory index (the lts-8
#       recipe: git ls-files 'docs/audits/*.md' minus the index's
#       audits/ link set = empty). lts-8's find was eighteen
#       sessions of audit docs shipping unindexed because nothing
#       failed — the gate inventory freeze is lifted for exactly
#       this check, so the map can never drift behind the records
#       again; coverage only, dead rows stay lts-6's instrument).
#       night-audit-3 extends the same recipe to the map's living
#       tree: every tracked docs/*.md (the index itself excepted),
#       docs/archive/*.md, docs/research/*.md, and
#       docs/research-future/*.md must carry a canonical ](...md)
#       row too — the ungated halves had drifted (the quota-saver
#       physics page and the v20-era archive had no rows)
#  21.  Secret-name consistency (night-dragon-maintenance-4 —
#       scripts/gates/check-secret-names.sh: every secrets.X reference
#       in any tracked file resolves to the canonical four-secret
#       inventory (GITHUB_TOKEN, CRATES_IO_TOKEN, GPG_SUBKEY_SEC,
#       GPG_SUBKEY_PW; the MAINTENANCE_PAT seat retired with
#       night-independent-4 — a stale spelling fails by name); the crates.io alias spellings (CARGO_TOKEN,
#       CRATES_TOKEN) are forbidden repo-wide and CARGO_REGISTRY_TOKEN
#       lives only at the workflow consumption site; every managed
#       secret stays wired to a workflow and named in
#       docs/MAINTENANCE.md's rotation table. A rogue spelling is a
#       silent no-op: Actions reads it as the empty string and the lane
#       publishes unauthenticated or skips signing with nothing failing)
#  22.  Fuzz includes (maintenance-5 —
#       scripts/gates/check-fuzz-includes.sh: harness-included files
#       compile standalone)
#  23.  CI runtime caps (night-zen-2 —
#       scripts/gates/check-timeout-caps.py: every job capped, none
#       below the 10-minute floor)
#  24.  Signature-asset evidence (night-art-master-1 —
#       scripts/gates/check-signature-assets.sh: the three-lane
#       protocol in assets/signature-assets.md (BLAKE3, SHA-512,
#       SHAKE256-64B) runs against the tracked bytes on every push —
#       the master logo, the eagle-eyes and QR artwork, and the D5
#       GPG trust anchors cannot be swapped or re-encoded while the
#       signed set still names the old digests; the gate also holds
#       the set contract (three sidecars, one identical path set, the
#       extend inventory) and a magic-byte sweep so an image in a
#       format the extend pattern does not name fails by name)
#  25.  Serde independence (night-independent-5 —
#       scripts/gates/check-serde-independence.py: the S1/X1 ban
#       holds beyond the root cargo deny invocation. Root, fuzz and
#       proofs lockfiles must carry zero serde-family packages (the
#       proofs zero joined the same day: the proptest bit-set
#       feature cut removed the last family member outside ebpf/),
#       and the ebpf lockfile may carry the family ONLY inside the
#       documented aya-build chain — any new consumer of serde,
#       serde_json, serde_core or serde_derive fails the push by
#       name, so the JSON stack can never re-enter the estate
#       quietly; a parse canary turns a blind dependency walk into
#       a loud red instead of a vacuous green)
# Pre-commit hook (NIGHT-dinner-1): the first wholesale run on a
# clone self-installs .githooks/pre-commit (git config
# core.hooksPath=.githooks — repo-local, never --global), so every
# future commit on that clone executes the commit-time prebuilt
# gate (scripts/gates/check-commit-gate.sh: parity + the
# ebpf/ <-> ebpf-prebuilt/ pairing rule) even when this wholesale
# script is forgotten. The hook enforces the same lane contract at
# commit time that section 18 enforces at push time.
#
# Missing tools are skipped with a warning so the gate stays usable
# on minimal development machines; CI runs this script WHOLESALE
# (the gate-keepers.yml wholesale job, full tool set installed, the
# NIGHT-hunt-23 class closure): every section, current and
# future, executes on every push — no gate can rot silently
# behind a missing CI mirror step again.
#
# Exit codes:
#   0 = all checks passed
#   1 = one or more checks failed

set -euo pipefail

# ── Colors ─────────────────────────────────────────────────────────────────
# night-cafe-1: the tiers come from the shared brand palette — the
# bash twin of src/output/color.rs — so this surface renders the exact
# values the CLI renders (mono when piped; the legacy RED/GREEN/
# YELLOW/NC names map onto the tiers inside the palette).
# shellcheck source=scripts/lib/ux_palette.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/ux_palette.sh"

PASS=0
FAIL=0
SKIP=0
FIX_MODE=false
# The zejtron summary port: a verdict that counts only passes and
# failures can read green while gates did not run in this seat. Every
# skipped or failed gate is recorded by name and the summary prints
# both lists, so a partial run can never masquerade as a full one
# (the night-dragon-maintenance-9 false green: markdownlint absent
# locally, seventeen violations counted only in CI).
SKIPPED_SECTIONS=()
FAILED_SECTIONS=()

if [[ "${1:-}" == "--fix" || "${1:-}" == "--fix-all" ]]; then
	FIX_MODE=true
fi

info() { echo -e "${GREEN}[PASS]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
# A skipped gate is a gate that did not run in this seat — tallied and
# named in the summary, never silently absorbed into a pass line. The
# CI wholesale seat installs every pinned tool and runs every section
# on every push, so anything skipped here is still enforced somewhere.
skip() {
	warn "$1"
	SKIP=$((SKIP + 1))
	SKIPPED_SECTIONS+=("$1")
}
fail() {
	echo -e "${RED}[FAIL]${NC} $1"
	FAIL=$((FAIL + 1))
	FAILED_SECTIONS+=("$1")
}
header() {
	echo ""
	echo "── $1 ──"
}

# ── 0. Pre-commit hook self-install (NIGHT-dinner-1) ─────────────
# The wholesale gates only run when remembered; the commit gate
# must run even when they are not. The first wholesale run on a
# clone therefore wires git to .githooks/pre-commit permanently:
# every future commit executes check-commit-gate.sh (prebuilt
# parity + the ebpf/ <-> ebpf-prebuilt/ pairing rule) with zero
# further setup. Idempotent, repo-local only (never --global), and
# harmless in CI where the checkout is disposable.
header "pre-commit hook (self-install)"
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
	hook_path="$(git config --local core.hooksPath || true)"
	if [ "${hook_path}" != ".githooks" ]; then
		git config --local core.hooksPath .githooks
		info "core.hooksPath=.githooks — every commit now runs the prebuilt commit gate"
	else
		info "core.hooksPath already .githooks — the commit gate is active"
	fi
else
	warn "not inside a git work tree — hook self-install skipped"
fi

# ── 1. Shell scripts (strict quad: bash -n + shellcheck + shfmt -d + source resolution) ───────
# Resolve the .sh file list once and reuse across the three sub-checks.
# Excludes .git and target/ trees; .git is repo metadata, target/ is
# build output (vendor-generated scripts there are not our concern).
SHELL_FILES=$(find . -name '*.sh' -not -path './.git/*' -not -path './target/*' 2>/dev/null)

# ── 1a. bash -n (syntax check) ─────────────────────────────────────────────
# Fast-fail pre-filter: if bash itself rejects the syntax, there is no
# point running shellcheck or shfmt — the file is not parseable. This
# catches unbalanced quotes/braces/heredocs in milliseconds, before the
# slower static-analysis tools even start.
header "bash -n (syntax)"
if [ -n "$SHELL_FILES" ]; then
	BASHN_ERR=0
	# shellcheck disable=SC2086 # word splitting is intentional for file list
	for f in $SHELL_FILES; do
		if ! bash -n "$f" 2>&1; then
			fail "bash -n: syntax error in $f"
			BASHN_ERR=$((BASHN_ERR + 1))
		fi
	done
	if [ "$BASHN_ERR" -eq 0 ]; then
		info "bash -n: all .sh files syntax-clean"
		PASS=$((PASS + 1))
	fi
else
	info "bash -n: no .sh files found"
	PASS=$((PASS + 1))
fi

# ── 1b. shellcheck (static analysis) ───────────────────────────────────────
header "shellcheck"
if command -v shellcheck >/dev/null 2>&1; then
	if [ -n "$SHELL_FILES" ]; then
		# -x follows `source` targets: shared libs (harness_lib.sh,
		# NIGHT-hunt-21) are checked in the sourcing scripts' context
		# too, not only standalone. Directives carry repo-root-relative
		# paths, and the gate always runs from the repo root.
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		if shellcheck -x ${SHELL_FILES} 2>&1; then
			info "shellcheck: all .sh files pass"
			PASS=$((PASS + 1))
		else
			fail "shellcheck: errors found in .sh files"
		fi
	else
		info "shellcheck: no .sh files found"
		PASS=$((PASS + 1))
	fi
else
	skip "shellcheck not installed — skipping"
fi

# ── 1c. shfmt -d (format check) ────────────────────────────────────────────
# Canonical style is shfmt's default: tab indent, function braces on
# their own line, case branches expanded. --fix runs `shfmt -w` to
# auto-canonicalize; the diff is then empty on the next run.
header "shfmt -d (format)"
if command -v shfmt >/dev/null 2>&1; then
	if [ -n "$SHELL_FILES" ]; then
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		if shfmt -d ${SHELL_FILES} 2>&1; then
			info "shfmt: all .sh files formatted"
			PASS=$((PASS + 1))
		else
			if $FIX_MODE; then
				# shellcheck disable=SC2086 # word splitting is intentional for file list
				if shfmt -w ${SHELL_FILES} 2>&1; then
					info "shfmt: auto-canonicalized (review $(git diff))"
					PASS=$((PASS + 1))
				else
					fail "shfmt: auto-format failed (review errors above)"
				fi
			else
				fail "shfmt: .sh files not formatted (run with --fix to auto-format)"
			fi
		fi
	else
		info "shfmt: no .sh files found"
		PASS=$((PASS + 1))
	fi
else
	skip "shfmt not installed — skipping (https://github.com/mvdan/sh)"
fi

# ── 1d. source resolution (NIGHT-blade-14) ────────────────────
# The one gap the triad left open: nothing ever EXECUTED a source
# line. bash -n is syntax-only; shellcheck -x follows the source=
# DIRECTIVE, which can point at the right file while the literal
# path went stale — exactly how scripts/depth/reload-test.sh shipped
# broken through the NIGHT-refactor-1 lib move (its directive said
# scripts/lib/, its source line still said its own directory, and
# the suite died on an unbound variable for root and non-root
# alike). This check resolves every `source X` / `. X` line the way
# bash would and verifies the target exists. No script-authored
# code is evaluated: the repo's two idioms (the cd/pwd idiom
# anchored at BASH_SOURCE[0], and a plain path relative to the
# sourcing script's own directory — never the caller's CWD) are
# resolved by construction; any other shape fails loudly, and a new
# idiom must extend this translator (fail-closed, never fail-open).
header "source resolution"
SRC_BAD=0
SRC_RE='^[[:space:]]*(source|\.)[[:space:]]+"\$\(cd[[:space:]]+"\$\(dirname[[:space:]]+"\$\{BASH_SOURCE\[0\]\}"\)(/(\.\.)+)*"[[:space:]]+&&[[:space:]]+pwd\)/([^"]+)"$'
SRC_PLAIN='^[[:space:]]*(source|\.)[[:space:]]+([^"$][^[:space:]]*)[[:space:]]*$'
# shellcheck disable=SC2086 # word splitting is intentional for file list
for f in $SHELL_FILES; do
	fdir="$(dirname "$f")"
	while IFS= read -r line; do
		if [[ $line =~ $SRC_RE ]]; then
			climb="${BASH_REMATCH[2]}"
			target="${BASH_REMATCH[4]}"
			if [ ! -e "$fdir$climb/$target" ]; then
				fail "source resolution: $f: target missing: $line"
				SRC_BAD=$((SRC_BAD + 1))
			fi
		elif [[ $line =~ $SRC_PLAIN ]]; then
			rel="${BASH_REMATCH[2]}"
			if [ ! -e "$fdir/$rel" ]; then
				fail "source resolution: $f: target missing: $line"
				SRC_BAD=$((SRC_BAD + 1))
			fi
		else
			fail "source resolution: $f: unsupported idiom (extend the 1d translator): $line"
			SRC_BAD=$((SRC_BAD + 1))
		fi
	done < <(grep -E '^[[:space:]]*(source|\.)[[:space:]]' "$f" 2>/dev/null || true)
done
if [ "$SRC_BAD" -eq 0 ]; then
	info "source resolution: every source target resolves"
	PASS=$((PASS + 1))
fi

# ── 2. Yamllint ────────────────────────────────────────────────────────────
header "Yamllint"
if command -v yamllint >/dev/null 2>&1; then
	# CI parity: .github/** must pass the repo .yamllint config — the
	# same one the CI gatekeepers job enforces wholesale (line-length max
	# 120 included). dinner-28: --strict is on — yamllint's warning-level
	# findings (line length, truthy key shapes) fail the gate instead of
	# scrolling past as yellow text; every CI warning is a failure, none
	# silently ignored (verified clean on the current tree: no finding
	# needed fixing to turn strict on).
	GITHUB_YAML=$(find .github -name '*.yml' -o -name '*.yaml' 2>/dev/null)
	YAML_OK=0
	if [ -n "$GITHUB_YAML" ]; then
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		yamllint -c .yamllint --strict ${GITHUB_YAML} 2>&1 || YAML_OK=1
	fi
	if [ "$YAML_OK" -eq 0 ]; then
		info "yamllint: all .github YAML files pass (repo config)"
		PASS=$((PASS + 1))
	else
		fail "yamllint: errors found in YAML files"
	fi
else
	skip "yamllint not installed — skipping"
fi

# ── 3. Actionlint ──────────────────────────────────────────────────────────
header "Actionlint"
if command -v actionlint >/dev/null 2>&1; then
	# NIGHT-runner-1: the runner-label allowlist rides the repo's
	# actionlint.yaml — 1.7.x never auto-detects a repo-local config
	# (only the user's own config dir), and the pinned 1.7.7 predates
	# Ubuntu 26.04's GA, so the explicit flag keeps this seat and CI
	# on the one contract (see actionlint.yaml's header).
	if actionlint -config-file actionlint.yaml .github/workflows/*.yml 2>&1; then
		info "actionlint: all workflow files pass"
		PASS=$((PASS + 1))
	else
		fail "actionlint: errors found in workflow files"
	fi
else
	skip "actionlint not installed — skipping"
fi

# ── 4. TOML Syntax ─────────────────────────────────────────────────────────
header "TOML Syntax"
if command -v python3 >/dev/null 2>&1; then
	TOML_ERR=0
	while IFS= read -r -d '' f; do
		if ! python3 -c "import tomllib, sys; tomllib.load(open(sys.argv[1], 'rb'))" "$f" 2>/dev/null; then
			echo -e "${RED}INVALID TOML: ${f}${NC}"
			TOML_ERR=$((TOML_ERR + 1))
		fi
	done < <(find . -name '*.toml' -not -path './target/*' -not -path './.git/*' -print0 2>/dev/null)
	if [ "$TOML_ERR" -eq 0 ]; then
		info "TOML: all .toml files valid"
		PASS=$((PASS + 1))
	else
		fail "TOML: ${TOML_ERR} file(s) have syntax errors"
	fi
else
	skip "python3 not installed — skipping"
fi

# ── 5. Codespell ──────────────────────────────────────────────────────────
header "Codespell"
if command -v codespell >/dev/null 2>&1; then
	if codespell --config .codespellrc . 2>&1; then
		info "codespell: no spelling errors"
		PASS=$((PASS + 1))
	else
		# Deliberately NOT auto-fixed even under --fix: codespell -w
		# would rewrite identifiers, ASCII art, and URLs where apparent
		# misspellings are intentional (see .codespellrc ignore list).
		fail "codespell: spelling errors found (never auto-fixed - review manually)"
	fi
else
	skip "codespell not installed — skipping"
fi

# ── 5b. Markdown lint (markdownlint-cli2, repo .markdownlint.json) ─────────
# NIGHT-improve-38: docs tidying — every *.md must pass the repo's
# markdownlint config (.markdownlint.json, MD013 line-length disabled so
# the prose-heavy docs breathe). The same shape yamllint carries for
# YAML and ruff carries for Python: one linter, one config, one gate.
# Skips gracefully when markdownlint-cli2 is not on PATH (local
# machines without node); CI installs it pinned (gate-keepers.yml).
header "Markdown lint (markdownlint-cli2)"
if command -v markdownlint-cli2 >/dev/null 2>&1; then
	# markdownlint-cli2 uses glob patterns natively — the '!' prefix
	# excludes. CHANGELOG.md and docs/archive/** are frozen history
	# (the v20-era split file moved from the root into docs/archive/
	# in the NIGHT-improve-43 re-issue — the docs/archive/**
	# exclusion is its lint shield now)
	# (the keepachangelog format's repeated headings, inline HTML
	# commit refs, and mixed list styles are the format's own shape,
	# not lint debt). The repo's .markdownlint.json config (MD013
	# line-length, MD024 duplicate-heading, MD033 inline-HTML, etc.
	# disabled where they conflict with the repo's established style)
	# is read automatically from the repo root.
	MD_OK=0
	if $FIX_MODE; then
		markdownlint-cli2 --fix '**/*.md' '!CHANGELOG.md' '!docs/archive/**' \
			'!target/**' '!ebpf/target/**' '!node_modules/**' 2>&1 || MD_OK=1
		# Re-check after fix: auto-fix may not resolve everything.
		markdownlint-cli2 '**/*.md' '!CHANGELOG.md' '!docs/archive/**' \
			'!target/**' '!ebpf/target/**' '!node_modules/**' 2>&1 || MD_OK=1
	else
		markdownlint-cli2 '**/*.md' '!CHANGELOG.md' '!docs/archive/**' \
			'!target/**' '!ebpf/target/**' '!node_modules/**' 2>&1 || MD_OK=1
	fi
	if [ "$MD_OK" -eq 0 ]; then
		info "markdownlint: all .md files pass (repo .markdownlint.json config)"
		PASS=$((PASS + 1))
	else
		fail "markdownlint: markdown issues found (run with --fix to auto-fix where possible)"
	fi
else
	skip "markdownlint-cli2 not installed — skipping (npm install -g markdownlint-cli2)"
fi

# ── 6. SPDX License Headers (scripts/gates/check-headers.sh) ──────────────────
# Dual-line contract (Copyright + SPDX-License-Identifier) across
# rs/c/h/py/sh/toml/yml/yaml/md, including untracked-but-present files
# (pre-commit proxy parity). CHANGELOG.md is excluded as frozen history.
header "SPDX License Headers (check-headers.sh)"
if [ -f scripts/gates/check-headers.sh ]; then
	if bash scripts/gates/check-headers.sh 2>&1; then
		info "license headers: all source, config, and doc files carry the header"
		PASS=$((PASS + 1))
	else
		fail "license headers: violations found (no auto-fix - add the 2-line header)"
	fi
else
	skip "check-headers.sh not found — skipping"
fi

# ── 7. File Permission Guard (644/755 owner rule) ─────────────────────────
# Tracked files 644 (755 when executable), directories 755, shebang
# parity. --fix runs the guard with --fix (chmod in place; the
# 644/755 exec-bit flips are visible in git diff, the umask-level
# 664/775 repairs are invisible because git records only the exec bit).
header "Permission Guard (644/755)"
if [ -f scripts/gates/check-permissions.sh ]; then
	if $FIX_MODE; then
		if bash scripts/gates/check-permissions.sh --fix 2>&1; then
			info "permissions: violations auto-fixed (review git diff for exec-bit changes)"
			PASS=$((PASS + 1))
		else
			fail "permissions: violations not fully auto-fixable (review output above)"
		fi
	else
		if bash scripts/gates/check-permissions.sh 2>&1; then
			info "permissions: files 644, executables and directories 755"
			PASS=$((PASS + 1))
		else
			fail "permissions: violations found (auto-fixable via --fix)"
		fi
	fi
else
	skip "check-permissions.sh not found — skipping"
fi

# ── 8. Emoji Sweep (repo-wide) ─────────────────────────────────────────────
# Owner rule: the project carries no emoji anywhere — docs, source,
# scripts, configs alike. The detector scans anything that decodes as
# strict UTF-8, so file types cannot escape it by extension.
# Excluded: .git, target, the binary logo asset, lockfiles, and
# CHANGELOG.md (a frozen historical record — archive content is
# never rewritten, the same exclusion policy as the docs audit)
# plus docs/archive/ — the frozen-history home the NIGHT-dinner-15
# restoration created (restored pre-v11 entries ride the identical
# never-rewritten policy). The former CHANGELOG-V11-ERA.md root
# duplicate was removed in NIGHT-dinner-19; the skip set keeps its
# entry so an old checkout running the sweep still excludes it.
header "Emoji Sweep (repo-wide)"
if command -v python3 >/dev/null 2>&1; then
	EMOJI_RC=0
	python3 - <<'PYEOF' || EMOJI_RC=1
import sys
from pathlib import Path

# Emoji-class codepoint ranges (enough coverage for the sweep; the
# goal is to block emoji, not to enumerate every Unicode symbol).
RANGES = (
    (0x1F000, 0x1FFFF),  # astral emoji (incl. regional indicator flags)
    (0x2600, 0x27BF),   # Miscellaneous Symbols .. Dingbats
    (0x2300, 0x23FF),   # Misc Technical (clocks, media controls, key caps)
    (0x2B00, 0x2BFF),   # Misc Symbols and Arrows (stars, thick arrows)
    (0xFE0F, 0xFE0F),   # Variation Selector-16 (emoji presentation)
    (0xFE0E, 0xFE0E),   # Variation Selector-15 (text presentation)
    (0x200D, 0x200D),   # Zero-Width Joiner (emoji composition)
)

# Allowed non-ASCII (typographic house style, never flagged): prose
# arrows U+2190..21FF, box drawing + geometric U+2500..25FF, em/en dash,
# ellipsis, bullet, math operators. None of those ranges intersect the
# fail blocks, so the allowlist needs no carve-outs.

def is_emoji(cp: int) -> bool:
    return any(lo <= cp <= hi for lo, hi in RANGES)

SKIP_DIRS = {".git", "target"}
SKIP_FILES = {"CHANGELOG.md", "CHANGELOG-V11-ERA.md", "CHANGELOG-V20-ERA.md"}
# The frozen-history home: docs/archive/ holds restored records that
# are never rewritten (NIGHT-dinner-15; the v20-era file moved there
# from the root in the NIGHT-improve-43 re-issue) — the same policy
# as the root changelog files above, scoped by path prefix so only
# this one directory is exempt. The name set above stays name-based,
# so it keeps matching the era file at either home.
SKIP_PREFIXES = ("docs/archive/",)
SKIP_SUFFIXES = (".png", ".lock")
hits = []
for path in Path(".").rglob("*"):
    if any(part in SKIP_DIRS for part in path.parts):
        continue
    if any(str(path).startswith(p) for p in SKIP_PREFIXES):
        continue
    if path.name in SKIP_FILES or path.suffix in SKIP_SUFFIXES or not path.is_file():
        continue
    try:
        text = path.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        continue
    for lineno, line in enumerate(text.splitlines(), 1):
        if any(is_emoji(ord(ch)) for ch in line):
            hits.append(f"{path}:{lineno}")

for h in hits[:20]:
    print(f"  emoji in: {h}")
if len(hits) > 20:
    print(f"  ... and {len(hits) - 20} more hit(s) not listed")

sys.exit(1 if hits else 0)
PYEOF
	if [ "$EMOJI_RC" -eq 0 ]; then
		info "emoji sweep: no emoji-class codepoints in working-tree text files (tracked + untracked)"
		PASS=$((PASS + 1))
	else
		fail "emoji sweep: emoji found (review the file:line list above)"
		warn "the sweep is working-tree-wide by design — untracked local artifacts (session logs, scratch dumps) are swept too; move them out of the repo or delete them"
	fi
else
	skip "python3 not installed — skipping"
fi

# ── 9. Rust Source LOC Cap (owner rule: 600, NIGHT-improve-44) ──────────────
# Hard limit from docs/RULES.md "Source file size cap". A file over the
# cap passes ONLY with a self-declared `// LOC_EXEMPT:` marker plus a
# one-line justification (tracked migration debt, not silent rot).
# NIGHT-blade-15: the same gate now also enforces the src/ root
# single-file policy (src/ root holds only main.rs; every other
# module lives in its subsystem directory as dir/mod.rs).
header "Rust LOC Cap + src Root Layout (check-loc.sh)"
if [ -f scripts/gates/check-loc.sh ]; then
	if bash scripts/gates/check-loc.sh 2>&1 | tail -20; then
		info "LOC cap + src root layout: all Rust files within policy"
		PASS=$((PASS + 1))
	else
		fail "LOC cap: file(s) over 600 lines — the no-mercy era: split them (NIGHT-improve-44)"
	fi
else
	skip "check-loc.sh not found — skipping"
fi

# ── 10. Rust Toolchain Version Sync ────────────────────────────────────────
# rust-toolchain.toml channel (authoritative pin) must agree with the
# Cargo.toml MSRV and every workflow RUST_VERSION env. Channel aliases
# (stable/beta/nightly) are rejected under the dormant-mode policy.
header "Rust Version Sync (check-rust-version-sync.sh)"
if [ -f scripts/gates/check-rust-version-sync.sh ]; then
	if bash scripts/gates/check-rust-version-sync.sh 2>&1; then
		info "rust version: toolchain pin, MSRV, and CI pins in sync"
		PASS=$((PASS + 1))
	else
		fail "rust version: sources out of sync (fix with ./scripts/dev/rust-version-to.sh <X.Y.Z>)"
	fi
else
	skip "check-rust-version-sync.sh not found — skipping"
fi

# ── 11. Documentation Disclaimer ──────────────────────────────────────────
# Every living .md file carries the stale-data disclaimer at the bottom
# (CHANGELOG.md excluded as frozen history). --fix auto-injects.
header "Documentation Disclaimer (inject-disclaimer.sh)"
if [ -f scripts/gates/inject-disclaimer.sh ]; then
	if bash scripts/gates/inject-disclaimer.sh --check 2>&1; then
		info "disclaimer: all living .md files carry the stale-data warning"
		PASS=$((PASS + 1))
	else
		if $FIX_MODE; then
			if bash scripts/gates/inject-disclaimer.sh >/dev/null 2>&1; then
				info "disclaimer: auto-injected (review git diff)"
				PASS=$((PASS + 1))
			else
				fail "disclaimer: auto-inject failed"
			fi
		else
			fail "disclaimer: .md file(s) missing the stale-data warning (auto-fixable via --fix)"
		fi
	fi
else
	skip "inject-disclaimer.sh not found — skipping"
fi

# ── 12. rustfmt (ebpf/ pure-Rust crate, exact CI parity) ──────────────────────
# The Gate-keepers workflow runs this exact command on every push
# (NIGHT-improve-13 moved the check wholesale here — one check, one
# place; the compile-carrying CI jobs build the crate with the same
# pinned nightly, NIGHT-improve-1 phase 3 retired the old
# clang-format gate with the C files). This check runs the CI
# command so a formatting regression cannot slip locally. The crate
# resolves its own toolchain from ebpf/rust-toolchain.toml.
header "rustfmt (ebpf/ crate, CI parity)"
if [ -d ebpf ]; then
	# Subshell: the cd must not leak into the gates below.
	# NIGHT-blade-18: cargo must EXIST before the verdict is rendered
	# -- the old shape ran the subshell blind, and an absent cargo
	# (exit 127, a PATH-stripped shell) failed into the same "needs
	# formatting" line as a real fmt diff, sending the engineer to
	# reformat a tree that was already canonical (caught live when a
	# timed-out agent shell lost its cargo PATH mid-session).
	if ! command -v cargo >/dev/null 2>&1; then
		fail "rustfmt: cargo not on PATH -- fix the toolchain environment (the tree cannot be checked from here)"
	elif (cd ebpf && cargo fmt --all -- --check) 2>&1; then
		info "rustfmt: ebpf/ formatted (exact CI command)"
		PASS=$((PASS + 1))
	else
		fail "rustfmt: ebpf/ needs formatting (run: cd ebpf && cargo fmt)"
	fi
else
	skip "ebpf/ directory not found — skipping"
fi

# ── 13. Test-Tree Discipline (owner rule, NIGHT-hunt-17) ──────────────────
# Every .rs test file lives under the single top-level test/ tree
# (cosmostrix Pattern C): no Cargo tests/ autodiscovery directory
# (autotests = false keeps the old path inert), no *_tests.rs or
# *_test.rs module files under src/, every [[test]] target declared
# in Cargo.toml points under test/, and every #[path] module wiring
# inside src/ resolves into test/. Test code gets the same one-tree
# discipline as production code — one tree, one place.
header "Test-Tree Discipline (all .rs test files under test/)"
DISC_OK=true
if [ -d tests ]; then
	fail "test-tree: tests/ directory exists — its contents belong under test/ (autotests = false)"
	DISC_OK=false
fi
STRAY_TEST_FILES=$(find src -type f \( -name '*_tests.rs' -o -name '*_test.rs' \) 2>/dev/null)
if [ -n "$STRAY_TEST_FILES" ]; then
	fail "test-tree: test module files under src/ (they belong under test/):"
	echo "$STRAY_TEST_FILES"
	DISC_OK=false
fi
BAD_TEST_PATHS=$(sed -n '/^\[\[test\]\]/,/^\[/{s/^path[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p;}' Cargo.toml 2>/dev/null | grep -v '^test/' || true)
if [ -n "$BAD_TEST_PATHS" ]; then
	fail "test-tree: [[test]] target path(s) outside test/:"
	echo "$BAD_TEST_PATHS"
	DISC_OK=false
fi
BAD_MOD_PATHS=$(grep -rn '#\[path = ' src/ 2>/dev/null | grep -v '/test/' || true)
if [ -n "$BAD_MOD_PATHS" ]; then
	fail "test-tree: #[path] module wirings in src/ that do not resolve under test/:"
	echo "$BAD_MOD_PATHS"
	DISC_OK=false
fi
if $DISC_OK; then
	info "test-tree: disciplined (no tests/, no src/*_tests.rs, [[test]] and #[path] under test/)"
	PASS=$((PASS + 1))
fi

# ── 14. Language Discipline (owner rule, NIGHT-hunt-19) ─────────────
# The repo is English-only: comments, docs, script text, string
# literals (chat may be mixed-language; committed artifacts never
# are). Section 8 — the emoji sweep — blocks emoji codepoints; this
# gate blocks the two paths the sweep cannot see: non-Latin scripts
# (intentional Unicode coverage data self-declares via the
# NON_LATIN_FIXTURE: marker, the // LOC_EXEMPT discipline) and
# Indonesian vocabulary (the mixed-language directive quote leak).
header "Language Discipline (check-language.sh)"
if [ -f scripts/gates/check-language.sh ]; then
	if bash scripts/gates/check-language.sh 2>&1; then
		info "language: English-only discipline holds (no non-Latin prose, no Indonesian vocabulary)"
		PASS=$((PASS + 1))
	else
		fail "language: non-English content found (review the file:line list above)"
	fi
else
	skip "check-language.sh not found — skipping"
fi

# ── 15. Python lint + format (ruff, NIGHT-improve-13) ─────────────────────
# cosmostrix gate parity ("lint python"): the scripts/ tree (six
# python harnesses + helpers) gets the same lint+format gate the
# shell tree has had since the beginning. Rule set and line-length
# live in .ruff.toml — an EXPLICIT select (E4/E7/E9/F/I), never
# ruff's implicit defaults (those expand between releases; pinned
# findings only, the NIGHT-hunt-20 tool philosophy). The EXE001
# shebang/executable parity cosmostrix checks in its ruff section is
# deliberately NOT repeated here: section 7, the permission guard,
# already owns that contract repo-wide.
header "Python lint + format (ruff)"
PY_FILES=$(find scripts -name '*.py' -not -path '*/target/*' 2>/dev/null)
if [ -n "$PY_FILES" ]; then
	if command -v ruff >/dev/null 2>&1; then
		RUFF_OK=0
		# shellcheck disable=SC2086 # word splitting is intentional for file list
		if ! ruff check ${PY_FILES} 2>&1; then
			if $FIX_MODE; then
				# shellcheck disable=SC2086 # word splitting is intentional for file list
				if ruff check --fix ${PY_FILES} 2>&1; then
					info "ruff check: auto-fixed (review git diff)"
				else
					fail "ruff check: unfixable python lint errors remain (fix manually)"
					RUFF_OK=1
				fi
			else
				fail "ruff check: python lint errors found (auto-fixable via --fix)"
				RUFF_OK=1
			fi
		fi
		if $FIX_MODE; then
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			ruff format ${PY_FILES} 2>&1
		else
			# shellcheck disable=SC2086 # word splitting is intentional for file list
			if ! ruff format --check ${PY_FILES} 2>&1; then
				fail "ruff format: python files not formatted (auto-fixable via --fix)"
				RUFF_OK=1
			fi
		fi
		if [ "$RUFF_OK" -eq 0 ]; then
			info "ruff: all python files lint-clean and formatted (.ruff.toml contract)"
			PASS=$((PASS + 1))
		fi
	else
		skip "ruff not installed — skipping (pip install ruff, or fetch the static binary from https://github.com/astral-sh/ruff/releases)"
	fi
else
	info "ruff: no .py files found"
	PASS=$((PASS + 1))
fi

# ── 16. Scripts LOC Cap (owner rule: 1000, NIGHT-lts-2) ───────────────────
# The scripts twin of section 9: every .sh/.py under scripts/
# (recursive) stays under the hard cap; a file over the cap passes
# ONLY with a self-declared `# LOC_EXEMPT:` marker plus a one-line
# justification (tracked migration debt, not silent rot). The three
# flagship harnesses carried their markers before this checker
# existed — this section is what turned those declarations into a
# live, every-push audit.
header "Scripts LOC Cap (check-scripts-loc.sh, limit 1000)"
if [ -f scripts/gates/check-scripts-loc.sh ]; then
	if bash scripts/gates/check-scripts-loc.sh 2>&1 | tail -25; then
		info "scripts LOC cap: all .sh/.py under scripts/ within policy (limit 1000)"
		PASS=$((PASS + 1))
	else
		fail "scripts LOC cap: script file(s) over 1000 lines without an exemption marker (split them or add # LOC_EXEMPT:)"
	fi
else
	skip "check-scripts-loc.sh not found — skipping"
fi

# ── 17. Release Parity (NIGHT-lts-9) ────────────────────────────────
# The four release platforms' local build aliases must carry the
# same -C codegen tokens as the release workflow's matrix rustflags
# (the optimization-tier parity the README documents). The lint token
# (-D warnings) is deliberately out of scope: the release build adds
# it via matrix env, the local alias deliberately does not — parity
# is about the codegen tier, not the lint posture. The workflow's own
# "Verify arch-baseline inputs" tripwire holds the canonical constant
# per platform at build time; this gate holds the cross-file equality
# at every push, before any tag is pushed.
header "Release Parity (check-release-parity.sh)"
if [ -f scripts/gates/check-release-parity.sh ]; then
	if bash scripts/gates/check-release-parity.sh 2>&1; then
		info "release parity: all four platforms' local aliases match the release matrix -C tokens"
		PASS=$((PASS + 1))
	else
		fail "release parity: platform -C token drift between .cargo/config.toml and release.yml (a local release-shape build would not be the release shape)"
	fi
else
	skip "check-release-parity.sh not found — skipping"
fi

# ── 17b. Version Family Sync (night-cafe-mclaren-1) ─────────────────
# The release lane's parity tripwire holds the ROOT Cargo.toml to the
# tag; this gate holds the whole DETECTED crate family to the root —
# every family manifest and every family [[package]] entry in every
# tracked-or-uncommitted lock, wherever it lives. A drifted sibling
# fails at push time with the heal recipe, never inside a release.
header "Version Family Sync (check-version-family-sync.sh)"
if [ -f scripts/gates/check-version-family-sync.sh ]; then
	if bash scripts/gates/check-version-family-sync.sh 2>&1; then
		info "version family sync: every detected family manifest and lock entry carries the root version"
		PASS=$((PASS + 1))
	else
		fail "version family sync: a family manifest or lock entry drifted from the root version (heal with ./scripts/dev/version-to.sh)"
	fi
else
	skip "check-version-family-sync.sh not found — skipping"
fi

# ── 18. Prebuilt eBPF Parity ─────────────────────────────────────────────────
# The ebpf-prebuilt/ lane is what a plain `cargo install zelynic`
# embeds (the full-featured registry build). The gate holds its three
# contracts: sane ELF objects, manifest rows that match the disk, and
# the ebpf/ tree-hash pin — the staleness guard that forces a
# refresh-prebuilt.sh run after every ebpf/ change.
header "Prebuilt eBPF Parity (check-prebuilt-parity.sh)"
if [ -f scripts/gates/check-prebuilt-parity.sh ]; then
	if bash scripts/gates/check-prebuilt-parity.sh 2>&1; then
		info "prebuilt parity: ebpf-prebuilt/ objects + manifest + ebpf/ tree pin all agree"
		PASS=$((PASS + 1))
	else
		fail "prebuilt parity: the registry lane is stale or inconsistent (run ./scripts/release/refresh-prebuilt.sh and commit ebpf-prebuilt/)"
	fi
else
	skip "check-prebuilt-parity.sh not found — skipping"
fi

# ── 19. Name-Case Rule (owner mandate, NIGHT-dinner-22) ─────────────
# The project name is lowercase zelynic in every context — the
# nginx/curl convention BRANDING 3.1 codified in NIGHT-dinner-21.
# check-name-case.py scans EVERY tracked file and every tracked
# path (git ls-files — the .cargo/ and .github/ hidden trees
# included), classifies each name token case by case, and fails on
# any casing outside the two legal families: lowercase, and the
# identifier family (ZELYNIC_* env vars, the ZELYNIC-DISCLAIMER
# marker, the banner titles heading the scripts/ gate files). No
# file is excluded from the scan — a wrong-case name anywhere
# fails the push.
header "Name-Case Rule (check-name-case.py)"
if [ -f scripts/gates/check-name-case.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-name-case.py 2>&1; then
		info "name-case: the project name is lowercase everywhere (identifier family legal)"
		PASS=$((PASS + 1))
	else
		fail "name-case: wrong-case project name found (see the file:line:token list above)"
	fi
elif [ ! -f scripts/gates/check-name-case.py ]; then
	skip "check-name-case.py not found — skipping"
else
	skip "python3 not installed — skipping"
fi

# ── 20. Index Completeness (NIGHT-total-lts-8 followup; the
#        living-tree half rides night-audit-3) ──────────────────────
# The owner approved lifting the gate-inventory freeze for exactly
# this gate: lts-8's one find was the docs/README.md audits index
# drifting twenty docs behind the records across eighteen sessions,
# with nothing failing because no instrument owned COVERAGE — lts-6's
# stale-reference sweep checks that paths resolve, not that the map
# covers the directory it maps. The gate holds the recipe lts-8
# recorded (section 2 of its audit doc): tracked docs/audits/*.md
# minus the index's audits/ link set must be empty, so an audit doc
# that ships without an institutional-memory row fails the push —
# before the commit, since git ls-files sees staged files too.
# night-audit-3 extends the same recipe to the map's living tree:
# tracked docs/*.md (the index itself excepted), docs/archive/*.md,
# docs/research/*.md, and docs/research-future/*.md minus the
# index's canonical link set must be empty as well — the ungated
# halves had drifted, and now they cannot again.
header "Index Completeness (check-audits-index.sh)"
if [ -f scripts/gates/check-audits-index.sh ]; then
	if bash scripts/gates/check-audits-index.sh 2>&1; then
		info "index: every tracked audit doc and living doc carries a docs/README.md row (the map is complete)"
		PASS=$((PASS + 1))
	else
		fail "index: tracked doc(s) missing from the docs/README.md index (add the rows — the institutional memory must stay mappable)"
	fi
else
	skip "check-audits-index.sh not found — skipping"
fi

# ── 21. Secret-Name Consistency (night-dragon-maintenance-4) ────────
# The CI secret surface is exactly five names (see the gate header for
# the inventory and the silent no-op failure mode). The gate holds all
# four contracts — canonical references repo-wide, contained crates.io
# alias spellings, workflow liveness, rotation-table parity — so a
# renamed or rogue secret fails the push instead of shipping an
# unauthenticated publish or an unsigned release.
header "Secret-Name Consistency (check-secret-names.sh)"
if [ -f scripts/gates/check-secret-names.sh ]; then
	if bash scripts/gates/check-secret-names.sh 2>&1; then
		info "secret names: the four-secret inventory is canonical across workflows, docs, and scripts"
		PASS=$((PASS + 1))
	else
		fail "secret-name drift found (a secrets.X reference outside the canonical inventory, or the rotation table out of sync — see the gate output above)"
	fi
else
	skip "check-secret-names.sh not found — skipping"
fi

# ── 22. Fuzz Include Law (night-dragon-maintenance-5) ───────────────
# The fuzz lane's path-include contract, held locally: every
# src/-rooted file the harnesses include (plus their declared
# submodules) must be crate-import-free, so the harness compiles the
# same bytes the binary ships. One `crate::` path in an included file
# reds the fuzz CI lane while every other gate stays green - this gate
# catches it before the commit instead. Fail closed: no targets, no
# include, or a missing file is a failure, never a pass.
header "Fuzz Include Law (check-fuzz-includes.sh)"
if [ -f scripts/gates/check-fuzz-includes.sh ]; then
	if bash scripts/gates/check-fuzz-includes.sh 2>&1; then
		info "fuzz include law: the harness includes compile standalone (no harness drift)"
		PASS=$((PASS + 1))
	else
		fail "fuzz include law: an included file carries crate:: in code (see the file:line list above - reach the sibling through super:: instead)"
	fi
else
	skip "check-fuzz-includes.sh not found — skipping"
fi

# ── 23. CI Runtime Caps (night-zen-2) ──────────────────────
# docs/RULES.md "CI Runtime Caps" is the rule's home: every workflow
# job declares timeout-minutes and no cap sits below the sanctioned
# floor (10 minutes) — an uncapped job hangs to the platform default
# instead of failing loudly, and a too-tight cap kills honest work on
# runner jitter. The gate parses the estate's yamllint-pinned shape
# (two-space job keys under jobs:) and fails with the file:job list.
header "CI Runtime Caps (check-timeout-caps.py)"
if [ -f scripts/gates/check-timeout-caps.py ] && command -v python3 >/dev/null 2>&1; then
	if python3 scripts/gates/check-timeout-caps.py 2>&1; then
		info "runtime caps: every job is capped and no cap sits below the floor"
		PASS=$((PASS + 1))
	else
		fail "runtime caps: an uncapped job or a below-floor cap found (see the file:job list above)"
	fi
elif [ ! -f scripts/gates/check-timeout-caps.py ]; then
	skip "check-timeout-caps.py not found — skipping"
else
	skip "python3 not installed — skipping"
fi

# ── 24. Signature-Asset Evidence (night-art-master-1) ────────────────
# The three-lane evidence protocol in assets/signature-assets.md was
# verified by hand once and owned by nothing afterwards: a re-encoded
# master logo or a re-keyed GPG anchor passed every lane while the
# signed set still described the old bytes. The gate runs all three
# lanes (b3sum, sha512sum, the fixed-64-byte SHAKE256 loop) and holds
# the set contract — three sidecars, one identical path set, the
# extend inventory — plus a magic-byte sweep for image formats the
# extend pattern does not name. Fail-closed by test: a corrupted
# digest row, a dropped sidecar row, and an unregistered image all
# red the push (the night-art-master-1 negative battery).
header "Signature-Asset Evidence (check-signature-assets.sh)"
if [ -f scripts/gates/check-signature-assets.sh ]; then
	if bash scripts/gates/check-signature-assets.sh 2>&1; then
		info "signature assets: the three evidence lanes reproduce the tracked bytes and the signed set is complete"
		PASS=$((PASS + 1))
	else
		fail "signature-asset evidence drift found (a digest does not match, the signed set drifted, or an image escaped it — see the gate output above)"
	fi
else
	skip "check-signature-assets.sh not found — skipping"
fi

# ── 25. Serde independence (night-independent-5) ──────────────────────────
# The S1/X1 ban holds beyond the root cargo deny invocation: zero
# serde-family packages on root/fuzz/proofs, and the ebpf family
# stays inside the documented aya-build chain. python3 is a hard
# dependency of the repo (check-policy.py, the sweep refresher) —
# the gate runs unconditionally and fails closed.
header "Serde Independence (check-serde-independence.py)"
if python3 scripts/gates/check-serde-independence.py 2>&1; then
	info "serde independence: the ban holds on every committed lockfile and manifest"
	PASS=$((PASS + 1))
else
	fail "serde independence drift found (a banned family member re-entered a clean lockfile, or the ebpf chain gained an undocumented consumer — see the gate output above)"
fi

# ── Summary ────────────────────────────────────────────────────────────────
echo ""
echo -e "${UX_BRAND}═══════════════════════════════════════════════════════════════${UX_RESET}"
echo -e "  Gatekeeper Results: ${GREEN}${PASS} passed${NC}, ${RED}${FAIL} failed${NC}, ${YELLOW}${SKIP} skipped${NC}"
if [ "${#SKIPPED_SECTIONS[@]}" -gt 0 ]; then
	echo "  Skipped gates — not run in this seat; the CI wholesale seat"
	echo "  installs every pinned tool and enforces them on every push:"
	for section in "${SKIPPED_SECTIONS[@]}"; do
		echo "    - ${section}"
	done
fi
echo -e "${UX_BRAND}═══════════════════════════════════════════════════════════════${UX_RESET}"

if [ "$FAIL" -gt 0 ]; then
	echo -e "${RED}COMMIT BLOCKED: ${FAIL} check(s) failed.${NC}"
	if [ "${#FAILED_SECTIONS[@]}" -gt 0 ]; then
		echo "Failed sections:"
		for section in "${FAILED_SECTIONS[@]}"; do
			echo "  - ${section}"
		done
	fi
	if ! $FIX_MODE; then
		echo "Fix the issues above, or run: ./scripts/gate-keepers.sh --fix"
		echo "(codespell findings are never auto-fixed - review those manually)"
	else
		echo "Auto-fixes applied where possible; remaining findings need manual"
		echo "attention. Re-run plain ./scripts/gate-keepers.sh to confirm."
	fi
	exit 1
else
	echo -e "${GREEN}All checks passed — safe to commit.${NC}"
	exit 0
fi
