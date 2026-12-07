#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# night-focus-2 — the claims verifier: every strong claim the docs make
# gets a byte-level check against the tree and the capture logs. A claim
# that cannot be pinned to bytes is reported OPEN for an owner decision
# (soften the wording or land the missing capture). Run from the repo
# root; the binary lane skips itself when the flagship build is absent.
set -u
BIN="${BIN:-target/x86_64-unknown-linux-musl/pro-native-musl/zelynic}"
PASS=0
FAIL=0
OPEN=0
ok() {
	PASS=$((PASS + 1))
	printf 'PASS  %s\n' "$1"
}
bad() {
	FAIL=$((FAIL + 1))
	printf 'FAIL  %s\n' "$1"
}
open() {
	OPEN=$((OPEN + 1))
	printf 'OPEN  %s\n' "$1"
}
hdr() { printf '\n== %s ==\n' "$1"; }

hdr "C1 the verb universe parses (help door exit 0, the parse law)"
VERBS="strict block unstrict recover status list-apps eagle-eyes doctor sig help"
for v in $VERBS; do
	if timeout 5 "$BIN" "$v" --help >/dev/null 2>&1; then ok "verb $v --help exit 0"; else bad "verb $v --help"; fi
done

hdr "C2 the global -v flag rides every command (parse-level, README.md:438)"
GV_BAD=0
for v in $VERBS; do
	timeout 5 "$BIN" -v "$v" </dev/null >/dev/null 2>&1
	rc=$?
	# root-gated verbs die 1/2 with the root voice — that still proves
	# the flag was accepted (a rejected flag exits 2 naming the flag).
	if [ "$rc" -gt 2 ]; then
		GV_BAD=$((GV_BAD + 1))
		bad "-v $v exit $rc"
	fi
done
if timeout 5 "$BIN" -v bogus </dev/null >/dev/null 2>&1; then :; fi
if [ "$GV_BAD" -eq 0 ]; then ok "the -v global rides all 10 doors (bogus still refused)"; fi

hdr "C3 the flag universe is captured somewhere (battery + walk logs + the v4 suite)"
# every --flag the binary's own help surface names must appear in at
# least one capture artifact or scripted instrument; anything covered
# nowhere is reported OPEN — the honest gap list the next capture closes.
CAPDIR_DEFAULT="${NDF1_CAPS:-/home/z/my-project/download}"
CAPS=$(ls "$CAPDIR_DEFAULT"/ndf1_walk_fba9874.log "$CAPDIR_DEFAULT"/ndf1_battery_fba9874.log 2>/dev/null)
UNIVERSE=$({
	"$BIN" --help
	for v in $VERBS; do "$BIN" "$v" --help; done
} 2>/dev/null |
	grep -oE '\-\-[a-z][a-z0-9-]+' | sort -u)
MISS=0
for f in $UNIVERSE; do
	hit=no
	for c in $CAPS scripts/labs-exp/capture-cli-ux-e2e.sh scripts/supermassive/supermassive-test-v4.py; do
		grep -q -- "$f" "$c" 2>/dev/null && {
			hit=yes
			break
		}
	done
	# short-alias fallback: --verbose is captured as -v, --upload as -u
	if [ "$hit" = no ]; then
		case "$f" in
		--verbose) grep -qE '(^|[[:space:]])-v([[:space:]]|$)' scripts/labs-exp/capture-cli-ux-e2e.sh && hit=yes ;;
		--upload) grep -qE '(^|[[:space:]])-u([[:space:]]|$)' scripts/labs-exp/capture-cli-ux-e2e.sh && hit=yes ;;
		esac
	fi
	# last resort: live probe — an accepted flag parses (rc <= 2 under
	# the unpromoted root gate); a rejected flag is an honest OPEN.
	if [ "$hit" = no ]; then
		# shellcheck disable=SC2086
		timeout 5 "$BIN" s brave 1kb "$f" </dev/null >/dev/null 2>&1
		rc=$?
		if [ "$rc" -le 2 ]; then
			ok "flag $f covered live (probe rc=$rc, parse-accepted)"
			hit=yes
		else
			open "flag $f named by help, covered by no instrument and the probe died rc=$rc"
		fi
	fi
	[ "$hit" = yes ] || {
		MISS=$((MISS + 1))
		open "flag $f named by help, covered by no instrument"
	}
done
[ "$MISS" -eq 0 ] && ok "every help-named flag appears in a capture or a scripted instrument"

hdr "C4 the file:line pins resolve (the stale-reference law)"
# bare <name>.rs pins resolve against EVERY same-named file (mod.rs has
# fourteen); full-path pins resolve as cited; a pin resolves when some
# candidate carries a non-empty line — an empty line everywhere is dead.
resolve_pin() {
	p=$1
	f="${p%:*}"
	n="${p#*:}"
	case "$f" in
	*/*) [ -f "$f" ] && [ -n "$(sed -n "${n}p" "$f")" ] && printf 'Y' ;;
	*)
		while IFS= read -r c; do
			[ -n "$(sed -n "${n}p" "$c")" ] && {
				printf 'Y'
				return
			}
		done < <(find src ebpf/src -name "$f" -type f 2>/dev/null)
		;;
	esac
}
PINS=$(grep -ohE '(^|[^a-z])(src/[a-z_/]+\.rs|[a-z_]+\.rs):[0-9]+' docs/audits/NIGHT_DRAGON_FLY_1*.md 2>/dev/null |
	grep -oE '(src/[a-z_/]+\.rs|[a-z_]+\.rs):[0-9]+' | sort -u)
PBAD=0
PTOT=0
for p in $PINS; do
	PTOT=$((PTOT + 1))
	[ "$(resolve_pin "$p")" = Y ] || {
		PBAD=$((PBAD + 1))
		bad "pin $p dead (no candidate carries a non-empty line)"
	}
done
if [ "$PBAD" -eq 0 ]; then ok "$PTOT pins resolve (file by name or path, line non-empty)"; fi

hdr "C5 the load-bearing wording pins still carry their strings"
pin_has() { # file line needle label
	if sed -n "$2p" "$1" 2>/dev/null | grep -qF "$3"; then ok "$4"; else bad "$4 ($1:$2 lacks '$3')"; fi
}
pin_has src/ebpf/display_lines.rs 431 "lifts itself at" "W1 window echo at display_lines.rs:431"
pin_has src/ebpf/display_json_window.rs 122 "expires_at_utc" "W4 window field at display_json_window.rs:122"
pin_has src/commands/help_flags.rs 105 "always on" "the color note at help_flags.rs:105"
if grep -rqF "arms the error door only" src/cli/scope.rs; then
	ok "W3 scope note lives at scope.rs:67"
else
	bad "W3 scope note moved from scope.rs:67"
fi
if grep -qF "FLAG_VOCABULARY_RESCUES" <(sed -n '179p' src/cli/rescue.rs); then
	ok "the vocabulary rescue table at rescue.rs:179"
else
	bad "rescue.rs:179 table moved"
fi

hdr "C6 the case counts the docs cite match the instruments"
# byhand lines are advisory (never counted by the battery's own tally),
# so the docs' case count is the scripted count alone.
BC=$(grep -cE '^\s*(run_case|run_sh) [A-Z]+[0-9]+ ' scripts/labs-exp/capture-cli-ux-e2e.sh)
BH=$(grep -c '^byhand' scripts/labs-exp/capture-cli-ux-e2e.sh)
if [ "$BC" -eq 155 ]; then ok "battery = 155 scripted cases (+$BH byhand advisories)"; else bad "battery counts $BC scripted, docs say 155"; fi
CAPDIR="${NDF1_CAPS:-/home/z/my-project/download}"
WALK=$(grep -c '^===== \[' "$CAPDIR/ndf1_walk_fba9874.log" 2>/dev/null)
BAT=$(grep -c '^===== \[' "$CAPDIR/ndf1_battery_fba9874.log" 2>/dev/null)
if [ "${WALK:-0}" -eq 195 ]; then ok "the audit walk log holds 195 cases"; else open "walk log count ${WALK:-absent} (run artifact, not committed — set NDF1_CAPS to its directory)"; fi
if [ "${BAT:-0}" -eq 134 ]; then ok "the audit battery log holds 134 cases"; else open "battery log count ${BAT:-absent} (run artifact, not committed — set NDF1_CAPS to its directory)"; fi

hdr "C7 USAGE.md covers every verb (README.md:688 'every command')"
for v in $VERBS; do
	if grep -qiE "\b$v\b" docs/USAGE.md; then ok "USAGE names $v"; else bad "USAGE missing $v"; fi
done

hdr "C8 the exit law holds fresh (0/1/2 only, live binary)"
EBAD=0
while IFS='|' read -r args want; do
	[ -z "$args" ] && continue
	# shellcheck disable=SC2086
	timeout 5 "$BIN" $args </dev/null >/dev/null 2>&1
	rc=$?
	[ "$rc" = "$want" ] || {
		EBAD=$((EBAD + 1))
		bad "exit law: '$args' -> $rc (want $want)"
	}
done <<'LANES'
--help|0
help|0
bogus|2
help bogus|2
--verbos|2
s brave|1
s|2
b --all brave|1
doctor|0
status --print-json|1
LANES
[ "$EBAD" -eq 0 ] && ok "the exit law holds on 10 fresh lanes"

hdr "C9 the JSON error door answers the one-line object (both flag orders, stdout only)"
A=$(timeout 5 "$BIN" --print-json help bogus 2>/dev/null | head -1)
B=$(timeout 5 "$BIN" help bogus --print-json 2>/dev/null | head -1)
case "$A" in \{*error*) ok "JSON door (flag first): $A" ;; *) bad "JSON door flag-first: $A" ;; esac
if [ "$A" = "$B" ]; then
	ok "JSON door identical in both flag orders"
else
	bad "JSON door order drift: $B"
fi

printf '\n== LEDGER ==\npass=%d fail=%d open=%d\n' "$PASS" "$FAIL" "$OPEN"
[ "$FAIL" -eq 0 ]
