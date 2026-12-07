#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# The E2E depth-stresstest init (night-dragon-maintenance-2): the
# guest side of .github/workflows/supermassive-e2e.yml, the sibling's
# supermassive-e2e contract sized to zelynic's own physics.
#
# The shard selector (night-T-1): the workflow builds ONE initramfs
# per kernel envelope and every CI shard boots it, naming its slice
# on the kernel cmdline (zelynic-suite=fast|surface|endurance) — the
# wall clock of the lane belongs to the slowest SINGLE suite, never
# to the sum. The prelude below (kernel floor, surfaces, egress,
# binary gate, doctor) runs on EVERY boot, selector or not: every
# shard still proves the floor. No cmdline parameter = all five
# suites, the canonical order, the pre-split behavior. Depth is
# never cut: the endurance clocks (the 300-cycle churn that exists
# to cross the 256-slot map boundary) run WHOLE — never sharded,
# never shortened (the nightly schedule retired, night-fly-1: the
# 40-minute endurance shard left CI by the owner's exhaust call and
# the clocks ride the owner's own host now, at full depth on demand).
#
# The contract: every surface, every guard, every error path,
# exercised against the REAL alias-built release binary, on two
# KVM micro-VM legs (the workflow owns them): the low-spec leg
# boots the documented floor kernel (jammy 5.15.0, the oldest
# kernel zelynic supports since night-netrunner-1 raised the floor
# off the retired impish 5.13 lane) and the best-spec leg boots the
# archive's dynamically resolved latest. Both legs run the
# IDENTICAL suite and the IDENTICAL check depth here — the budget
# buys headroom, never depth — and both run it in the modes the
# owner named: the unprivileged USER leg first (the honest refusal
# contract), then the ROOT legs (zelynic is a root tool —
# README's "Linux kernel 5.15.0+, cgroup v2, root"; the enforcement
# depth belongs to root by design, never to sudo-of-convenience).
#
# The suite is canonical invocations only (the e2e house rule, the
# same law supermassive-init.sh carries): the four depth suites the
# owner runs locally, each with --binary pinned, each its own
# E2E-RESULT row:
#   1. scripts/depth/nonroot-depth-test.sh   - the USER-mode leg
#      (the full command surface as an unprivileged user: refusal
#      ladder, fail-fast validation, no-panic edges)
#   2. scripts/depth/limiter-depth-test.sh   - the realtime depth
#      stresstest (measured rates, BPF-counter cross-checks, the
#      kernel-span verdict family) — full depth, both legs
#   3. scripts/depth/endurance-test.sh       - the LTS clocks
#      (map-slot churn amplification + the monitor soak) — full
#      depth, both legs
#   4. scripts/sandbox/smoke-cli.sh          - the whole CLI surface
#      battery as root (every verb, every guard, real policing,
#      leak postconditions, the unprivileged refusal row)
#   5. scripts/bench/quota-saver-ab.sh       - the quota saver's
#      A/B proof (night-netrunner-4): the additive internet
#      guest, run only here because this guest is the one CI lane
#      with cgroup v2 + root + real egress; an honest refusal is
#      a SKIP row and never reddens the kernel-floor verdict.
#
# Verdict relay: the VM cannot pass exit codes through qemu — the
# E2E-RESULT / E2E-VERDICT sentinel lines ARE the relay (the
# kernel-floor contract supermassive-init.sh keeps, one namespace
# over so the two lanes' log greps can never cross-contaminate).
#
# PID-1 rules (the kernel-floor lessons, kept verbatim): no systemd
# here — this script owns every mount; it must NEVER exit without
# ending the VM, and the exit rides qemu's isa-debug-exit port
# device (reboot(2) poweroff silently no-ops in a direct-boot
# guest) — see guest_exit.
set -u
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

# Root-owned __pycache__ wall (night-cafe-1): the guest runs as root,
# so the export keeps every interpreter this init spawns from writing
# repo-local bytecode (docs/MAINTENANCE.md, the pycache class).
export PYTHONDONTWRITEBYTECODE=1

FAILURES=0
note() {
	echo "E2E-RESULT: $1 — $2"
	if [ "$2" != "PASS" ]; then
		FAILURES=$((FAILURES + 1))
	fi
}
guest_exit() {
	# The serial drain (the 2026-10-28 best-specs seat lesson):
	# the verdict line's only drain window is the gap between its
	# echo and this exit — isa-debug-exit ends the VM the instant
	# the port write lands, and the emulated 16550's TX shift is
	# not guaranteed done by then. The c012c19 seat lost the race
	# with EVERY leg green: vm.log carried "E2E-VERDICT: PA", the
	# "SS" died in the UART, and the workflow's exact-match grep
	# read a red suite. Two seconds of quiet before the port
	# write — every row ahead of the verdict drained inside the
	# next test's runtime; the verdict is the one line whose drain
	# had to be bought.
	sleep 2
	# The deterministic VM exit (the kernel-floor run-4 lesson):
	# qemu's isa-debug-exit device ends the VM the moment one
	# byte lands on port 0xf4; /dev/port is the root-writable
	# port-I/O window (seek = the port number), and the written
	# value 0 makes qemu exit with status 1 — the rc the
	# workflow's boot step accepts as the guest's deliberate
	# exit, the E2E-* sentinel lines being the verdict.
	printf '\x00' | dd of=/dev/port bs=1 seek=244 count=1 2>/dev/null || true
	# Belts, in order: the raw poweroff syscall (if this guest
	# ever grows an ACPI S5 path), then the sleep loop (never
	# spin the runner's budget — the outer timeout owns the
	# last resort).
	python3 -c 'import os; os.sync(); os.reboot(os.LINUX_REBOOT_CMD_POWER_OFF)' 2>/dev/null || true
	while true; do sleep 60; done
}
Z=/opt/zelynic
if ! cd "$Z"; then
	# A PID 1 must never plain-exit (the guest would panic-wedge):
	# exit through the port device with the verdict already naming
	# the failure.
	echo "E2E-VERDICT: FAIL (cannot cd $Z — rootfs assembly bug)"
	guest_exit
fi
# ── the kernel surfaces, before anything that needs them ──────────────
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs dev /dev
exec >/dev/console 2>&1
echo "E2E: init on $(uname -r)"
# The floor itself — the whole reason these legs exist. Numeric
# (supermassive-init's shape): the low leg boots the documented
# floor (jammy 5.15.0) and the best leg boots the archive's latest,
# so one check serves both ends of the span: uname -r's major.minor
# must sit at or above 5.15, the verified matrix's floor since
# night-netrunner-1 (docs/KERNEL_COMPATIBILITY.md).
kver=$(uname -r)
major=${kver%%.*}
minor=$(echo "$kver" | cut -d. -f2 | grep -oE '^[0-9]+' || echo 0)
if [ "${major:-0}" -gt 5 ] || { [ "${major:-0}" -eq 5 ] && [ "${minor:-0}" -ge 15 ]; }; then
	note "kernel $kver (the 5.15+ verified floor)" PASS
else
	note "kernel (uname -r = $kver, wanted >= 5.15)" FAIL
fi
# The family witness (night-kernel-matrix-1, the kernel-matrix legs):
# the cmdline names the family the leg claims to boot
# (zelynic-kernel-glob=6.8.* on the noble leg, 6.1.* on bookworm,
# 6.6.* on the Alpine LTS leg, 5.15.* on the floor) — uname -r must
# match it, so a resolver drift fails LOUDLY here instead of quietly
# testing the wrong kernel and filing a runtime record for a family
# that never ran. The dynamic best leg names no glob and rides the
# floor check alone.
KGLOB=$(sed -n 's/.*zelynic-kernel-glob=\([^ ]*\).*/\1/p' /proc/cmdline)
if [ -n "${KGLOB}" ]; then
	# shellcheck disable=SC2254  # the witness MUST glob-match: a quoted
	# pattern would compare literally and never witness a family
	if case "$kver" in ${KGLOB}) true ;; *) false ;; esac then
		note "kernel family witness (uname -r = $kver, wanted $KGLOB)" PASS
	else
		note "kernel family witness (uname -r = $kver, wanted $KGLOB)" FAIL
	fi
fi
# Everything the five suites need (PID 1 owns them all): tmpfs
# scratch, /run state, cgroup v2 (the rigs' own cgroup mkdirs),
# bpffs (the pin surface), devpts (the monitor pty soak), loopback
# (the traffic lanes).
if mount -t tmpfs tmp /tmp &&
	mount -t tmpfs run /run &&
	mkdir -p /sys/fs/cgroup /sys/fs/bpf /dev/pts &&
	mount -t cgroup2 none /sys/fs/cgroup &&
	mount -t bpf bpf /sys/fs/bpf &&
	mount -t devpts devpts /dev/pts &&
	ip link set lo up; then
	note "kernel surfaces (proc, sysfs, devtmpfs, cgroup2, bpffs, devpts, loopback)" PASS
else
	note "kernel surfaces" FAIL
fi
# ── the egress (NIGHT-approved-1's contract, the same shape the ───────
# supermassive battery carries): qemu's user-mode networking
# attaches a virtio-net NIC with a deterministic static shape —
# guest 10.0.2.15/24, gateway 10.0.2.2, DNS 10.0.2.3. The bus layer
# is built into every kernel this guest boots; the 5.15.0 floor's
# virtio_net is a MODULE staged by the rootfs assembly (the
# three-module insmod chain: failover, net_failover, virtio_net —
# run 37520041688's lesson). The depth suites themselves run on
# loopback; the egress keeps the informational probes (the update
# check's time-boxed network row) honest instead of hanging.
KVER=$(uname -r)
KMOD="/lib/modules/$KVER/kernel"
# The module chain, dependency order, failures LOUD (the kernel-matrix
# legs' lesson: Debian and Alpine ship virtio and virtio_ring as MODULES
# where Ubuntu builds them in — virtio_net.ko's insmod dies with
# Unknown symbol unless the transport pair loads first, and the old
# silent `2>/dev/null || true` chain left the egress red with no
# evidence on the console), and the transport itself is split: the
# device probes only when virtio_pci (plus its legacy/modern_dev
# halves on the kernels that ship them split) rides the bus — the
# run that loaded all five modules and still saw no eth0 taught
# that. Ubuntu-built kernels stage no transport pair at all — the
# chain skips what is not there.
for mod in drivers/virtio/virtio_ring drivers/virtio/virtio \
	drivers/virtio/virtio_pci_legacy_dev drivers/virtio/virtio_pci_modern_dev \
	drivers/virtio/virtio_pci net/core/failover drivers/net/net_failover \
	drivers/net/virtio_net; do
	f="$KMOD/$mod.ko"
	[ -f "$f" ] || continue
	if insmod "$f" 2>/dev/null; then
		echo "E2E: module $mod loaded"
	else
		echo "E2E: module $mod: insmod FAILED:"
		insmod "$f" 2>&1 | head -2 || true
	fi
done
if [ -e /sys/class/net/eth0 ] &&
	ip link set eth0 up &&
	ip addr add 10.0.2.15/24 dev eth0 &&
	ip route add default via 10.0.2.2 &&
	printf 'nameserver 10.0.2.3\n' >/etc/resolv.conf; then
	note "egress (SLIRP user-net, virtio-net 10.0.2.15 via 10.0.2.2)" PASS
else
	note "egress (virtio-net eth0 bring-up)" FAIL
fi
# ── the lean prelude: the binary is the one the workflow built ────────
# The payload shape names itself (the rootfs assembly wrote
# /opt/zelynic/PAYLOAD-SHAPE beside the binary — the release-tier
# alias the from-source law mandates, never a bare cargo release
# shape). "unknown" means the marker never landed — a rootfs
# assembly bug, visible in the log, never silent.
SHAPE="unknown"
if [ -r "$Z/PAYLOAD-SHAPE" ]; then
	SHAPE=$(tr -d '[:space:]' <"$Z/PAYLOAD-SHAPE")
fi
echo "E2E: payload shape: $SHAPE"
# The BINARY GATE (the harness law, USAGE's stale-binary incident):
# the binary's -V must carry the checkout's own version, so a stale
# artifact can never masquerade as the build under test.
WANT=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$Z/Cargo.toml" | head -1)
GOT=$(./zelynic -V 2>/dev/null | head -1 || true)
if [ -n "$WANT" ] && printf '%s' "$GOT" | grep -qF "$WANT"; then
	note "binary gate (-V carries the checkout's $WANT)" PASS
else
	note "binary gate (-V '$GOT' vs checkout $WANT)" FAIL
fi
if ./zelynic doctor >/dev/null 2>&1; then
	note "doctor (bpf syscall answers on this kernel)" PASS
else
	note "doctor (bpf syscall answers on this kernel)" FAIL
fi
# ── the suite selector (night-T-1's shard relay) ──────────────────────
# The workflow's stage job builds ONE initramfs per kernel envelope;
# each CI shard boots the SAME initrd and names its slice on the
# kernel cmdline (zelynic-suite=), read here from /proc/cmdline — the
# selector rides the boot, never the image. No parameter (the local
# /init shape) means all five, the canonical order, byte-for-byte
# the pre-split behavior. An unknown value fails LOUDLY (a red row)
# and falls back to all — a selector typo can never silently shallow
# a leg.
SUITE="all"
# /proc/cmdline is ONE newline-less line: read it whole, then split
# it here. Two run-42889381702 lessons in one line: a bare `while
# read` drops the newline-less final line on its EOF exit, and even
# with the `|| [ -n "$word" ]` rescue a single-variable read puts
# the WHOLE line into the variable - the case never matches and the
# parameter never parses (the VM shards silently run "all"). The
# unquoted expansion is the word split; SC2086 is the intent.
CMDLINE=$(cat /proc/cmdline)
# shellcheck disable=SC2086
for word in $CMDLINE; do
	case "$word" in
	zelynic-suite=*) SUITE=${word#zelynic-suite=} ;;
	esac
done
case "$SUITE" in
fast | surface | endurance | all) ;;
*)
	note "suite selector '$SUITE' (wanted fast|surface|endurance|all)" FAIL
	SUITE="all"
	;;
esac
echo "E2E: suite selector: $SUITE (fast = nonroot + limiter, surface = smoke + quota, endurance = the LTS clocks)"

# ── the suite: four canonical invocations, USER leg first ─────────────
# 1. The USER-mode leg (night-dragon-maintenance-2's "real user"):
#    the full command surface as an unprivileged user — setpriv into
#    nobody's uid/gid from a writable cwd. The rig REFUSES euid 0 by
#    design (it pins what an unprivileged user sees), so the setpriv
#    drop is the contract, not a workaround.
case "$SUITE" in
fast | all)
	if (cd /tmp && setpriv --reuid=65534 --regid=65534 --clear-groups \
		"$Z/scripts/depth/nonroot-depth-test.sh" --binary "$Z/zelynic"); then
		note "USER leg - nonroot depth suite (the unprivileged contract)" PASS
	else
		note "USER leg - nonroot depth suite (the unprivileged contract)" FAIL
	fi
	# 2. The realtime depth stresstest (the owner's words), FULL depth on
	#    both legs — the budget buys headroom, never depth.
	if ./scripts/depth/limiter-depth-test.sh --binary "$Z/zelynic"; then
		note "ROOT leg - limiter depth stresstest (full, measured + cross-checked)" PASS
	else
		note "ROOT leg - limiter depth stresstest (full, measured + cross-checked)" FAIL
	fi
	;;
esac
# 3. The LTS clocks, FULL depth on both legs: the map-slot churn
#    amplification (any group-slot leak exhausts the 256 cap and
#    fails loudly) plus the monitor's pty soak (no unbounded
#    collection, no fd leak). The 300-cycle campaign exists to walk
#    ~300 fresh group slots against the 256-entry map cap — the
#    boundary crossing IS the test, so it is never sharded and never
#    shortened; it runs whole (night-T-1 moved it to the nightly
#    schedule, never out of depth).
case "$SUITE" in
endurance | all)
	if ./scripts/depth/endurance-test.sh --binary "$Z/zelynic"; then
		note "ROOT leg - endurance clocks (full churn + monitor soak)" PASS
	else
		note "ROOT leg - endurance clocks (full churn + monitor soak)" FAIL
	fi
	;;
esac
# 4. The whole CLI surface as root: every verb, every guard, real
#    policing against the unlimited baseline, leak postconditions,
#    the unprivileged refusal row — the smoke battery the sandbox
#    lane runs, on both kernel ends of the span.
case "$SUITE" in
surface | all)
	if ./scripts/sandbox/smoke-cli.sh --binary "$Z/zelynic"; then
		note "ROOT leg - CLI surface smoke (every verb, every guard)" PASS
	else
		note "ROOT leg - CLI surface smoke (every verb, every guard)" FAIL
	fi
	;;
esac
# 5. The quota saver's A/B proof (night-netrunner-4, the final
#    polish): scenario A (zelynic) against the legacy drop-based
#    counterfactual - the same real download and upload twice over
#    one virtual 100 MB ledger, the two exact contract lines. This
#    guest is the one CI lane with cgroup v2 + root + real egress,
#    so the lines print here, verbatim, in both legs' logs. The
#    internet lane is a guest of the kernel-floor legs: a mirror
#    hiccup or an honest refusal is a SKIP row (it never reddens
#    the verdict); a run that claims success without both lines
#    is a contract breach and FAILs.
case "$SUITE" in
surface | all)
	QUOTA_LOG=/tmp/quota-ab.log
	if ./scripts/bench/quota-saver-ab.sh --binary "$Z/zelynic" >"$QUOTA_LOG" 2>&1; then
		cat "$QUOTA_LOG"
		if grep -q '^test download results the internet kuota save total is ' "$QUOTA_LOG" &&
			grep -q '^test upload results the internet kuota save total is ' "$QUOTA_LOG"; then
			note "ROOT leg - quota saver A/B (the two exact contract lines)" PASS
		else
			note "ROOT leg - quota saver A/B (run claimed but the lines are missing)" FAIL
		fi
	else
		cat "$QUOTA_LOG" >&2 || true
		echo "E2E-RESULT: ROOT leg - quota saver A/B — SKIP (the internet lane never reddens the kernel-floor legs)"
	fi
	rm -f "$QUOTA_LOG"
	;;
esac
# ── the verdict relay ──────────────────────────────────────────────────
if [ "$FAILURES" -eq 0 ]; then
	echo "E2E-VERDICT: PASS"
else
	echo "E2E-VERDICT: FAIL ($FAILURES row(s) red)"
fi
guest_exit
