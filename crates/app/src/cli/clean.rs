use std::path::PathBuf;

use tri_core::entry::Entry;
use tri_core::weight::Weight;

use super::args::Clean;
use super::{Bench, ask, find, head, inner};
use crate::words::{shared, size};

struct Job {
    entry: Entry,
    builds: Vec<(PathBuf, Weight)>,
}

pub fn run(clean: &Clean, bench: &Bench) -> Result<(), String> {
    let survey = bench.machine.survey();
    let spots = find::trees(&clean.trees, &bench.machine.home, &survey)?;
    let jobs: Vec<Job> = survey
        .glance(&spots)
        .into_iter()
        .map(|entry| Job {
            builds: survey.heavy(&entry.tree.path),
            entry,
        })
        .filter(|job| !job.builds.is_empty())
        .collect();
    if jobs.is_empty() {
        println!("Não há pastas de build ou dependências para apagar.");
        return Ok(());
    }
    for job in &jobs {
        print!("{}", page(job, bench));
    }
    let busy = jobs.iter().any(|job| !job.entry.users.is_empty());
    if busy && clean.yes {
        return Err(
            "nada foi apagado, porque há worktree em uso. Rode sem --yes para confirmar".to_owned(),
        );
    }
    let freed = jobs
        .iter()
        .flat_map(|job| &job.builds)
        .map(|(_, weight)| weight.freed())
        .sum();
    if !clean.yes && !ask::sure(&format!("Apagar estas pastas e liberar {}?", size(freed)))? {
        return Err("cancelado, nada foi apagado".to_owned());
    }
    let mut failed = Vec::new();
    for job in &jobs {
        let paths: Vec<PathBuf> = job.builds.iter().map(|(path, _)| path.clone()).collect();
        failed.extend(survey.clean(&job.entry, &paths));
    }
    if failed.is_empty() {
        println!("Pastas apagadas. O código não foi alterado.");
        return Ok(());
    }
    let said: Vec<String> = failed
        .iter()
        .map(|(path, error)| format!("{}: {error}", path.display()))
        .collect();
    Err(format!(
        "algumas pastas não foram apagadas. O código não foi alterado.\n{}",
        said.join("\n")
    ))
}

fn page(job: &Job, bench: &Bench) -> String {
    let mut text = head(&job.entry, bench.paint);
    if !job.entry.users.is_empty() {
        text.push_str(&format!(
            "  Atenção: aberta em {}. Apagar agora pode causar erros nesses programas.\n",
            job.entry.users.join(", ")
        ));
    }
    text.push_str("  Pastas que dá para gerar de novo:\n");
    for (path, weight) in &job.builds {
        text.push_str(&format!(
            "    {:>7}  {}\n",
            size(weight.total),
            inner(path, &job.entry)
        ));
    }
    if let Some(shared) = shared(job.builds.iter().map(|(_, weight)| *weight).sum()) {
        text.push_str(&format!("  {shared}\n"));
    }
    text + "\n"
}
