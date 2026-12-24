use tri_core::port::{Disk as _, Git as _};
use tri_core::spread::spread;
use tri_infra::git::Cli;

use super::args::List;
use super::{Desk, find, json, print, text};
use crate::words::now;

pub fn run(list: &List, desk: &Desk) -> Result<(), String> {
    let repos = match list.repo.as_deref() {
        Some(wanted) => find::repos(wanted, &desk.home),
        None => desk.home.repos(),
    };
    if let (Some(wanted), true) = (&list.repo, repos.is_empty()) {
        return Err(format!("nenhum repo chamado {wanted} tem worktrees"));
    }
    if list.fetch {
        for (repo, result) in repos.iter().zip(spread(&repos, |repo| Cli.fetch(repo))) {
            if let Err(error) = result {
                eprintln!(
                    "tri: git fetch falhou no repo {}: {error}",
                    find::called(repo)
                );
            }
        }
    }
    let survey = desk.survey();
    let found = survey.spots(&repos);
    find::warn(&found.failed);
    let entries = survey.entries(&found.items);
    print(&if list.json {
        json::list(&entries)
    } else {
        text::list(&entries, desk.paint, now())
    })
}
