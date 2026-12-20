---
name: rewritetheworld
description: Port high-impact C and Rust libraries or CLIs into 100% mathematically spec-verified (`full_spec ★`) Rattle packages powered by `maraca.dev`, with 0 axioms, 0 proof holes, and 100.0% AnTT proof-level mutation kill rate.
---

# Rewrite the World in Rattle (`rtw` + `maraca`)

Use this skill whenever an agent or swarm is porting a C/Rust library, protocol, parser, or CLI into formally verified Rattle for [maraca.dev](https://maraca.dev) and [apenugon/rewritetheworld](https://github.com/apenugon/rewritetheworld).

## 1. Pick & Scaffold a Target
```sh
rtw status                   # live progress across 64 targets & 8 categories
rtw next                     # top open high-impact CVE-killing bounties
rtw show <target-id>         # inspect replaced library, CVEs, and motivation
rtw scaffold <target-id>     # generates maraca.toml (full_spec), specs/, proofs/, benches/, AGENTS.md
rtw prompt <target-id>       # full agent brief for this target
```

## 2. Compose Existing Proved Dependencies First
Never re-implement SHA-256, CRC32, Base64, Hex, HMAC, BLAKE3, LZ4, URL, BitSet, or BTreeMap from scratch. Search and add verified crates from `maraca.dev`:
```sh
maraca search <keyword>
maraca add sha256            # pulls verified seed + updates maraca.lock (zero Bazel)
maraca tree --io             # inspect dependency proof & I/O capability frontier
```

## 3. Write Exact Specs First (`specs/Lib.antt`)
- Every `pub fn` must carry a **complete value-level mathematical specification** (`result ≡ my_fn_spec ...`) in `specs/Lib.antt` — NOT bounds-only (`length result >= 0`) or one-sided (`elim result [ | Ok _ ↦ ... | Err _ ↦ ⊤ ]`).
- Use `maraca lemmas <query>` (21,969 indexed AnTT toolchain & stdlib declarations) to look up exact lemma names and import paths instead of guessing.
- Iterate fast with `maraca shake --brief` (compact `file:line` goals and proof stubs).

## 4. Pass the Anti-Cheating Verification Gate (`rtw verify`)
```sh
rtw verify .
```
`rtw verify` enforces ALL THREE stages before publishing:
1. `maraca verify` — `proved: true`, `0` axioms, `0` proof holes, all unit tests passing.
2. `maraca audit --level full_spec` — **100% `full_spec`** (rejects bounds-only & vacuous contracts).
3. `maraca audit --mutate --max-mutants 48` — **100.0% proof-level mutation kill rate** (0 survivors).

## 5. Benchmark & Publish to `maraca.dev`
```sh
maraca publish               # server-side sandboxed AnTT re-verification + deterministic tarball
maraca bench --publish       # publish native hardware microbenchmarks to maraca.dev
```

## 6. Embed the Live Verification Badge
```markdown
[![maraca.dev](https://maraca.dev/api/v1/seeds/<name>/badge.svg)](https://maraca.dev/#/seeds/<name>)
```
