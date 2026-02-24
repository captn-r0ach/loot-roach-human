use crate::common::Smell;
use regex::RegexSet;
use std::sync::LazyLock;

pub fn sniff_secrets_pattern(content: &str) -> Vec<Smell> {
    // TODO: consider returning matching regexes?
    // TODO: consider returning matching line(s)??

    if PATTERNS.is_match(content) {
        return vec![Smell::new("secrets_string", 10, "contains a secret string")];
    }

    vec![]
}

static PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        // AWS
        r"\b((?:A3T[A-Z0-9]|AKIA|ASIA|ABIA|ACCA)[A-Z2-7]{16})\b",
        // GitHub tokens
        r"ghp_[0-9a-zA-Z]{36}",
        r"gho_[0-9a-zA-Z]{36}",
        // Private keys
        r"(?i)-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY",
        // Generic secrets
        r#"(?i)(?:api|key|token|secret|password|passwd|_pass)[\s'"]*[:=][\s'"]*[^\s'"]+"#,
        // JWT
        r"ey[a-zA-Z0-9]{17,}\.ey[a-zA-Z0-9/_-]{17,}\.[a-zA-Z0-9/_-]{10,}",
        // Stripe
        r"\b(?:sk|rk)_(?:test|live|prod)_[a-zA-Z0-9]{10,99}\b",
        // Slack
        r"xoxb-[0-9]{10,13}-[0-9]{10,13}[a-zA-Z0-9-]*",
        // OpenAI
        r"\bsk-[A-Za-z0-9_-]{40,}\b",
        // Connection strings
        r"(?i)(?:mysql|postgres|mongodb)://[^\s]+",
    ])
    .unwrap()
});
