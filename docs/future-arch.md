# Future Architecture: General Privesc Scanner

## Overview

Evolve loot-roach from file-focused secret scanner to full privesc enumeration tool (linpeas-like but Rust, fast, single binary).

## Pipeline

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│ Data Source │───▶│  Extractors │───▶│   Scoring   │───▶│  Reporters  │
└─────────────┘    └─────────────┘    └─────────────┘    └──────┬──────┘
                                                                │
                                                         ┌──────▼──────┐
                                                         │  LLM Layer  │ (optional)
                                                         └─────────────┘
```

## Data Sources

Trait-based collectors that gather raw data:

```rust
pub enum DataSource {
    File { path: PathBuf, content: Option<String> },
    Process { pid: u32, name: String, cmdline: String },
    Network { proto: String, local: String, remote: String },
    Config { source: String, content: String },
    Command { cmd: String, output: String },
}
```

Sources to implement:
- **FileSystem** - recursive file walking (exists already)
- **ProcFS** - /proc/* for processes, network, mounts
- **CommandRunner** - sudo -l, getcap, etc
- **Environment** - env vars, cgroups, container detection

## Extractors

Analyze data sources, emit findings with scores:

```rust
pub trait Extractor: Sync {
    fn name(&self) -> &str;
    fn accepts(&self, source: &DataSource) -> bool;
    fn extract(&self, source: &DataSource) -> Vec<Smell>;
}
```

### Priority 1 (core privesc)
- SUID/SGID binaries
- Capabilities
- Sudo misconfigs
- Cron/systemd timers with writable scripts
- World-writable paths
- SSH keys and configs

### Priority 2 (enumeration)
- Kernel version + CVE matching
- Process enumeration
- Network listeners
- Container breakout checks
- Interesting groups membership

### Priority 3 (credential stores - long tail)
- Existing: secret patterns, entropy (keep these)
- PuTTY/plink sessions
- Browser credential stores
- Desktop keyrings (gnome-keyring, kwallet)
- App-specific configs (FileZilla, WinSCP, etc)

## Scoring

Keep it simple - each extractor returns Smell with score baked in. Sum per finding. Context modifiers later if needed (e.g., writable + SUID = bonus).

## Reporters

- **JSON** - machine readable, pipe to jq
- **Pretty** - terminal colors, human readable
- **HTML** - for reports (later)

## LLM Layer (optional)

`--explain` flag sends findings to LLM for:
- Plain english exploit paths
- Finding explanations
- Report narrative generation

Local model option for sensitive client data.

## Why Rust

- Single static binary, no deps on target
- Fast parallel scanning (rayon)
- Memory safe
- Embeddable CVE database at compile time

## MVP

1. Refactor data model to support non-file sources
2. Add SUID/capability/cron extractors
3. Ship it, iterate
