pub mod entropy;
pub mod secrets_pattern;

use crate::common::{Loot, Smell};
use crate::sniffers::content::entropy::*;
use crate::sniffers::content::secrets_pattern::*;
use std::fs;

pub type ContentSniffer = fn(content: &str) -> Vec<Smell>;

pub fn sniff_content(loot: &Loot) -> Vec<Smell> {
    let content_sniffers: Vec<ContentSniffer> = vec![sniff_secrets_pattern, sniff_entropy];

    // Bail before reading monster large files
    let is_too_big = fs::metadata(&loot.path_buf)
        .map(|m| m.len() > 10_000_000) //NOTE: config constant
        .unwrap_or(true);

    if is_too_big {
        return vec![];
    }

    //println!("reading contents of: {}", &loot.file_name);

    let file_contents = fs::read_to_string(&loot.path_buf).unwrap_or_default();

    let content_smells: Vec<Smell> = content_sniffers
        .iter()
        .flat_map(|sniffer| sniffer(&file_contents))
        .collect();

    content_smells
}
