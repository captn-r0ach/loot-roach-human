// TODO:
// - dynamically set filters as command line args

mod content_filters;
mod path_filters;

use std::fs;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use content_filters::{contains_secrets, ContentFilter};
use path_filters::{extension_blacklist, PathFilter};

struct Config {
    search_root: String,
    path_filters: Option<Vec<PathFilter>>,
    content_filters: Option<Vec<ContentFilter>>,
}

fn main() {
    let config = Config {
        search_root: String::from("./test/test-fs/lin"),
        path_filters: Some(vec![extension_blacklist]),
        content_filters: Some(vec![contains_secrets]),
    };

    goblin_run(&config);
}

fn goblin_run(config: &Config) {
    // TODO: collections/iter is materialized too many times, keep lazy to avoid repeat looping..
    // crawl all the paths
    let crawled_paths = crawl_paths(Path::new(&config.search_root));

    // Path Filtering
    let paths = match &config.path_filters {
        Some(filters) => crawled_paths
            .into_iter()
            .filter(|path| filters.iter().all(|filter| filter(path)))
            .collect(),
        None => crawled_paths,
    };

    // content filtering
    let paths = match &config.content_filters {
        Some(filters) => paths
            .into_iter()
            .map(|path| {
                let file_content = read_file_to_string(&path).unwrap_or_default();
                (path, file_content)
            })
            .filter(|(_, contents)| {
                filters
                    .iter()
                    .all(|content_filter| content_filter(contents))
            })
            .map(|(path, _)| path)
            .collect(),

        None => paths,
    };

    // print final result?
    for path in paths {
        println!("{:?}", path);
    }
}

// === file crawling routine
fn crawl_paths(path: &Path) -> Vec<PathBuf> {
    // file leaf -> base case
    if path.is_file() {
        return vec![path.to_path_buf()];
    }

    // directory -> recursive step
    fs::read_dir(path)
        .ok() // we dont care about error cases
        .into_iter() // turn into iterable of
        .flatten() // unwraps the Option type
        // filter and unwrap readable entries
        .filter_map(|entry| entry.ok()) // filter
        .flat_map(|entry| crawl_paths(&entry.path()))
        .collect()
}

fn read_file_to_string(file_path: &Path) -> Result<String, io::Error> {
    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
