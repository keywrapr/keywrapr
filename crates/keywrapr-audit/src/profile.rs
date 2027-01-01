#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditProfile {
    Default,
    Nist2027,
    Cnsa2,
}

impl AuditProfile {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "default" => Ok(Self::Default),
            "nist-2027" | "nist2027" => Ok(Self::Nist2027),
            "cnsa2" => Ok(Self::Cnsa2),
            other => Err(format!(
                "Unknown audit profile '{other}'. Use default, nist-2027, or cnsa2."
            )),
        }
    }

    pub fn as_report_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Nist2027 => "nist-2027",
            Self::Cnsa2 => "cnsa2",
        }
    }

    pub fn runs_nist2027_rules(self) -> bool {
        matches!(self, Self::Nist2027 | Self::Cnsa2)
    }
}

pub fn hygiene_rule_ids() -> &'static [&'static str] {
    &[
        "CRYPTO-001",
        "CRYPTO-002",
        "CRYPTO-003",
        "CRYPTO-010",
        "RAND-001",
        "TIMING-001",
        "SECRET-001",
        "ENV-001",
        "SCAN-001",
    ]
}

pub fn nist2027_rule_ids() -> &'static [&'static str] {
    &[
        "KW-2027-001",
        "KW-2027-002",
        "KW-2027-003",
        "KW-2027-004",
        "KW-2027-005",
        "KW-2027-006",
        "KW-2027-007",
    ]
}

pub fn rules_evaluated_for(profile: AuditProfile) -> Vec<String> {
    let mut ids: Vec<String> = hygiene_rule_ids()
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    if profile.runs_nist2027_rules() {
        ids.extend(nist2027_rule_ids().iter().map(|s| (*s).to_string()));
    }
    ids
}