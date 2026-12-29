#[path = "../../../infra/tests/shop/mod.rs"]
mod shop;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::{Root, WindowExt as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Entity, SharedString, TestAppContext, VisualTestContext, WindowBounds,
    point, px, size,
};
use shop::Shop;
use tri_core::entry::Verdict;
use tri_core::frame::{Area, Frame};
use tri_core::tree;
use tri_infra::disk::Home;
use tri_infra::frame::Frames;

use super::{Desk, Kind, bind};
use crate::machine::Machine;
use crate::shell;
use crate::theme;

struct Bench<'a> {
    desk: Entity<Desk>,
    cx: &'a mut VisualTestContext,
}

fn machine(shop: &Shop) -> Machine {
    Machine {
        home: Home::new(shop.root.clone()),
        frames: Frames::new(&shop.path("kept")),
    }
}

fn open<'a>(shop: &Shop, cx: &'a mut TestAppContext) -> Bench<'a> {
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
        bind(cx);
    });
    let machine = machine(shop);
    let slot = Rc::new(RefCell::new(None));
    let kept = slot.clone();
    let (_, cx) = cx.add_window_view(|window, cx| {
        let desk = cx.new(|cx| Desk::new(machine, window, cx));
        *kept.borrow_mut() = Some(desk.clone());
        Root::new(desk, window, cx)
    });
    cx.simulate_resize(size(px(1280.), px(860.)));
    cx.run_until_parked();
    let desk = slot.borrow_mut().take().unwrap();
    Bench { desk, cx }
}

impl Bench<'_> {
    fn click(&mut self, id: impl Into<SharedString>) {
        let id = id.into();
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        });
        self.cx.run_until_parked();
    }

    fn part(&mut self, kind: Kind, paths: &[PathBuf]) {
        let desk = self.desk.clone();
        self.cx.update(|window, cx| {
            desk.update(cx, |desk, cx| desk.part(kind, paths, window, cx));
        });
        self.cx.run_until_parked();
    }

    fn names(&mut self, verdict: Verdict) -> Vec<String> {
        self.desk.read_with(self.cx, |desk, _| {
            let entries = desk.entries.iter();
            let entries = entries.filter(|entry| entry.verdict() == verdict);
            entries.map(|entry| tree::name(&entry.tree.path)).collect()
        })
    }

    fn asking(&mut self) -> bool {
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }
}

#[gpui_kit::test]
fn the_board_shows_every_tree_by_answer(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-board");
    shop.grow("done", "main");
    shop.grow("work", "main");
    shop.write("work", "note.txt", "note\n");
    let mut desk = open(&shop, cx);
    assert_eq!(desk.names(Verdict::Safe), ["done"]);
    assert_eq!(desk.names(Verdict::Here), ["work"]);
    let weighed = desk.desk.read_with(desk.cx, |desk, _| desk.weighed);
    assert!(weighed);
}

#[gpui_kit::test]
fn removing_asks_first_and_then_the_list_forgets_it(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-remove");
    let done = shop.grow("done", "main");
    let mut desk = open(&shop, cx);
    desk.part(Kind::Remove, std::slice::from_ref(&done));
    assert!(desk.asking() && done.exists());
    desk.click("remove-now");
    assert!(!done.exists());
    assert!(!desk.asking());
    assert!(desk.names(Verdict::Safe).is_empty());
}

#[gpui_kit::test]
fn cancelling_keeps_the_tree(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-cancel");
    let done = shop.grow("done", "main");
    let mut desk = open(&shop, cx);
    desk.part(Kind::Remove, std::slice::from_ref(&done));
    desk.click("close");
    assert!(!desk.asking());
    assert!(done.exists());
}

#[gpui_kit::test]
fn loose_work_offers_to_free_space_instead(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-instead");
    shop.write("main", ".git/info/exclude", "target\n");
    let work = shop.grow("work", "main");
    shop.write("work", "note.txt", "note\n");
    shop.write("work", "target/app", "app\n");
    let mut desk = open(&shop, cx);
    desk.part(Kind::Remove, std::slice::from_ref(&work));
    desk.click("instead");
    assert!(work.join("target").exists());
    desk.click("clean-now");
    assert!(!work.join("target").exists());
    assert!(work.join("note.txt").exists());
}

#[gpui_kit::test]
fn what_changed_while_the_question_was_open_stays(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-changed");
    let done = shop.grow("done", "main");
    let mut desk = open(&shop, cx);
    desk.part(Kind::Remove, std::slice::from_ref(&done));
    shop.write("done", "late.txt", "late\n");
    desk.click("remove-now");
    assert!(done.join("late.txt").exists());
    assert!(desk.asking());
    assert_eq!(desk.names(Verdict::Here), ["done"]);
}

#[gpui_kit::test]
fn checking_rows_adds_up_and_removes_only_them(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-check");
    let paths = ["one", "two", "three"].map(|name| shop.grow(name, "main"));
    let mut desk = open(&shop, cx);
    let chosen = |desk: &mut Bench| desk.desk.read_with(desk.cx, |desk, _| desk.chosen.len());
    let pick = |path: &PathBuf| SharedString::from(format!("pick {}", path.display()));
    desk.click(pick(&paths[0]));
    desk.click(pick(&paths[1]));
    assert_eq!(chosen(&mut desk), 2);
    assert!(desk.desk.read_with(desk.cx, |desk, _| desk.page.is_none()));
    desk.click(pick(&paths[1]));
    assert_eq!(chosen(&mut desk), 1);
    desk.click(pick(&paths[2]));
    desk.click("remove-chosen");
    assert!(desk.asking() && paths[0].exists());
    desk.click("remove-now");
    assert!(!paths[0].exists() && paths[1].exists() && !paths[2].exists());
    assert_eq!(chosen(&mut desk), 0);
}

#[gpui_kit::test]
fn the_group_check_takes_all_and_escape_lets_go(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-all");
    for name in ["one", "two"] {
        shop.grow(name, "main");
    }
    let mut desk = open(&shop, cx);
    let chosen = |desk: &mut Bench| desk.desk.read_with(desk.cx, |desk, _| desk.chosen.len());
    desk.click("Pode apagar");
    assert_eq!(chosen(&mut desk), 2);
    desk.click("Pode apagar");
    assert_eq!(chosen(&mut desk), 0);
    desk.click("Pode apagar");
    desk.cx.simulate_keystrokes("escape");
    assert_eq!(chosen(&mut desk), 0);
}

#[gpui_kit::test]
fn a_tree_that_would_lose_work_cannot_be_checked(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-locked");
    let work = shop.grow("work", "main");
    let done = shop.grow("done", "main");
    shop.write("work", "note.txt", "note\n");
    let mut desk = open(&shop, cx);
    let chosen = |desk: &mut Bench| desk.desk.read_with(desk.cx, |desk, _| desk.chosen.clone());
    desk.click(SharedString::from(format!("pick {}", work.display())));
    assert!(chosen(&mut desk).is_empty());
    desk.click(SharedString::from(format!("pick {}", done.display())));
    shop.write("done", "late.txt", "late\n");
    let view = desk.desk.clone();
    view.update(desk.cx, |desk, cx| desk.load(cx));
    desk.cx.run_until_parked();
    assert!(chosen(&mut desk).is_empty());
}

#[gpui_kit::test]
fn a_page_reads_its_changes_and_closes_when_the_tree_goes(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-page");
    let work = shop.grow("work", "main");
    shop.write("work", "note.txt", "note\n");
    let desk = open(&shop, cx);
    let view = desk.desk.clone();
    view.update(desk.cx, |desk, cx| desk.visit(&work, cx));
    desk.cx.run_until_parked();
    let read = view.read_with(desk.cx, |desk, _| {
        desk.page.as_ref().map(|page| page.files_read())
    });
    assert_eq!(read, Some(Some(1)));
    shop.git("main", &["worktree", "remove", "--force", "../work"]);
    view.update(desk.cx, |desk, cx| desk.load(cx));
    desk.cx.run_until_parked();
    assert!(view.read_with(desk.cx, |desk, _| desk.page.is_none()));
}

#[gpui_kit::test]
fn a_repo_folds_and_visiting_a_tree_opens_it_again(cx: &mut TestAppContext) {
    let shop = Shop::open("desk-fold");
    let done = shop.grow("done", "main");
    let mut desk = open(&shop, cx);
    let view = desk.desk.clone();
    let repo = view.read_with(desk.cx, |desk, _| desk.entries[0].repo.clone());
    let id = SharedString::from(format!("repo {}", repo.display()));
    let expanded = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(id.clone()).expanded()
        })
    };
    assert_eq!(expanded(&mut desk), Some(true));
    desk.click(id.clone());
    assert_eq!(expanded(&mut desk), Some(false));
    view.update(desk.cx, |desk, cx| desk.load(cx));
    desk.cx.run_until_parked();
    assert_eq!(expanded(&mut desk), Some(false));
    desk.click(id.clone());
    assert_eq!(expanded(&mut desk), Some(true));
    desk.click(id.clone());
    view.update(desk.cx, |desk, cx| desk.visit(&done, cx));
    desk.cx.run_until_parked();
    assert_eq!(expanded(&mut desk), Some(true));
}

fn opened(shop: &Shop, cx: &mut TestAppContext) -> WindowBounds {
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
        shell::open(machine(shop), cx);
    });
    cx.run_until_parked();
    let window = cx.windows()[0];
    window
        .update(cx, |_, window, _| window.window_bounds())
        .unwrap()
}

fn keep(shop: &Shop, screen: Option<String>) {
    let frame = Frame {
        area: Area {
            x: 40.,
            y: 60.,
            width: 900.,
            height: 700.,
        },
        maximized: false,
        screen,
    };
    machine(shop).frames.save(&frame).unwrap();
}

#[gpui_kit::test]
fn the_first_window_opens_centered_and_inside_the_screen(cx: &mut TestAppContext) {
    let shop = Shop::open("frame-first");
    let bounds = Bounds::new(point(px(320.), px(110.)), size(px(1280.), px(860.)));
    assert_eq!(opened(&shop, cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn the_window_opens_where_it_was_left(cx: &mut TestAppContext) {
    let shop = Shop::open("frame-back");
    let screen = cx.update(|cx| cx.primary_display().unwrap().uuid().unwrap());
    keep(&shop, Some(screen.to_string()));
    let bounds = Bounds::new(point(px(40.), px(60.)), size(px(900.), px(700.)));
    assert_eq!(opened(&shop, cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn a_window_left_on_a_screen_that_is_gone_opens_as_the_first(cx: &mut TestAppContext) {
    let shop = Shop::open("frame-gone");
    keep(&shop, Some("gone".to_owned()));
    let bounds = Bounds::new(point(px(320.), px(110.)), size(px(1280.), px(860.)));
    assert_eq!(opened(&shop, cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn the_window_keeps_its_size_once_it_rests(cx: &mut TestAppContext) {
    let shop = Shop::open("frame-rest");
    let bench = open(&shop, cx);
    bench.cx.simulate_resize(size(px(1000.), px(640.)));
    bench.cx.simulate_resize(size(px(1010.), px(650.)));
    assert_eq!(machine(&shop).frames.load(), None);
    bench.cx.executor().advance_clock(Duration::from_secs(1));
    bench.cx.run_until_parked();
    let frame = machine(&shop).frames.load().unwrap();
    assert_eq!((frame.area.width, frame.area.height), (1010., 650.));
    assert!(!frame.maximized);
}
