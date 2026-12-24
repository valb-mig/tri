use std::cell::OnceCell;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use tri_core::port::{Disk as _, Git as _};
use tri_core::survey::{Found, Spot, Survey};
use tri_core::tree;
use tri_infra::disk::Home;
use tri_infra::git::Cli;
use tri_infra::os;

pub fn repos(wanted: &str, home: &Home) -> Vec<PathBuf> {
    if let Some(repo) = around(Path::new(wanted)) {
        return vec![repo];
    }
    let mut repos = home.repos();
    repos.retain(|repo| called(repo) == wanted);
    repos
}

pub fn trees(wanted: &[String], home: &Home, survey: &Survey) -> Result<Vec<Spot>, String> {
    let known = OnceCell::new();
    let mut found: Vec<Spot> = Vec::new();
    for name in wanted {
        let folder = Path::new(name);
        let spot =
            match around(folder).filter(|_| name == "." || name.contains(['/', MAIN_SEPARATOR])) {
                Some(repo) => standing(folder, spots(survey, &[repo]))?,
                None => named(name, known.get_or_init(|| spots(survey, &home.repos())))?,
            };
        if !found.contains(&spot) {
            found.push(spot);
        }
    }
    Ok(found)
}

fn named(wanted: &str, spots: &[Spot]) -> Result<Spot, String> {
    let same: Vec<&Spot> = spots
        .iter()
        .filter(|spot| tree::name(&spot.tree.path) == wanted || full(spot) == wanted)
        .collect();
    match same.as_slice() {
        [] => Err(format!(
            "nenhuma worktree chamada {wanted}. Veja os nomes com tri ls"
        )),
        [spot] => Ok((*spot).clone()),
        several => {
            let names: Vec<String> = several.iter().map(|spot| full(spot)).collect();
            Err(format!(
                "há mais de uma worktree chamada {wanted}. Use uma destas: {}",
                names.join(", ")
            ))
        }
    }
}

pub fn warn(failed: &[(PathBuf, std::io::Error)]) {
    for (repo, error) in failed {
        eprintln!("tri: não foi possível ler o repo {}: {error}", called(repo));
    }
}

pub fn called(repo: &Path) -> String {
    match repo.parent() {
        Some(root) if repo.ends_with(".git") => tree::name(root),
        _ => tree::name(repo),
    }
}

fn full(spot: &Spot) -> String {
    format!("{}/{}", tree::name(&spot.repo), tree::name(&spot.tree.path))
}

fn around(folder: &Path) -> Option<PathBuf> {
    folder.is_dir().then(|| Cli.repo(folder).ok()).flatten()
}

fn spots(survey: &Survey, repos: &[PathBuf]) -> Vec<Spot> {
    let Found { items, failed } = survey.spots(repos);
    warn(&failed);
    items
}

fn standing(folder: &Path, spots: Vec<Spot>) -> Result<Spot, String> {
    let folder = os::real(folder).map_err(|error| error.to_string())?;
    spots
        .into_iter()
        .filter(|spot| folder.starts_with(&spot.tree.path))
        .max_by_key(|spot| spot.tree.path.as_os_str().len())
        .ok_or_else(|| "esta é a pasta principal do repo, não uma worktree".to_owned())
}
