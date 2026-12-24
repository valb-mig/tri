use std::path::PathBuf;

use crate::standing::Standing;
use crate::tree::Tree;
use crate::weight::Weight;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Safe,
    Here,
    Busy,
    Gone,
}

impl Verdict {
    pub const ALL: [Self; 4] = [Self::Safe, Self::Here, Self::Busy, Self::Gone];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub repo: PathBuf,
    pub tree: Tree,
    pub standing: Option<Standing>,
    pub weight: Weight,
    pub users: Vec<String>,
    pub stray: Vec<PathBuf>,
}

impl Entry {
    pub fn verdict(&self) -> Verdict {
        if self.tree.gone {
            return Verdict::Gone;
        }
        if !self.users.is_empty() {
            return Verdict::Busy;
        }
        match &self.standing {
            Some(standing) if standing.loose == 0 && standing.alone == 0 => Verdict::Safe,
            _ => Verdict::Here,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(standing: Option<Standing>) -> Entry {
        Entry {
            repo: "/w/shop".into(),
            tree: Tree {
                path: "/w/shop-fix".into(),
                branch: Some("fix".into()),
                main: false,
                locked: false,
                gone: false,
            },
            standing,
            weight: Weight::default(),
            users: Vec::new(),
            stray: Vec::new(),
        }
    }

    #[test]
    fn everything_uploaded_is_safe() {
        assert_eq!(entry(Some(Standing::default())).verdict(), Verdict::Safe);
    }

    #[test]
    fn a_loose_file_or_a_lonely_commit_is_only_here() {
        let loose = Standing {
            loose: 1,
            ..Standing::default()
        };
        let alone = Standing {
            alone: 1,
            ..Standing::default()
        };
        assert_eq!(entry(Some(loose)).verdict(), Verdict::Here);
        assert_eq!(entry(Some(alone)).verdict(), Verdict::Here);
    }

    #[test]
    fn what_could_not_be_read_is_never_safe() {
        assert_eq!(entry(None).verdict(), Verdict::Here);
    }

    #[test]
    fn a_running_program_wins_over_safe_and_a_missing_folder_over_all() {
        let mut busy = entry(Some(Standing::default()));
        busy.users.push("claude".into());
        assert_eq!(busy.verdict(), Verdict::Busy);
        busy.tree.gone = true;
        assert_eq!(busy.verdict(), Verdict::Gone);
    }
}
