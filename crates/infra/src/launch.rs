use std::env;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};

pub const APART: &str = "TRI_APART";

pub fn apart() -> io::Result<()> {
    Command::new(env::current_exe()?)
        .env(APART, "1")
        .current_dir("/")
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}
