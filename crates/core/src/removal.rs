use std::io;
use std::path::PathBuf;

use crate::entry::Entry;
use crate::survey::Survey;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Order {
    pub lose: bool,
    pub branch: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Locked,
    Busy(Vec<String>),
    Base(String),
    Unread,
    Loose(usize),
    Adrift(usize),
    Branch(usize),
}

#[derive(Debug)]
pub enum Trouble {
    Changed,
    Blocked(Block),
    Tree(io::Error),
    Branch(io::Error),
}

impl Order {
    pub fn block(self, entry: &Entry) -> Option<Block> {
        if entry.tree.locked {
            return Some(Block::Locked);
        }
        if !entry.users.is_empty() {
            return Some(Block::Busy(entry.users.clone()));
        }
        let branch = entry.tree.branch.as_ref().filter(|_| self.branch);
        let Some(standing) = &entry.standing else {
            let known = entry.tree.gone && branch.is_none();
            return (!known && !self.lose).then_some(Block::Unread);
        };
        if let Some(base) = branch.filter(|branch| Some(*branch) == standing.base.as_ref()) {
            return Some(Block::Base(base.clone()));
        }
        if self.lose {
            return None;
        }
        match (standing.loose, standing.alone) {
            (0, 0) => None,
            (0, commits) if entry.tree.branch.is_none() => Some(Block::Adrift(commits)),
            (0, commits) => branch.map(|_| Block::Branch(commits)),
            (files, _) => Some(Block::Loose(files)),
        }
    }
}

impl Survey<'_> {
    pub fn remove(&self, seen: &Entry, order: Order) -> Result<(), Trouble> {
        let now = self.again(seen).ok_or(Trouble::Changed)?;
        if let Some(block) = order.block(&now) {
            return Err(Trouble::Blocked(block));
        }
        if now.standing != seen.standing || now.stray != seen.stray || now.tree != seen.tree {
            return Err(Trouble::Changed);
        }
        let dirty = now
            .standing
            .as_ref()
            .is_none_or(|standing| standing.loose > 0);
        self.git
            .remove(&now.repo, &now.tree.path, dirty && order.lose)
            .map_err(Trouble::Tree)?;
        match &now.tree.branch {
            Some(branch) if order.branch => {
                self.git.forget(&now.repo, branch).map_err(Trouble::Branch)
            }
            _ => Ok(()),
        }
    }

    pub fn clean(&self, entry: &Entry, builds: &[PathBuf]) -> Vec<(PathBuf, io::Error)> {
        let now = self.builds(&entry.tree.path).0;
        builds
            .iter()
            .filter(|build| now.contains(build))
            .filter_map(|build| Some((build.clone(), self.disk.erase(build).err()?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standing::Standing;
    use crate::tree::Tree;
    use crate::weight::Weight;

    const PLAIN: Order = Order {
        lose: false,
        branch: false,
    };
    const BRANCH: Order = Order {
        lose: false,
        branch: true,
    };
    const LOSE: Order = Order {
        lose: true,
        branch: false,
    };

    fn entry(loose: usize, alone: usize) -> Entry {
        Entry {
            repo: "/w/shop".into(),
            tree: Tree {
                path: "/w/fix".into(),
                branch: Some("fix".into()),
                main: false,
                locked: false,
                gone: false,
            },
            standing: Some(Standing {
                base: Some("main".into()),
                loose,
                alone,
                ..Standing::default()
            }),
            weight: Weight::default(),
            users: Vec::new(),
            stray: Vec::new(),
        }
    }

    #[test]
    fn commits_survive_in_the_branch_and_loose_files_do_not() {
        assert_eq!(PLAIN.block(&entry(0, 0)), None);
        assert_eq!(PLAIN.block(&entry(0, 5)), None);
        assert_eq!(BRANCH.block(&entry(0, 5)), Some(Block::Branch(5)));
        assert_eq!(PLAIN.block(&entry(2, 0)), Some(Block::Loose(2)));
        assert_eq!(LOSE.block(&entry(2, 5)), None);
    }

    #[test]
    fn commits_without_a_branch_would_be_lost() {
        let mut adrift = entry(0, 3);
        adrift.tree.branch = None;
        assert_eq!(PLAIN.block(&adrift), Some(Block::Adrift(3)));
    }

    #[test]
    fn losing_on_purpose_never_unlocks_what_is_in_use_or_locked() {
        let mut busy = entry(0, 0);
        busy.users.push("claude".into());
        assert_eq!(LOSE.block(&busy), Some(Block::Busy(vec!["claude".into()])));
        busy.tree.locked = true;
        assert_eq!(LOSE.block(&busy), Some(Block::Locked));
    }

    #[test]
    fn the_main_branch_is_never_dropped() {
        let mut main = entry(0, 0);
        main.tree.branch = Some("main".into());
        let all = Order {
            lose: true,
            branch: true,
        };
        assert_eq!(all.block(&main), Some(Block::Base("main".into())));
        assert_eq!(PLAIN.block(&main), None);
    }

    #[test]
    fn a_tree_that_cannot_be_read_is_only_dropped_on_purpose() {
        let mut unread = entry(0, 0);
        unread.standing = None;
        assert_eq!(PLAIN.block(&unread), Some(Block::Unread));
        assert_eq!(LOSE.block(&unread), None);
        unread.tree.gone = true;
        assert_eq!(PLAIN.block(&unread), None);
        assert_eq!(BRANCH.block(&unread), Some(Block::Unread));
    }
}
