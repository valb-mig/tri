use std::env;

use tri_core::survey::Survey;
use tri_infra::disk::Home;
use tri_infra::git::Cli;
use tri_infra::process::Proc;

#[derive(Clone)]
pub struct Machine {
    pub home: Home,
}

impl Machine {
    pub fn here() -> Self {
        Self {
            home: Home(env::home_dir().unwrap_or_default()),
        }
    }

    pub fn survey(&self) -> Survey<'_> {
        Survey {
            git: &Cli,
            disk: &self.home,
            programs: &Proc,
        }
    }
}
