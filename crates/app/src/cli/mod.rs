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

use std::io::{self, IsTerminal as _, Write as _};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser as _;
use tri_core::entry::Entry;
use tri_core::tree;

use args::{Line, Task};
use paint::Paint;
use tri_infra::git::Cli;

use crate::machine::Machine;
use crate::words::GITLESS;

struct Bench {
    machine: Machine,
    paint: Paint,
}

pub enum Next {
    Window,
    Exit(ExitCode),
}

pub fn run() -> Next {
    let Some(task) = Line::parse().task else {
        return Next::Window;
    };
    if !Cli.found() {
        eprintln!("tri: {GITLESS}");
        return Next::Exit(ExitCode::FAILURE);
    }
    let bench = Bench {
        machine: Machine::here(),
        paint: Paint::new(io::stdout().is_terminal()),
    };
    let done = match &task {
        Task::Ls(list) => list::run(list, &bench),
        Task::Show(show) => show::run(show, &bench),
        Task::Clean(clean) => clean::run(clean, &bench),
        Task::Rm(remove) => remove::run(remove, &bench),
    };
    match done {
        Ok(()) => Next::Exit(ExitCode::SUCCESS),
        Err(error) => {
            eprintln!("tri: {error}");
            Next::Exit(ExitCode::FAILURE)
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
