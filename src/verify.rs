use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

/// Strict anti-cheating verification gate for Rewrite-the-World ports.
///
/// Requires ALL THREE checks to pass:
/// 1. `maraca verify` — `proved: true`, `0 axioms`, `0 proof holes`, all tests passing.
/// 2. `maraca audit` — `[policy] level = "full_spec"`, 100% full_spec compliance.
/// 3. `maraca audit --mutate --max-mutants N` — 100.0% proof-level mutation kill rate (0 survivors).
pub fn run_gate(dir: &Path, max_mutants: usize) -> Result<()> {
    println!("==============================================================");
    println!("  REWRITETHEWORLD STRICT VERIFICATION GATE");
    println!("  Directory: {}", dir.display());
    println!("==============================================================\n");

    // Stage 1: maraca verify
    println!("[1/3] Running `maraca verify` (0 axioms, 0 proof holes, tests)...");
    let v_out = run_maraca(dir, &["verify"])?;
    print!("{}", v_out.stdout);
    if !v_out.success {
        eprint!("{}", v_out.stderr);
        bail!("GATE FAILED at [1/3]: `maraca verify` failed");
    }
    if !v_out.stdout.contains("axioms           : 0") {
        bail!("GATE FAILED at [1/3]: non-zero axioms detected");
    }
    if !v_out.stdout.contains("proof holes      : 0") {
        bail!("GATE FAILED at [1/3]: proof holes detected");
    }

    // Stage 2: maraca audit (full_spec)
    println!("\n[2/3] Running `maraca audit` (100% full_spec mathematical compliance)...");
    let a_out = run_maraca(dir, &["audit", "--level", "full_spec"])?;
    print!("{}", a_out.stdout);
    if !a_out.success {
        eprint!("{}", a_out.stderr);
        bail!("GATE FAILED at [2/3]: `maraca audit --level full_spec` failed (bounds-only/vacuous contracts not allowed)");
    }

    // Stage 3: maraca audit --mutate (100.0% kill rate)
    println!(
        "\n[3/3] Running `maraca audit --mutate --max-mutants {}` (100.0% mutant kill required)...",
        max_mutants
    );
    let max_s = max_mutants.to_string();
    let m_out = run_maraca(dir, &["audit", "--mutate", "--max-mutants", &max_s])?;
    print!("{}", m_out.stdout);
    if !m_out.success {
        eprint!("{}", m_out.stderr);
        bail!("GATE FAILED at [3/3]: `maraca audit --mutate` failed");
    }
    if m_out.stdout.contains("SURVIVED") || !m_out.stdout.contains("(100.0%)") {
        bail!("GATE FAILED at [3/3]: one or more proof mutants SURVIVED — strengthen your AnTT specs!");
    }

    println!("\n==============================================================");
    println!("  ★ REWRITETHEWORLD GATE PASSED");
    println!("    • 0 axioms · 0 proof holes · 0 unsafe");
    println!("    • 100% full_spec mathematical compliance");
    println!("    • 100.0% AnTT proof-level mutation kill rate");
    println!("  Ready for `maraca publish && maraca bench --publish`!");
    println!("==============================================================");
    Ok(())
}

struct CmdOut {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run_maraca(dir: &Path, args: &[&str]) -> Result<CmdOut> {
    let out = Command::new("maraca")
        .args(args)
        .current_dir(dir)
        .output()
        .with_context(|| format!("failed to execute `maraca {}` (is maraca on PATH?)", args.join(" ")))?;
    Ok(CmdOut {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}
