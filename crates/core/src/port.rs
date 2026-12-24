use std::io;
use std::path::{Path, PathBuf};

use crate::detail::{Change, Commit};
use crate::standing::Standing;
use crate::tree::Tree;
use crate::weight::Weight;

pub trait Git: Sync {
    fn repo(&self, folder: &Path) -> io::Result<PathBuf>;
    fn trees(&self, repo: &Path) -> io::Result<Vec<Tree>>;
    fn standing(&self, tree: &Path) -> io::Result<Standing>;
    fn ignored(&self, tree: &Path) -> io::Result<Vec<PathBuf>>;
    fn changes(&self, tree: &Path, root: &str) -> io::Result<Vec<Change>>;
    fn commits(&self, tree: &Path) -> io::Result<Vec<Commit>>;
    fn patch(&self, tree: &Path, root: &str, change: &Change) -> io::Result<String>;
    fn fetch(&self, repo: &Path) -> io::Result<()>;
    fn remove(&self, repo: &Path, tree: &Path, force: bool) -> io::Result<()>;
    fn forget(&self, repo: &Path, branch: &str) -> io::Result<()>;
}

pub trait Disk: Sync {
    fn repos(&self) -> Vec<PathBuf>;
    fn weigh(&self, tree: &Path, builds: &[PathBuf]) -> Weight;
    fn erase(&self, folder: &Path) -> io::Result<()>;
}

pub trait Programs: Sync {
    fn running(&self) -> Vec<Program>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub folder: PathBuf,
}
