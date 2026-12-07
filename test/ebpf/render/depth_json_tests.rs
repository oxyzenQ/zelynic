// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Pins for the `eagle-eyes --depth --print-json` scripting document
//! (NIGHT-master-1; moved whole from report_tests.rs at NIGHT-blade-5
//! when the JSON half of the depth report split into the depth_json
//! sibling — same fixtures, same stable v11 vocabulary, plus the
//! blade-5 ledger and controller-resource fields).
//!
//! Message law (night-dragon-maintenance-T1 (S4)): assert failures
//! name the missing contract piece — the field, the verdict — and
//! never embed the composed document. The document carries the
//! socket-cookie join's fields, CodeQL models a cookie-named field
//! as a sensitive source and a panic format string as a logging
//! sink, so every `got: {text}` diagnostic stood as a High
//! cleartext-logging alert on main (15 in this file alone). The
//! fixture values are synthetic — no secret ever moved — but the
//! standing noise buried real findings, so the embedding idiom
//! retired; the missing-field name IS the pin a triage needs.

use super::*;

use crate::ebpf::identity::depth::{CgroupDepth, CgroupResources, ProcessFacts};
use crate::ebpf::limiter::{LimiterStatsRaw, PolicyRaw};
use crate::ebpf::render::report::{DepthReport, Enforcement};

use std::collections::HashMap;

/// A raw policy row for fixtures (rate, matching burst, group 0).
fn policy(rate_bps: u64) -> Option<PolicyRaw> {
    Some(PolicyRaw {
        rate_bps,
        burst_bytes: rate_bps,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 0,
        flags: 0,
    })
}

/// The owner's example member (the report_tests twin).
fn member_fixture() -> ProcessFacts {
    ProcessFacts {
        pid: 1234,
        comm: "cat-test".to_string(),
        uid: 1000,
        user: Some("cat".to_string()),
        ppid: 1,
        state: "S (sleeping)".to_string(),
        threads: 4,
        rss_kb: 1234,
        exe: Some("/home/cat/cat-test".to_string()),
        exe_deleted: false,
        kind: Some("binary"),
        script: None,
        mode: Some("755".to_string()),
        cwd: Some("/home/cat".to_string()),
        cmdline: Some("./cat-test --serve".to_string()),
        started_ago_secs: Some(620),
        started_epoch: Some(1_758_900_000),
    }
}

pub(crate) fn report_fixture(enforcement: Enforcement) -> DepthReport {
    DepthReport {
        target: "cg:1234".to_string(),
        cgroup_id: 1234,
        name: "cat-test".to_string(),
        depth: CgroupDepth {
            rel_path: Some("/cat-test".to_string()),
            resources: CgroupResources::default(),
            procs: vec![member_fixture()],
        },
        enforcement,
        enforcement_stats: None,
        conns: None,
        traffic: None,
        traffic_note: None,
        histogram: None,
        lanes: None,
    }
}

/// The JSON document is the scripting contract: the targets array
/// wraps per-target reports, a partial miss rides as its own entry,
/// and the field names are the stable v11 API vocabulary (the
/// NIGHT-blade-5 additions ride beside, never instead).
#[test]
fn json_document_shape_is_the_scripting_contract() {
    let report = report_fixture(Enforcement::Limited {
        download: policy(100_000),
        upload: policy(100_000),
    });
    let doc = depth_doc_json(
        &[report],
        &[("ghost".to_string(), "no live cgroup matches".to_string())],
        None,
    );
    let text = doc.to_json();
    assert!(
        text.starts_with("{\"targets\":[{"),
        "the scripting document opens with the targets array head"
    );
    for field in [
        "\"target\":\"cg:1234\"",
        "\"cgroup_id\":1234",
        "\"name\":\"cat-test\"",
        "\"cgroup_path\":\"/sys/fs/cgroup/cat-test\"",
        "\"uid\":1000",
        "\"user\":\"cat\"",
        "\"enforcement\":\"limited\"",
        "\"download_bytes_per_sec\":100000",
        "\"upload_bytes_per_sec\":100000",
        "\"group_id\":0",
        "\"oldest_started_secs\":620",
        "\"processes\":1",
        "\"pid\":1234",
        "\"comm\":\"cat-test\"",
        "\"kind\":\"binary\"",
        "\"permission\":\"755\"",
        "\"cwd\":\"/home/cat\"",
        "\"started_ago_secs\":620",
        "\"target\":\"ghost\"",
        "\"error\":\"no live cgroup matches\"",
        // NIGHT-blade-7: the deletion flag rides every process row
        // (additive — a script that ignores it is untouched).
        "\"exe_deleted\":false",
    ] {
        assert!(text.contains(field), "the JSON contract must carry {field}");
    }
    // The unlimited shape: nulls, never fabricated zeroes.
    let doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], None);
    let text = doc.to_json();
    assert!(text.contains("\"enforcement\":\"unlimited\""));
    assert!(text.contains("\"download_bytes_per_sec\":null"));
    assert!(text.contains("\"upload_bytes_per_sec\":null"));
    // The blade-5 layers are null in the unlimited shape too.
    assert!(text.contains("\"enforcement_stats\":null"));
    assert!(text.contains("\"cgroup_memory_bytes\":null"));
    assert!(text.contains("\"cgroup_cpu_usage_usec\":null"));
    // NIGHT-private-research-3: an unmeasured window is null too — a
    // script can tell "no window ran" from "zero traffic moved".
    assert!(text.contains("\"traffic\":null"));
    // NIGHT-upgrade-charger-core-1-a: the audit is null when no
    // window ran — absence, never a fabricated clean.
    assert!(text.contains("\"bypass_audit\":null"));
}

/// NIGHT-upgrade-charger-core-1-a: the bypass-shadow audit rides the
/// scripting document with the whole verdict vocabulary and the
/// honest null — a triage script gates on "verdict" without parsing
/// the text report's block.
#[test]
fn json_carries_the_bypass_audit() {
    use crate::ebpf::bypass::{
        NicTotals, SHADOW_RX_FLOOR_BYTES, SHADOW_TX_FLOOR_BYTES, ShadowVerdict, shadow_audit,
    };

    let clean = shadow_audit(
        Some(NicTotals {
            tx_bytes: 0,
            rx_bytes: 0,
        }),
        Some(NicTotals {
            tx_bytes: 10_000_000,
            rx_bytes: 11_000_000,
        }),
        9_800_000,
        10_700_000,
        3,
    );
    let doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], Some(&clean));
    let text = doc.to_json();
    assert!(
        text.contains("\"bypass_audit\":{\"window_secs\":3"),
        "the audit object carries the window"
    );
    assert!(
        text.contains("\"nic_tx_bytes\":10000000"),
        "the interface totals ride"
    );
    assert!(
        text.contains("\"bpf_tx_bytes\":9800000"),
        "the hook totals ride"
    );
    assert!(
        text.contains("\"shadow_tx_bytes\":200000"),
        "the shadow is the gap"
    );
    assert!(
        text.contains("\"verdict\":\"clean\""),
        "a healthy window is clean"
    );
    // night-verdict-closure-T3 (B4): the derived percentages ride
    // trailing — the same whole-percent figures the text report's
    // bypass section prints (200000/10000000 = 2%, 300000/11000000
    // = 2%), machine-checkable from the one document.
    assert!(
        text.contains("\"shadow_tx_percent\":2"),
        "the tx shadow percent is the text figure"
    );
    assert!(
        text.contains("\"shadow_rx_percent\":2"),
        "the rx shadow percent is the text figure"
    );

    // The flagged shape: every side of the verdict vocabulary the
    // constructor can produce.
    let flagged = shadow_audit(
        Some(NicTotals {
            tx_bytes: 0,
            rx_bytes: 0,
        }),
        Some(NicTotals {
            tx_bytes: SHADOW_TX_FLOOR_BYTES + 10 * 1024 * 1024,
            rx_bytes: 0,
        }),
        0,
        0,
        3,
    );
    assert_eq!(flagged.verdict, ShadowVerdict::BypassedTx);
    // night-cafe-1 (F9c): the floor gate rides the document — the
    // quiet-window context the prose names and a raw percent pair
    // needs to read honestly. The clean window above (both shadows
    // under their floors) reads true; this one (tx shadow past the
    // floor) reads false — the additive trailing boolean, the
    // verdict's both-gates law as one field.
    let quiet_doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], Some(&clean));
    assert!(
        quiet_doc.to_json().contains("\"quiet_window\":true"),
        "a window under both floors is quiet"
    );
    assert!(
        depth_doc_json(
            &[report_fixture(Enforcement::Unlimited)],
            &[],
            Some(&flagged)
        )
        .to_json()
        .contains("\"quiet_window\":false"),
        "a shadow past its floor is not a quiet window"
    );
    let rx_flagged = shadow_audit(
        Some(NicTotals {
            tx_bytes: 0,
            rx_bytes: 0,
        }),
        Some(NicTotals {
            tx_bytes: 0,
            rx_bytes: SHADOW_RX_FLOOR_BYTES + 10 * 1024 * 1024,
        }),
        0,
        0,
        3,
    );
    assert_eq!(rx_flagged.verdict, ShadowVerdict::BypassedRx);
    let doc = depth_doc_json(
        &[report_fixture(Enforcement::Unlimited)],
        &[],
        Some(&flagged),
    );
    let text = doc.to_json();
    assert!(
        text.contains("\"verdict\":\"bypassed_tx\""),
        "the flagged verdict names its side"
    );

    // The unavailable shape: a window that ran against unreadable
    // counters is a named verdict, never a silent clean.
    let unreadable = shadow_audit(None, None, 1000, 2000, 3);
    assert_eq!(unreadable.verdict, ShadowVerdict::Unavailable);
    let doc = depth_doc_json(
        &[report_fixture(Enforcement::Unlimited)],
        &[],
        Some(&unreadable),
    );
    let text = doc.to_json();
    assert!(
        text.contains("\"verdict\":\"unavailable\""),
        "the sysfs failure is honest"
    );
}

/// NIGHT-blade-7: the deleted-on-disk exe flag rides the scripting
/// document as a boolean — a triage pipeline filters on it instead of
/// parsing the text report's marker.
#[test]
fn json_carries_the_deleted_exe_flag() {
    let mut report = report_fixture(Enforcement::Unlimited);
    report.depth.procs[0].exe_deleted = true;
    let doc = depth_doc_json(&[report], &[], None);
    let text = doc.to_json();
    assert!(
        text.contains("\"exe_deleted\":true"),
        "the deleted marker must serialize as true"
    );
}

/// NIGHT-private-research-3: the focus-window measurement rides the
/// document — the kernel's own window totals under `traffic`, the
/// per-endpoint attribution under each endpoint row's byte fields.
/// A socket the join resolved carries figures; a cookie-less or
/// silent socket carries nulls (the honest absence, never a
/// fabricated zero); a window that never ran carries `traffic: null`
/// (distinguishable from a zero-traffic window that DID run).
#[test]
fn json_carries_the_traffic_focus_window() {
    use crate::ebpf::connections::{CgroupConnections, ProcessDetail, Proto, SocketInfo};
    use crate::ebpf::loader::{CgroupDelta, SocketBytes};
    use crate::ebpf::render::depth_traffic::{TrafficFocus, traffic_focus};

    let mut conns = crate::ebpf::connections::ConnectionMap::new();
    conns.insert(
        1234,
        CgroupConnections {
            total_procs: 1,
            socket_holders: vec![ProcessDetail {
                pid: 4242,
                comm: "curl".to_string(),
                sockets: vec![
                    SocketInfo {
                        inode: 42,
                        proto: Proto::Tcp,
                        remote: "142.250.191.78:443".to_string(),
                        state: "ESTABLISHED",
                        queued: false,
                        cookie: Some(1001),
                        deep: None,
                    },
                    SocketInfo {
                        inode: 42,
                        proto: Proto::Tcp,
                        remote: "93.184.216.34:443".to_string(),
                        state: "ESTABLISHED",
                        queued: false,
                        cookie: Some(1002),
                        deep: None,
                    },
                    // night-improve-62: the v6 family reaches the JSON
                    // document — the endpoints array spells `tcp6`, the
                    // ss/netstat vocabulary, the same as_str the trees
                    // and the depth rows speak.
                    SocketInfo {
                        inode: 42,
                        proto: Proto::Tcp6,
                        remote: "[2001:db8::1]:443".to_string(),
                        state: "ESTABLISHED",
                        queued: false,
                        cookie: Some(4001),
                        deep: None,
                    },
                ],
            }],
        },
    );
    let mut socket_bytes = HashMap::new();
    socket_bytes.insert(
        1001,
        SocketBytes {
            dl: 10_000_000,
            ul: 300_000,
        },
    );
    // cookie 1002 stays unjoined: the honest-absence branch.
    // night-netrunner-4: the deep window rides the SAME join — the
    // mover's cookie carries the kernel's RFC 6298 pair plus the
    // window's retransmit share, so the document's four trailing
    // fields render measured figures for exactly the row the bytes
    // joined (the nulls on the other rows stay honest).
    let mut deep_windows = HashMap::new();
    deep_windows.insert(
        1001,
        crate::ebpf::connections::TcpDeepWindow {
            rtt_us: 19_000,
            rttvar_us: 9_000,
            retrans_window: 1,
            segs_out_window: 712,
        },
    );
    let deltas = vec![CgroupDelta {
        cgroup_id: 1234,
        packets: 3,
        bytes: 300_000,
        total_bytes: 0,
        ingress_packets: 100,
        ingress_bytes: 10_000_000,
        ingress_total_bytes: 0,
    }];
    let focus: TrafficFocus =
        traffic_focus(1234, 3, &deltas, Some(&conns), &socket_bytes, &deep_windows);

    let mut report = report_fixture(Enforcement::Unlimited);
    report.conns = conns.get(1234).cloned();
    report.traffic = Some(focus);
    let doc = depth_doc_json(&[report], &[], None);
    let text = doc.to_json();
    for field in [
        // NIGHT-improve-63: the traffic object carries the window's
        // own ranked endpoint attribution — movers first (the 10 MB
        // join leads), the byteless rows behind it, nulls honest.
        // night-verdict-closure-T6 (H3): every row's dedupe key
        // (socket_inode) rides trailing — the fixtures' 42.
        "\"traffic\":{\"window_secs\":3,\"download_bytes\":10000000,\"upload_bytes\":300000,\"endpoints\":[{\"pid\":4242,\"comm\":\"curl\",\"proto\":\"tcp\",\"remote\":\"142.250.191.78:443\",\"state\":\"ESTABLISHED\",\"download_bytes\":10000000,\"upload_bytes\":300000,\"socket_inode\":42,\"rtt_us\":19000,\"rttvar_us\":9000,\"retrans_window\":1,\"segs_out_window\":712},{\"pid\":4242,\"comm\":\"curl\",\"proto\":\"tcp\",\"remote\":\"93.184.216.34:443\",\"state\":\"ESTABLISHED\",\"download_bytes\":null,\"upload_bytes\":null,\"socket_inode\":42,\"rtt_us\":null,\"rttvar_us\":null,\"retrans_window\":null,\"segs_out_window\":null},{\"pid\":4242,\"comm\":\"curl\",\"proto\":\"tcp6\",\"remote\":\"[2001:db8::1]:443\",\"state\":\"ESTABLISHED\",\"download_bytes\":null,\"upload_bytes\":null,\"socket_inode\":42,\"rtt_us\":null,\"rttvar_us\":null,\"retrans_window\":null,\"segs_out_window\":null}]}",
        "\"remote\":\"142.250.191.78:443\"",
        "\"download_bytes\":10000000",
        "\"upload_bytes\":300000",
        "\"remote\":\"93.184.216.34:443\"",
        "\"proto\":\"tcp\"",
        "\"proto\":\"tcp6\"",
        "\"remote\":\"[2001:db8::1]:443\"",
        "\"download_bytes\":null",
        "\"upload_bytes\":null",
        // The dedupe key's own pin: distinct rows are distinguishable
        // even when the (pid, proto, remote, state) tuple collides.
        "\"socket_inode\":42",
        // night-netrunner-4: the mover's deep family rides MEASURED
        // (the RFC 6298 pair plus the window's retrans share with its
        // denominator); the byteless rows' four fields stay null.
        "\"rtt_us\":19000",
        "\"rttvar_us\":9000",
        "\"retrans_window\":1",
        "\"segs_out_window\":712",
    ] {
        assert!(
            text.contains(field),
            "the private-research-3 JSON contract must carry {field}"
        );
    }
    // The ranking contract, pinned positionally: inside the traffic
    // object the byte mover leads and the byteless rows follow (the
    // same order the text focus view renders).
    let traffic_start = text
        .find("\"traffic\":{\"window_secs\":3")
        .expect("the traffic object rides the document");
    let traffic_end = text[traffic_start..]
        .find("},\"procs\"")
        .map_or(text.len(), |i| traffic_start + i);
    let traffic = &text[traffic_start..traffic_end];
    let mover = traffic
        .find("142.250.191.78:443")
        .expect("the mover row rides the window ranking");
    let quiet = traffic
        .find("93.184.216.34:443")
        .expect("the byteless row rides the window ranking");
    assert!(
        mover < quiet,
        "movers first: the window ranking leads with the byte mover"
    );
}

/// NIGHT-blade-5: the ledger and the controller's resource view ride
/// the document when they resolved — exact figures, flat names, the
/// same null-not-zero honesty as every optional field.
#[test]
fn json_carries_the_ledger_and_controller_resources() {
    let mut report = report_fixture(Enforcement::Limited {
        download: policy(100_000),
        upload: policy(0),
    });
    report.enforcement_stats = Some(LimiterStatsRaw {
        packets_allowed: 9_001,
        packets_dropped: 42,
        bytes_allowed: 1_400_000_000,
        bytes_dropped: 6_200_000,
        ce_marked_packets: 7,
        ce_marked_bytes: 10_500,
        bytes_saved_by_edt: 0,
        bytes_saved_by_ecn: 0,
        measured_srtt_us: 0,
    });
    report.depth.resources = CgroupResources {
        memory_current_bytes: Some(2_500_000),
        cpu_usage_usec: Some(62_000_000),
    };
    let doc = depth_doc_json(&[report], &[], None);
    let text = doc.to_json();
    for field in [
        "\"enforcement_stats\":{\"packets_allowed\":9001",
        "\"packets_dropped\":42",
        "\"bytes_allowed\":1400000000",
        "\"bytes_dropped\":6200000",
        "\"ce_marked_packets\":7",
        "\"ce_marked_bytes\":10500",
        "\"cgroup_memory_bytes\":2500000",
        "\"cgroup_cpu_usage_usec\":62000000",
    ] {
        assert!(
            text.contains(field),
            "the blade-5 JSON contract must carry {field}"
        );
    }
}

// ── charger-core-3c: the depth JSON's per-socket honesty pins ────

/// A per-socket policy's depth row carries the boolean markers (and
/// the bps figures stay exactly the rates); a cgroup-lane row omits
/// them — the additive rule, the same skip-when-false shape the
/// status JSON owns.
#[test]
fn per_socket_fields_join_the_depth_row() {
    let enforcement = Enforcement::Limited {
        download: Some(PolicyRaw {
            rate_bps: 500_000,
            burst_bytes: 500_000,
            floor_bps: 0,
            ceil_bps: 0,
            group_id: 0,
            flags: 1,
        }),
        upload: policy(200_000),
    };
    let report = report_fixture(enforcement);
    let doc = depth_doc_json(&[report], &[], None);
    let text = doc.to_json();
    assert!(
        text.contains("\"download_per_socket\":true"),
        "the dl marker serializes"
    );
    assert!(
        !text.contains("\"upload_per_socket\""),
        "the false ul marker is omitted"
    );
    assert!(text.contains("\"download_bytes_per_sec\":500000"));
}

// night-frontier-2B (schema v34): the histogram block's additive
// contract — null while absent, the full shape when a row rides.
#[test]
fn json_histogram_block_is_null_while_absent() {
    let doc = depth_doc_json(&[report_fixture(Enforcement::Unlimited)], &[], None);
    let text = doc.to_json();
    assert!(
        text.contains("\"histogram\":null"),
        "the absent block serializes as the honest null"
    );
}

#[test]
fn json_histogram_block_carries_buckets_and_quantiles() {
    let mut row = crate::ebpf::limiter::hist::HistRowRaw::default();
    row.size[10] = 600; // the 1 KiB class
    row.size[13] = 400; // the 8 KiB class
    row.srtt[19] = 3; // the 1 s class (the RTT lane's harvest)
    let mut report = report_fixture(Enforcement::Unlimited);
    report.histogram = Some(crate::ebpf::render::HistSection {
        download: Some(row),
        upload: None,
    });
    let text = depth_doc_json(&[report], &[], None).to_json();
    // The cadence field rides so a script can scale counts to rates.
    assert!(
        text.contains("\"sample_shift\":10"),
        "the sample_shift cadence field rides"
    );
    // The size half: 1000 samples, p50 in the 1 KiB bucket, p95/p99
    // in the 8 KiB bucket (the cumulative 40% there completes them).
    assert!(
        text.contains("\"samples\":1000"),
        "the size half counts 1000 samples"
    );
    assert!(
        text.contains("\"p50\":1024"),
        "p50 lands in the 1 KiB class"
    );
    assert!(
        text.contains("\"p95\":8192"),
        "p95 lands in the 8 KiB class"
    );
    assert!(
        text.contains("\"p99\":8192"),
        "p99 lands in the 8 KiB class"
    );
    // The srtt half rides its own shape (3 samples, all 1 s class).
    assert!(
        text.contains("\"srtt\":{\"samples\":3,\"buckets\""),
        "the srtt half rides its own shape"
    );
    assert!(
        text.contains("\"p50\":524288"),
        "the srtt p50 lands in the 1 s class"
    );
    // The absent upload row renders as the whole-half null —
    // absence, never zeros (an inner-half null pair is the shape a
    // PRESENT row with zero samples would take).
    assert!(
        text.contains("\"upload\":null"),
        "the absent upload row renders as the whole-half null"
    );
}
