use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Serialize)]
pub struct Smell {
    pub smell_type: String,
    pub score: usize,
    pub msg: String,
}

impl Smell {
    pub fn new(smell_type: &str, score: usize, msg: &str) -> Smell {
        Smell {
            smell_type: smell_type.to_string(),
            score,
            msg: msg.to_string(),
        }
    }
}

pub type Sniffer = fn(&Loot) -> Vec<Smell>;

#[derive(Debug, Serialize)]
pub struct Loot {
    pub file_name: String,
    pub path_buf: PathBuf,
    pub smells: Vec<Smell>,
    pub score: usize,
}

impl Loot {
    pub fn new(path_buf: PathBuf) -> Loot {
        let file_name = path_buf
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();

        Loot {
            file_name,
            path_buf,
            smells: Vec::new(),
            score: 0,
        }
    }
}
