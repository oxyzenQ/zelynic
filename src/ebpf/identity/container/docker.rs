// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The docker half of the container-native resolution (charger-
//! core-2, TIER A #5) — the Engine API over the unix socket and
//! the container's cgroup directory. Split from the parent module
//! at the 500-LOC owner cap; the walk and the cgroup-id resolution
//! live in the parent (the k8s lane shares them).

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};

use super::{cgroup_id_of, find_cgroup_dir};
use crate::json::Value;
// NIGHT-cybersecurity-2's always-compiled re-export — the output
// lane module is private from here (the ebpf-lane compile pinned it).
use crate::ebpf::identity::sanitize_comm;

/// The docker Engine API endpoint and reply budget. The 4 MiB cap
/// holds ~2000 containers at the API's entry size — beyond that the
/// reply is refused instead of read unbounded.
const DOCKER_API_PATH: &str = "/v1.24/containers/json?all=1";
const DOCKER_REPLY_CAP: usize = 4 * 1024 * 1024;
/// Socket probes, in order: the canonical path, /run (the same file
/// on systems where /var/run is the symlink), then the rootless
/// daemon's $XDG_RUNTIME_DIR socket.
const DOCKER_SOCKETS: [&str; 2] = ["/var/run/docker.sock", "/run/docker.sock"];

/// One Engine API entry, reduced to the fields the match needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DockerEntry {
    pub(super) id: String,
    pub(super) names: Vec<String>,
    /// The daemon's own liveness verdict for this entry
    /// (charger-core-2d): `State.Running` plus `State.Status` when
    /// the reply carries them. `None` on ancient or odd replies
    /// keeps the caller's old unrecognized-layout error wording —
    /// an unknown state never guesses.
    pub(super) state: Option<DockerState>,
}

/// The liveness half of the Engine API's State field — all the
/// resolver needs to refuse a stopped container honestly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DockerState {
    pub(super) running: bool,
    /// The daemon's short status word ("running", "exited",
    /// "created", ...) — the error's evidence, printed verbatim
    /// (night-hunt-40: verbatim AFTER the parse-time sanitize —
    /// control characters became '?' at the choke point).
    pub(super) status: String,
}

/// Pure: the liveness verdict from one entry's State value. Modern
/// daemons (API 1.12+) carry an object with Running/Status; the
/// ancient list shape carried a bare status string ("running" is
/// the only live word). Anything else is unknown — None, so the
/// caller keeps its old error instead of guessing.
pub(super) fn docker_state_parse(state: &Value) -> Option<DockerState> {
    if let Some(running) = state.get("Running").and_then(|v| v.as_bool()) {
        let status = sanitize_comm(
            state
                .get("Status")
                .and_then(|v| v.as_str())
                .unwrap_or(if running { "running" } else { "stopped" }),
        );
        return Some(DockerState { running, status });
    }
    if let Some(status) = state.as_str() {
        return Some(DockerState {
            running: status == "running",
            status: sanitize_comm(status),
        });
    }
    None
}

/// Pure: the stopped-container refusal line (charger-core-2d). The
/// list endpoint answers `?all=1` — a stopped container's NAME
/// resolves to its full id, but its cgroup was torn down at exit,
/// so the walk that follows can only miss and blame the LAYOUT —
/// a false claim (the layout is fine; the workload is gone). The
/// honest verdict names the daemon's own status word and points
/// at the tool for the one thing left to do: a policy against the
/// dead cgroup is an orphan, and `zelynic recover` sweeps those.
pub(super) fn stopped_container_line(name: &str, status: &str) -> String {
    format!(
        "container '{name}' is not running (docker status: {status}) — the container's \
         cgroup is torn down at exit, so there is no live workload to target\n  \
         tip: if a policy against its dead cgroup lingers, 'zelynic recover' removes it"
    )
}

/// Pure: the docker match verdict for one typed reference against
/// the API list — no match, one full id, or ambiguity (two entries
/// matched: a too-short id prefix, the only shape that can get
/// here — docker enforces unique names). The One verdict carries
/// the matched entry's liveness state so the caller can refuse a
/// stopped container before paying the cgroup-tree walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DockerMatch {
    None,
    One {
        id: String,
        state: Option<DockerState>,
    },
    Ambiguous(Vec<String>),
}

/// Pure: does one entry match the typed reference? By name (the
/// API prefixes names with '/', docker ps shows the stripped form),
/// or by id prefix (the docker CLI convention — the typed hex is a
/// prefix of the full 64-char id; at least 4 chars so a stray short
/// string cannot claim a match).
pub(super) fn docker_entry_matches(entry: &DockerEntry, typed: &str) -> bool {
    if typed.len() >= 4 && entry.id.starts_with(typed) {
        return true;
    }
    entry
        .names
        .iter()
        .any(|n| n.strip_prefix('/') == Some(typed))
}

/// The display short id: the first 12 CHARS, never a byte slice.
/// night-hunt-40: `&id[..12.min(id.len())]` panicked when byte 12
/// fell mid-UTF-8 on a daemon-supplied Id — docker ids are hex in
/// practice, but this parser deliberately survives a lying daemon
/// (non-200 → error, non-JSON → error, odd State → None), so
/// char-boundary safety belongs to that same contract.
fn short_id(id: &str) -> String {
    id.chars().take(12).collect()
}

/// Pure: the whole-list verdict.
pub(super) fn docker_match(entries: &[DockerEntry], typed: &str) -> DockerMatch {
    let matched: Vec<&DockerEntry> = entries
        .iter()
        .filter(|e| docker_entry_matches(e, typed))
        .collect();
    match matched.as_slice() {
        [] => DockerMatch::None,
        [one] => DockerMatch::One {
            id: one.id.clone(),
            state: one.state.clone(),
        },
        many => DockerMatch::Ambiguous(
            many.iter()
                .map(|e| {
                    e.names
                        .first()
                        .map(|n| n.trim_start_matches('/').to_string())
                        .unwrap_or_else(|| short_id(&e.id))
                })
                .collect(),
        ),
    }
}

/// Pure: the socket paths to try, in probe order, as a function of
/// the XDG value — the two system sockets first, then the rootless
/// daemon's $XDG_RUNTIME_DIR socket. night-cyber-2 split the ladder
/// out of the env reader (verbatim, zero behavior change) so the
/// rootless probe order pins rootlessly: the system daemon answers
/// when both sockets exist, and the operator's rootless socket is
/// the fallback where no system socket is present.
fn socket_path_ladder(xdg: Option<&str>) -> Vec<PathBuf> {
    let mut ladder: Vec<PathBuf> = DOCKER_SOCKETS.iter().map(PathBuf::from).collect();
    if let Some(xdg) = xdg {
        ladder.push(PathBuf::from(xdg).join("docker.sock"));
    }
    ladder
}

fn docker_socket_candidates() -> Vec<PathBuf> {
    socket_path_ladder(std::env::var("XDG_RUNTIME_DIR").ok().as_deref())
}

/// Pure: the honest fallthrough line — the refusal names every
/// probed path, so the operator sees the whole ladder the resolver
/// walked before giving up. night-cyber-2 extracted the inline
/// literal verbatim so the wording pins rootlessly, the same
/// pure-verdict-line pattern as `stopped_container_line`; the bytes
/// the binary emits are unchanged.
fn socket_not_found_line() -> &'static str {
    "docker socket not found — is the docker daemon running?\n  \
     tried: /var/run/docker.sock, /run/docker.sock, $XDG_RUNTIME_DIR/docker.sock"
}

/// One HTTP-over-unix-socket GET, read to EOF with a 2s deadline
/// either way — a hung daemon wedges nothing. HTTP/1.0 keeps the
/// reply unchunked (Go's net/http honors it), so the body is the
/// raw JSON after the header block.
fn docker_http_get(socket: &Path) -> Result<Vec<u8>> {
    let stream =
        UnixStream::connect(socket).map_err(|e| anyhow!("docker socket connect failed ({e})"))?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(2)))?;
    let mut stream = stream;
    let request = format!("GET {DOCKER_API_PATH} HTTP/1.0\r\nHost: docker\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    let mut reply = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        reply.extend_from_slice(&chunk[..n]);
        if reply.len() > DOCKER_REPLY_CAP {
            bail!(
                "docker API reply exceeded {} bytes — refused",
                DOCKER_REPLY_CAP
            );
        }
    }
    Ok(reply)
}

/// Split the HTTP reply at the header/body boundary and parse the
/// entries. The status line must carry 200 (a 404/500 is a daemon
/// answer, not a container miss — it surfaces as its own error).
///
/// night-hunt-40: every daemon-supplied string (Id, Names, State
/// status) passes [`sanitize_comm`] at this one choke point — the
/// sanitize.rs contract ("every downstream consumer safe by
/// construction") applied to the docker lane, whose refusal lines,
/// ambiguous lists, and display labels otherwise print daemon
/// bytes the admin's terminal renders verbatim (OSC 52 clipboard
/// writes, forged output rows, alt-screen corruption). Honest
/// strings ride the fast path byte-identical, so matching and
/// verdicts are unchanged.
pub(super) fn parse_docker_reply(reply: Vec<u8>) -> Result<Vec<DockerEntry>> {
    let split = reply
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| anyhow!("docker API reply had no header/body boundary"))?;
    let (head, body) = reply.split_at(split + 4);
    let head = String::from_utf8_lossy(head);
    let status_ok = head
        .lines()
        .next()
        .is_some_and(|l| l.contains(" 200 ") || l.ends_with(" 200"));
    if !status_ok {
        bail!(
            "docker API answered non-200: {}",
            head.lines().next().unwrap_or("(no status line)")
        );
    }
    // S1: the reply parses through the hand-written lane (crate::json)
    // — no serde in the graph. The error wording keeps its sentence
    // shape; the offset detail rides the parser's Display.
    let value = Value::parse(body).map_err(|e| anyhow!("docker API reply is not JSON: {e}"))?;
    let arr = value
        .as_array()
        .ok_or_else(|| anyhow!("docker API reply is not a container list"))?;
    let mut entries = Vec::with_capacity(arr.len());
    for item in arr {
        let id = sanitize_comm(item.get("Id").and_then(|v| v.as_str()).unwrap_or(""));
        let names = item
            .get("Names")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_str().map(sanitize_comm))
                    .collect()
            })
            .unwrap_or_default();
        // charger-core-2d: the liveness verdict rides the same reply
        // — absent or odd shapes stay None (unknown, never a guess).
        let state = item.get("State").and_then(docker_state_parse);
        entries.push(DockerEntry { id, names, state });
    }
    Ok(entries)
}

/// Resolve `docker://<name>` to the container's cgroup id.
pub(super) fn resolve_docker(name: &str) -> Result<Vec<u32>> {
    let socket = docker_socket_candidates()
        .into_iter()
        .find(|p| p.exists())
        .ok_or_else(|| anyhow!(socket_not_found_line()))?;
    crate::output::verbose::vlog!("container", "docker API via {}", socket.display());
    let entries = parse_docker_reply(docker_http_get(&socket)?)?;
    crate::output::verbose::vlog!(
        "container",
        "docker API listed {} container(s), matching '{name}'",
        entries.len()
    );
    let (full_id, state) = match docker_match(&entries, name) {
        DockerMatch::One { id, state } => (id, state),
        DockerMatch::None => {
            bail!("no container named '{name}' — checked running and stopped containers")
        }
        DockerMatch::Ambiguous(labels) => {
            bail!(
                "'{name}' matches {} containers ({}) — use the full 64-char id or the exact name",
                labels.len(),
                labels.join(", ")
            )
        }
    };

    // charger-core-2d: the stopped-container short-circuit. The list
    // answers `?all=1`, so a stopped container's name still resolves
    // to its full id — but its cgroup was torn down at exit, and the
    // walk below could only miss and blame the layout ("unrecognized
    // cgroup driver layout", a false claim: the layout is fine, the
    // workload is gone). The daemon's own verdict refuses first,
    // skipping the whole bounded walk; an unknown state (None) keeps
    // the walk — a leaked cgroup on a stopped container still
    // resolves, and the layout error stays the honest answer there.
    // The k8s lane owns the same distinction one lane up ("the pod is
    // not running on this node"); this closes the docker lane's
    // asymmetry.
    if let Some(DockerState {
        running: false,
        status,
    }) = &state
    {
        bail!("{}", stopped_container_line(name, status));
    }

    let dir = find_cgroup_dir(&PathBuf::from("/sys/fs/cgroup"), &|p| {
        docker_cgroup_matches(p, &full_id)
    })
    .ok_or_else(|| {
        let short = short_id(&full_id);
        anyhow!(
            "container '{name}' (id {short}) has no cgroup under /sys/fs/cgroup — \
             unrecognized cgroup driver layout"
        )
    })?;
    let id = cgroup_id_of(&dir)
        .ok_or_else(|| anyhow!("container cgroup {} could not be stat()ed", dir.display()))?;
    crate::output::verbose::vlog!(
        "container",
        "docker://{name} → {} (cgroup cg:{id})",
        dir.display()
    );
    Ok(vec![id])
}

/// Pure: is this directory the docker container's cgroup? Both
/// drivers' shapes: systemd's `docker-<full-id>.scope` (at any slice
/// depth, rootless included), and the cgroupfs driver's
/// `docker/<full-id>` (the id directory UNDER a docker directory).
pub(super) fn docker_cgroup_matches(path: &Path, full_id: &str) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name == format!("docker-{full_id}.scope") {
        return true;
    }
    name == full_id
        && path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            == Some("docker")
}

// NIGHT-hunt-17: pins live under the single test/ tree (cosmostrix
// Pattern C), #[path]-wired exactly like the identity pins. The
// docker-lane pins split here (charger-core-2d) when the 2d liveness
// verdict grew container_tests.rs past the 500-LOC owner cap.
#[cfg(test)]
#[path = "../../../../test/ebpf/identity/docker_tests.rs"]
mod docker_tests;
