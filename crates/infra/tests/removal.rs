mod shop;

use std::fs;

use shop::Shop;
use tri_core::entry::Entry;
use tri_core::port::Disk as _;
use tri_core::removal::{Block, Order, Trouble};
use tri_core::survey::Survey;
use tri_core::tree;
use tri_infra::disk::Home;
use tri_infra::git::Cli;
use tri_infra::os;

const PLAIN: Order = Order {
    lose: false,
    branch: false,
};
const LOSE: Order = Order {
    lose: true,
    branch: false,
};
const BRANCH: Order = Order {
    lose: false,
    branch: true,
};

fn with<T>(shop: &Shop, work: impl FnOnce(&Survey) -> T) -> T {
    let home = Home::new(shop.root.clone());
    work(&Survey {
        git: &Cli,
        disk: &home,
        programs: &os::Machine,
    })
}

fn entry(shop: &Shop, name: &str) -> Entry {
    let repos = Home::new(shop.root.clone()).repos();
    with(shop, |survey| {
        let spots = survey.spots(&repos).items;
        survey
            .entries(&spots)
            .into_iter()
            .find(|entry| tree::name(&entry.tree.path) == name)
            .unwrap()
    })
}

fn remove(shop: &Shop, entry: &Entry, order: Order) -> Result<(), Trouble> {
    with(shop, |survey| survey.remove(entry, order))
}

fn has_branch(shop: &Shop, name: &str) -> bool {
    shop.path("main/.git/refs/heads").join(name).exists()
}

#[test]
fn a_safe_tree_goes_and_its_branch_stays_unless_asked() {
    let shop = Shop::open("rm-safe");
    for name in ["one", "two"] {
        shop.grow(name, "main");
    }
    remove(&shop, &entry(&shop, "one"), PLAIN).unwrap();
    assert!(!shop.path("one").exists());
    assert!(has_branch(&shop, "one"));
    remove(&shop, &entry(&shop, "two"), BRANCH).unwrap();
    assert!(!shop.path("two").exists());
    assert!(!has_branch(&shop, "two"));
    assert!(shop.path("main/list.txt").exists());
}

#[test]
fn commits_that_never_went_up_stay_in_the_branch() {
    let shop = Shop::open("rm-alone");
    shop.grow("fix", "main");
    shop.commit("fix", "fix.txt", "fix\n");
    let fix = entry(&shop, "fix");
    let refused = remove(&shop, &fix, BRANCH);
    assert!(matches!(refused, Err(Trouble::Blocked(Block::Branch(1)))));
    remove(&shop, &fix, PLAIN).unwrap();
    shop.git("main", &["show", "fix:fix.txt"]);
}

#[test]
fn loose_work_only_goes_on_purpose() {
    let shop = Shop::open("rm-loose");
    shop.grow("fix", "main");
    shop.write("fix", "note.txt", "note\n");
    let fix = entry(&shop, "fix");
    let refused = remove(&shop, &fix, PLAIN);
    assert!(matches!(refused, Err(Trouble::Blocked(Block::Loose(1)))));
    assert!(shop.path("fix/note.txt").exists());
    remove(&shop, &fix, LOSE).unwrap();
    assert!(!shop.path("fix").exists());
}

#[test]
fn what_changed_after_the_question_stays() {
    let shop = Shop::open("rm-changed");
    for name in ["loose", "secret", "moved", "worse"] {
        shop.grow(name, "main");
    }
    shop.write("main", ".git/info/exclude", ".env\n");
    shop.write("worse", "a.txt", "a\n");
    let seen = |name: &str| entry(&shop, name);
    let (loose, secret, moved, worse) =
        (seen("loose"), seen("secret"), seen("moved"), seen("worse"));
    shop.write("loose", "note.txt", "note\n");
    shop.write("secret", ".env", "KEY=1\n");
    shop.commit("moved", "new.txt", "new\n");
    shop.write("worse", "b.txt", "b\n");

    let refused = remove(&shop, &loose, PLAIN);
    assert!(matches!(refused, Err(Trouble::Blocked(Block::Loose(1)))));
    for (seen, order) in [(&secret, PLAIN), (&moved, PLAIN), (&worse, LOSE)] {
        let refused = remove(&shop, seen, order);
        assert!(matches!(refused, Err(Trouble::Changed)), "{refused:?}");
        assert!(seen.tree.path.exists());
    }
}

#[test]
fn a_locked_tree_and_a_commit_without_branch_stay() {
    let shop = Shop::open("rm-locked");
    shop.grow("locked", "main");
    shop.git("main", &["worktree", "lock", "../locked"]);
    let refused = remove(&shop, &entry(&shop, "locked"), LOSE);
    assert!(matches!(refused, Err(Trouble::Blocked(Block::Locked))));

    shop.grow("adrift", "main");
    shop.git("adrift", &["switch", "-q", "--detach"]);
    shop.commit("adrift", "lost.txt", "lost\n");
    let refused = remove(&shop, &entry(&shop, "adrift"), PLAIN);
    assert!(matches!(refused, Err(Trouble::Blocked(Block::Adrift(1)))));
    assert!(shop.path("locked").exists() && shop.path("adrift").exists());
}

#[test]
fn a_missing_folder_is_only_forgotten() {
    let shop = Shop::open("rm-gone");
    shop.grow("fix", "main");
    fs::remove_dir_all(shop.path("fix")).unwrap();
    remove(&shop, &entry(&shop, "fix"), PLAIN).unwrap();
    assert!(!shop.path("main/.git/worktrees/fix").exists());
    assert!(has_branch(&shop, "fix"));
}

#[test]
fn cleaning_takes_the_build_and_nothing_else() {
    let shop = Shop::open("clean");
    shop.write("main", ".gitignore", "target\nnode_modules\n.env\ndata\n");
    shop.write("main", "docs/build/kept.txt", "kept\n");
    shop.git("main", &["add", "-A"]);
    shop.git("main", &["commit", "-q", "-m", "docs"]);
    shop.write("main", "node_modules/lib/index.js", "shared\n");
    shop.grow("fix", "main");
    shop.write("fix", "target/debug/app", &"x".repeat(1 << 16));
    shop.write("fix", "web/node_modules/a/index.js", "a\n");
    shop.write("fix", "dist/loose.txt", "not ignored\n");
    shop.write("fix", ".env", "KEY=1\n");
    shop.write("fix", "data/base.sqlite", "rows\n");
    shop.write("fix", "note.txt", "note\n");
    shop.link("main/node_modules", "fix/node_modules");

    let fix = entry(&shop, "fix");
    let failed = with(&shop, |survey| {
        let builds: Vec<_> = survey
            .heavy(&fix.tree.path)
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        assert_eq!(
            builds,
            [shop.path("fix/target"), shop.path("fix/web/node_modules")]
        );
        survey.clean(&fix, &builds)
    });
    assert!(failed.is_empty(), "{failed:?}");
    assert!(!shop.path("fix/target").exists());
    assert!(!shop.path("fix/web/node_modules").exists());
    for kept in [
        "fix/dist/loose.txt",
        "fix/docs/build/kept.txt",
        "fix/.env",
        "fix/data/base.sqlite",
        "fix/note.txt",
        "fix/node_modules/lib/index.js",
        "main/node_modules/lib/index.js",
    ] {
        assert!(shop.path(kept).exists(), "{kept}");
    }
}

#[test]
fn files_linked_from_elsewhere_free_nothing() {
    let shop = Shop::open("links");
    let big = "x".repeat(1 << 20);
    shop.write("store", "lib.js", &big);
    shop.write("fix", "node_modules/own.js", &big);
    let link = |from: &str, to: &str| fs::hard_link(shop.path(from), shop.path(to)).unwrap();
    link("store/lib.js", "fix/node_modules/lib.js");
    link("fix/node_modules/own.js", "fix/node_modules/twin.js");
    let weight = Home::new(shop.root.clone()).weigh(&shop.path("fix"), &[]);
    assert!(weight.total >= 2 << 20 && weight.total < 3 << 20);
    assert!(weight.held >= 1 << 20 && weight.held < 2 << 20);
}

#[test]
fn a_link_to_another_folder_goes_and_what_it_points_to_stays() {
    let shop = Shop::open("rm-link");
    shop.write("main", ".git/info/exclude", "node_modules\n");
    shop.write("store", "lib/index.js", "shared\n");
    shop.grow("fix", "main");
    shop.write("fix", "web/keep.txt", "keep\n");
    shop.git("fix", &["add", "-A"]);
    shop.git("fix", &["commit", "-q", "-m", "web"]);
    shop.link("store", "fix/node_modules");
    shop.link("store/lib", "fix/web/node_modules");
    remove(&shop, &entry(&shop, "fix"), PLAIN).unwrap();
    assert!(!shop.path("fix").exists());
    assert!(shop.path("store/lib/index.js").exists());
}
