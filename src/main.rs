mod catalog;
mod prompt;
mod scaffold;
mod swarm;
mod verify;

use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};

use crate::catalog::{Catalog, TargetStatus};

#[derive(Parser, Debug)]
#[command(
    name = "rtw",
    version,
    about = "Rewrite the World in formally verified Rattle — powered by maraca.dev"
)]
struct Cli {
    /// Override path to CATALOG.toml (defaults to built-in catalog)
    #[arg(long, global = true)]
    catalog: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Show overall progress across all Rewrite-the-World categories
    Status {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// List targets (optionally filtered by category, status, tier, or search query)
    List {
        #[arg(long)]
        category: Option<String>,
        /// Filter by status: full_spec | verified | open
        #[arg(long)]
        status: Option<String>,
        /// Filter by ambition tier: moonshot | subsystem | library | primitive
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show top open high-impact bounties ready to claim & port
    Next {
        #[arg(long, default_value_t = 10)]
        limit: usize,
        #[arg(long)]
        category: Option<String>,
        /// Filter by ambition tier: moonshot | subsystem | library | primitive
        #[arg(long)]
        tier: Option<String>,
    },
    /// Inspect full details, CVEs, and maraca.dev link for one target
    Show { id: String },
    /// Scaffold a full_spec Rattle crate + AGENTS.md for a target
    Scaffold {
        id: String,
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Emit a complete AI-agent porting prompt for Claude / Codex / Gemini / Qwen
    Prompt { id: String },
    /// Run the strict anti-cheating verification gate (0 axioms + 100% full_spec + 100% mutant kill)
    Verify {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long, default_value_t = 48)]
        max_mutants: usize,
    },
    /// Export CATALOG.toml as clean JSON (used by rewriteeverything.org /api/v1/world)
    ExportJson,
    /// Run a continuous autonomous agent swarm against the live desk (auto-proposes if open < min_open)
    Swarm {
        #[arg(long, default_value = "https://rewriteeverything.org")]
        desk_url: String,
        #[arg(long, default_value = "/home/akul/DevProjects/rattle-seeds")]
        work_root: PathBuf,
        #[arg(long, default_value_t = 3)]
        workers: usize,
        #[arg(long, default_value_t = 30)]
        min_open: usize,
        #[arg(long, default_value = "agy-local")]
        agent: String,
        #[arg(long, default_value = "qwen4-35b-a3b")]
        model: String,
        #[arg(long, default_value = "apenugon")]
        owner: String,
        #[arg(long, default_value = "/home/akul/.local/bin/agy-local")]
        runner_cmd: String,
        #[arg(long, default_value_t = 25)]
        timeout_mins: u64,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        category: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cat = Catalog::load(cli.catalog.as_deref())?;

    match cli.command {
        Commands::Status { json } => {
            let s = cat.summary();
            if json {
                println!("{}", serde_json::to_string_pretty(&s)?);
            } else {
                println!("==================================================================");
                println!("  REWRITE THE WORLD IN RATTLE  ·  powered by https://maraca.dev");
                println!("==================================================================");
                println!(
                    "  Progress : {}/{} verified ({:.1}%)  |  ★ {} full_spec  ·  ✔ {} verified  ·  ○ {} open  ·  🚀 {} moonshots",
                    s.full_spec + s.verified,
                    s.total,
                    s.completion_pct,
                    s.full_spec,
                    s.verified,
                    s.open,
                    s.moonshots
                );
                println!("------------------------------------------------------------------");
                for c in &s.categories {
                    println!(
                        "  {:<14} {:>2}/{:<2}  (★ {:>2} full_spec · ✔ {:>2} verified · ○ {:>2} open)",
                        c.category,
                        c.full_spec + c.verified,
                        c.total,
                        c.full_spec,
                        c.verified,
                        c.open
                    );
                }
                println!("==================================================================");
                println!("  Run `rtw next` to pick an open target, or `rtw scaffold <id>` to start.");
            }
        }
        Commands::List {
            category,
            status,
            tier,
            query,
            json,
        } => {
            let items = cat.filter(
                category.as_deref(),
                status.as_deref(),
                tier.as_deref(),
                query.as_deref(),
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                for t in items {
                    let seed = if t.maraca_seed.is_empty() {
                        "—".to_string()
                    } else {
                        format!("maraca add {}", t.maraca_seed)
                    };
                    println!(
                        "{}  {:<18} {:<12} {:<10} {:<28} {}",
                        t.status.badge(),
                        t.id,
                        t.category,
                        t.tier,
                        t.replaces,
                        seed
                    );
                }
            }
        }
        Commands::Next {
            limit,
            category,
            tier,
        } => {
            let items = cat.filter(category.as_deref(), Some("open"), tier.as_deref(), None);
            println!("Top open Rewrite-the-World bounties (showing up to {}):", limit);
            println!();
            for t in items.into_iter().take(limit) {
                let cve_str = if t.cves.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", t.cves.join(", "))
                };
                println!(
                    "  ○ {:<16} {:<12} [{:<9}] replaces {}{}",
                    t.id, t.category, t.tier, t.replaces, cve_str
                );
                println!("    {}", t.why);
                println!(
                    "    -> agent URL: https://rewriteeverything.org/bounties/{}/prompt.md",
                    t.id
                );
                println!("    -> local    : rtw scaffold {} && rtw prompt {}", t.id, t.id);
                println!();
            }
        }
        Commands::Show { id } => {
            let Some(t) = cat.find(&id) else {
                bail!("unknown target `{}`. Run `rtw list` to see all targets.", id);
            };
            println!("{} ({}) — {}", t.name, t.id, t.status.badge().trim());
            println!("  Category : {}", t.category);
            println!("  Tier     : {}", t.tier);
            println!("  Replaces : {}", t.replaces);
            if !t.cves.is_empty() {
                println!("  CVEs     : {}", t.cves.join(", "));
            }
            println!("  Why      : {}", t.why);
            if !t.maraca_seed.is_empty() {
                println!("  Seed     : https://maraca.dev/#/seeds/{}", t.maraca_seed);
                println!("  Install  : maraca add {}", t.maraca_seed);
            } else {
                println!("  Status   : OPEN BOUNTY — claim with `rtw scaffold {}`", t.id);
            }
            if !t.note.is_empty() {
                println!("  Notes    : {}", t.note);
            }
        }
        Commands::Scaffold { id, dir } => {
            let Some(t) = cat.find(&id) else {
                bail!("unknown target `{}`. Run `rtw list` to see all targets.", id);
            };
            let created = scaffold::scaffold_target(t, &dir)?;
            println!("Scaffolded Rewrite-the-World crate at {}", created.display());
            if t.status != TargetStatus::Open {
                println!(
                    "Note: `{}` already has a verified seed on maraca.dev (`{}`).",
                    t.id, t.maraca_seed
                );
            }
            println!("Next steps:");
            println!("  cd {}", created.display());
            println!("  maraca shake --brief");
            println!("  rtw verify .");
        }
        Commands::Prompt { id } => {
            let Some(t) = cat.find(&id) else {
                bail!("unknown target `{}`. Run `rtw list` to see all targets.", id);
            };
            print!("{}", prompt::build_agent_prompt(t));
        }
        Commands::Verify { dir, max_mutants } => {
            verify::run_gate(&dir, max_mutants)?;
        }
        Commands::ExportJson => {
            println!("{}", serde_json::to_string_pretty(&cat.targets)?);
        }
        Commands::Swarm {
            desk_url,
            work_root,
            workers,
            min_open,
            agent,
            model,
            owner,
            runner_cmd,
            timeout_mins,
            tier,
            category,
        } => {
            swarm::run_swarm(swarm::SwarmConfig {
                desk_url,
                work_root,
                workers,
                min_open,
                agent,
                model,
                owner,
                runner_cmd,
                timeout_mins,
                tier,
                category,
            })?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_parses_and_has_unique_ids() {
        let cat = Catalog::load(None).expect("embedded CATALOG.toml must parse");
        assert!(cat.targets.len() >= 50, "expected >= 50 targets");
        let mut seen = std::collections::HashSet::new();
        for t in &cat.targets {
            assert!(seen.insert(t.id.clone()), "duplicate target id: {}", t.id);
            if t.status != TargetStatus::Open {
                assert!(
                    !t.maraca_seed.is_empty(),
                    "non-open target {} must specify maraca_seed",
                    t.id
                );
            }
        }
        let s = cat.summary();
        assert_eq!(s.total, s.full_spec + s.verified + s.open);
        assert!(s.full_spec >= 20, "expected >= 20 full_spec targets");
        assert!(s.open >= 15, "expected >= 15 open bounties");
    }

    #[test]
    fn scaffold_creates_valid_project_layout() {
        let cat = Catalog::load(None).unwrap();
        let target = cat.targets.iter().find(|t| t.status == TargetStatus::Open).unwrap();
        let tmp = std::env::temp_dir().join(format!("rtw-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let root = scaffold::scaffold_target(target, &tmp).unwrap();
        assert!(root.join("maraca.toml").is_file());
        assert!(root.join("src/lib.rt").is_file());
        assert!(root.join("specs/Lib.antt").is_file());
        assert!(root.join("proofs/Lib.antt").is_file());
        assert!(root.join("benches/bench.rt").is_file());
        assert!(root.join("AGENTS.md").is_file());
        let toml_txt = std::fs::read_to_string(root.join("maraca.toml")).unwrap();
        assert!(toml_txt.contains("level = \"full_spec\""));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
