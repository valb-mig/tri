mod read;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::UNIX_EPOCH;

use tri_core::detail::{Change, Commit, Kind, Lines};
use tri_core::port::Git;
use tri_core::standing::Standing;
use tri_core::tree::Tree;

use crate::os;

const REFS: &str = "--format=%(refname)%00%(symref)";

const PLAIN: [&str; 4] = [
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
];
const READABLE: u64 = 8 << 20;

pub struct Cli;

impl Cli {
    pub fn found(&self) -> bool {
        os::quiet(Command::new("git").arg("--version"))
            .output()
            .is_ok_and(|out| out.status.success())
    }
}

impl Git for Cli {
    fn repo(&self, folder: &Path) -> io::Result<PathBuf> {
        let out = ask(
            folder,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )?;
        Ok(os::native(out.trim_end_matches(['\r', '\n'])))
    }

    fn trees(&self, repo: &Path) -> io::Result<Vec<Tree>> {
        let out = ask(repo, &["worktree", "list", "--porcelain", "-z"])?;
        let mut trees = read::trees(&out);
        for tree in &mut trees {
            tree.gone |= !tree.path.exists();
        }
        Ok(trees)
    }

    fn standing(&self, tree: &Path) -> io::Result<Standing> {
        let base = base(tree)?;
        let mut apart = vec!["rev-list", "--count", "HEAD", "--not", "--remotes"];
        apart.extend(base.as_deref());
        let alone = read::count(&ask(tree, &apart)?)?;
        let (behind, ahead) = match &base {
            Some(base) => {
                let range = format!("{base}...HEAD");
                read::pair(&ask(
                    tree,
                    &["rev-list", "--left-right", "--count", &range],
                )?)?
            }
            None => (0, alone),
        };
        let landed = match &base {
            Some(base) => ahead == 0 || absorbed(tree, base),
            None => false,
        };
        let root = match &base {
            Some(base) if !landed => ask(tree, &["merge-base", base, "HEAD"])
                .or_else(|_| ask(tree, &["rev-parse", "HEAD"]))?,
            _ => ask(tree, &["rev-parse", "HEAD"])?,
        };
        let loose = loose(tree)?;
        Ok(Standing {
            root: root.trim().to_owned(),
            touched: touched(tree, &loose)?,
            base: base.as_deref().map(read::short),
            behind,
            ahead,
            alone: if landed { 0 } else { alone },
            loose: loose.len(),
            landed,
        })
    }

    fn ignored(&self, tree: &Path) -> io::Result<Vec<PathBuf>> {
        let out = ask(
            tree,
            &[
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "--directory",
                "-z",
            ],
        )?;
        Ok(read::fields(&out)
            .map(|path| tree.join(os::native(path.trim_end_matches('/'))))
            .collect())
    }

    fn changes(&self, tree: &Path, root: &str) -> io::Result<Vec<Change>> {
        let mut args = vec!["diff", "--raw", "--numstat", "-z"];
        args.extend(PLAIN);
        args.push(root);
        let mut changes = read::changes(&ask(tree, &args)?);
        let others = ask(tree, &["ls-files", "--others", "--exclude-standard", "-z"])?;
        changes.extend(read::fields(&others).map(|path| Change {
            path: os::native(path),
            kind: Kind::New,
            tracked: false,
            lines: lines(&tree.join(path)),
        }));
        changes.sort_unstable_by(|one, other| one.path.cmp(&other.path));
        Ok(changes)
    }

    fn commits(&self, tree: &Path) -> io::Result<Vec<Commit>> {
        let base = base(tree)?;
        let mut apart = vec!["rev-list", "HEAD", "--not", "--remotes"];
        apart.extend(base.as_deref());
        let alone = ask(tree, &apart)?;
        let range = base.map(|base| format!("^{base}"));
        let mut args = vec!["log", "-z", "--format=%H%x09%h%x09%s", "HEAD"];
        args.push(range.as_deref().unwrap_or("--not"));
        if range.is_none() {
            args.push("--remotes");
        }
        Ok(read::commits(&ask(tree, &args)?, &alone))
    }

    fn patch(&self, tree: &Path, root: &str, change: &Change) -> io::Result<String> {
        let path = change
            .path
            .to_string_lossy()
            .replace('\\', if cfg!(windows) { "/" } else { "\\" });
        let mut args = vec!["diff"];
        args.extend(PLAIN);
        if change.tracked {
            args.extend([root, "--", &path]);
            return ask(tree, &args);
        }
        args.extend(["--no-index", "--", "/dev/null", &path]);
        let out = command(tree, &args).output()?;
        match out.status.code() {
            Some(0 | 1) => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
            _ => Err(failure(&out)),
        }
    }

    fn fetch(&self, repo: &Path) -> io::Result<()> {
        let folder = match repo.parent() {
            Some(root) if repo.ends_with(".git") => root,
            _ => repo,
        };
        ask(folder, &["fetch", "--all", "--quiet"]).map(drop)
    }

    fn remove(&self, repo: &Path, tree: &Path, force: bool) -> io::Result<()> {
        os::clear(tree)?;
        let mut call = command(repo, &["worktree", "remove"]);
        if force {
            call.arg("--force");
        }
        said(call.arg("--").arg(tree)).map(drop)
    }

    fn forget(&self, repo: &Path, branch: &str) -> io::Result<()> {
        ask(repo, &["branch", "--quiet", "-D", "--", branch]).map(drop)
    }
}

fn ask(folder: &Path, args: &[&str]) -> io::Result<String> {
    said(&mut command(folder, args))
}

fn said(call: &mut Command) -> io::Result<String> {
    let out = call.output()?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(failure(&out))
    }
}

fn failure(out: &Output) -> io::Error {
    io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_owned())
}

fn command(folder: &Path, args: &[&str]) -> Command {
    let mut call = Command::new("git");
    call.args(["--no-optional-locks", "--literal-pathspecs"])
        .args(["-c", "core.fsmonitor=false", "-C"])
        .arg(folder)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null());
    os::quiet(&mut call);
    call
}

fn lines(path: &Path) -> Option<Lines> {
    if fs::symlink_metadata(path).ok()?.len() > READABLE {
        return None;
    }
    let text = fs::read(path).ok()?;
    if text.contains(&0) {
        return None;
    }
    let ends = text.iter().filter(|byte| **byte == b'\n').count();
    let open = text.last().is_some_and(|byte| *byte != b'\n');
    Some(Lines {
        added: ends + usize::from(open),
        removed: 0,
    })
}

fn base(tree: &Path) -> io::Result<Option<String>> {
    let refs = ask(
        tree,
        &[
            "for-each-ref",
            REFS,
            "refs/remotes",
            "refs/heads/main",
            "refs/heads/master",
        ],
    )?;
    Ok(read::base(&refs))
}

fn absorbed(tree: &Path, base: &str) -> bool {
    let root = format!("{base}^{{tree}}");
    let merged = ask(tree, &["merge-tree", "--write-tree", base, "HEAD"]);
    let kept = ask(tree, &["rev-parse", &root]);
    matches!((merged, kept), (Ok(merged), Ok(kept)) if merged == kept)
}

fn loose(tree: &Path) -> io::Result<Vec<PathBuf>> {
    let out = ask(
        tree,
        &[
            "status",
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
            "-z",
        ],
    )?;
    Ok(read::fields(&out)
        .filter_map(|field| field.get(3..))
        .map(|path| tree.join(path))
        .collect())
}

fn touched(tree: &Path, loose: &[PathBuf]) -> io::Result<u64> {
    let moved = ask(tree, &["log", "-g", "-1", "--date=unix", "--format=%gd"])?;
    let moved = match read::moment(&moved) {
        Some(moment) => moment,
        None => read::count(&ask(tree, &["log", "-1", "--format=%ct"])?)? as u64,
    };
    let edited = loose.iter().filter_map(|path| {
        let time = fs::symlink_metadata(path).ok()?.modified().ok()?;
        Some(time.duration_since(UNIX_EPOCH).ok()?.as_secs())
    });
    Ok(edited.fold(moved, u64::max))
}
