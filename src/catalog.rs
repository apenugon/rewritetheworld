use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const EMBEDDED_CATALOG_TOML: &str = include_str!("../CATALOG.toml");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetStatus {
    FullSpec,
    Verified,
    Open,
}

impl TargetStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TargetStatus::FullSpec => "full_spec",
            TargetStatus::Verified => "verified",
            TargetStatus::Open => "open",
        }
    }

    pub fn badge(&self) -> &'static str {
        match self {
            TargetStatus::FullSpec => "★ FULL_SPEC",
            TargetStatus::Verified => "✔ VERIFIED ",
            TargetStatus::Open => "○ OPEN     ",
        }
    }
}

fn default_tier() -> String {
    "library".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    pub id: String,
    pub name: String,
    pub category: String,
    #[serde(default = "default_tier")]
    pub tier: String,
    pub replaces: String,
    #[serde(default)]
    pub cves: Vec<String>,
    pub why: String,
    #[serde(default)]
    pub maraca_seed: String,
    pub status: TargetStatus,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    #[serde(rename = "target")]
    pub targets: Vec<Target>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryStats {
    pub category: String,
    pub total: usize,
    pub full_spec: usize,
    pub verified: usize,
    pub open: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct CatalogSummary {
    pub total: usize,
    pub full_spec: usize,
    pub verified: usize,
    pub open: usize,
    pub moonshots: usize,
    pub completion_pct: f64,
    pub categories: Vec<CategoryStats>,
}

impl Catalog {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let raw = match path {
            Some(p) => fs::read_to_string(p)
                .with_context(|| format!("failed to read catalog at {}", p.display()))?,
            None => EMBEDDED_CATALOG_TOML.to_string(),
        };
        let cat: Catalog = toml::from_str(&raw).context("failed to parse CATALOG.toml")?;
        Ok(cat)
    }

    pub fn find(&self, id: &str) -> Option<&Target> {
        self.targets
            .iter()
            .find(|t| t.id.eq_ignore_ascii_case(id) || t.maraca_seed.eq_ignore_ascii_case(id))
    }

    pub fn filter(
        &self,
        category: Option<&str>,
        status: Option<&str>,
        tier: Option<&str>,
        query: Option<&str>,
    ) -> Vec<&Target> {
        let q = query.map(|s| s.to_ascii_lowercase());
        self.targets
            .iter()
            .filter(|t| {
                if let Some(cat) = category {
                    if !t.category.eq_ignore_ascii_case(cat) {
                        return false;
                    }
                }
                if let Some(st) = status {
                    if !t.status.as_str().eq_ignore_ascii_case(st) {
                        return false;
                    }
                }
                if let Some(tr) = tier {
                    if !t.tier.eq_ignore_ascii_case(tr) {
                        return false;
                    }
                }
                if let Some(ref needle) = q {
                    let hay = format!(
                        "{} {} {} {} {} {} {}",
                        t.id, t.name, t.category, t.tier, t.replaces, t.maraca_seed, t.why
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(needle) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub fn summary(&self) -> CatalogSummary {
        let mut by_cat: BTreeMap<String, CategoryStats> = BTreeMap::new();
        let mut full_spec = 0usize;
        let mut verified = 0usize;
        let mut open = 0usize;
        let mut moonshots = 0usize;

        for t in &self.targets {
            if t.tier.eq_ignore_ascii_case("moonshot") {
                moonshots += 1;
            }
            let entry = by_cat
                .entry(t.category.clone())
                .or_insert_with(|| CategoryStats {
                    category: t.category.clone(),
                    total: 0,
                    full_spec: 0,
                    verified: 0,
                    open: 0,
                });
            entry.total += 1;
            match t.status {
                TargetStatus::FullSpec => {
                    full_spec += 1;
                    entry.full_spec += 1;
                }
                TargetStatus::Verified => {
                    verified += 1;
                    entry.verified += 1;
                }
                TargetStatus::Open => {
                    open += 1;
                    entry.open += 1;
                }
            }
        }

        let total = self.targets.len();
        let completion_pct = if total == 0 {
            0.0
        } else {
            ((full_spec + verified) as f64) * 100.0 / (total as f64)
        };

        CatalogSummary {
            total,
            full_spec,
            verified,
            open,
            moonshots,
            completion_pct,
            categories: by_cat.into_values().collect(),
        }
    }
}
