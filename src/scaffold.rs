use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::catalog::Target;

/// Scaffold a ready-to-verify Rattle package for a Rewrite-the-World target.
pub fn scaffold_target(target: &Target, out_dir: &Path) -> Result<PathBuf> {
    let crate_name = target.id.replace('-', "_");
    let root = out_dir.join(&crate_name);
    if root.exists() {
        bail!("directory already exists: {}", root.display());
    }

    fs::create_dir_all(root.join("src"))?;
    fs::create_dir_all(root.join("specs"))?;
    fs::create_dir_all(root.join("proofs"))?;
    fs::create_dir_all(root.join("benches"))?;

    let cves_line = if target.cves.is_empty() {
        "Eliminates memory-safety and spec-divergence bug classes.".to_string()
    } else {
        format!("Historical CVEs eliminated by formal verification: {}.", target.cves.join(", "))
    };

    let manifest = format!(
        r#"[seed]
name = "{crate_name}"
version = "0.1.0"
edition = "2026"
kind = "lib"
description = "Formally verified (100% full_spec) Rattle replacement for {replaces}."
license = "Apache-2.0"
repository = "https://github.com/apenugon/rewritetheworld"
keywords = ["{cat}", "verified", "rewritetheworld", "rattle", "full_spec"]

[toolchain]
rattle = "0.1.0"
require_proved = true

[policy]
level = "full_spec"

[dependencies]
"#,
        crate_name = crate_name,
        replaces = target.replaces.replace('"', "'"),
        cat = target.category,
    );
    fs::write(root.join("maraca.toml"), manifest).context("writing maraca.toml")?;

    let lib_rt = format!(
        r#"// Copyright 2026 rewritetheworld contributors
// SPDX-License-Identifier: Apache-2.0

//! `{crate_name}` — Formally verified Rattle replacement for {replaces}.
//!
//! {why}
//! {cves_line}

#![targets("x86_64-linux")]
#![total(derives)]

ghost {{
    from Rattle.{crate_name}.specs use identity_spec
}};

/// Placeholder entry point — replace with exact spec-verified API functions.
#[total]
pub fn version_tag() -> u64
    ensures {{ result ≡ identity_spec 1 }}
{{
    1
}}

#[test]
fn test_version_tag() {{
    assert_eq!(version_tag(), 1);
}}
"#,
        crate_name = crate_name,
        replaces = target.replaces,
        why = target.why,
        cves_line = cves_line,
    );
    fs::write(root.join("src/lib.rt"), lib_rt).context("writing src/lib.rt")?;

    let specs_antt = format!(
        r#"-- Copyright 2026 rewritetheworld contributors
-- SPDX-License-Identifier: Apache-2.0

-- Exact mathematical specification for `{crate_name}` (target: {name}).

from Prim.Native.Nat use ℕ

abbrev pub identity_spec : ℕ → ℕ
identity_spec x = x
"#,
        crate_name = crate_name,
        name = target.name,
    );
    fs::write(root.join("specs/Lib.antt"), specs_antt).context("writing specs/Lib.antt")?;

    let proofs_antt = r#"-- Copyright 2026 rewritetheworld contributors
-- SPDX-License-Identifier: Apache-2.0

from RattleGenerated.Prelude use ThisTarget

mod proofs {𝓁} ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
"#;
    fs::write(root.join("proofs/Lib.antt"), proofs_antt).context("writing proofs/Lib.antt")?;

    let bench_rt = format!(
        r#"// Microbenchmarks for `{crate_name}` (`maraca bench --publish`).
#![targets("x86_64-linux")]

use {crate_name}::version_tag;

#[bench]
fn bench_version_tag() {{
    let _ = version_tag();
}}
"#,
        crate_name = crate_name,
    );
    fs::write(root.join("benches/bench.rt"), bench_rt).context("writing benches/bench.rt")?;

    let agents_md = crate::prompt::build_agent_prompt(target);
    fs::write(root.join("AGENTS.md"), agents_md).context("writing AGENTS.md")?;

    Ok(root)
}
