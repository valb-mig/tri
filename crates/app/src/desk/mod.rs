mod board;
mod farewell;
mod page;
mod sidebar;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    Icon, Root, Sizable as _, StyledExt as _, TITLE_BAR_HEIGHT, TitleBar, WindowExt as _,
    window_corner_radii, window_paddings,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tri_core::entry::Entry;
use tri_core::port::{Disk as _, Git as _};
use tri_core::removal::Order;
use tri_core::spread::spread;
use tri_core::survey::Spot;
use tri_core::tree;
use tri_infra::git::Cli;

use crate::machine::Machine;
use crate::theme::{self, palette};
use crate::ui::{self, Glyph};
use crate::words::{GITLESS, now};
use farewell::{Farewell, Kind};
use page::Page;

const CONTEXT: &str = "Desk";
const BAR: f32 = 34.;
const SIDEBAR: Pixels = px(296.);
const NARROW: Pixels = px(860.);
const STALE: u64 = 30;
const DIALOG: Pixels = px(520.);

actions!(desk, [Reload, Home, ToggleSidebar, Quit]);

pub fn bind(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| {
        for window in cx.windows() {
            window
                .update(cx, |_, window, _| window.remove_window())
                .ok();
        }
    });
    cx.bind_keys([
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-r", Reload, Some(CONTEXT)),
        KeyBinding::new("f5", Reload, Some(CONTEXT)),
        KeyBinding::new("escape", Home, Some(CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidebar, Some(CONTEXT)),
    ]);
}

#[derive(Default)]
struct Working(usize);

impl Global for Working {}

pub fn rest(cx: &mut App) {
    if cx.windows().is_empty() && cx.default_global::<Working>().0 == 0 {
        cx.quit();
    }
}

pub fn open(cx: &mut App) {
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("tri".into()),
            ..TitleBar::title_bar_options()
        }),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("tri".into()),
        window_background: WindowBackgroundAppearance::Blurred,
        window_min_size: Some(size(px(480.), px(400.))),
        ..TitleBar::window_options()
    };
    cx.open_window(options, |window, cx| {
        let desk = cx.new(|cx| Desk::new(Machine::here(), window, cx));
        cx.new(|cx| Root::new(desk, window, cx).bg(transparent_black()))
    })
    .detach_and_log_err(cx);
}

pub struct Desk {
    machine: Machine,
    entries: Vec<Entry>,
    read: Option<u64>,
    weighed: bool,
    loading: Option<Task<()>>,
    fetching: Option<Task<()>>,
    notice: Option<String>,
    page: Option<Page>,
    chosen: HashSet<PathBuf>,
    folded: HashSet<PathBuf>,
    sidebar: bool,
    room: Size<Pixels>,
    focus: FocusHandle,
}

impl Desk {
    pub fn new(machine: Machine, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| theme::dress(cx))
            .detach();
        cx.observe_window_activation(window, |desk, window, cx| {
            let old = desk.read.is_some_and(|read| now() > read + STALE);
            if window.is_window_active() && old {
                desk.load(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut desk = Self {
            machine,
            entries: Vec::new(),
            read: None,
            weighed: false,
            loading: None,
            fetching: None,
            notice: None,
            page: None,
            chosen: HashSet::new(),
            folded: HashSet::new(),
            sidebar: true,
            room: Size::default(),
            focus,
        };
        desk.load(cx);
        desk
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        let machine = self.machine.clone();
        let glance = cx.background_spawn(async move {
            if !Cli.found() {
                return (Vec::new(), Some(GITLESS.to_owned()));
            }
            let survey = machine.survey();
            let found = survey.spots(&machine.home.repos());
            let failed: Vec<String> = found
                .failed
                .iter()
                .map(|(repo, error)| format!("{}: {error}", repo.display()))
                .collect();
            let notice = (!failed.is_empty())
                .then(|| format!("Não foi possível ler estes repos: {}", failed.join("; ")));
            (survey.glance(&found.items), notice)
        });
        let machine = self.machine.clone();
        self.loading = Some(cx.spawn(async move |desk, cx| {
            let (entries, notice) = glance.await;
            let mut weighing = entries.clone();
            let shown = desk.update(cx, |desk, cx| desk.glanced(entries, notice, cx));
            if shown.is_err() {
                return;
            }
            let weigh = cx.background_spawn(async move {
                machine.survey().weigh(&mut weighing);
                weighing
            });
            let entries = weigh.await;
            desk.update(cx, |desk, cx| {
                desk.entries = entries;
                desk.weighed = true;
                desk.read = Some(now());
                desk.loading = None;
                desk.reread(cx);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn glanced(&mut self, mut entries: Vec<Entry>, notice: Option<String>, cx: &mut Context<Self>) {
        for entry in &mut entries {
            if let Some(old) = self.entry(&entry.tree.path) {
                entry.weight = old.weight;
                entry.stray.clone_from(&old.stray);
            }
        }
        self.entries = entries;
        let open = self.entries.iter();
        let open = open.filter(|entry| Order::default().block(entry).is_none());
        let open: HashSet<&PathBuf> = open.map(|entry| &entry.tree.path).collect();
        self.chosen.retain(|path| open.contains(path));
        self.notice = notice;
        if self.page.is_some() && self.shown().is_none() {
            self.page = None;
        }
        cx.notify();
    }

    fn fetch(&mut self, cx: &mut Context<Self>) {
        let mut repos: Vec<PathBuf> = self
            .entries
            .iter()
            .map(|entry| entry.repo.clone())
            .collect();
        repos.sort_unstable();
        repos.dedup();
        let fetched = cx.background_spawn(async move {
            let results = spread(&repos, |repo| Cli.fetch(repo));
            repos
                .iter()
                .zip(results)
                .filter_map(|(repo, result)| Some((tree::name(repo), result.err()?.to_string())))
                .collect::<Vec<_>>()
        });
        self.fetching = Some(cx.spawn(async move |desk, cx| {
            let failed = fetched.await;
            desk.update(cx, |desk, cx| {
                desk.fetching = None;
                desk.load(cx);
                desk.notice = (!failed.is_empty()).then(|| {
                    let names: Vec<String> = failed.into_iter().map(|(repo, _)| repo).collect();
                    format!("git fetch falhou em: {}", names.join(", "))
                });
            })
            .ok();
        }));
        cx.notify();
    }

    fn entry(&self, path: &Path) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.tree.path == path)
    }

    fn shown(&self) -> Option<&Entry> {
        self.entry(&self.page.as_ref()?.path)
    }

    fn total(&self) -> u64 {
        self.entries.iter().map(|entry| entry.weight.total).sum()
    }

    fn choose(&mut self, paths: &[PathBuf], on: bool, cx: &mut Context<Self>) {
        for path in paths {
            if on {
                self.chosen.insert(path.clone());
            } else {
                self.chosen.remove(path);
            }
        }
        cx.notify();
    }

    fn fold(&mut self, repo: &Path, cx: &mut Context<Self>) {
        if !self.folded.remove(repo) {
            self.folded.insert(repo.to_owned());
        }
        cx.notify();
    }

    fn back(&mut self, cx: &mut Context<Self>) {
        if self.page.is_none() {
            self.chosen.clear();
        }
        self.home(cx);
    }

    fn home(&mut self, cx: &mut Context<Self>) {
        self.page = None;
        cx.notify();
    }

    fn part(&mut self, kind: Kind, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        let spots: Vec<Spot> = paths
            .iter()
            .filter_map(|path| self.entry(path))
            .map(|entry| Spot {
                repo: entry.repo.clone(),
                tree: entry.tree.clone(),
            })
            .collect();
        let desk = cx.weak_entity();
        let farewell = cx.new(|cx| Farewell::new(kind, self.machine.clone(), spots, desk, cx));
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .centered()
                .w(DIALOG)
                .close_button(false)
                .child(farewell.clone())
        });
    }

    fn trail(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let part = |glyph: Glyph, text: String| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(Icon::from(glyph).size(theme::size(14.)))
                .child(text)
        };
        let shown = self.shown();
        div()
            .flex()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .text_size(theme::size(13.))
            .font_medium()
            .text_color(rgb(palette().faded))
            .child(
                part(Glyph::All, "Todas".to_owned())
                    .id("trail")
                    .cursor_pointer()
                    .hover(|style| style.text_color(rgb(palette().ink)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|desk, _, _, cx| desk.home(cx))),
            )
            .when_some(shown, |this, entry| {
                let split = || div().text_color(rgb(palette().line)).child("/");
                this.child(split())
                    .child(part(Glyph::Repo, tree::name(&entry.repo)))
                    .child(split())
                    .child(
                        part(Glyph::Tree, tree::name(&entry.tree.path))
                            .text_color(rgb(palette().graphite)),
                    )
            })
    }
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = theme::pixels(BAR, cx).max(TITLE_BAR_HEIGHT);
        let view = window.viewport_size();
        let frame = window_paddings(window);
        let width = view.width - frame.left - frame.right;
        let sidebar = self.sidebar && width >= NARROW;
        self.room = size(
            width - if sidebar { SIDEBAR } else { px(0.) },
            view.height - frame.top - frame.bottom - bar,
        );
        let corners = window_corner_radii(window, cx);
        let content = match self.shown().cloned() {
            Some(entry) => self.page(&entry, cx),
            None => self.board(cx),
        };
        let tray = match self.page {
            Some(_) => None,
            None => self.tray(cx),
        };
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|desk, _: &Reload, _, cx| desk.load(cx)))
            .on_action(cx.listener(|desk, _: &Home, _, cx| desk.back(cx)))
            .on_action(cx.listener(|desk, _: &ToggleSidebar, _, cx| {
                desk.sidebar = !desk.sidebar;
                cx.notify();
            }))
            .flex()
            .size_full()
            .text_color(rgb(palette().ink))
            .font(theme::font(theme::TEXT, FontWeight::NORMAL))
            .text_size(theme::size(14.))
            .when(sidebar, |this| {
                let body = div().h_full().flex_none().child(self.sidebar(corners, cx));
                this.child(ui::enter("sidebar-in", point(px(-24.), px(0.)), body))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .bg(rgb(palette().paper))
                    .rounded_r(corners.top_right)
                    .overflow_hidden()
                    .when(!sidebar, |this| this.rounded_l(corners.top_left))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .child(
                                div().flex_1().min_w_0().child(
                                    TitleBar::new()
                                        .h(bar)
                                        .window_controls(!cfg!(windows))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_1()
                                                .min_w_0()
                                                .items_center()
                                                .gap_3()
                                                .when(width >= NARROW, |this| {
                                                    this.child(
                                                        Button::new("fold")
                                                            .ghost()
                                                            .xsmall()
                                                            .icon(Icon::from(Glyph::Sidebar))
                                                            .tooltip(
                                                                "Mostrar ou esconder a lateral",
                                                            )
                                                            .on_click(cx.listener(
                                                                |desk, _, _, cx| {
                                                                    desk.sidebar = !desk.sidebar;
                                                                    cx.notify();
                                                                },
                                                            )),
                                                    )
                                                })
                                                .child(self.trail(cx)),
                                        ),
                                ),
                            )
                            .when(cfg!(windows), |this| this.child(ui::controls(bar, window))),
                    )
                    .children(self.notice.clone().map(|notice| {
                        div()
                            .px_4()
                            .py_2()
                            .bg(rgb(palette().here_soft))
                            .text_size(theme::size(13.))
                            .child(notice)
                    }))
                    .child(div().flex_1().min_h_0().child(content))
                    .children(tray),
            )
    }
}
