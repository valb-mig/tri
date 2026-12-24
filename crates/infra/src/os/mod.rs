#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

use tri_core::port::{Program, Programs};

pub const APART: &str = "TRI_APART";

pub struct Machine;

impl Programs for Machine {
    fn running(&self) -> Vec<Program> {
        programs()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Facts {
    pub bytes: u64,
    pub link: Option<Link>,
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub id: (u64, u64),
    pub count: u64,
}
