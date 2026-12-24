mod shop;

use std::fs;
use std::process::Command;

use shop::Shop;
use tri_core::detail::Kind;
use tri_core::entry::{Entry, Verdict};
use tri_core::port::{Disk as _, Git as _};
use tri_core::standing::Standing;
use tri_core::survey::Survey;
use tri_core::tree;
use tri_infra::disk::Home;
use tri_infra::git::Cli;
use tri_infra::process::Proc;

fn survey(shop: &Shop) -> Vec<Entry> {
    let home = Home(shop.root.clone());
    let survey = Survey {
        git: &Cli,
        disk: &home,
        programs: &Proc,
    };
    let found = survey.spots(&home.repos());
    assert!(found.failed.is_empty(), "{:?}", found.failed);
    survey.entries(&found.items)
}

fn standing(shop: &Shop, name: &str) -> Standing {
    Cli.standing(&shop.path(name)).unwrap()
}

#[test]
fn a_commit_is_only_here_until_it_goes_up() {
    let shop = Shop::open("alone");
    shop.grow("fix", "main");
    shop.commit("fix", "fix.txt", "fix\n");
    let here = standing(&shop, "fix");
    assert_eq!((here.ahead, here.alone, here.landed), (1, 1, false));

    shop.git("fix", &["push", "-q", "origin", "fix"]);
    let up = standing(&shop, "fix");
    assert_eq!((up.ahead, up.alone, up.landed), (1, 0, false));
}

#[test]
fn a_tree_grown_from_another_branch_counts_only_its_own_commits() {
    let shop = Shop::open("nested");
    shop.grow("base", "main");
    shop.commit("base", "a.txt", "a\n");
    shop.commit("base", "b.txt", "b\n");
    shop.git("base", &["push", "-q", "origin", "base"]);
    shop.grow("top", "base");
    shop.commit("top", "c.txt", "c\n");
    let top = standing(&shop, "top");
    assert_eq!((top.ahead, top.alone), (3, 1));
}

#[test]
fn a_squash_merge_has_landed_even_after_main_moves_on() {
    let shop = Shop::open("squash");
    shop.grow("fix", "main");
    shop.commit("fix", "a.txt", "a\n");
    shop.commit("fix", "b.txt", "b\n");
    shop.git("main", &["merge", "-q", "--squash", "fix"]);
    shop.git("main", &["commit", "-q", "-m", "squash"]);
    shop.commit("main", "later.txt", "later\n");
    shop.git("main", &["push", "-q"]);
    let fix = standing(&shop, "fix");
    assert_eq!((fix.behind, fix.ahead), (2, 2));
    assert!(fix.landed);
    assert_eq!(fix.alone, 0);
}

#[test]
fn a_reverted_or_conflicting_change_has_not_landed() {
    let shop = Shop::open("revert");
    shop.grow("undone", "main");
    shop.commit("undone", "a.txt", "a\n");
    shop.grow("clash", "main");
    shop.commit("clash", "list.txt", "two\n");
    shop.git("main", &["merge", "-q", "--squash", "undone"]);
    shop.git("main", &["commit", "-q", "-m", "squash"]);
    shop.git("main", &["revert", "--no-edit", "HEAD"]);
    shop.commit("main", "list.txt", "three\n");
    shop.git("main", &["push", "-q"]);
    for name in ["undone", "clash"] {
        let standing = standing(&shop, name);
        assert!(!standing.landed, "{name}");
        assert_eq!(standing.alone, 1, "{name}");
    }
}

#[test]
fn loose_files_are_counted_one_by_one() {
    let shop = Shop::open("loose");
    shop.grow("fix", "main");
    shop.write("fix", "list.txt", "changed\n");
    shop.write("fix", "new folder/a.txt", "a\n");
    shop.write("fix", "new folder/b.txt", "b\n");
    let fix = standing(&shop, "fix");
    assert_eq!(fix.loose, 3);
    assert!(fix.landed);
}

#[test]
fn the_survey_answers_for_every_tree_of_the_folder() {
    let shop = Shop::open("survey");
    shop.write("main", ".gitignore", "target\n.env\n");
    shop.commit("main", "kept.txt", "kept\n");
    shop.git("main", &["push", "-q"]);
    for name in ["safe", "here", "busy", "gone"] {
        shop.grow(name, "main");
    }
    shop.write("safe", "target/debug/app", &"x".repeat(1 << 20));
    shop.write("safe", ".env", "KEY=1\n");
    shop.write("here", "note.txt", "note\n");
    fs::remove_dir_all(shop.path("gone")).unwrap();
    let mut program = Command::new("sleep")
        .arg("30")
        .current_dir(shop.path("busy"))
        .spawn()
        .unwrap();
    let entries = survey(&shop);
    program.kill().unwrap();
    program.wait().unwrap();

    let entry = |name: &str| {
        entries
            .iter()
            .find(|entry| tree::name(&entry.tree.path) == name)
            .unwrap()
    };
    assert_eq!(entries.len(), 4);
    assert_eq!(entry("safe").verdict(), Verdict::Safe);
    assert_eq!(entry("here").verdict(), Verdict::Here);
    assert_eq!(entry("busy").verdict(), Verdict::Busy);
    assert_eq!(entry("busy").users, ["sleep"]);
    assert_eq!(entry("gone").verdict(), Verdict::Gone);
    assert_eq!(tree::name(&entry("safe").repo), "main");
    let weight = entry("safe").weight;
    assert!(weight.build >= 1 << 20);
    assert!(weight.total > weight.build);
    assert_eq!(entry("here").weight.build, 0);
    assert_eq!(entry("safe").stray, [shop.path("safe/.env")]);
    assert!(entry("here").stray.is_empty());
}

#[test]
fn a_repo_without_remote_compares_with_its_own_main() {
    let shop = Shop::open("offline");
    shop.git("main", &["remote", "remove", "origin"]);
    shop.grow("fix", "main");
    shop.commit("fix", "fix.txt", "fix\n");
    let fix = standing(&shop, "fix");
    assert_eq!(fix.base.as_deref(), Some("main"));
    assert_eq!((fix.ahead, fix.alone), (1, 1));
}

#[test]
fn a_fetch_shows_what_landed_on_the_remote() {
    let shop = Shop::open("fetch");
    shop.grow("fix", "main");
    shop.git(".", &["clone", "-q", "remote.git", "other"]);
    shop.commit("other", "news.txt", "news\n");
    shop.git("other", &["push", "-q"]);
    assert_eq!(standing(&shop, "fix").behind, 0);
    Cli.fetch(&Cli.repo(&shop.path("fix")).unwrap()).unwrap();
    assert_eq!(standing(&shop, "fix").behind, 1);
}

type Seen = (String, Kind, Option<(usize, usize)>);

fn change(shop: &Shop, name: &str) -> Vec<Seen> {
    let root = standing(shop, name).root;
    let changes = Cli.changes(&shop.path(name), &root).unwrap();
    changes
        .into_iter()
        .map(|change| {
            let path = change.path.to_string_lossy().into_owned();
            let lines = change.lines.map(|lines| (lines.added, lines.removed));
            (path, change.kind, lines)
        })
        .collect()
}

#[test]
fn the_difference_is_what_the_tree_did_and_not_what_main_did_since() {
    let shop = Shop::open("changes");
    shop.commit("main", "old.txt", "old\n");
    shop.git("main", &["push", "-q"]);
    shop.grow("fix", "main");
    shop.commit("fix", "list.txt", "one\ntwo\n");
    shop.git("fix", &["rm", "-q", "old.txt"]);
    shop.write("fix", "app/[id].tsx", "a\nb");
    shop.write("fix", "app/i.tsx", "other\n");
    shop.write("fix", "photo.bin", "\0\0");
    shop.commit("main", "later.txt", "later\n");
    shop.git("main", &["push", "-q"]);
    assert_eq!(
        change(&shop, "fix"),
        [
            ("app/[id].tsx".into(), Kind::New, Some((2, 0))),
            ("app/i.tsx".into(), Kind::New, Some((1, 0))),
            ("list.txt".into(), Kind::Changed, Some((1, 0))),
            ("old.txt".into(), Kind::Removed, Some((0, 1))),
            ("photo.bin".into(), Kind::New, None),
        ]
    );
}

#[test]
fn a_patch_reads_one_file_tracked_or_not() {
    let shop = Shop::open("patch");
    shop.grow("fix", "main");
    shop.commit("fix", "app/[id].tsx", "tracked\n");
    shop.commit("fix", "app/i.tsx", "neighbour\n");
    shop.write("fix", "loose.txt", "loose\n");
    let tree = shop.path("fix");
    let root = standing(&shop, "fix").root;
    let changes = Cli.changes(&tree, &root).unwrap();
    let patch = |name: &str| {
        let change = changes.iter().find(|one| one.path.ends_with(name));
        Cli.patch(&tree, &root, change.unwrap()).unwrap()
    };
    assert!(patch("[id].tsx").contains("+tracked"));
    assert!(!patch("[id].tsx").contains("neighbour"));
    assert!(patch("loose.txt").contains("+loose"));
}

#[test]
fn a_landed_tree_differs_only_by_its_loose_files() {
    let shop = Shop::open("landed");
    shop.grow("fix", "main");
    shop.commit("fix", "a.txt", "a\n");
    shop.git("main", &["merge", "-q", "--squash", "fix"]);
    shop.git("main", &["commit", "-q", "-m", "squash"]);
    shop.git("main", &["push", "-q"]);
    assert!(change(&shop, "fix").is_empty());
    shop.write("fix", "loose.txt", "loose\n");
    assert_eq!(change(&shop, "fix").len(), 1);
}

#[test]
fn each_commit_says_whether_it_went_up() {
    let shop = Shop::open("commits");
    shop.grow("fix", "main");
    shop.commit("fix", "up.txt", "up\n");
    shop.git("fix", &["push", "-q", "origin", "fix"]);
    shop.commit("fix", "here.txt", "here\n");
    let commits = Cli.commits(&shop.path("fix")).unwrap();
    let said: Vec<(&str, bool)> = commits
        .iter()
        .map(|commit| (commit.subject.as_str(), commit.alone))
        .collect();
    assert_eq!(said, [("here.txt", true), ("up.txt", false)]);
}
