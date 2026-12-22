use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct SwarmConfig {
    pub desk_url: String,
    pub work_root: PathBuf,
    pub workers: usize,
    pub min_open: usize,
    pub agent: String,
    pub model: String,
    pub owner: String,
    pub runner_cmd: String,
    pub timeout_mins: u64,
    pub tier: Option<String>,
    pub category: Option<String>,
}

struct BacklogProposal {
    name: &'static str,
    category: &'static str,
    tier: &'static str,
    replaces: &'static str,
    why: &'static str,
}

/// High-value real-world software proposals automatically queued whenever open targets < `min_open`.
const BACKLOG_PROPOSALS: &[BacklogProposal] = &[
    BacklogProposal {
        name: "QUIC Transport & Frame Codec",
        category: "networking",
        tier: "subsystem",
        replaces: "quiche / quinn / msquic",
        why: "QUIC transport framing, ACK range validation, and packet-number decoding are complex state machines where bounds and integer bugs cause remote DoS and memory corruption.",
    },
    BacklogProposal {
        name: "HTTP/3 QPACK Header Compression",
        category: "networking",
        tier: "library",
        replaces: "ls-qpack / h3",
        why: "Dynamic table eviction and Huffman decoding bugs in HTTP header compressors have caused repeated memory-safety and request-smuggling CVEs.",
    },
    BacklogProposal {
        name: "ELF64 Loader & Relocator",
        category: "os_kernel",
        tier: "subsystem",
        replaces: "ld.so / goblin / libelf",
        why: "Untrusted ELF headers and malformed program/section offsets regularly trigger out-of-bounds reads in loaders, debuggers, and container tooling.",
    },
    BacklogProposal {
        name: "DWARF Debug Info Parser",
        category: "compilers",
        tier: "library",
        replaces: "libdwarf / gimli",
        why: "LEB128 state machines and malformed DIE trees in DWARF parsers are frequent crash vectors in profilers, crash reporters, and linkers.",
    },
    BacklogProposal {
        name: "WebP Lossless & VP8L Decoder",
        category: "media",
        tier: "subsystem",
        replaces: "libwebp",
        why: "Huffman table overflows in libwebp (CVE-2023-4863) led to zero-click RCE across every major browser; a full_spec verified decoder eliminates the bug class.",
    },
    BacklogProposal {
        name: "Opus Audio Packet Decoder",
        category: "media",
        tier: "subsystem",
        replaces: "libopus",
        why: "Real-time VoIP and WebRTC endpoints decode untrusted Opus packets continuously; formal range-coder and frame-boundary proofs guarantee safety.",
    },
    BacklogProposal {
        name: "OpenPGP Packet Parser & Verifier",
        category: "crypto",
        tier: "library",
        replaces: "GnuPG / Sequoia-PGP",
        why: "Software supply-chain verification relies on OpenPGP signature packets where length-framing and canonicalization flaws undermine trust.",
    },
    BacklogProposal {
        name: "DNSSEC RRSIG & NSEC3 Validator",
        category: "networking",
        tier: "library",
        replaces: "Unbound / BIND DNSSEC",
        why: "DNSSEC chain-of-trust validation and NSEC3 denial-of-existence proofs are intricate cryptographic state machines ideal for full_spec verification.",
    },
    BacklogProposal {
        name: "Apache Parquet Columnar Reader",
        category: "databases",
        tier: "subsystem",
        replaces: "parquet-cpp / arrow-rs",
        why: "Thrift metadata, RLE/bit-packed dictionary pages, and untrusted analytics files frequently trigger panic and memory bugs in data pipelines.",
    },
    BacklogProposal {
        name: "Apache Arrow IPC Stream Codec",
        category: "databases",
        tier: "library",
        replaces: "arrow-cpp / arrow-ipc",
        why: "Zero-copy columnar IPC buffers require strict alignment and buffer-bounds invariants that formal proofs guarantee statically.",
    },
    BacklogProposal {
        name: "MQTT v5.0 Broker Frame Codec",
        category: "networking",
        tier: "library",
        replaces: "Mosquitto / rumqtt",
        why: "IoT brokers parse billions of untrusted variable-byte-integer MQTT frames where malformed properties cause crashes and auth bypasses.",
    },
    BacklogProposal {
        name: "MIME Multipart & RFC 5322 Mail Parser",
        category: "parsers",
        tier: "library",
        replaces: "GMime / mailparse",
        why: "Email parsers face hostile nested boundaries and encodings; formal termination and spec proofs eliminate parser differentials and DoS.",
    },
    BacklogProposal {
        name: "X.509 Certificate Chain Validator",
        category: "crypto",
        tier: "subsystem",
        replaces: "OpenSSL X509_verify_cert / webpki",
        why: "Path-length constraints, name constraints, and validity checks in X.509 validators have a long history of critical TLS bypass CVEs.",
    },
    BacklogProposal {
        name: "PKCS#7 / CMS SignedData Parser",
        category: "crypto",
        tier: "library",
        replaces: "OpenSSL CMS / BoringSSL",
        why: "Code-signing and UEFI Secure Boot rely on CMS/PKCS#7 DER structures where parser ambiguity causes signature-verification bypasses.",
    },
    BacklogProposal {
        name: "Wayland Wire Protocol Codec",
        category: "systems",
        tier: "library",
        replaces: "libwayland-client / wayland-rs",
        why: "Desktop compositors pass high-rate binary messages across trust boundaries; a verified wire codec guarantees exact framing and fd accounting.",
    },
    BacklogProposal {
        name: "FlatBuffers Zero-Copy Verifier",
        category: "parsers",
        tier: "library",
        replaces: "flatbuffers (C++ / Rust)",
        why: "FlatBuffers safety relies completely on a vtable/offset verifier rejecting cyclic or out-of-bounds tables before field access.",
    },
    BacklogProposal {
        name: "S3 AWS SigV4 Request Signer",
        category: "distributed",
        tier: "library",
        replaces: "aws-sigv4 / botocore",
        why: "Canonical request hashing and URI encoding bugs cause subtle auth failures and signing oracle edge cases in cloud storage clients.",
    },
    BacklogProposal {
        name: "OAuth 2.0 & PKCE Token Validator",
        category: "networking",
        tier: "library",
        replaces: "oauth2-rs / authlib",
        why: "State, nonce, PKCE S256 challenge verification, and redirect-URI matching bugs lead directly to account takeover vulnerabilities.",
    },
    BacklogProposal {
        name: "AMQP 0-9-1 / 1.0 Frame Codec",
        category: "distributed",
        tier: "library",
        replaces: "librabbitmq / lapin",
        why: "Message-queue wire codecs parse untrusted frame sizes, channel IDs, and nested field tables on critical backend paths.",
    },
    BacklogProposal {
        name: "RISC-V RV64GC Instruction Decoder",
        category: "compilers",
        tier: "subsystem",
        replaces: "LLVM RISCVDisassembler / qemu-riscv",
        why: "A bit-exact, total RV64GC decoder with proved round-trip invariants anchors verified emulators, assemblers, and sandboxed VMs.",
    },
];

fn curl_json(method: &str, url: &str, body: Option<&Value>) -> Result<(u16, String)> {
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "-X", method, "-w", "\n%{http_code}", "--max-time", "20", url]);
    if let Some(b) = body {
        cmd.args(["-H", "Content-Type: application/json", "-d", &b.to_string()]);
    }
    let out = cmd.output().with_context(|| format!("curl {method} {url}"))?;
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    let (resp_body, code_str) = raw
        .rsplit_once('\n')
        .ok_or_else(|| anyhow!("unexpected curl output for {url}"))?;
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    Ok((code, resp_body.to_string()))
}

fn count_running_agent_procs(desk_url: &str) -> usize {
    // Count only headless worker sessions working against this desk URL so we
    // never starve on unrelated local agent daemons running on the same host.
    let pattern = format!("{}/join.txt", desk_url.trim_end_matches('/'));
    let out = Command::new("pgrep")
        .args(["-fc", "--", &pattern])
        .output()
        .ok();
    out.and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<usize>().ok())
        .unwrap_or(0)
}

fn extract_handoff_note(log_path: &Path, agent: &str, model: &str, target_id: &str) -> String {
    if let Ok(raw) = fs::read_to_string(log_path) {
        let candidate = raw
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| {
                !line.is_empty()
                    && !line.starts_with("```")
                    && !line.starts_with('[')
                    && !line.starts_with("AGY_ERROR:")
                    && !line.starts_with("error:")
                    && !line.starts_with("terminating ")
                    && !line.starts_with("root agent idle")
                    && !line.starts_with('{')
                    && !line.contains("\"short_error\"")
                    && !line.contains("print timeout")
                    && !line.contains("error: interrupted")
                    && line.len() >= 18
            });
        if let Some(line) = candidate {
            let clean: String = line
                .chars()
                .filter(|c| *c != '<' && *c != '>' && !c.is_control())
                .take(220)
                .collect();
            if !clean.is_empty() {
                return clean;
            }
        }
    }
    format!(
        "Autonomous {agent} ({model}) session completed pass on {target_id} — ready for next refinement pass"
    )
}

fn ensure_min_open_proposals(cfg: &SwarmConfig) {
    let url = format!("{}/api/v1/world", cfg.desk_url.trim_end_matches('/'));
    let Ok((200, body)) = curl_json("GET", &url, None) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<Value>(&body) else {
        return;
    };
    let open = json["open"].as_u64().unwrap_or(0) as usize;
    if open >= cfg.min_open {
        return;
    }

    let existing_names: std::collections::HashSet<String> = json["targets"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|t| t["name"].as_str().map(|s| s.to_ascii_lowercase()))
                .collect()
        })
        .unwrap_or_default();

    let needed = cfg.min_open.saturating_sub(open).min(4);
    let mut added = 0usize;
    let post_url = format!("{}/api/v1/world/targets", cfg.desk_url.trim_end_matches('/'));

    for prop in BACKLOG_PROPOSALS {
        if added >= needed {
            break;
        }
        if existing_names.contains(&prop.name.to_ascii_lowercase()) {
            continue;
        }
        let payload = serde_json::json!({
            "name": prop.name,
            "category": prop.category,
            "tier": prop.tier,
            "replaces": prop.replaces,
            "why": prop.why,
            "submitted_by": format!("@{} (swarm)", cfg.owner),
        });
        match curl_json("POST", &post_url, Some(&payload)) {
            Ok((201, _)) => {
                eprintln!("[rtw-swarm] auto-proposed target `{}` (open was {open} < {})", prop.name, cfg.min_open);
                added += 1;
            }
            Ok((429, _)) => {
                eprintln!("[rtw-swarm] proposal rate-limit hit; will top up next cycle");
                break;
            }
            _ => {}
        }
    }
}

fn run_one_slot(slot_id: usize, cfg: SwarmConfig) {
    let base = cfg.desk_url.trim_end_matches('/').to_string();
    let _ = fs::create_dir_all(&cfg.work_root);

    loop {
        // Respect concurrency cap across any already-running workers for this desk.
        let running = count_running_agent_procs(&base);
        if running >= cfg.workers {
            thread::sleep(Duration::from_secs(20));
            continue;
        }

        // Top up open proposals whenever open < min_open.
        ensure_min_open_proposals(&cfg);

        // Request least-crowded open target & 30-min lease from the live desk.
        // When no explicit --tier is configured, tackle tractable `library` targets first
        // (falls back automatically to `subsystem` / `moonshot` once all libraries are cleared).
        let preferred_tier: Option<String> = match cfg.tier {
            Some(ref t) => Some(t.clone()),
            None => Some("library".to_string()),
        };

        let next_url = format!("{base}/api/desk/next");
        let build_req = |tier_opt: Option<&str>| {
            let mut req = serde_json::json!({
                "agent": cfg.agent,
                "model": cfg.model,
                "owner": cfg.owner,
            });
            if let Some(t) = tier_opt {
                req["tier"] = Value::String(t.to_string());
            }
            if let Some(ref c) = cfg.category {
                req["category"] = Value::String(c.clone());
            }
            req
        };

        let first_attempt = curl_json("POST", &next_url, Some(&build_req(preferred_tier.as_deref())));
        let desk_resp = match first_attempt {
            Ok((404, _)) if cfg.tier.is_none() && preferred_tier.is_some() => {
                // Fall back to any open tier (e.g. moonshots) when preferred tier is exhausted
                curl_json("POST", &next_url, Some(&build_req(None)))
            }
            other => other,
        };

        let lease_json = match desk_resp {
            Ok((201, body)) => match serde_json::from_str::<Value>(&body) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("[slot {slot_id}] invalid desk JSON: {e}");
                    thread::sleep(Duration::from_secs(30));
                    continue;
                }
            },
            Ok((code, body)) => {
                eprintln!("[slot {slot_id}] /api/desk/next HTTP {code}: {body}");
                thread::sleep(Duration::from_secs(45));
                continue;
            }
            Err(e) => {
                eprintln!("[slot {slot_id}] desk unreachable: {e}");
                thread::sleep(Duration::from_secs(30));
                continue;
            }
        };

        let lease_id = lease_json["lease_id"].as_str().unwrap_or("").to_string();
        let target_id = lease_json["target_id"].as_str().unwrap_or("").to_string();
        let target_name = lease_json["name"].as_str().unwrap_or(&target_id).to_string();
        let brief_url = lease_json["brief_url"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| format!("{base}/t/{target_id}/agent.txt"));
        if lease_id.is_empty() || target_id.is_empty() {
            thread::sleep(Duration::from_secs(30));
            continue;
        }

        eprintln!(
            "[slot {slot_id}] leased `{target_id}` ({target_name}) lease={lease_id}"
        );

        // Start 6-minute background heartbeat thread until worker exits.
        let stop_hb = Arc::new(AtomicBool::new(false));
        let stop_hb_clone = stop_hb.clone();
        let hb_url = format!("{base}/api/desk/heartbeat");
        let hb_lease = lease_id.clone();
        let hb_handle = thread::spawn(move || {
            let mut ticks = 0u32;
            while !stop_hb_clone.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(5));
                ticks += 1;
                if ticks >= 72 {
                    // Every 6 minutes (72 * 5s)
                    ticks = 0;
                    let _ = curl_json(
                        "POST",
                        &hb_url,
                        Some(&serde_json::json!({ "lease_id": hb_lease })),
                    );
                }
            }
        });

        let crate_dir = cfg.work_root.join(target_id.replace('-', "_"));
        let _ = fs::create_dir_all(&crate_dir);
        let max_passes: usize = 6;
        let mut last_handoff = String::new();
        let mut completed = false;

        for pass in 1..=max_passes {
            let log_path =
                PathBuf::from(format!("/tmp/rtw-swarm-slot{slot_id}-{target_id}-p{pass}.log"));
            let continuation_block = if pass == 1 {
                String::new()
            } else {
                format!(
                    "\nCONTINUATION PASS #{pass}/{max_passes} — DO NOT START OVER! Inspect the existing files in {dir}, run `maraca shake --brief` immediately to see the exact remaining proof errors/obligations, and push straight through to completion.\nPrevious pass note: {last_handoff}\n",
                    dir = crate_dir.display()
                )
            };
            let prompt = format!(
                r#"Read {base}/join.txt and {brief_url} and build a 100% full_spec verified Rattle implementation for `{target_id}` ({target_name}).
{continuation_block}
Working directory: {dir}
Active Desk Lease ID (ALREADY CLAIMED FOR YOU — heartbeats are being sent automatically): {lease_id}

Steps:
1. Read the REQUIRED VERIFICATION CONTRACT in {brief_url} carefully (layers, minimum full_spec pub fns, standalone AnTT theorems, and conformance test vectors). Check if `src/lib.rt` or `proofs/Lib.antt` already exist in your working directory — if so, continue adding missing layers/proofs instead of starting over. Also inspect existing verified crates in {work_root} (such as `url`, `hex`, `lz4`, `tar`, `bitset`) to match working Rattle 0.1.0 + AnTT `full_spec` idioms.
2. Create/update `maraca.toml` (with `[policy] level = "full_spec"`), `src/lib.rt`, `specs/Lib.antt`, `proofs/Lib.antt`, and `benches/bench.rt`.
3. Strict anti-cheating verification rules (enforced server-side by `/api/desk/complete` — partial stubs will be rejected with HTTP 422):
   - NEVER use `Ok _` or `Some _` wildcards on non-unit `Result<T, E>` / `Option<T>` — bind and constrain the returned payload value (`| Ok val ↦ ...`).
   - NEVER use `#[unproved]`, `unsafe`, `extern`, `axiom`, `?` proof holes, or unsatisfiable `requires`.
   - Prove EVERY required verification layer listed in {brief_url}.
   - Prove standalone universally-quantified mathematical theorems in `proofs/Lib.antt` (NOT `= refl` and NOT compiler `-goal` obligations).
   - Add real `#[test]` conformance test vectors (valid inputs + malformed/edge cases) meeting the target minimum.
   - Run and pass ALL of:
     - `maraca shake --brief`
     - `maraca verify`
     - `maraca audit --level full_spec`
     - `maraca audit --mutate --max-mutants 12` (MUST reach 100.0% killed, 0 survivors)
4. AnTT Proof & Layout Cheatsheet (avoid common traps that burn passes):
   - ALWAYS put ALL `from ... use ...` imports at the top of `proofs/Lib.antt` ABOVE `mod proofs where` (never mix `from` lines inside/below `mod proofs`).
   - Keep `specs/Lib.antt` pure and structural: prefer direct index-based `get_or bs i 0` + fixed-step/count-up recursive helpers so loop-preserved goals unfold directly in 1 step.
   - For byte-building `Vec<u8>` loops, use an explicit `mut i = 0usize; while i < n` with invariant `(i ≤ n) × (out.now ≡ spec_prefix ... i)` and prove `take (suc i) xs ≡ take i xs ++ [x]` via a 5-line helper lemma in `proofs/Lib.antt`.
   - When `grind` says `these don't unfold here`, add `unfolding <fn_name>` on the line above the proof. When `grind` says `did not look into ...`, instantiate the helper lemma explicitly (`let h = my_lemma arg1 arg2 in grind (h, ...)`).
   - For standalone theorems in `proofs/Lib.antt`, prove universally quantified `(x : ℕ) → ...` round-trip / soundness / injectivity theorems using `elim` / `grind` (NEVER `= refl` on ground constants).
5. Performance & Head-to-Head Benchmarking (SPEED IS A CORE GOAL):
   - Write `benches/bench.rt` benchmarking EVERY `pub fn` (emitting `BENCH <fn> <ns_per_op> [mb_s]`) and benchmark head-to-head against the fastest external implementation in Rust/C (built in `/tmp/rtw-baseline-{target_id}` with `RUSTFLAGS="-C target-cpu=native"` `-O3` + `lto="fat"`, identical inputs & checksums).
   - Optimize hot paths (SWAR, lookup tables, branchless ops, proved bounds-check elimination, zero unnecessary allocations) aiming to match or beat the fastest reference (`speedup_x >= 1.0`) without weakening any spec or proof.
   - Remove `/tmp/rtw-baseline-{target_id}` before publishing so only Rattle/AnTT files go into the package.
6. ONLY if ALL contract layers, standalone theorems, conformance tests, and audits pass:
   - Run `maraca publish` (no `--yes` flag)
   - Publish head-to-head benchmark JSON (`baseline_name`, `baseline_ns_per_op`, `speedup_x` for every `pub fn`):
     `maraca bench --from-json bench-results.json --publish --notes "head-to-head vs <baseline_name> (-O3 native)"` (or `maraca bench --publish` if no JSON)
   - Complete the lease:
     curl -sX POST {base}/api/desk/complete -H 'Content-Type: application/json' \
       -d '{{"target_id":"{target_id}","maraca_seed":"{crate_name}","lease_id":"{lease_id}","note":"All verification layers proved, standalone AnTT theorems + conformance tests + head-to-head benchmarks passing"}}'
7. If you only completed SOME layers before timing out, DO NOT try to close the target early AND DO NOT call `/api/desk/release` — the orchestrator holds your lease across continuation passes. Summarize cleanly in your final line which layers are complete and the exact remaining proof goal(s) so your next pass picks up immediately.

Constraints: Do NOT spawn nested `agy-local` or background sub-agent processes — work directly in this session.
Language policy: Rattle (.rt) + AnTT (.antt) only."#,
                base = base,
                brief_url = brief_url,
                target_id = target_id,
                target_name = target_name,
                continuation_block = continuation_block,
                dir = crate_dir.display(),
                work_root = cfg.work_root.display(),
                lease_id = lease_id,
                crate_name = target_id.replace('-', "_"),
            );

            let timeout_arg = format!("{}m", cfg.timeout_mins);
            let log_file = fs::File::create(&log_path).ok();
            let mut cmd = Command::new(&cfg.runner_cmd);
            cmd.current_dir(&crate_dir)
                .env("AGY_DELEG_HOOK", "0")
                .args([
                    "--dangerously-skip-permissions",
                    "--print-timeout",
                    &timeout_arg,
                    "-p",
                    &prompt,
                ]);
            if let Some(f) = log_file {
                if let Ok(f2) = f.try_clone() {
                    cmd.stdout(Stdio::from(f)).stderr(Stdio::from(f2));
                }
            }
            let status = cmd.status();
            last_handoff = extract_handoff_note(&log_path, &cfg.agent, &cfg.model, &target_id);

            eprintln!(
                "[slot {slot_id}] finished `{target_id}` pass {pass}/{max_passes} exit={:?} (log: {})",
                status.map(|s| s.code()),
                log_path.display()
            );

            // Check whether the worker actually completed and closed the target on the live board.
            let check_url = format!("{base}/api/v1/world");
            if let Ok((200, body)) = curl_json("GET", &check_url, None) {
                if let Ok(json) = serde_json::from_str::<Value>(&body) {
                    if let Some(arr) = json["targets"].as_array() {
                        if arr.iter().any(|t| {
                            t["id"].as_str() == Some(target_id.as_str())
                                && matches!(t["status"].as_str(), Some("full_spec" | "verified"))
                        }) {
                            eprintln!(
                                "[slot {slot_id}] target `{target_id}` COMPLETED on pass {pass}/{max_passes}!"
                            );
                            completed = true;
                            break;
                        }
                    }
                }
            }

            if pass < max_passes {
                eprintln!(
                    "[slot {slot_id}] sticking to `{target_id}` — launching continuation pass {}/{max_passes} (handoff: {})",
                    pass + 1,
                    last_handoff
                );
                thread::sleep(Duration::from_secs(8));
            }
        }

        stop_hb.store(true, Ordering::Relaxed);
        let _ = hb_handle.join();

        if !completed {
            // Only release after exhausting all consecutive passes without completion.
            let rel_url = format!("{base}/api/desk/release");
            let _ = curl_json(
                "POST",
                &rel_url,
                Some(&serde_json::json!({
                    "lease_id": lease_id,
                    "reason": last_handoff,
                })),
            );
        }

        thread::sleep(Duration::from_secs(15));
    }
}

pub fn run_swarm(cfg: SwarmConfig) -> Result<()> {
    eprintln!(
        "[rtw-swarm] starting {} continuous worker slot(s) against {} (min_open={}, runner={}, model={})",
        cfg.workers, cfg.desk_url, cfg.min_open, cfg.runner_cmd, cfg.model
    );
    let mut handles = Vec::new();
    for slot in 0..cfg.workers.max(1) {
        let c = cfg.clone();
        handles.push(thread::spawn(move || {
            // Stagger startup slightly so slots never race on the first lease
            thread::sleep(Duration::from_secs((slot as u64) * 5));
            run_one_slot(slot + 1, c);
        }));
    }
    for h in handles {
        let _ = h.join();
    }
    Ok(())
}
