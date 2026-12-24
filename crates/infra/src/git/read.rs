use std::collections::HashSet;
use std::io;
use std::path::PathBuf;

use tri_core::detail::{Change, Commit, Kind, Lines};
use tri_core::tree::Tree;

use crate::os;

const MAINS: [&str; 2] = ["main", "master"];

pub fn fields(out: &str) -> impl Iterator<Item = &str> {
    out.split('\0').filter(|field| !field.is_empty())
}

pub fn count(out: &str) -> io::Result<usize> {
    out.trim().parse().map_err(io::Error::other)
}

pub fn pair(out: &str) -> io::Result<(usize, usize)> {
    let (left, right) = out
        .split_once('\t')
        .ok_or_else(|| io::Error::other(out.to_owned()))?;
    Ok((count(left)?, count(right)?))
}

pub fn moment(out: &str) -> Option<u64> {
    let (_, rest) = out.split_once("@{")?;
    rest.split_once('}')?.0.parse().ok()
}

pub fn short(reference: &str) -> String {
    match reference.strip_prefix("refs/remotes/") {
        Some(rest) => rest.split_once('/').map_or(rest, |(_, name)| name),
        None => reference.trim_start_matches("refs/heads/"),
    }
    .to_owned()
}

pub fn base(out: &str) -> Option<String> {
    let refs: Vec<(&str, &str)> = out
        .lines()
        .filter_map(|line| line.split_once('\0'))
        .collect();
    let exists = |wanted: &str| refs.iter().any(|(name, _)| *name == wanted);
    let pointed = |head: &str| {
        refs.iter()
            .find(|(name, target)| name.ends_with(head) && exists(target))
            .map(|(_, target)| (*target).to_owned())
    };
    let named = |place: &str| {
        MAINS
            .iter()
            .map(|main| format!("{place}{main}"))
            .find(|name| exists(name))
    };
    pointed("refs/remotes/origin/HEAD")
        .or_else(|| named("refs/remotes/origin/"))
        .or_else(|| pointed("/HEAD"))
        .or_else(|| named("refs/heads/"))
}

pub fn trees(out: &str) -> Vec<Tree> {
    let mut list: Vec<Tree> = Vec::new();
    for field in fields(out) {
        if let Some(path) = field.strip_prefix("worktree ") {
            list.push(Tree {
                path: os::native(path),
                branch: None,
                main: list.is_empty(),
                locked: false,
                gone: false,
            });
            continue;
        }
        let Some(tree) = list.last_mut() else {
            continue;
        };
        match field.split_once(' ').unwrap_or((field, "")) {
            ("branch", name) => tree.branch = Some(short(name)),
            ("locked", _) => tree.locked = true,
            ("prunable", _) => tree.gone = true,
            _ => {}
        }
    }
    list
}

pub fn changes(out: &str) -> Vec<Change> {
    let mut list: Vec<Change> = Vec::new();
    let mut fields = fields(out);
    while let Some(field) = fields.next() {
        if let Some(raw) = field.strip_prefix(':') {
            let Some(path) = fields.next() else {
                break;
            };
            list.push(Change {
                path: path.into(),
                kind: match raw.as_bytes().last() {
                    Some(b'A') => Kind::New,
                    Some(b'D') => Kind::Removed,
                    _ => Kind::Changed,
                },
                tracked: true,
                lines: None,
            });
            continue;
        }
        let mut cells = field.splitn(3, '\t');
        let mut number = || cells.next()?.parse().ok();
        let (added, removed) = (number(), number());
        let path = cells.next().map(PathBuf::from);
        let change = list
            .iter_mut()
            .find(|change| Some(&change.path) == path.as_ref());
        if let (Some(change), Some(added), Some(removed)) = (change, added, removed) {
            change.lines = Some(Lines { added, removed });
        }
    }
    list
}

pub fn commits(out: &str, alone: &str) -> Vec<Commit> {
    let alone: HashSet<&str> = alone.lines().collect();
    fields(out)
        .filter_map(|field| {
            let mut cells = field.splitn(3, '\t');
            let full = cells.next()?;
            Some(Commit {
                hash: cells.next()?.to_owned(),
                subject: cells.next()?.to_owned(),
                alone: alone.contains(full),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_trees_of_a_repo() {
        let out = "worktree /w/shop\0HEAD aaa\0branch refs/heads/main\0\0\
                   worktree /w/shop/.claude/worktrees/x\0HEAD bbb\0detached\0locked\0\0\
                   worktree /gone\0HEAD ccc\0branch refs/heads/ana/old\0prunable gitdir file points to non-existent location\0\0";
        let trees = trees(out);
        assert_eq!(trees.len(), 3);
        assert!(trees[0].main && !trees[1].main);
        assert_eq!(trees[1].branch, None);
        assert!(trees[1].locked && !trees[1].gone);
        assert_eq!(trees[2].branch.as_deref(), Some("ana/old"));
        assert!(trees[2].gone);
    }

    #[test]
    fn the_base_is_what_origin_points_to() {
        let refs = "refs/heads/main\0\n\
                    refs/remotes/origin/HEAD\0refs/remotes/origin/trunk\n\
                    refs/remotes/origin/main\0\n\
                    refs/remotes/origin/trunk\0\n";
        assert_eq!(base(refs).as_deref(), Some("refs/remotes/origin/trunk"));
        let refs = "refs/heads/main\0\nrefs/remotes/origin/master\0\n";
        assert_eq!(base(refs).as_deref(), Some("refs/remotes/origin/master"));
        assert_eq!(
            base("refs/heads/main\0\n").as_deref(),
            Some("refs/heads/main")
        );
        assert_eq!(base(""), None);
    }

    #[test]
    fn reads_when_the_head_last_moved() {
        assert_eq!(moment("HEAD@{1798000000}\n"), Some(1_798_000_000));
        assert_eq!(moment(""), None);
    }
}
