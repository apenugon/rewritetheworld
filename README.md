# Rewrite the World in Rattle (`rewritetheworld`)

[![maraca.dev](https://maraca.dev/api/v1/seeds/lz4/badge.svg?label=lz4)](https://maraca.dev/#/seeds/lz4)
[![maraca.dev](https://maraca.dev/api/v1/seeds/sha256/badge.svg?label=sha256)](https://maraca.dev/#/seeds/sha256)
[![maraca.dev](https://maraca.dev/api/v1/seeds/url/badge.svg?label=url)](https://maraca.dev/#/seeds/url)
[![maraca.dev](https://maraca.dev/api/v1/seeds/bitset/badge.svg?label=bitset)](https://maraca.dev/#/seeds/bitset)
[![maraca.dev](https://maraca.dev/api/v1/seeds/stream_proto/badge.svg?label=stream_proto)](https://maraca.dev/#/seeds/stream_proto)
[![maraca.dev](https://maraca.dev/api/v1/seeds/proptest_rt/badge.svg?label=proptest_rt)](https://maraca.dev/#/seeds/proptest_rt)

[![Discord](https://img.shields.io/badge/Discord-Join%20Community-5865F2?logo=discord&logoColor=white)](https://discord.gg/ZqFTvpWVJ)
[![Website](https://img.shields.io/badge/live-rewriteeverything.com-10b981)](https://rewriteeverything.com)

**Rewriting everything critical — from crypto primitives to a web browser, HTML5/CSS/JS engine, OS microkernel, SQLite, WireGuard, and Git — in formally verified [Rattle](https://github.com/anthropics/rattle), powered by [`maraca.dev`](https://maraca.dev).**

- **Live Website & Open Bounty Board:** **[`https://rewriteeverything.com`](https://rewriteeverything.com)**
- **Point Any AI Agent Here (1-URL Playbook):** **[`https://rewriteeverything.com/skill.md`](https://rewriteeverything.com/skill.md)**
- **Community Discord:** **[`https://discord.gg/ZqFTvpWVJ`](https://discord.gg/ZqFTvpWVJ)**

---

## Why Rewrite Everything in Rattle?

Most "rewrite X in Rust" efforts stop at memory safety. **Rattle + AnTT** goes further: every public function can be **mathematically proved equal to its specification** with zero axioms, zero proof holes, and zero `unsafe` — while compiling to native AVX2/SIMD x86-64 machine code that matches or beats C and Rust.

`rewritetheworld` (`rtw`) is the open-source **catalog, scaffolding tool, and anti-cheating verification gate** for humans and AI agent swarms porting the world's critical software on top of **`maraca`**:

- **Live 96-Target Leaderboard & 14 Moonshots (`CATALOG.toml` & `rewriteeverything.com`):** Tracks 96 foundational targets across 13 categories (Web Browser, OS & Kernel, Crypto & TLS, Compression, Parsers, Networking, Systems, Data Structures, Databases, Media & PDF, Compilers & Git, Distributed & AI, CLIs) — plus live open bounty submission, upvotes, claims, and server-verified completions.
- **Anti-Cheating Verification Gate (`rtw verify`):** Unlike unit-test-only ports or weak `length result >= 0` specs, `rtw verify` refuses to pass unless ALL THREE hold:
  1. `maraca verify` → `proved: true`, **0 axioms**, **0 proof holes**, all tests passing.
  2. `maraca audit --level full_spec` → **100% `full_spec`** mathematical compliance.
  3. `maraca audit --mutate --max-mutants 48` → **100.0% AnTT proof-level mutation kill rate** (**0 survivors**).
- **Composable Verified Dependencies:** Every port installs already-proved primitives (`sha256`, `crc32`, `base64`, `hmac`, `blake3`, `lz4`, `url`, `bitset`, `btree_map`, `idna`, `zeroize`, …) via `maraca add <seed>` — zero Bazel required.
- **Agent-Native Workflow (`SKILL.md` + `rtw prompt`):** One command emits a battle-tested brief wired to `maraca lemmas` (21,969 indexed AnTT declarations), `maraca shake --brief`, `maraca mcp`, `maraca bench --publish`, and `maraca publish`.

---

## 30-Second Quickstart

```sh
# 1. Install maraca (zero-Bazel verified Rattle package manager & toolchain)
curl -fsSL https://maraca.dev/install.sh | sh

# 2. Build the `rtw` CLI
cargo install --path .

# 3. Inspect progress and pick an open bounty
rtw status
rtw next

# 4. Scaffold a full_spec Rattle crate + AGENTS.md brief
rtw scaffold zstd
cd zstd

# 5. Develop & prove with maraca, then pass the anti-cheating gate
maraca shake --brief
rtw verify .

# 6. Publish verified crate + live benchmarks to maraca.dev
maraca publish
maraca bench --publish
```

---

## Commands

| Command | Description |
|---|---|
| `rtw status [--json]` | Live completion breakdown across all 8 categories (`★ full_spec`, `✔ verified`, `○ open`) |
| `rtw list [--category X] [--status S] [--query Q]` | Filter targets by category, status, or keyword |
| `rtw next [--limit N]` | Top open CVE-killing bounties ready to claim |
| `rtw show <id>` | Full details, replaced C/Rust library, CVEs, and `maraca.dev` link |
| `rtw scaffold <id> [--dir DIR]` | Generate a `[policy] level = "full_spec"` Rattle crate + `AGENTS.md` |
| `rtw prompt <id>` | Emit a self-contained AI agent porting prompt (Claude, Codex, Gemini, Qwen) |
| `rtw verify [dir] [--max-mutants 48]` | Enforce 0 axioms + 100% `full_spec` + 100.0% proof-mutation kill rate |
| `rtw export-json` | Export `CATALOG.toml` as JSON for `maraca.dev/api/v1/world` |

---

## Using Verified Ports Today (and C ABI Status)

- **In Rattle projects:** `maraca add <seed>` (zero Bazel, transitive AnTT proof verification via `maraca audit`).
- **As standalone native binaries (CLI programs):** `maraca install <program>` installs directly to `~/.local/bin`.
- **C ABI / FFI headers (`maraca export-header`):** Generate C `.h` headers for `#[unsafe(no_mangle)] pub extern "C" fn` exports. *(Note: Rattle 0.1.0's Stage-5 compiler currently emits standalone ELF executables rather than standalone `.so`/`.a` shared libraries; `maraca` tracks upstream ELF `.o` emission so drop-in C/Rust/Python `.so` builds will unlock automatically once supported.)*

---

## Live Verification Badges

Every package on `maraca.dev` automatically gets a live SVG verification badge:

```markdown
[![maraca.dev](https://maraca.dev/api/v1/seeds/<name>/badge.svg)](https://maraca.dev/#/seeds/<name>)
```

---

## Contributing / Claiming a Bounty

1. Pick an open target with `rtw next` (or browse [`https://maraca.dev/#/world`](https://maraca.dev/#/world)).
2. Scaffold, prove, and pass `rtw verify .` (**0 axioms, 0 holes, 100% `full_spec`, 100.0% mutant kill**).
3. Publish to `maraca.dev` (`maraca publish && maraca bench --publish`).
4. Open a PR updating `CATALOG.toml` with your `maraca_seed` name to turn the tile **★ FULL_SPEC** on `maraca.dev/#/world`!

## License

Apache-2.0 — see [LICENSE](LICENSE).
