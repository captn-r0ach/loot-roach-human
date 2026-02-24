pub mod content;
pub mod paths;

use crate::sniffers::paths::*;

use crate::sniffers::content::*;

use crate::common::{Loot, Sniffer};

pub fn sniff_loot(mut loot: Loot) -> Option<Loot> {
    // === Path sniffers
    let path_sniffers: Vec<Sniffer> = vec![
        sniff_configs,
        sniff_data_files,
        sniff_documents,
        sniff_env_files,
        sniff_key_files,
        sniff_password_stores,
        sniff_ssh_files,
        sniff_history_files,
        sniff_source_files,
    ];

    loot.smells = path_sniffers
        .iter()
        .flat_map(|sniffer| sniffer(&loot))
        .collect();

    // ==== filter out low signal paths to avoid further processing
    loot.score = loot.smells.iter().map(|smell| smell.score).sum();
    if loot.score < 1 {
        return None;
    }

    // === Content sniffers
    let content_smells = sniff_content(&loot);

    loot.smells.extend(content_smells);

    // Finalize loot score
    loot.score = loot.smells.iter().map(|smell| smell.score).sum();
    Some(loot)
}
