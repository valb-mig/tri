#![allow(dead_code)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};

use tri_infra::os;

pub const IDLE: &str = if cfg!(windows) { "ping" } else { "sleep" };

pub struct Shop {
    pub root: PathBuf,
}

impl Shop {
    pub fn open(name: &str) -> Self {
        let root = env::temp_dir().join(format!("tri-{name}-{}", process::id()));
        fs::remove_dir_all(&root).ok();
        fs::create_dir_all(&root).unwrap();
        let root = os::real(&root).unwrap();
        let shop = Self { root };
        shop.git(".", &["init", "-q", "--bare", "-b", "main", "remote.git"]);
        shop.git(".", &["init", "-q", "-b", "main", "main"]);
        shop.git("main", &["config", "core.autocrlf", "false"]);
        shop.commit("main", "list.txt", "one\n");
        shop.git("main", &["remote", "add", "origin", "../remote.git"]);
        shop.git("main", &["push", "-q", "-u", "origin", "main"]);
        shop
    }

    pub fn path(&self, folder: &str) -> PathBuf {
        self.root.join(folder)
    }

    pub fn grow(&self, name: &str, from: &str) -> PathBuf {
        let folder = format!("../{name}");
        self.git(
            "main",
            &["worktree", "add", "-q", "-b", name, &folder, from],
        );
        self.path(name)
    }

    pub fn commit(&self, folder: &str, file: &str, text: &str) {
        self.write(folder, file, text);
        self.git(folder, &["add", "-A"]);
        self.git(folder, &["commit", "-q", "-m", file]);
    }

    pub fn write(&self, folder: &str, file: &str, text: &str) {
        let path = self.path(folder).join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn idle(&self, folder: &str) -> Child {
        let args: &[&str] = match cfg!(windows) {
            true => &["-n", "30", "127.0.0.1"],
            false => &["30"],
        };
        Command::new(IDLE)
            .args(args)
            .current_dir(self.path(folder))
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    }

    pub fn link(&self, from: &str, to: &str) {
        let (from, to) = (self.path(from), self.path(to));
        #[cfg(unix)]
        std::os::unix::fs::symlink(from, to).unwrap();
        #[cfg(windows)]
        {
            let native = |path: PathBuf| os::native(&path.to_string_lossy());
            let made = Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([native(to), native(from)])
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(made.success());
        }
    }

    pub fn git(&self, folder: &str, args: &[&str]) {
        let out = Command::new("git")
            .current_dir(self.path(folder))
            .args(["-c", "user.name=ana", "-c", "user.email=ana@shop"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "git {args:?}: {said}");
    }
}

impl Drop for Shop {
    fn drop(&mut self) {
        fs::remove_dir_all(Path::new(&self.root)).ok();
    }
}
