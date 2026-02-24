mod common;
mod crawler;
mod path_filters;
mod sniffers;

use rayon::prelude::*;
use serde_json;

use common::Loot;
use crawler::Crawler;
use path_filters::path_extension_blacklist;
use sniffers::sniff_loot;

fn main() {
    // get first arg as search root
    let search_root = std::env::args().nth(1).unwrap_or("".to_string());

    let crawler = Crawler::new(search_root.into());

    // sniff: filter, smell, score
    let mut loot: Vec<Loot> = crawler
        .par_bridge()
        .map(Loot::new)
        .filter(|l| path_extension_blacklist(&l.path_buf))
        .filter_map(sniff_loot)
        .filter(|l| l.score > 0)
        .collect();

    // sort findings by score
    loot.sort_by(|a, b| b.score.cmp(&a.score));

    println!("{}", serde_json::to_string_pretty(&loot).unwrap());
}

const BANNER: &str = r#"
       .--.       .--.
    _  `    \     /    `  _
     `\.===. \.^./ .===./`    LOOT-ROACH
            \/`"`\/           cockroach.systems
         ,  |     |  ,
        / `\|`-.-'|/` \       sniffing...
       /    |  \  |    \
    .-' ,-'`|   ; |`'-, '-.
        |   |    \|   |
        |   |    ;|   |
        |   \    //   |
        |    `._//'   |
       .'             `.
    _,'                 `,_
"#;
