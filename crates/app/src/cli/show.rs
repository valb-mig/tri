use std::path::{Path, PathBuf};
use std::slice;

use tri_core::detail::{Change, Detail};
use tri_core::entry::Entry;
use tri_core::port::Git as _;
use tri_infra::git::Cli;

use super::args::Show;
use super::paint::Paint;
use super::{Bench, find, json, page, print};
use crate::words::now;

pub fn run(show: &Show, bench: &Bench) -> Result<(), String> {
    print(&read(show, bench)?)
}

fn read(show: &Show, bench: &Bench) -> Result<String, String> {
    let survey = bench.machine.survey();
    let spots = find::trees(slice::from_ref(&show.tree), &bench.machine.home, &survey)?;
    let entry = survey.entries(&spots).remove(0);
    let detail = survey.detail(&entry).map_err(|error| error.to_string())?;
    match &show.diff {
        Some(file) => patches(&entry, &detail, file.as_deref(), bench.paint),
        None if show.json => Ok(json::show(&entry, &detail)),
        None => Ok(page::show(
            &entry,
            &detail,
            &bench.machine.home.root,
            bench.paint,
            now(),
        )),
    }
}

fn patches(
    entry: &Entry,
    detail: &Detail,
    file: Option<&Path>,
    paint: Paint,
) -> Result<String, String> {
    let wanted: Vec<&Change> = detail
        .changes
        .iter()
        .filter(|change| file.is_none_or(|file| change.path == file))
        .collect();
    if let (Some(file), true) = (file, wanted.is_empty()) {
        return Err(format!("{} não mudou nesta worktree", file.display()));
    }
    let Some(standing) = &entry.standing else {
        return Err("não foi possível ler esta worktree".to_owned());
    };
    let tree: &PathBuf = &entry.tree.path;
    wanted
        .into_iter()
        .map(|change| {
            Cli.patch(tree, &standing.root, change)
                .map(|patch| paint.patch(&patch))
                .map_err(|error| error.to_string())
        })
        .collect()
}
