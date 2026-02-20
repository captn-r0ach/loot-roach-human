use std::collections::HashSet;
use std::path::PathBuf;

pub type PathFilter = fn(&PathBuf) -> bool;

pub fn extension_blacklist(path: &PathBuf) -> bool {
    let blacklist: HashSet<&str> = HashSet::from([
        "exe", "zip", "dll", "so", "bin", "o",
        "jpg", "jpeg", "png", "gif", "bmp", "ico",
        "pdf", "doc", "docx", "xls", "xlsx",
        "tar", "gz", "rar", "7z",
        "mp3", "mp4", "avi", "mov",
    ]);

    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| !blacklist.contains(ext))
        .unwrap_or(true)
}
