use std::fs;
use std::path::Path;
use std::process;

use tri_core::port::{Program, Programs};
use tri_core::tree;

pub struct Proc;

impl Programs for Proc {
    fn running(&self) -> Vec<Program> {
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
