use std::fs;
use std::path::PathBuf;

pub struct Crawler {
    stack: Vec<PathBuf>,
}

impl Crawler {
    pub fn new(search_root: PathBuf) -> Self {
        Crawler {
            stack: vec![search_root],
        }
    }
}

impl Iterator for Crawler {
    type Item = PathBuf;

    fn next(&mut self) -> Option<Self::Item> {
        //println!("next");
        while !self.stack.is_empty() {
            let path = self.stack.pop()?;

            // println!("popped {:?} from stack", path);

            // Skip symlinks
            if path.is_symlink() {
                continue;
            }

            if path.is_file() {
                return Some(path);
            }

            // Open dir and push contents
            if path.is_dir() {
                let entries = fs::read_dir(&path).ok()?.flatten();
                for entry in entries {
                    // println!("pushing {:?}", entry.path());
                    self.stack.push(entry.path());
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod test {
    use super::Crawler;

    #[test]
    fn test_crawler_basic() {
        let crawler = Crawler::new("./test/test-fs".into());
        let files: Vec<_> = crawler.collect();

        println!("{:?}", files);

        assert!(!files.is_empty())
    }
}
