use crate::common::{Loot, Smell};
use regex::RegexSet;
use std::collections::HashSet;
use std::sync::LazyLock;

// === Config files ===
pub fn sniff_configs(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> = HashSet::from([
        "json",
        "yaml",
        "yml",
        "toml",
        "ini",
        "cfg",
        "conf",
        "config",
        "xml",
        "plist",
        "properties",
    ]);
    sniff_by_extension(loot, extensions, "config", 1)
}

// === Data files (exfil gold) ===
pub fn sniff_data_files(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> = HashSet::from([
        "csv", "tsv", "xlsx", "xls", "sql", "sqlite", "db", "mdb", "json", "parquet", "avro",
    ]);
    sniff_by_extension(loot, extensions, "data", 2)
}

// === Key files (high value) ===
pub fn sniff_key_files(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> = HashSet::from([
        "pem", "key", "p12", "pfx", "crt", "cer", "jks", "keystore", "pub", "ppk", "asc",
    ]);
    sniff_by_extension(loot, extensions, "key", 5)
}

// === Password stores ===
pub fn sniff_password_stores(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> =
        HashSet::from(["kdbx", "kdb", "psafe3", "1pif", "agilekeychain"]);
    sniff_by_extension(loot, extensions, "password_store", 5)
}

// === Environment files ===
pub fn sniff_env_files(loot: &Loot) -> Vec<Smell> {
    let filename = loot
        .path_buf
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("");

    let env_files: HashSet<&str> = HashSet::from([
        ".env",
        ".envrc",
        ".env.local",
        ".env.development",
        ".env.production",
        ".bashrc",
        ".zshrc",
        ".profile",
        ".bash_profile",
        ".netrc",
        ".pgpass",
        ".my.cnf",
    ]);

    if env_files.contains(filename) {
        return vec![Smell::new("env_file", 4, filename)];
    }

    vec![]
}

// === SSH files ===
static SSH_PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"\.ssh/",
        r"id_rsa",
        r"id_ecdsa",
        r"id_ed25519",
        r"id_dsa",
        r"authorized_keys",
        r"known_hosts",
    ])
    .unwrap()
});

pub fn sniff_ssh_files(loot: &Loot) -> Vec<Smell> {
    let path_str = loot.path_buf.to_string_lossy();
    if SSH_PATTERNS.is_match(&path_str) {
        return vec![Smell::new("ssh", 8, &loot.file_name)];
    }
    vec![]
}

// === Documents and text files ===
pub fn sniff_documents(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> = HashSet::from(["pdf", "docx", "txt"]);
    sniff_by_extension(loot, extensions, "documents", 5)
}

// === History files ===
static HISTORY_PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"\.zsh_history$",
        r"\.bash_history$",
        r"\.sh_history$",
        r"\.python_history$",
        r"\.mysql_history$",
        r"\.psql_history$",
    ])
    .unwrap()
});

pub fn sniff_history_files(loot: &Loot) -> Vec<Smell> {
    let path_str = loot.path_buf.to_string_lossy();
    if HISTORY_PATTERNS.is_match(&path_str) {
        return vec![Smell::new("history_files", 5, &loot.file_name)];
    }
    vec![]
}

// === Source code files ===
pub fn sniff_source_files(loot: &Loot) -> Vec<Smell> {
    let extensions: HashSet<&str> = HashSet::from([
        "py", "js", "ts", "jsx", "tsx", "rs", "go", "c", "cpp", "h", "java", "kt", "scala", "rb",
        "php", "pl", "sh", "bash", "ps1", "cs", "vb",
    ]);
    sniff_by_extension(loot, extensions, "source", 1)
}

// === Helper ===
pub fn sniff_by_extension(
    loot: &Loot,
    extensions: HashSet<&str>,
    smell_type: &str,
    score: usize,
) -> Vec<Smell> {
    let ext = match loot.path_buf.extension().and_then(|e| e.to_str()) {
        Some(e) => e,
        None => return vec![],
    };

    if extensions.contains(ext) {
        return vec![Smell::new(smell_type, score, ext)];
    }

    vec![]
}

