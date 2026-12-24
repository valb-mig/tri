mod args;
mod ask;
mod clean;
mod find;
mod json;
mod list;
mod page;
mod paint;
mod remove;
mod show;
mod text;

use std::env;
use std::io::{self, IsTerminal as _, Write as _};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser as _;
use tri_core::entry::Entry;
use tri_core::survey::Survey;
use tri_core::tree;
use tri_infra::disk::Home;
use tri_infra::git::Cli;
use tri_infra::process::Proc;

use args::{Line, Task};
use paint::Paint;

struct Desk {
    home: Home,
    paint: Paint,
}

impl Desk {
    fn survey(&self) -> Survey<'_> {
        Survey {
            git: &Cli,
            disk: &self.home,
            programs: &Proc,
        }
    }
}

pub fn run() -> ExitCode {
    let line = Line::parse();
    let desk = Desk {
        home: Home(env::home_dir().unwrap_or_default()),
        paint: Paint::new(io::stdout().is_terminal()),
    };
    let done = match &line.task {
        Task::Ls(list) => list::run(list, &desk),
        Task::Show(show) => show::run(show, &desk),
        Task::Clean(clean) => clean::run(clean, &desk),
        Task::Rm(remove) => remove::run(remove, &desk),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tri: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print(page: &str) -> Result<(), String> {
    match io::stdout().write_all(page.as_bytes()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn full(entry: &Entry) -> String {
    format!(
        "{}/{}",
        tree::name(&entry.repo),
        tree::name(&entry.tree.path)
    )
}

fn head(entry: &Entry, paint: Paint) -> String {
    format!(
        "{} {}\n",
        paint.strong(&tree::name(&entry.tree.path)),
        paint.soft(&format!("(repo {})", tree::name(&entry.repo)))
    )
}

fn inner(path: &Path, entry: &Entry) -> String {
    match path.strip_prefix(&entry.tree.path) {
        Ok(inner) if inner.as_os_str().is_empty() => ".".to_owned(),
        Ok(inner) => inner.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}
