#[path = "../../infra/tests/shop/mod.rs"]
mod shop;

use std::process::{Command, Output, Stdio};

use shop::Shop;

fn tri(shop: &Shop, args: &[&str]) -> (bool, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_tri"))
        .args(args)
        .env("HOME", &shop.root)
        .current_dir(&shop.root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&stdout).into_owned() + &String::from_utf8_lossy(&stderr);
    (status.success(), said)
}

#[test]
fn nothing_goes_without_a_confirmation() {
    let shop = Shop::open("cli-ask");
    shop.grow("fix", "main");
    let (done, said) = tri(&shop, &["rm", "fix"]);
    assert!(!done && said.contains("use --yes"), "{said}");
    assert!(shop.path("fix").exists());
    let (done, said) = tri(&shop, &["rm", "fix", "--yes"]);
    assert!(done && said.contains("Branch fix mantido"), "{said}");
    assert!(!shop.path("fix").exists());
}

#[test]
fn one_refusal_keeps_them_all() {
    let shop = Shop::open("cli-all");
    shop.grow("safe", "main");
    shop.grow("work", "main");
    shop.write("work", "note.txt", "note\n");
    let (done, said) = tri(&shop, &["rm", "safe", "work", "--yes"]);
    assert!(!done && said.contains("tri rm main/work --lose"), "{said}");
    assert!(shop.path("safe").exists() && shop.path("work").exists());
}

#[test]
fn a_tree_in_use_stays_even_when_losing_on_purpose() {
    let shop = Shop::open("cli-busy");
    shop.grow("fix", "main");
    let mut program = Command::new("sleep")
        .arg("30")
        .current_dir(shop.path("fix"))
        .spawn()
        .unwrap();
    let (done, said) = tri(&shop, &["rm", "fix", "--yes", "--lose"]);
    program.kill().unwrap();
    program.wait().unwrap();
    assert!(!done && said.contains("aberta em sleep"), "{said}");
    assert!(shop.path("fix").exists());
}

#[test]
fn the_repo_itself_is_never_a_target() {
    let shop = Shop::open("cli-main");
    shop.grow("fix", "main");
    for wanted in ["main", "./main", "main/main"] {
        let (done, said) = tri(&shop, &["rm", wanted, "--yes", "--lose"]);
        assert!(!done, "{wanted}: {said}");
    }
    assert!(shop.path("main/list.txt").exists());
}

#[test]
fn cleaning_says_when_there_is_nothing_to_clean() {
    let shop = Shop::open("cli-clean");
    shop.write("main", ".git/info/exclude", "target\n");
    shop.grow("fix", "main");
    let (done, said) = tri(&shop, &["clean", "fix", "--yes"]);
    assert!(done && said.contains("Não há pastas"), "{said}");
    shop.write("fix", "target/app", "app\n");
    let (done, said) = tri(&shop, &["clean", "fix", "--yes"]);
    assert!(done && said.contains("Pastas apagadas"), "{said}");
    assert!(shop.path("fix/list.txt").exists() && !shop.path("fix/target").exists());
}
