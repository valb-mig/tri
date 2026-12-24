use std::collections::HashMap;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

use tri_core::port::Disk;
use tri_core::spread::spread;
use tri_core::weight::Weight;

use crate::os::{self, Facts, Link};

const CLOSED: [&str; 5] = [".git", "node_modules", "target", ".cache", "AppData"];
const OPEN: usize = usize::MAX;
const HIDDEN: usize = 4;
const INSIDE: usize = 2;
const BEYOND: usize = 4;

#[derive(Clone)]
pub struct Home {
    pub root: PathBuf,
    beyond: Vec<PathBuf>,
}

impl Home {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            beyond: Vec::new(),
        }
    }

    pub fn with(self, beyond: Vec<PathBuf>) -> Self {
        Self { beyond, ..self }
    }
}

impl Disk for Home {
    fn repos(&self) -> Vec<PathBuf> {
        let near = [(&self.root, OPEN)];
        let far = self.beyond.iter().map(|folder| (folder, BEYOND));
        let start = near.into_iter().chain(far).filter_map(|(folder, reach)| {
            Some(Spot {
                folder: folder.clone(),
                reach,
                device: os::device(&fs::metadata(folder).ok()?),
            })
        });
        let mut repos = descend(start.collect(), look);
        repos.sort_unstable();
        repos.dedup();
        repos
    }

    fn weigh(&self, tree: &Path, builds: &[PathBuf]) -> Weight {
        if !fs::symlink_metadata(tree).is_ok_and(|data| data.is_dir()) {
            return Weight::default();
        }
        let start = vec![(tree.to_owned(), false)];
        let parts = descend(start, |(folder, build)| measure(folder, *build, builds));
        let mut weight = Weight::default();
        let mut shared: HashMap<(u64, u64), (Link, Weight, u64)> = HashMap::new();
        for part in parts {
            weight = weight + part.own;
            for (link, weight) in part.shared {
                shared.entry(link.id).or_insert((link, weight, 0)).2 += 1;
            }
        }
        weight
            + shared
                .into_values()
                .map(|(link, weight, seen)| Weight {
                    held: if seen < link.count { weight.total } else { 0 },
                    ..weight
                })
                .sum()
    }

    fn erase(&self, folder: &Path) -> io::Result<()> {
        os::erase(folder)
    }
}

struct Spot {
    folder: PathBuf,
    reach: usize,
    device: u64,
}

struct Part {
    own: Weight,
    shared: Vec<(Link, Weight)>,
}

fn descend<T: Sync + Send, R: Send>(
    mut level: Vec<T>,
    visit: impl Fn(&T) -> (Vec<T>, Option<R>) + Sync,
) -> Vec<R> {
    let mut found = Vec::new();
    while !level.is_empty() {
        let mut below = Vec::new();
        for (inner, result) in spread(&level, &visit) {
            below.extend(inner);
            found.extend(result);
        }
        level = below;
    }
    found
}

fn entries(folder: &Path) -> Vec<DirEntry> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .collect()
}

fn look(spot: &Spot) -> (Vec<Spot>, Option<PathBuf>) {
    let entries = entries(&spot.folder);
    let has = |name: &str| entries.iter().any(|entry| entry.file_name() == name);
    if has("HEAD") && has("objects") && has("refs") {
        return (Vec::new(), has("worktrees").then(|| spot.folder.clone()));
    }
    let store = spot.folder.join(".git");
    let repo = has(".git");
    let found = (repo && store.join("worktrees").is_dir()).then_some(store);
    let reach = if repo { INSIDE } else { spot.reach };
    if reach == 0 {
        return (Vec::new(), found);
    }
    let inner = entries.iter().filter(|entry| {
        entry.file_type().is_ok_and(|kind| kind.is_dir())
            && !CLOSED.iter().any(|closed| entry.file_name() == *closed)
            && entry
                .metadata()
                .is_ok_and(|data| os::device(&data) == spot.device)
    });
    let inner = inner.map(|entry| {
        let hidden = entry.file_name().as_encoded_bytes().starts_with(b".");
        Spot {
            folder: entry.path(),
            device: spot.device,
            reach: (reach - 1).min(if hidden { HIDDEN } else { OPEN }),
        }
    });
    (inner.collect(), found)
}

fn measure(folder: &Path, build: bool, builds: &[PathBuf]) -> (Vec<(PathBuf, bool)>, Option<Part>) {
    let mut inner = Vec::new();
    let mut part = Part {
        own: Weight::default(),
        shared: Vec::new(),
    };
    for entry in entries(folder) {
        let Ok(data) = entry.metadata() else {
            continue;
        };
        let Facts { bytes, link } = os::facts(&entry, &data);
        let path = data.is_dir().then(|| entry.path());
        let build = build || path.as_ref().is_some_and(|path| builds.contains(path));
        let weight = Weight {
            total: bytes,
            build: if build { bytes } else { 0 },
            held: 0,
        };
        match link {
            Some(link) => part.shared.push((link, weight)),
            None => part.own = part.own + weight,
        }
        inner.extend(path.map(|path| (path, build)));
    }
    (inner, Some(part))
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process;

    use super::*;

    #[test]
    fn finds_repos_inside_repos_without_reading_everything() {
        let root = env::temp_dir().join(format!("tri-repos-{}", process::id()));
        let found = [
            "a/.git",
            "a/nested/.git",
            "a/nested/deep/er/.git",
            "x/y/z/w/v/plain/.git",
            ".config/nvim/.git",
        ];
        let skipped = [
            "a/one/two/three/.git",
            "b/node_modules/c/.git",
            ".tool/1/2/3/4/5/.git",
        ];
        for store in found.iter().chain(&skipped) {
            fs::create_dir_all(root.join(store).join("worktrees")).unwrap();
        }
        fs::create_dir_all(root.join("no-worktrees/.git")).unwrap();
        for part in ["objects", "refs", "worktrees"] {
            fs::create_dir_all(root.join("bare.git").join(part)).unwrap();
        }
        fs::write(root.join("bare.git/HEAD"), "").unwrap();

        let mut wanted: Vec<PathBuf> = found.iter().map(|store| root.join(store)).collect();
        wanted.push(root.join("bare.git"));
        wanted.sort_unstable();
        assert_eq!(Home::new(root.clone()).repos(), wanted);
        fs::remove_dir_all(root).unwrap();
    }
}
