use std::env;

use tri_core::survey::Survey;
use tri_infra::disk::Home;
use tri_infra::frame::Frames;
use tri_infra::git::Cli;
use tri_infra::os;

const ONLY: &str = "TRI_HOME";

#[derive(Clone)]
pub struct Machine {
    pub home: Home,
    pub frames: Frames,
}

impl Machine {
    pub fn here() -> Self {
        let home = match env::var_os(ONLY) {
            Some(folder) => Home::new(folder.into()),
            None => Home::new(env::home_dir().unwrap_or_default()).with(os::beyond()),
        };
        Self {
            home,
            frames: Frames::new(&os::data().join("tri")),
        }
    }

    pub fn survey(&self) -> Survey<'_> {
        Survey {
            git: &Cli,
            disk: &self.home,
            programs: &os::Machine,
        }
    }
}
