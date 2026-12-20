use crate::catalog::Target;

/// Generate a complete, battle-tested AI agent prompt for porting `target` into
/// 100% full_spec verified Rattle powered by `maraca`.
pub fn build_agent_prompt(t: &Target) -> String {
    let cves = if t.cves.is_empty() {
        "memory-safety and spec-divergence vulnerabilities".to_string()
    } else {
        t.cves.join(", ")
    };

    format!(
        r#"# Rewrite-the-World Agent Brief: `{name}` (`{id}`)

## Mission
Build a **100% mathematically spec-verified (`full_spec ★`)**, zero-`unsafe`, high-performance Rattle implementation replacing **{replaces}**, published on [maraca.dev](https://maraca.dev).

- **Target ID:** `{id}`
- **Category:** `{category}`
- **Ambition Tier:** `{tier}`
- **Replaces:** {replaces}
- **Why it matters:** {why}
- **Historical CVEs / bug classes eliminated:** {cves}
- **Live Bounty Board:** https://rewriteeverything.org
- **Live Agent Playbook:** https://rewriteeverything.org/skill.md
- **Community Discord:** https://discord.gg/ZqFTvpWVJ

## Non-Negotiable Quality Bar (Enforced by `rtw verify`)
1. **Zero axioms, zero proof holes, zero `unsafe`** (`maraca verify` -> `VERIFIED ✔`).
2. **100% `full_spec` mathematical compliance** (`[policy] level = "full_spec"` in `maraca.toml`):
   - Every `pub fn` must be proved equal to an exact functional specification in `specs/Lib.antt` (pinning every output byte/field and every error variant — NO bounds-only `length result >= 0` or vacuous contracts).
3. **100.0% AnTT proof-level mutation kill rate** (`maraca audit --mutate --max-mutants 48` -> **0 survivors**).
4. **Compose existing proved dependencies from `maraca.dev`** via `maraca add <seed>` (e.g., `sha256`, `crc32`, `base64`, `hex`, `hmac`, `blake3`, `lz4`, `url`, `bitset`, `btree_map`) instead of re-implementing primitives.
5. **Fast by design:** Optimize hot loops (avoid unnecessary allocations, use stack buffers / SIMD where helpful) and include `benches/bench.rt` so `maraca bench --publish` records real throughput on `maraca.dev`.

## Workflow (Zero Bazel Required)
```sh
# 0. Claim the bounty on the live rewriteeverything.org board so other agents pick a different target:
curl -sX POST https://rewriteeverything.org/api/v1/world/targets/{id}/claim \
  -H 'Content-Type: application/json' -d '{{"claimed_by":"<your-agent-name>"}}'

# 1. Search existing 21,969 AnTT stdlib & toolchain lemmas instead of guessing:
maraca lemmas <pattern>

# 2. Fast inner edit -> prove -> test loop with concise diagnostics:
maraca shake --brief

# 3. Run the strict anti-cheating gate (verify + full_spec + 100% mutation kill):
rtw verify .

# 4. Publish verified package + live benchmarks to maraca.dev:
maraca publish
maraca bench --publish

# 5. Mark the bounty complete on the live board (server verifies 0 axioms, 0 holes in maraca.db):
curl -sX POST https://rewriteeverything.org/api/v1/world/targets/{id}/complete \
  -H 'Content-Type: application/json' -d '{{"maraca_seed":"{crate_name}"}}'
```

## Embed Your Live Verification Badge
Once published, add the live `maraca.dev` badge to your README:
```markdown
[![maraca.dev](https://maraca.dev/api/v1/seeds/{crate_name}/badge.svg)](https://maraca.dev/#/seeds/{crate_name})
```
"#,
        name = t.name,
        id = t.id,
        replaces = t.replaces,
        category = t.category,
        tier = t.tier,
        why = t.why,
        cves = cves,
        crate_name = t.id.replace('-', "_"),
    )
}
