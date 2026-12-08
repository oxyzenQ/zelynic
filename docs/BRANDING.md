<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# zelynic Brand Guidelines

This document defines the visual identity and communication standards for the zelynic project. It ensures consistent branding across all touchpoints — from the GitHub repository to the CLI output and documentation.

---

## 1. Brand Identity

**zelynic** is a serious Linux bandwidth control system for process-aware monitoring, shaping, and validation. The brand reflects:

- **Technical Precision** — enforced by a pure eBPF datapath on cgroup v2
- **Reliability** — robust per-process network behavior control
- **Professionalism** — clean CLI, detailed diagnostics, and thorough validation
- **Clarity** — clean CLI output, box-mode monitoring (`eagle-eyes`)

---

## 2. Brand Color

**zelynic brand purple: `#A855F7` (RGB 168, 85, 247)** — the cosmostrix
branding color format, shared across the owner's projects.

The color is rendered in whatever depth the terminal actually supports
(capability-aware, ported from the cosmostrix output contract):

| Capability | Detection | Encoding |
|---|---|---|
| TrueColor | `COLORTERM=truecolor/24bit`, `TERM` contains `-direct`/`-truecolor`, or truecolor-native terminal names (alacritty, kitty, ghostty, wezterm, foot, contour) | `ESC[38;2;168;85;247m` |
| 256-color | `TERM` contains `256color` | `ESC[38;5;135m` (closest xterm-256 cube match) |
| 16-color | `TERM` set but unrecognized | `ESC[35m` (magenta) |
| Mono | `NO_COLOR`, `CLICOLOR=0`, or not a TTY (unless `CLICOLOR_FORCE=1`) | plain text |

There is no `--no-color` CLI option (NIGHT-hunt-5 owner mandate: purple
is branding, branding has no opt-out) — color is always on for
terminals, and the standard env vars above remain the only control
surface, exactly like cosmostrix.

Source of truth: `src/output/mod.rs` (`BRAND_PURPLE_RGB`, `brand_open()`).

Usage surfaces:

- `-V` / `--version` header (name + version + description) — regular weight
- `--help` banner and section headings — bold (single-tier help surface,
  NIGHT-improve-3: the former --help-all reference merged into --help);
  command group headings carry the same bold purple (NIGHT-improve-5:
  strict / limit / block / unstrict / monitor / system). The reference's
  GRAMMAR renders calm grey (NIGHT-hunt-35/39, the owner's tier law):
  every command synopsis whole-line, every option spelling token-wise
  (table columns and inline prose, the flag_row law), and — the hunt-39
  peak extension, owner approved — every target-form token (the
  `<process_name>` / `<cgroup_id>` / `<a>::<b>::<c>` placeholder shapes,
  the `cg:<cgroup_id>` prefix, the `docker://` and `k8s://` URI forms,
  the target_row law). Runnable examples stay status green; concrete
  examples and prose stay default
- clap error rendering — headers and Usage in bold purple via
  `clap_styles()` (`src/cli/styles.rs`); error labels bold red. Since
  the hunt-39 peak extension the suggestion CANDIDATES (a similar
  argument's / subcommand's spelling, the redirect successors) ride
  the grammar grey tier, the typed mistake keeps the invalid yellow,
  and the canonical `For more information, try '--help'.` footer
  composes its `--help` spelling grey (the ux bridge)
- `status` / `eagle-eyes` / `recover` / `list-apps` banners — bold
  (NIGHT-dinner-23 closed the gap where recover's banner rendered
  plain while this list had always named it bold; the recover report
  also joined the diagnostic family's verdict contract — State words
  in the bold semantic tier, orphan findings in warn, affirmative
  Result values in status green, partial-failure results in warn,
  quoted commands in suggestion white)
- `--check-update` report banner — bold

Status colors use the same capability tiers (owner color contract,
NIGHT-hunt-5 — cosmostrix S-master-HUNT-5 lineage):

| Semantic | RGB | Used for |
|---|---|---|
| Brand purple | `#A855F7` | banners, section headings, Usage headers |
| Status green | `#50FA7B` | affirmative doctor verdicts (YES, SUPPORTED), up-to-date |
| Error red | `#FF5A5A` | `error:` labels and error bodies |
| Warning yellow | `#FFEB3C` | `!` warning labels, warnings, update-available |
| Suggestion white | `#DCEBFF` | the status-frame contracts that wrap runnable commands directly (display.rs stale lines, recover.rs action lines) — content, not grammar |
| Grammar grey | `#8B8B8B` | help synopses, option spellings, and target-form tokens (flag_row / target_row); error-lane suggestion candidates, redirect successors, and the footer's `--help` (clap valid, hunt-39 peak law); passive `tip:` / `hint:` advice on the labeled error lane since NIGHT-improve-73 — one advisory tier on both the clap and ux error surfaces |

All styled output degrades to plain text when piped so ANSI codes never
leak into scripts, logs, or JSON consumers. Every user-facing print goes
through the broken-pipe-safe macros (`println_safe!` / `eprintln_safe!` /
`eprint_safe!`)
so piping into a short reader (`zelynic --help | head -2`) truncates
cleanly instead of panicking with exit 101. One color law governs every
surface since NIGHT-improve-73: `--color-mode` (and the env ladder)
answers for the clap error render too — Mono strips the clap render to
plain text, Color16 swaps the palette mapping in, and the colored rungs
emit clap's ANSI bytes unchanged.

Exit-code contract: clap usage errors exit 2; runtime failures exit 1.

### 2.1. Monitor layout (NIGHT-hunt-7)

The `eagle-eyes` monitor renders "boring but elegant flagship"
(owner contract): one bold-purple title bar filled to the full frame
width, regular-purple column headers, thin separators, right-aligned
numerics, and no per-cell noise (values are never packed as
`89 (1.2 MB)` — that is what the RATE column is for).

- Title bar: `╭──…── zelynic eagle-eyes ──…──╮`, bold purple —
  the frame's TOP border (NIGHT-boost-20): rounded corners
  connecting to the bar's own fill; identity only, the fill owning
  both corners since NIGHT-engrave-3 retired the top-right key
  hint (the legend lives in the footer's status line alone).
  NIGHT-engrave-12: the title rides the MIDDLE of the bar — the
  former fixed `╭───` prefix (one trailing space) hugged it to the
  top-left; the
  leftover columns now flank it as two balanced dash runs around
  one gutter each side (the floor left, the remainder right, the
  `{:^}` convention). NIGHT-engrave-11: at the sweep-capable depths
  the bar's furniture (corner, flank fills, corner) sweeps the
  frame's wave ACROSS the columns while the core label stays flat
  bold brand — identity never dims; the flat rungs keep the flat
  bytes.
- Column headers: `top process  download  upload  total`, regular
  purple (NIGHT-engrave-1: lowercase, the owner's exact titles).
  NIGHT-engrave-4: the `top process` title spans the whole identity
  region (rank cell + gap + label column) so it starts at the
  frame's canonical text column — the same line every footer and
  note row starts on — and the numeric titles close at the
  two-column right gutter, the mirror of the left: the table's
  figures end two columns before the right rail on BOTH edges,
  symmetric air (the owner's border-gap audit).
- Frame borders (NIGHT-boost-20; margins NIGHT-engrave-8; the
  horizontal masterclass NIGHT-engrave-11): gradient side rails
  and a closing floor row that sweeps the same wave across the
  columns — the active theme's brand color sweeping dark-bright-dark
  down the frame AND across its horizontals (the cosmostrix
  msg-border BD-02 triangle-wave contract, the floor's bright
  foundation re-expressed as the sweep's glowing center: dark
  corners, one continuous wave on all four edges). The box sits ONE column inside the
  terminal on each side — both rails exactly one column from the
  edges, the final terminal column never painted (terminal physics:
  a row that paints the last column leaves the cursor pending-wrap,
  where the trailing erase-to-EOL eats the right rail on some
  terminals) — so the frame renders identically everywhere.
- Rows and totals: terminal default color — the purple frame carries
  the brand so data stays maximally readable.
- The layout re-probes width AND height every frame (TIOCGWINSZ), so
  resizing the terminal adapts on the next refresh: columns degrade
  (RATE first), labels truncate with an ellipsis, and the
  row count follows the height (NIGHT-boost-1: no --limit, no cap —
  the window IS the budget) so frames never scroll.
- Refresh cadence: `--interval` (1s..60s, default 1s — realtime
  precision); the RATE column divides deltas by exactly that interval.
- Eagle-eyes detail (NIGHT-hunt-8; the two-level tree of
  NIGHT-boost-21): multi-tenant cgroups carry a
  `+N` process suffix — `cg:73386 (alacritty +3)` — and up to four
  detail lines naming the socket-holding processes inside. A
  one-socket process renders inline:
  `└ curl (4242) → 142.250.191.78:443`; a multi-socket process
  expands its endpoints as indented children under a count-carrying
  header: `└ firefox (4242) 3 sockets:` with `├`/`└` endpoint
  children (two shown in the ranked table, all of them in the focus
  view). Endpoints name their protocol
  (`tcp 142.250.185.78:443`, `udp 8.8.8.8:53` — every proto since
  night-improve-61), busy sockets flagged `[busy]`; remaining
  holders collapse into `+N more socket-holding processes`. Detail
  lines count against the height budget so frames never scroll.
- Footer block (NIGHT-engrave-4, the owner's dashboard rebuild; the
  NIGHT-engrave-6 speed pair seated below the story row): the
  bottom block reads in the owner's exact line order — `top consumer
  is curl` (the name brand purple, the engrave-1 contract: the one
  living thing in the grey block), `478 packets + 1 cgroups` (grey,
  session horizon), `total usage internet in 1h:20s = 10.2 GB` (grey,
  SI decimal — the same ladder every byte figure rides),
  `peak arrival dl | ul = 20.2 GB/s | 1.0 GB/s` and `avg arrival dl |
  ul = 10.2 GB/s | 1.1 MB/s` (grey — the session speed pair: the peak
  and the average per direction, arrival-labeled since
  night-private-research-7 — pre-verdict figures, so a peak above the
  policy is the demand the limit absorbed; same watched scope and
  same clock as the total row above them, honest `0 B/s` zeroes at
  rest),
  `limit target with 'sudo zelynic ss curl 100kb'` (grey prefix,
  the quoted command in the ACTIVE theme's brand tier since
  NIGHT-engrave-7 — purple under netrunner, the theme's own accent
  under itself: the frame's two living accents, the consumer's name
  and the command to act on it), the status line, and the build stamp
  (purple). Purple grid and stamp, brand-tier consumer name and
  command, grey everything else: subordinate information
  dimmer than the data it annotates, actionable accents brighter.

#### 2.1.1. The report-table family (NIGHT-engrave-5)

The eagle-eyes table style is the ONE table style: `sudo zelynic
status` and `zelynic list-apps` (the REPORT surfaces — command
output that is a table) answer to the same contract the monitor's
table carries, in the surface classes below. The owner's audit
caught status as the last uppercase holdout: `CGROUP / DOWNLOAD /
UPLOAD / ALLOWED / DROPPED` over a plain hyphen separator; both
report tables now render the monitor's exact family.

- Title bar: `╭──…── zelynic status ──…──╮` /
  `╭──…── zelynic list-apps ──…──╮` — the flagship title bar (the
  title centered per NIGHT-engrave-12), spanning the table's own
  width (the status branch frames — clean, stale pins — span the
  terminal width: no table to size to). Since
  NIGHT-private-research-3 the
  content stacks directly under it: the report surfaces carry zero
  blank filler lines (the engrave-5 breathing gap retired by the
  owner's compact-and-simple directive; the live monitor's frame
  chrome keeps its own spacing — it is a different surface class).
- Column headers: lowercase, regular purple (`cgroup download
  upload allowed dropped`; `process procs sockets cgroup id uid`).
- Grid: the monitor's own purple grid (render/footer.rs
  `grid_line`, one border family across every zelynic table),
  full-width and flush with the left edge — the `|---` shape.
- Data rows: status green (the eagle table's calm tier) — every
  status row is a live enforced limit, the affirmative state.
- Prose lines: grey, lowercase (`watchdog: 30s remaining`,
  `active limits: N dl, N ul`, the list-apps census line); warn
  yellow for the expired-watchdog verdict and the stale-pins
  finding; suggestion white for the quoted recovery command. The
  branch frames carry the same chrome: title, gap, story, gap,
  stamp.
- Verdict VALUES keep their case (BLOCKED, the `--print-json`
  watchdog states) — titles are furniture, verdicts are states.

Surface classes (the style map): flagship frames (eagle-eyes,
status) and the discovery table (list-apps) carry the eagle table
contract above; the signature stamp belongs to the flagship pair
(NIGHT-boost-5's original list). Action prose — the enforcement
verbs' stderr confirmations — keeps sentence case (an action log,
not a report). The reference surfaces (help, doctor, errors) keep
their own established idioms (the "━━━" banner family and the
labeled error renderer).

### 2.2. Monitor themes (NIGHT-boost-18, improve-27; NIGHT-engrave-7)

**Background contract (NIGHT-boost-26, live since NIGHT-boost-32)**:
the frame's BACKGROUND follows the TERMINAL, never the builtin
palettes — a grey-themed terminal renders a grey eagle-eyes frame,
a dark one a dark frame. At monitor open the terminal is asked for
its background (the standard OSC 11 query, a 100 ms bounded ask)
and every frame row paints that exact triple at TrueColor depth
(the nearest xterm-cube cell at 256). The follow is LIVE
(NIGHT-boost-32): the monitor re-asks every couple of seconds and
absorbs the answer from its input drain — zero blocking, so a
mid-session background change (alacritty's live config reload) is
followed within one ask instead of freezing the open-time color,
and a slow SSH answer costs no stall. Only the grid lines, data,
and info keep the theme's FOREGROUND vocabulary — the table above
governs glyphs, not the canvas they sit on. Terminals that do not
answer (or the shallow 16-color/Mono depths) render exactly as
before: no background escape, the terminal's own default showing
through.

The eagle-eyes monitor cycles twelve palettes with `t` (forward,
modulo wraparound — the uppercase `T` twin was retired by
NIGHT-engrave-2 at the owner's "better only simple 't'" call).
Themes are SCOPED to the live monitor: nothing outside the
alt-screen key handler ever writes the theme state, so every other
surface (help, errors, status, list-apps) always renders the default
and the CLI's byte output is unchanged. The default is `netrunner`,
whose encodings are byte-identical to the constants the color layer
carried before themes existed.

Cycle order and palettes (source of truth:
`src/output/theme.rs`, the `slot!` table):

| # | Theme | Brand | Ok | Warn | Hot | Grey |
|---|---|---|---|---|---|---|
| 1 | `netrunner` (default) | `#A855F7` | `#50FA7B` | `#FFEB3C` | `#FF3B30` | `#8B8B8B` |
| 2 | `night_cyber` | `#00E5FF` | `#00FF9F` | `#FFC857` | `#FF2E63` | `#6B7A8F` |
| 3 | `forest` | `#7CB342` | `#69F0AE` | `#FDD835` | `#D84315` | `#7D8B6E` |
| 4 | `spaceflight` | `#4FC3F7` | `#64FFDA` | `#FFD740` | `#FF5252` | `#90A4AE` |
| 5 | `carbon` | `#D6D6D6` | `#AAFFB2` | `#F5C518` | `#FF4D4D` | `#9E9E9E` |
| 6 | `atomic` | `#FF6D00` | `#00E676` | `#FFEA00` | `#FF1744` | `#B0BEC5` |
| 7 | `cafe` | `#C68B59` | `#A8C686` | `#E8B54D` | `#C0392B` | `#B5A89C` |
| 8 | `server` | `#6E9BC5` | `#33D17A` | `#F2A33C` | `#E5484D` | `#9AA5B1` |
| 9 | `moonlight` | `#B8CCE8` | `#9FD8B5` | `#E8D48B` | `#D98A8A` | `#A6B0C2` |
| 10 | `hacker` | `#33FF33` | `#00E5A8` | `#FFE14D` | `#FF4757` | `#8FA88F` |
| 11 | `depth_sea` | `#1FBFAD` | `#5FD78A` | `#E8C56A` | `#FF6B6B` | `#7E9AA6` |
| 12 | `curiosity` | `#A020F0` | `#3DFFA0` | `#FFC442` | `#FF2A55` | `#9484A8` |

The NIGHT-engrave-7 frontier five (the owner's realism mandate —
scene-accurate, not toy): `cafe` is the warm coffee-house (roasted
caramel brand, honey amber, burnt-sienna heat, taupe
subordinates); `server` is the datacenter rack (steel-blue brand,
LED-green status, amber warning LED, alarm-red heat, brushed-steel
subordinates); `moonlight` is the pale cool night (moonlit blue,
mist green, pale gold, dusk-rose heat — a pale palette that never
screams); `hacker` is the phosphor terminal (P1-green brand on
black, mint status, terminal yellow, alert red); `depth_sea` is
the deep ocean (bioluminescent teal, kelp green, sand gold, coral
heat). Their 256-depth fallbacks follow the same computed
contract: brand/ok on the NEAREST xterm cube match (cafe 173/150,
server 68/78, moonlight 152/151, hacker 83/43, depth_sea 37/78),
warn/hot on the visibility precedents (cafe's honey amber joins
night_cyber's khaki 221 and its burnt sienna keeps the pure red
corner 196; server's amber LED rides its true 215 with the alarm
red one rung under carbon's at 167; moonlight's pale gold and dusk
rose take their nearest rungs 186/174; hacker's terminal yellow
takes the saturated corner 220 and its pink-leaning alert red the
197 atomic precedent; depth_sea's sand gold and coral take 185/203),
and the 16-color picks keep the pairwise-distinct contract with the
brand on a bright slot where the identity must outrank data (cafe
93, server 94, moonlight 94, hacker 92; depth_sea's cyan needs no
bright escape — its ok is green, no collision).

NIGHT-dinner-30 grew the catalog to twelve: `curiosity`, the
owner's deep neon masterclass purple — an electric violet brand
`#A020F0` (deeper and more blue-core than netrunner's orchid, the
same cosmostrix brand-purple format), neon mint status, golden
amber warn, neon crimson heat, violet-tinted grey subordinates.
Its 256-depth fallbacks follow the same computed contract:
brand/ok on the NEAREST xterm cube match (129/85), warn on the
khaki rung 221 (the night_cyber/cafe precedent — the amber's blue
channel does not earn the pure gold corner), hot on its true
crimson corner 197 (nearest and the visibility family), grey on
the uniform 245/90 ramp; the 16-color brand takes bright magenta
95 so the frame's identity stays a tier above the data on legacy
terminals.

Each slot of every theme carries all three capability encodings
(TrueColor RGB, xterm-256 index, 16-color SGR) plus their bold
twins, generated by the `slot!` macro from the same numbers this
table documents — the table and the docs cannot drift apart
silently (the catalog pins hold the lockstep).

The NIGHT-boost-23 masterclass audit pinned the fallback contract
the table now follows: the brand/ok slots take the NEAREST xterm
cube match (hue must read true — forest's leaf-green brand had
rendered olive 71, carbon's pale-mint ok had rendered saturated
spring green 48 at 28x the nearest error, carbon's silver brand had
dimmed onto the grey ramp's 188 rung 250, below its own 16-color
fallback's hierarchy); warn/hot keep the visibility precedent — the
saturated corner wins while the hue family holds, and per-theme hue
truths land where the palette earns them (night_cyber's soft-amber
warn on the khaki rung 221, forest's burnt-orange crown on its true
166, carbon's soft red on 203, atomic's pink-leaning crown on 197);
16-color distinctness within a theme is absolute (no two slots share
an SGR — forest's brand takes bright green 92 clear of ok's 32,
atomic's brand takes bright yellow 93 clear of warn's 33, the brand
always the bright slot so the frame's identity outranks its data);
the grey slot degrades to the neutral grey ramp (245 / bright black
90) in every theme — subordinate text stays subordinate whatever the
accent becomes.

NIGHT-lts-9 made that contract COMPUTED (the "aim to high
accurate" audit): the xterm cube is rebuilt inside the pin
(`test/output/theme_palette_tests.rs`), every theme's brand/ok
index is graded against the nearest cube cell of its own TrueColor
RGB (parsed from the table's rendered escapes, never duplicated
literals), and the whole 11 x 5 matrix was walked under both the
RGB metric and a CIE Lab cross-check. The walk found exactly ONE
wrong seat: night_cyber's brand #00E5FF had ridden the pure-cyan
corner 51 (0,255,255) at 676 squared error — 3.4x its true nearest
cell 45 (0,215,255) at 196, an oversaturated green-ward hue on
every 256-color terminal; it rides 45 now (pinned, with the retired
corner asserted strictly farther). Everything else is
metric-nearest, a legal tie (spaceflight's brand has two
equidistant cells), or a documented override: carbon's brand keeps
the cube's white corner 231 — the ONE tier-hierarchy exception,
pinned with its rationale (the metric-nearest 188 would render the
256 tier dimmer than the theme's own 16-color white fallback); the
grey slot keeps the uniform 245 ramp; and the warn/hot visibility
corners keep their documented precedents (the Lab view disagrees
with a few RGB-metric seats by small margins; the RGB cube metric
is the documented contract and the pin enforces exactly that — one
metric, one truth).

The border gradient interpolates in LINEAR LIGHT since NIGHT-boost-23
(the exact IEC 61966-2-1 sRGB transfer, decode-blend-encode): the
naive sRGB lerp darkened perceptual midtones — the ramp banded near
the dark anchor and rushed through bright — while the gamma-correct
midpoint renders at the brightness the arithmetic claims. The
anchors (brand, the 42% dark floor) and the triangle wave (the BD-02
contract) are unchanged; only the blend between them got honest.

The capability ladder itself auto-falls-back (truecolor -> 256 cube
-> 16 palette -> mono) per terminal, and `--color-mode`
(NIGHT-boost-23, the cosmostrix contract: 0/16/8|256/24|32) forces a
depth for terminals whose environment lies about truecolor — see
USAGE.md. A cycled frame names its theme in the footer's
status line (`1s realtime - theme atomic - q quit - t theme - ↑↓ scroll - ←→ section`, the
NIGHT-engrave-2 legend) — and since NIGHT-engrave-3 that row is the
key hints' only home (the title's top-right hint retired then and
stayed retired through the engrave-4 footer rebuild); a theme
change repaints within the same 50ms wake, never
at the next refresh tick. Error red
and suggestion white are hardwired: they belong to the CLI error
surface, which never themes.

---

## 3. Name Usage

### 3.1. Correct form

The name is **always lowercase** — `zelynic` — in every context,
the nginx/curl convention (NIGHT-dinner-21 owner mandate): prose,
titles, headings, code, CLI output, comments, commit subjects.
There is no context where a capital `Z` is correct, including the
start of a sentence.

| Context | Format |
|---|---|
| Running text / prose | zelynic |
| Titles / headings | zelynic |
| Code / CLI | `zelynic` (lowercase) |

The one uppercase family that survives is identifiers, never the
name itself: the `ZELYNIC_*` environment variables
(`ZELYNIC_BUILD`, `ZELYNIC_BINARY`, `ZELYNIC_SANDBOX_CACHE`, ...),
the `<!-- ZELYNIC-DISCLAIMER -->` injection marker, and the
all-caps banner comment titles heading the scripts/ gate files —
shell and identifier conventions, not brand displays.

Since NIGHT-dinner-22 the rule is machine-enforced:
`scripts/gates/check-name-case.py` (gate-keepers section 19) scans
every tracked file and path and fails the build on any casing
outside these two families — nothing is excluded from the scan.

### 3.2. Incorrect forms

- A capitalized first letter, or any internal capital, in any
  context (every letter of the name is lowercase, even at the start
  of a sentence — machine-enforced, see 3.1)
- ~~Oxy~~ (legacy name, do not use for new mentions)
- ~~zelynicX~~ (derivative form)

### 3.3. The engine name — the cosmic dragon

The engine and architecture name is **the cosmic dragon** — one
name over two named surfaces of the same lineage (NIGHT-improve-68):
**the cosmic dragon architecture** (the body: pure eBPF, one
hooking layer, no daemon) and **the cosmic dragon engine** (the
heart: the limiter's six-layer verdict path, defined canonically in
[INNOVATIONS.md](INNOVATIONS.md)); the render lineage is **the
cosmic dragon render engine** (cosmostrix) — the same
lowercase convention the name zelynic carries (NIGHT-audit-2, the
owner's consistency call): the name `cosmic dragon` is lowercase in
every context — prose, titles, headings, comments — and in running
prose it carries the definite article, exactly like the README
tagline always has ("The cosmic dragon counts every byte that
leaves the den"). The article is ordinary English: capitalized only
as the first word of a sentence or heading ("The cosmic dragon
architecture eliminates..."), never capitalized inside the name
itself.

| Context | Format |
|---|---|
| Running text / prose | the cosmic dragon engine / the cosmic dragon render engine / the cosmic dragon architecture |
| Sentence or heading start | The cosmic dragon... |
| Identifiers | `COSMIC_DRAGON_*` (consts, filenames — e.g. `docs/COSMIC_DRAGON_ARCHITECTURE.md`), `cosmic_dragon_engine` (the cosmostrix module path) |

Never renamed, never re-cased — verbatim by nature (the audit
leaves them exactly as their owners wrote them):

- the GPG signing identities `rezky_nightky (oxyzenQ)
  <oxyzenQ@proton.me>` (the primary UID) and `Rezky Cahya Sahputra
  (cosmic dragon) <130107241+oxyzenQ@users.noreply.github.com>` (the
  aka UID) — real-world key data, verbatim
- cosmostrix's own artifacts quoted verbatim: the workflow name
  "Cosmic Dragon Guard - Release", the retired zelynic `-V` literal
  `Architecture: Cosmic Dragon (pure eBPF)` (byte-exact history)
- the owner-approved voice fragments ("cold, silent, cosmic dragon"
  in the release-notes generator's aesthetic — the generator itself
  retired in night-simple-1, the fragments stay) — motto fragments,
  not noun phrases

Since NIGHT-audit-2 the casing law is machine-enforced beside the
zelynic law: `scripts/gates/check-name-case.py` fails on any casing
of `cosmic dragon` outside the lowercase form and the two literal
families above.

---

## 4. Logo

### 4.1. Logo file

The official logo is located at [`assets/zelynic-original-logo-2026.png`](../assets/zelynic-original-logo-2026.png).

### 4.2. Usage rules

- **Clear space**: maintain padding equal to at least 25% of the logo height on all sides
- **Aspect ratio**: always preserve the original aspect ratio — do not stretch or distort

### 4.3. The immutable master (LTS governance)

[`assets/zelynic-original-logo-2026.png`](../assets/zelynic-original-logo-2026.png)
is the one and only approved master identity, permanently frozen for
the project's lifetime:

- **No redesign** — no regeneration, replacement, or reinterpretation;
  geometry, proportions, emblem, colors, and visual character do not
  move. LTS means no future redesign.
- **Technical conversions only** — format and size changes that
  preserve the original visual identity are permitted; every export
  must reproduce the master, never reinterpret it.
- **The archive is git history** — superseded artwork is a commit,
  not a file: the interim `z.png` pass retired at `b9a7766` (2026-11-28)
  and every earlier iteration stay retrievable forever; nothing is
  deleted, and the active `assets/` set carries only the master.
- **Provenance is time plus bytes** — the GPG-signed commit chain
  dates every change, and the three evidence sidecars
  (`assets/signature.b3sum`, `signature.sha512sum`,
  `signature.shake256`) pin all eight tracked asset bytes including
  the D5 GPG trust anchors; one `b3sum -c assets/signature.b3sum`
  run at the repo root names a swapped or re-encoded logo; since
  night-art-master-1 the wholesale gate (section 24) runs all three
  lanes on every push, so the proof is enforced, not just available.
  The repository's [IP-EVIDENCE vault](../IP-EVIDENCE/README.md)
  carries the full committed lineage — every distinct artwork state
  byte-extracted from history under triple-hash manifests — while the
  owner's private evidence vault holds the raw creative trail
  (design sources, prompts); this repository holds the master, the
  lineage, and the proofs.
- **Scope law** — branding lives in `assets/` and documentation only:
  no image dependencies, no embedded artwork in the kernel, eBPF, or
  runtime components. The binary's identity is the `sig` provenance
  depth system, not a picture.
- **The fork boundary rides the same proofs** — a contribution fork
  must keep the asset bytes digest-identical or name the change in a
  signed commit; see the trademark rules and the
  [signature-assets](../assets/signature-assets.md) protocol.

---

## 5. Tone of Voice

zelynic's communication should be technical, authoritative, and direct.

- **Factual** — describe capabilities and validation status clearly (e.g., "Validated on Arch/CachyOS")
- **Concise** — respect the user's time in CLI output and documentation
- **Transparent** — explain backend choices and requirements (root, kernel versions)

---

## 6. Third-party Usage

External projects or articles referencing zelynic should:

- Use the correct project name: zelynic (always lowercase)
- Link to the official repository: <https://github.com/oxyzenQ-systems/zelynic>
- Acknowledge it as a Rust-based CLI tool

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
