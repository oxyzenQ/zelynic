<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-dragon-fly-1: the copy-paste capture manual (rev 4, the focus-era help-surface walk)

Date: 2026-11-29. Tree under test: `main` at `fba9874` (the source this
walk was written from and the tree the audit sandbox built and ran).
Rev 3 walked the surface at `b9a7766`; the night-focus-1..4 series then
landed on `main` and moved the help estate itself, so this rev re-walks
the whole ladder: the `help` verb joins the vocabulary (P6-a), the
`--print-json` note reads as a scope law (W3), the error tips speak one
house voice (P6-e), and the rate ladder speaks bytes (W2). Every
changed cell below was byte-verified against the freshly built
source-built flagship (v80.5.0-dragon.3, `local-pro-native-musl`,
`ZELYNIC_EBPF_LANE=source-built`) before this rev was written.

The owner's shape request for this rev: plain commands only — no
capture harness, no helper function, pure realtime usage. Each section
below is one paste block; run it, let the terminal scroll, and send the
whole scrollback back for the analyzer diff. The section letters match
rev 3's namespace so findings stay citable by ID; the case catalog with
per-case expected verdicts remains
`NIGHT_DRAGON_FLY_1_CLI_UX_E2E_MANUAL_2026-11-27.md` (rev 2) plus the
drift cells of this file. The one-shot battery
(`scripts/labs-exp/capture-cli-ux-e2e.sh`, 155 cases, ID-tagged) stays
available as the fast path for an ID-tagged log.

## The safety contract (read first)

- Everything below except the R-series runs WITHOUT sudo. The
  unpromoted refusal (the root gate's own wording) is audit material.
- The R-series is opt-in and owns its cleanup tail. Never run the
  apply cases unpromoted expecting them to succeed — under euid 0 they
  do, and a whole-fleet limit that outlives the walk is the documented
  accident shape (2026-11-27).
- `--reset-terminal` clears the screen by design — BYHAND only.

## Setup (paste once, the provenance header)

```sh
zelynic -V; uname -a; id -u
```

## E — environment and identity

```sh
zelynic -V
zelynic --version
```

## A — the help and metadata doors (now including the help verb)

```sh
zelynic --help
zelynic -h
zelynic
zelynic help
zelynic help strict
zelynic help s
zelynic help ee
zelynic help doctor
zelynic help help
zelynic help bogus
zelynic --help | head -3
zelynic --print-json --help
zelynic --print-json -h
zelynic --print-json -V
zelynic --print-json
zelynic s -V
zelynic doctor -V
```

BYHAND (A12): `zelynic --reset-terminal` — silent by design, clears
the screen; run by hand only when you actually want the reset.

Rev-4 laws the captures must show (verified on `fba9874`): `help` bare
prints the whole reference byte-identical to `--help` (exit 0); the
per-verb doors print that verb's own help bytes with the canonical
name (`help s` renders `Usage: zelynic strict`); an unknown topic is a
usage-class exit-2 block naming the verbs; the hidden vocabulary
resolves to nothing (the hunt-Z9 law); `--print-json` riding any help
door prints the scope note on stderr —
`--print-json arms the error door only (JSON reports: status,
list-apps, eagle-eyes --depth, doctor)` — one line, stdout clean.

## B — the per-verb local help doors (clap, exit 0)

```sh
zelynic strict -h
zelynic strict --help
zelynic s -h
zelynic block -h
zelynic unstrict -h
zelynic eagle-eyes -h
zelynic eagle-eyes --help
zelynic status -h
zelynic list-apps -h
zelynic doctor -h
zelynic sig -h
zelynic recover -h
zelynic help -h
zelynic strict -h --print-json
```

## X — the reference walk: every example the --help surface teaches, unpromoted

Typed exactly as `--help` prints them (minus the `sudo` prefix), at
the privilege-free rung. A grammar or parse rejection here is a real
finding; the expected shape on the enforcement verbs is the root
refusal (exit 1), never a silent no-op.

```sh
zelynic strict brave 100kb
zelynic strict brave -d 100kb
zelynic strict firefox -d 1mb -u 500kb
zelynic s nginx 500kb --per-socket
zelynic s brave::curl::pacman 1mb
zelynic s cg:1234::1245 100kb
zelynic s docker://nginx 100kb
zelynic s k8s://prod/web-abc 1mb
zelynic s netns://sandbox 500kb
zelynic s iface://red 2mb
zelynic block brave
zelynic b brave::curl::pacman
zelynic unstrict brave
zelynic u brave::curl::pacman
zelynic recover
zelynic status
zelynic list-apps
zelynic eagle-eyes </dev/null
zelynic eagle-eyes brave </dev/null
zelynic eagle-eyes 12345/brave/firefox </dev/null
zelynic eagle-eyes --interval 3s </dev/null
zelynic ee cg:1234 --depth
zelynic ee cg:1234 --depth --focus 5s
zelynic ee 12345 --depth --print-json
zelynic ee --deep </dev/null
zelynic doctor
zelynic sig
zelynic s --all 500kb
zelynic s --all -d 1mb -u 500kb
zelynic b --all
zelynic u --all
zelynic s brave 1mb --during 2h
zelynic b brave::curl --during 30m
zelynic s firefox 1mb --floor 100kb
zelynic s curl 1mb --floor-download 50kb --ceil-upload 200kb
zelynic s nginx 500kb --no-test
zelynic s brave 100kb --force-this
zelynic -v status
zelynic status --print-json
```

The live-monitor lanes ride `</dev/null` so the interactive gate
answers instead of waiting on a TTY (the D75 contract).

## C — the --print-json contract lanes

```sh
zelynic doctor --print-json
zelynic status --print-json
zelynic list-apps --print-json
zelynic eagle-eyes --depth --print-json
zelynic --print-json strictt
zelynic --print-json snapshot
zelynic --print-json __probe-serve
zelynic --print-json --verbos
zelynic --print-json s brave 1kb
zelynic --print-json sig
zelynic --print-json --color-mode 99
zelynic --print-json help bogus
zelynic help bogus --print-json
```

The last two are rev-4 lanes: the help verb's own JSON error door —
the unknown topic speaks the one-line JSON object (exit 1) in both
flag orders.

## D — the rescue, suggestion and wording lanes

Retired spellings (the redirect table):

```sh
zelynic strictt
zelynic sttict
zelynic statuss
zelynic observe
zelynic top
zelynic eagle-eye
zelynic limit-all
zelynic la
zelynic strict-single
zelynic strict-multi
zelynic ss
zelynic sm
zelynic block-single
zelynic block-multi
zelynic bs
zelynic bm
zelynic unstrict-single
zelynic unstrict-multi
zelynic us
zelynic um
zelynic strict-all
zelynic sa
zelynic block-all
zelynic ba
zelynic unstrict-all
zelynic ua
zelynic snapshot
zelynic restore
```

Flag rescues and the escape hatch:

```sh
zelynic --verbos
zelynic --VERBOS
zelynic --json
zelynic s brave 1kb --json
zelynic s brave 1kb --check-updat
zelynic s brave 1kb --check-updated
zelynic s brave 1kb --no-probe
zelynic ee brave --info
zelynic s brave 1mb --allow-dangerous
zelynic s brave 550kb -- -V
zelynic s brave 550kb -- -i
zelynic ee brave electron
zelynic ee brave/electron
```

Rev-4 drift on two cells: the retired `--no-probe` and
`--allow-dangerous` spellings no longer redirect — they die as
usage-class exit-2 errors whose tip names the modern spelling
(`a similar argument exists: '--no-test'` / `'--force-this'`).

The color-mode doors:

```sh
zelynic --color-mode
zelynic --color-mode 99 doctor
zelynic --color-mode 0 doctor
zelynic --color-mode 16 --verbos
c=$(zelynic --color-mode 0 --verbos 2>&1 | tr -cd "\033" | wc -c); printf "ESC bytes on the mono error lane: %s (expects 0)\n" "$c"
c=$(zelynic --color-mode 16 --verbos 2>&1 | tr -cd "\033" | wc -c); printf "ESC bytes on the 16-rung error lane: %s (expects > 0)\n" "$c"
r=$(zelynic --color-mode 16 --verbos 2>&1 | tr -cd "\033" | grep -c "38;2;" || true); printf "truecolor RGB escapes on the 16-rung: %s (remap law expects 0)\n" "$r"
```

The value lanes: rates, bounds, and the during grammar:

```sh
zelynic s brave 1kib
zelynic s brave 10mbps
zelynic s brave 1MB
zelynic s brave 5.5xb
zelynic s brave 500b
zelynic s brave 0.9kb
zelynic s brave 2tb
zelynic s brave 1000b
zelynic s brave 1kb --during 3min
zelynic s brave 1kb --during 0s
zelynic s brave 1kb --during 6y
zelynic s brave 1kb --during 30mn
zelynic s brave 1kb --during 1h30m
zelynic s brave 1kb --during 2.5h
```

Positional and grammar lanes:

```sh
zelynic s
zelynic s brave
zelynic s brave 1mb -d 2mb
zelynic s brave 1mb --floor 100kb --floor-download 50kb
zelynic s --all 500kb --per-socket
zelynic s brave::steam::curl 1mb --per-socket
zelynic s "" 1kb
zelynic s cg: 1kb
zelynic s cg:abc 1kb
zelynic s docker:// 1kb
zelynic ee ""
zelynic ee --interval 0s
zelynic ee --interval 61s
zelynic ee --focus 0s
zelynic ee --focus 31s
zelynic ee --focus 5s </dev/null
zelynic --check-update
zelynic status
zelynic list-apps
zelynic s brave 1kb
zelynic s k8s://prod/web 1kb
zelynic s netns://sandbox 1kb
zelynic s iface://red 1kb
zelynic s brave::steam 100kb
zelynic s cg:1234::1245 100kb
```

## F — the color, wrap and environment law

```sh
NO_COLOR=1 zelynic --help | head -12
COLUMNS=40 zelynic --help | head -24
COLUMNS=200 zelynic --help | head -6
TERM=dumb zelynic doctor | head -12
NO_COLOR=1 zelynic s brave 1kb 2>&1 | head -6
COLUMNS=40 zelynic --print-json doctor | wc -l
LC_ALL=C zelynic --help | head -6
```

The `wc -l` cell is the one-line JSON contract: exactly 1.

## G — determinism (now with the same-bytes laws)

```sh
a=$(zelynic --help | sha256sum | cut -d" " -f1); b=$(zelynic --help | sha256sum | cut -d" " -f1); [ "$a" = "$b" ] && echo HELP-DETERMINISTIC || echo HELP-NONDETERMINISTIC
zelynic doctor --print-json >/tmp/zg-a 2>/dev/null; sleep 1; zelynic doctor --print-json >/tmp/zg-b 2>/dev/null; diff /tmp/zg-a /tmp/zg-b >/dev/null && echo DOCTOR-JSON-DETERMINISTIC || echo DOCTOR-JSON-DIFFERS
NO_COLOR=1 sh -c 'zelynic --help | sha256sum | cut -d" " -f1; zelynic help | sha256sum | cut -d" " -f1'
NO_COLOR=1 sh -c 'zelynic strict --help | sha256sum | cut -d" " -f1; zelynic help strict | sha256sum | cut -d" " -f1; zelynic s --help | sha256sum | cut -d" " -f1; zelynic help s | sha256sum | cut -d" " -f1'
```

Rev-4 pinned values on `fba9874`: the bare pair hashes identical
(`616b9ee7…`), the four-door verb pair hashes identical
(`941665a6…`) — the alias canonicalization renders the same bytes.
The hash lanes ride `NO_COLOR=1` ON PURPOSE (the 2026-11-30
owner-dump audit, F2): the capability probe keys on STDERR
(`src/output/color.rs`), so a piped help render in a tty-attached
shell still walks the ladder, reads the terminal's truecolor TERM,
and hashes STYLED bytes — a third deterministic mode, not
nondeterminism. Pinned mono (`616b9ee7…` / `941665a6…`) is what the
captures and the pins compare: forced mono is the one
environment-independent lane.

## S — the rev-4 hunts (this session, grounded in the current tree)

- S-H4: the scope note rides the help verb's bare door
  (`zelynic --print-json help`) — one stderr line, the reference on
  stdout, exit 0.
- S-H5: the suggestion gap — **CLOSED by the 2026-11-30 fix
  (commit 176f3315)**. `zelynic blockk` (the direct typo door)
  answers with clap's nearest-repair join; the help-topic door
  `zelynic help blockk` NOW carries the same sentence — the shared
  engine (the topic parses against a fresh command tree, clap's
  candidates ride, hidden ones drop — the hunt-Z9 law) and the
  shared sentence law the JSON contract renders. The live shape:

  ```text
  error: unknown help topic 'blockk'
    tip: some similar subcommands exist: 'b', 'block'
    tip: the verbs: strict, block, unstrict, recover, status, list-apps, eagle-eyes, doctor, sig
    tip: the whole reference: zelynic help (or 'zelynic --help')
  ```

  The JSON door joins the repair ahead of the verb list, exit 1:
  `{"error": "unknown help topic 'blockk'", "tip": "some similar
  subcommands exist: 'b', 'block'; the verbs: …"}`. The candidate
  list is the shared engine's, not a frozen one — clap bumps may
  shift it; the doors may never disagree (the test pin freezes the
  live bytes the way the strictt pin does).
- S-H6: `zelynic help --help` — the flag-shaped topic word lands on
  the help door's own help (exit 0), not an unknown-topic death.
- S-H7: the sweep-lane stray word, re-run on this tree: `s --all
  brave` now dies on the unit-ladder voice (`unknown unit 'brave'`)
  instead of rev 3's digit-crime prediction — the S-H1 cell is
  corrected in this rev, the product speaks the better sentence.

```sh
zelynic --print-json help
zelynic help blockk
zelynic blockk
zelynic help --help
zelynic s --all brave
zelynic s --all
zelynic --print-json s --all brave
zelynic s --all 500kb extra
```

The wording watchlist — **CLOSED by the 2026-11-30 unification
(commits dfdba618 + f3a7a02d)**: the color note speaks the truth
(`Color output follows the terminal — NO_COLOR=1 forces mono`), the
flag table's tokens ARE clap's value names (`--color-mode M` /
`--during DUR` / `--focus SEC` / `--interval SEC` — the usage errors
print the same token, `<M>`/`<DUR>`/`<SEC>`), and the range token is
`1s..30s` everywhere it renders (the root reference's `--focus
<1s..30s>`, the local help's doc comments, the interval twin
`1s..60s`). The pins above moved with the wording: on the fixed tree
the bare pair hashes `83e044bd…` and the four-door pair hashes
`9408d54f…` (mono lanes; the 2026-11-30 owner-dump audit's addendum
carries the record).

## R — the root lane (opt-in, owns its cleanup)

Preferred shape: the battery's root lane, which arms its own exit
trap (`unstrict --all` best-effort + the spawned sleep killed):

```sh
sudo -v && RUN_ROOT=1 bash scripts/labs-exp/capture-cli-ux-e2e.sh > zelynic-ndf1-e2e-root.log 2>&1
```

If you walk it by hand instead, run `sudo -v` first, then:

```sh
sleep 300 & echo $! > /tmp/zelynic-smoke.pid
sudo zelynic --check-update
sudo zelynic doctor
sudo zelynic sig
sudo zelynic status
sudo zelynic status --print-json
sudo zelynic list-apps
sudo zelynic list-apps --print-json
sudo zelynic recover
sudo zelynic -v status
sudo zelynic -v status --print-json
sudo zelynic strict sleep 1mb
sudo zelynic status
sudo zelynic ee sleep --depth
sudo zelynic ee sleep --depth --print-json
sudo zelynic s sleep 1mb --per-socket
sudo zelynic u sleep
sudo zelynic s sleep 500kb --during 30s
sudo zelynic u sleep
sudo zelynic u sleep
sudo zelynic ee --focus 5s </dev/null
```

BYHAND (R22/R23): `sudo zelynic ee cg:<ID> --depth --focus 5s` (pick
the ID from the list-apps row) and the fleet sweep
`sudo zelynic s --all 500kb` then `sudo zelynic u --all` — run only
when you accept it. The cleanup tail (never skip):

```sh
kill "$(cat /tmp/zelynic-smoke.pid)" 2>/dev/null; sudo zelynic unstrict --all; unset sleep_pid
```

R17's expectation is the W1 window echo
(`display_lines.rs:431`: `window: lifts itself at <wall UTC>
(<the operator's own spelling>)`), built at the apply instant
(night-focus-3), and the status `--print-json` row's window object
(`during` + `expires_at_utc`, `display_json_window.rs`). The battery
landed the pairing as R18 (2026-11-29): the case reads the standing
`--during` row at status time and answers the former blind spot in the
log itself (`window object: LIVE` / `ABSENT`), so the next capture
proves the pair or prints the honest absence. Old R18-R22 ride R19-R23.

## The drift verdict: rev-3 cells against `fba9874`

| Rev-3 cell | Rev-4 tree (`fba9874`) |
| --- | --- |
| A04 `zelynic help` refused (exit 1, tip to `--help`) | **EXIT 0** — the P6-a verb, the whole reference bare, byte-identical to `--help` |
| no per-verb topic door | **NEW** — `help <verb>` prints that verb's `--help` bytes; aliases canonicalize; unknown topic exit 2 with the verb list; hidden vocabulary filtered |
| scope note `--print-json ignored (JSON surface: …)` | **REWORDING** — `arms the error door only (JSON reports: status, list-apps, eagle-eyes --depth, doctor)` (W3) |
| D35 `--no-probe` redirect tip | **HARD ERROR** — exit 2, `a similar argument exists: '--no-test'` |
| D37 `--allow-dangerous` redirect tip | **HARD ERROR** — exit 2, `a similar argument exists: '--force-this'` |
| D60/D61 `Example: zelynic strict brave 100kb` | **VOICE** — `tip: zelynic strict brave 100kb` (P6-e, one house voice) |
| bytes ladder `1000 b/s` | **REWORDING** — `1000 B/s` (W2) |
| color-mode ladder `0 mono, 16, 8 or 256` | **REWORDING** — `0 mono, 16 palette, 8 or 256 (cube), 24 or 32 (truecolor)` |
| S-H1 expected the digit-crime voice on the sweep lane | **CELL CORRECTED** — the lane dies on the unit-ladder voice (`unknown unit 'brave'`) |
| `block` verb took no container grammar | **DOCS** — the container reference grammar (docker://, k8s://, netns://, iface://) is documented on the verb |
| status/list-apps/doctor verb descriptions | **DOCS** — each now names its JSON line (`--print-json for the JSON line`) |
| flag-table verb-help pointer | **REWORDING** — `each verb carries its own: 'zelynic strict -h' (or 'zelynic help strict')` |

## The audit sandbox's own honest record (2026-11-29, this rev's evidence)

The walk above ran in the audit sandbox against the source-built
flagship (tree `fba9874` clean, `refresh-prebuilt.sh --check` in sync,
nightly `nightly-2026-09-18` + `bpf-linker 0.11.1`, b3sum `1.8.7`):

- 195 walk cases + 134 battery cases captured; exit codes only 0, 1
  or 2 across the whole surface; zero panics, zero SIGPIPE kills.
- The rev-4 laws pinned byte-exact: help-bare and the four-door verb
  pair hash identical (G03/G04); G01/G02 determinism hold; A05
  broken-pipe exit 0; F06 one line under `COLUMNS=40`; D46/D47 color
  remap (0 ESC mono, 16 ESC on the 16-rung, 0 truecolor RGB).
- The sandbox kernel is below the eBPF floor (5.10, no cgroup v2):
  `doctor` says so itself (`NOT SUPPORTED`, ladder 9/10,
  `kernel_floor_met: false`) and every live lane refuses honestly
  (`root required — eBPF operations need CAP_BPF`). The live-monitor,
  window-echo and fleet lanes therefore ride the owner machine (the
  R-series) and the CI kernel matrix — nothing here was faked green.
- `sig` verified 5/6 depths on the source-built binary and printed
  `SIGNATURE: UNSIGNED` — the local-build law, honest by design.
- **One new finding, unlanded:** the help-topic typo door skips the
  suggestion engine (S-H5) — `zelynic help blockk` gives the flat
  verb list where the direct door gives the nearest-repair line.
  Class C candidate, the owner's call.
- The wording watchlist carries over open (three items above).

## Rev-4 freshness re-proof (2026-11-30, tree `911648dd`)

The CLI estate was re-diffed at the current head:
`git diff fba9874..911648dd -- src/cli src/commands` is empty —
every help byte, door, redirect, suggestion line and drift cell in
this file carries over unchanged; the walk below is still the
current surface. The one source-family commit between (`cb2ce561`,
night-simple-1) moved the version channel only (the Cargo surfaces
to `80.5.0-simple.1`, locks and the ebpf-prebuilt lane in parity):
a fresh build at head prints `v80.5.0-simple.1` on `-V` — expected,
not a finding; the `v80.5.0-dragon.3` mention above is this rev's
own sandbox record. Coverage re-proven from source at `911648dd`:
all ten canonical verbs (strict, block, unstrict, recover, status,
list-apps, eagle-eyes, doctor, sig, help) hold a door cell in the
walk, all four short aliases are typed, every example the reference
prints has an X-series lane, and every flag literal in
`src/commands/help_flags.rs` — including the retired
`--deep` / `--no-probe` / `--allow-dangerous` rescue lanes —
appears in the paste blocks.

## What to send back

The whole terminal scrollback, setup line through the last S-series
block (plus the root lane's log if it ran). The analyzer diffs it
against this file's drift cells and the rev-2 catalog's expectations —
every finding citable by ID. For an ID-tagged machine log instead, the
battery stays the fast path:
`ZELYNIC_BIN=/path/to/zelynic bash scripts/labs-exp/capture-cli-ux-e2e.sh`.

## Method notes

- The walk was re-derived from the CLI estate read whole at
  `fba9874`: `src/main.rs`,
  `src/cli/{root,surface,ux,argv,redirects,rescue,tips,suggestion,
  scope,json_error,styles,mod}.rs`, `src/commands/{help,help_flags,
  mod}.rs`, plus the runtime anchors the drift table cites
  (`commands/strict.rs`, `commands/strict_all.rs`,
  `ebpf/limiter/parse.rs`, `ebpf/display_lines.rs`,
  `ebpf/display_json_window.rs`, `ebpf/limiter/policy_label.rs`).
- The benchmark rule is honored by the letter: this task ships
  documentation only — no runtime code path changed — so no 10s A/B
  run is spent on it. The capture logs this walk produces stay the
  A/B baseline for every CLI UX fix that lands after.
- The night-focus series that moved the surface since rev 3 landed
  as `night-focus-1` (P1-P5), `night-focus-2` (P6-a..e + the
  matched-name law), `night-focus-3` (W1, W2) and `night-focus-4`
  (W3, W4) — the audit-side W5 (early-return doors) has no landing
  commit on `main` yet and stays queued, not forgotten.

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
