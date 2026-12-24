use std::cmp::Reverse;
use std::io;
use std::path::{Path, PathBuf};

use crate::build::redone;
use crate::detail::Detail;
use crate::entry::Entry;
use crate::port::{Disk, Git, Program, Programs};
use crate::spread::spread;
use crate::tree::Tree;
use crate::weight::Weight;

pub struct Survey<'a> {
    pub git: &'a dyn Git,
    pub disk: &'a dyn Disk,
    pub programs: &'a dyn Programs,
}

#[derive(Debug, Default)]
pub struct Found<T> {
    pub items: Vec<T>,
    pub failed: Vec<(PathBuf, io::Error)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub repo: PathBuf,
    pub tree: Tree,
}

impl Survey<'_> {
    pub fn spots(&self, repos: &[PathBuf]) -> Found<Spot> {
        let mut items = Vec::new();
        let mut failed = Vec::new();
        let listed = spread(repos, |repo| self.git.trees(repo));
        for (repo, list) in repos.iter().zip(listed) {
            match list {
                Ok(list) => items.extend(linked(repo, list)),
                Err(error) => failed.push((repo.clone(), error)),
            }
        }
        Found { items, failed }
    }

    pub fn entries(&self, spots: &[Spot]) -> Vec<Entry> {
        let mut entries = self.glance(spots);
        self.weigh(&mut entries);
        entries
    }

    pub fn weigh(&self, entries: &mut [Entry]) {
        for entry in entries.iter_mut().filter(|entry| !entry.tree.gone) {
            let (builds, stray) = self.builds(&entry.tree.path);
            entry.weight = self.disk.weigh(&entry.tree.path, &builds);
            entry.stray = stray;
        }
    }

    pub fn glance(&self, spots: &[Spot]) -> Vec<Entry> {
        let programs = self.programs.running();
        spread(spots, |spot| self.read(spot, &programs))
    }

    pub fn detail(&self, entry: &Entry) -> io::Result<Detail> {
        let Some(standing) = &entry.standing else {
            return Ok(Detail::default());
        };
        let tree = &entry.tree.path;
        Ok(Detail {
            changes: self.git.changes(tree, &standing.root)?,
            commits: self.git.commits(tree)?,
            builds: self.heavy(tree),
        })
    }

    pub fn heavy(&self, tree: &Path) -> Vec<(PathBuf, Weight)> {
        let mut builds: Vec<(PathBuf, Weight)> = self
            .builds(tree)
            .0
            .into_iter()
            .map(|build| {
                let weight = self.disk.weigh(&build, &[]);
                (build, weight)
            })
            .filter(|(_, weight)| weight.total > 0)
            .collect();
        builds.sort_by_key(|(_, weight)| Reverse(weight.total));
        builds
    }

    pub fn again(&self, seen: &Entry) -> Option<Entry> {
        let trees = self.git.trees(&seen.repo).ok()?;
        let tree = trees.into_iter().find(|tree| tree.path == seen.tree.path)?;
        let spot = Spot {
            repo: seen.repo.clone(),
            tree,
        };
        let mut entry = self.read(&spot, &self.programs.running());
        if !entry.tree.gone {
            entry.stray = self.builds(&entry.tree.path).1;
        }
        Some(entry)
    }

    fn read(&self, spot: &Spot, programs: &[Program]) -> Entry {
        let tree = &spot.tree;
        Entry {
            repo: spot.repo.clone(),
            tree: tree.clone(),
            standing: (!tree.gone)
                .then(|| self.git.standing(&tree.path).ok())
                .flatten(),
            weight: Weight::default(),
            users: users(&tree.path, programs),
            stray: Vec::new(),
        }
    }

    pub(crate) fn builds(&self, tree: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let ignored = self.git.ignored(tree).unwrap_or_default();
        ignored.into_iter().partition(|path| redone(path))
    }
}

fn linked(repo: &Path, list: Vec<Tree>) -> impl Iterator<Item = Spot> {
    let root = list
        .iter()
        .find(|tree| tree.main)
        .map_or_else(|| repo.to_owned(), |tree| tree.path.clone());
    list.into_iter()
        .filter(|tree| !tree.main)
        .map(move |tree| Spot {
            repo: root.clone(),
            tree,
        })
}

fn users(tree: &Path, programs: &[Program]) -> Vec<String> {
    let mut names: Vec<String> = programs
        .iter()
        .filter(|program| program.folder.starts_with(tree))
        .map(|program| program.name.clone())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_uses_the_tree_it_stands_in_and_not_its_neighbour() {
        let program = |name: &str, folder: &str| Program {
            name: name.into(),
            folder: folder.into(),
        };
        let programs = [
            program("zsh", "/w/shop-fix"),
            program("claude", "/w/shop-fix/src"),
            program("claude", "/w/shop-fix"),
            program("nvim", "/w/shop-fix-2"),
        ];
        assert_eq!(
            users(Path::new("/w/shop-fix"), &programs),
            ["claude", "zsh"]
        );
    }
}
