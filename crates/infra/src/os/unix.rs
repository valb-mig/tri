use std::env;
use std::fs::{self, DirEntry, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

use tri_core::port::Program;
use tri_core::tree;

use super::{APART, Facts, Link};

const BLOCK: u64 = 512;

pub fn native(path: &str) -> PathBuf {
    path.into()
}

pub fn real(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize()
}

pub fn data() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| env::home_dir().unwrap_or_default().join(".local/share"))
}

pub fn device(data: &Metadata) -> u64 {
    data.dev()
}

pub fn facts(_: &DirEntry, data: &Metadata) -> Facts {
    Facts {
        bytes: data.blocks() * BLOCK,
        link: (!data.is_dir() && data.nlink() > 1).then(|| Link {
            id: (data.dev(), data.ino()),
            count: data.nlink(),
        }),
    }
}

pub fn beyond() -> Vec<PathBuf> {
    Vec::new()
}

pub fn clear(_: &Path) -> io::Result<()> {
    Ok(())
}

pub fn erase(folder: &Path) -> io::Result<()> {
    fs::remove_dir_all(folder)
}

pub fn quiet(command: &mut Command) -> &mut Command {
    command
}

pub fn colors() -> bool {
    true
}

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

pub fn programs() -> Vec<Program> {
    let own = process::id().to_string();
    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            name != own.as_str() && name.as_encoded_bytes().iter().all(u8::is_ascii_digit)
        })
        .filter_map(|entry| program(&entry.path()))
        .collect()
}

fn program(folder: &Path) -> Option<Program> {
    Some(Program {
        folder: fs::read_link(folder.join("cwd")).ok()?,
        name: called(&fs::read(folder.join("cmdline")).ok()?)
            .or_else(|| Some(fs::read_to_string(folder.join("comm")).ok()?.trim().into()))?,
    })
}

fn called(line: &[u8]) -> Option<String> {
    let first = line.split(|byte| *byte == 0).next()?;
    let first = String::from_utf8_lossy(first);
    let word = first.split_whitespace().next()?;
    Some(tree::name(Path::new(word.trim_start_matches('-'))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_called_by_its_short_name() {
        assert_eq!(
            called(b"/home/ana/.local/bin/claude\0-p\0").as_deref(),
            Some("claude")
        );
        assert_eq!(called(b"-zsh\0").as_deref(), Some("zsh"));
        assert_eq!(called(b"").as_deref(), None);
    }
}
