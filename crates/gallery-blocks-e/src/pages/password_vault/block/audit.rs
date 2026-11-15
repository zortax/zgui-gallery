//! Watchtower's findings: passwords that are weak, used more than once, or old.

use super::data::OLD_AFTER;
use super::item::Item;
use super::strength::{Strength, estimate};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Risk {
    Weak,
    Reused,
    Old,
}

impl Risk {
    pub const ALL: [Self; 3] = [Self::Weak, Self::Reused, Self::Old];

    pub fn name(self) -> &'static str {
        match self {
            Self::Weak => "Weak",
            Self::Reused => "Reused",
            Self::Old => "Old",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Weak => "weak",
            Self::Reused => "reused",
            Self::Old => "old",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

/// One finding about one risk of one item.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub risk: Risk,
    pub severity: Severity,
    /// "Used by 3 items", "30 bits", "5 years".
    pub detail: String,
}

/// Everything Watchtower found about one item, worst first.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub index: usize,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn severity(&self) -> Severity {
        self.findings
            .iter()
            .map(|f| f.severity)
            .min()
            .unwrap_or(Severity::Low)
    }

    pub fn has(&self, risk: Risk) -> bool {
        self.findings.iter().any(|f| f.risk == risk)
    }
}

/// Checks every item with a password. Reports come worst first, then by title.
pub fn audit(items: &[Item]) -> Vec<Report> {
    let mut reports: Vec<Report> = items
        .iter()
        .filter_map(|item| {
            let password = item.password()?;
            let mut findings = Vec::new();
            let uses = items
                .iter()
                .filter(|other| other.password() == Some(password))
                .count();
            if uses > 1 {
                findings.push(Finding {
                    risk: Risk::Reused,
                    severity: Severity::High,
                    detail: format!("Used by {uses} items"),
                });
            }
            let bits = estimate(password);
            let strength = Strength::of(bits);
            if strength <= Strength::Fair {
                findings.push(Finding {
                    risk: Risk::Weak,
                    severity: if strength == Strength::Weak {
                        Severity::High
                    } else {
                        Severity::Medium
                    },
                    detail: format!("{bits:.0} bits"),
                });
            }
            if item.age > OLD_AFTER {
                let years = item.age / 365;
                findings.push(Finding {
                    risk: Risk::Old,
                    severity: if years >= 5 {
                        Severity::Medium
                    } else {
                        Severity::Low
                    },
                    detail: format!("{years} years"),
                });
            }
            findings.sort_by_key(|f| f.severity);
            (!findings.is_empty()).then_some(Report {
                index: item.index,
                findings,
            })
        })
        .collect();
    reports.sort_by(|a, b| {
        a.severity()
            .cmp(&b.severity())
            .then(b.findings.len().cmp(&a.findings.len()))
            .then_with(|| items[a.index].title.cmp(&items[b.index].title))
    });
    reports
}

/// A score out of 100: every flagged item costs points by how serious its worst finding is.
pub fn score(reports: &[Report]) -> u32 {
    let cost: u32 = reports
        .iter()
        .map(|r| match r.severity() {
            Severity::High => 5,
            Severity::Medium => 3,
            Severity::Low => 2,
        })
        .sum();
    100u32.saturating_sub(cost)
}
