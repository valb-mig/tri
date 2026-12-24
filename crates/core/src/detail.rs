use std::path::PathBuf;

use crate::weight::Weight;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    pub changes: Vec<Change>,
    pub commits: Vec<Commit>,
    pub builds: Vec<(PathBuf, Weight)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    New,
    Changed,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    pub kind: Kind,
    pub tracked: bool,
    pub lines: Option<Lines>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub added: usize,
    pub removed: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub subject: String,
    pub alone: bool,
}

impl Detail {
    pub fn lines(&self) -> Lines {
        let lines = self.changes.iter().filter_map(|change| change.lines);
        lines.fold(Lines::default(), |sum, lines| Lines {
            added: sum.added + lines.added,
            removed: sum.removed + lines.removed,
        })
    }
}
