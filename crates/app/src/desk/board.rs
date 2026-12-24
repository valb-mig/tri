use std::cmp::Reverse;
use std::collections::HashSet;
use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tri_core::entry::{Entry, Verdict};
use tri_core::removal::Order;
use tri_core::tree;
use tri_core::weight::Weight;

use super::Desk;
use super::farewell::Kind;
use crate::theme::{self, palette};
use crate::ui::{self, Glyph, branch, tint};
use crate::words::{ago, barrier, drift, many, meaning, now, situation, size, title};

const STRAY: &str =
    "Tem arquivos ignorados pelo git, como .env, que são apagados junto. Abra para ver quais.";
const EDGE: Pixels = px(32.);
const ROOMY: Pixels = px(860.);
const SNUG: Pixels = px(620.);
const WHEN: f32 = 96.;
const HEAVY: f32 = 104.;
const SAID: f32 = 232.;
const PICK: f32 = 32.;
const ROW: f32 = 60.;
const LOCKED: f32 = 0.35;
const CHOSEN: f32 = 0.1;

impl Desk {
    pub fn board(&self, cx: &mut Context<Self>) -> AnyElement {
        let repos = self.entries.iter().map(|entry| &entry.repo);
        let repos: HashSet<_> = repos.collect();
        let count = match (self.entries.is_empty(), self.read) {
            (true, None) => "Procurando worktrees…".to_owned(),
            (true, _) => "Nenhuma worktree encontrada".to_owned(),
            _ => {
                let mut text = format!(
                    "{} em {}",
                    many(self.entries.len(), "worktree"),
                    many(repos.len(), "repo")
                );
                if self.weighed {
                    text.push_str(&format!(", {}", size(self.total())));
                }
                text
            }
        };
        let groups = Verdict::ALL.map(|verdict| self.group(verdict, cx));
        let body = div()
            .flex()
            .flex_col()
            .gap_8()
            .px(EDGE)
            .pt_8()
            .pb_12()
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_4()
                    .child(
                        div().child(heading("Worktrees")).child(
                            div().text_color(rgb(palette().faded)).child(count),
                        ),
                    )
                    .when(!self.entries.is_empty(), |this| {
                        this.child(
                            Button::new("fetch")
                                .outline()
                                .icon(Icon::from(Glyph::Refresh))
                                .label("Rodar git fetch")
                                .loading(self.fetching.is_some())
                                .tooltip("Atualiza o que o git sabe do remoto, em todos os repos da lista")
                                .on_click(cx.listener(|desk, _, _, cx| desk.fetch(cx))),
                        )
                    }),
            )
            .children(groups.into_iter().flatten());
        div()
            .id("board")
            .size_full()
            .overflow_y_scrollbar()
            .child(ui::enter("board-in", point(px(0.), px(8.)), body))
            .into_any_element()
    }

    fn group(&self, verdict: Verdict, cx: &mut Context<Self>) -> Option<Div> {
        let mut entries: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| entry.verdict() == verdict)
            .collect();
        if entries.is_empty() {
            return None;
        }
        entries.sort_by_key(|entry| Reverse(entry.weight.total));
        let weight: Weight = entries.iter().map(|entry| entry.weight).sum();
        let mut count = many(entries.len(), "worktree");
        match verdict {
            _ if !self.weighed => {}
            Verdict::Gone => {}
            Verdict::Safe => count.push_str(&format!(", libera {}", size(weight.freed()))),
            _ => count.push_str(&format!(", {}", size(weight.total))),
        }
        let open: Vec<PathBuf> = entries
            .iter()
            .filter(|entry| Order::default().block(entry).is_none())
            .map(|entry| entry.tree.path.clone())
            .collect();
        let picked = open.iter().filter(|path| self.chosen.contains(*path));
        let picked = picked.count();
        let whole = !open.is_empty() && verdict != Verdict::Here;
        let every = whole.then(|| {
            let all = picked == open.len();
            Checkbox::new(title(verdict))
                .checked(all)
                .indeterminate(picked > 0 && !all)
                .accessibility_label(format!("Selecionar todas em {}", title(verdict)))
                .tooltip("Selecionar todas deste grupo")
                .on_change(cx.listener(move |desk, _: &bool, _, cx| {
                    desk.choose(&open, !all, cx);
                }))
        });
        let head = div()
            .flex()
            .items_start()
            .pb_2()
            .border_b_1()
            .border_color(rgb(palette().line))
            .child(div().flex_none().w(px(PICK)).pt(px(4.)).children(every))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(theme::size(17.))
                                    .font_semibold()
                                    .child(title(verdict)),
                            )
                            .child(div().text_color(rgb(palette().faded)).child(count)),
                    )
                    .child(
                        div()
                            .text_size(theme::size(13.))
                            .text_color(rgb(palette().faded))
                            .child(meaning(verdict)),
                    ),
            );
        let heaviest = self
            .entries
            .iter()
            .map(|entry| entry.weight.total)
            .max()
            .unwrap_or(0);
        let rows = entries
            .into_iter()
            .map(|entry| self.line(entry, heaviest, cx).into_any_element())
            .collect::<Vec<_>>();
        Some(div().flex().flex_col().child(head).children(rows))
    }

    fn pick(&self, entry: &Entry, chosen: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let path = entry.tree.path.clone();
        let block = Order::default().block(entry);
        let name = tree::name(&path);
        let key = path.display().to_string();
        let open = block.is_none();
        let near = path.clone();
        div()
            .id(SharedString::from(format!("near {key}")))
            .flex()
            .flex_none()
            .items_center()
            .w(px(PICK))
            .h(theme::size(ROW))
            .mr(px(-24.))
            .cursor_default()
            .on_click(cx.listener(move |desk, _, _, cx| {
                cx.stop_propagation();
                if open {
                    desk.choose(std::slice::from_ref(&near), !chosen, cx);
                }
            }))
            .child(
                Checkbox::new(SharedString::from(format!("pick {key}")))
                    .checked(chosen)
                    .disabled(!open)
                    .when(!open, |this| this.opacity(LOCKED))
                    .accessibility_label(format!("Selecionar {name}"))
                    .when_some(block, |this, block| {
                        this.tooltip(format!("{name} {}", barrier(&block)))
                    })
                    .on_change(cx.listener(move |desk, on: &bool, _, cx| {
                        cx.stop_propagation();
                        desk.choose(std::slice::from_ref(&path), *on, cx);
                    })),
            )
    }

    pub fn tray(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut chosen: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| self.chosen.contains(&entry.tree.path))
            .collect();
        if chosen.is_empty() {
            return None;
        }
        chosen.sort_by_key(|entry| Reverse(entry.weight.total));
        let paths: Vec<PathBuf> = chosen.iter().map(|one| one.tree.path.clone()).collect();
        let freed: u64 = chosen.iter().map(|one| one.weight.freed()).sum();
        let said = match chosen.len() {
            1 => "1 worktree selecionada".to_owned(),
            count => format!("{count} worktrees selecionadas"),
        };
        let gain = if self.weighed {
            format!("Libera {}", size(freed))
        } else {
            "Medindo…".to_owned()
        };
        let tray = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .px(EDGE)
            .py_3()
            .border_t_1()
            .border_color(rgb(palette().line))
            .bg(rgb(palette().hover_soft))
            .child(
                div()
                    .flex_none()
                    .text_size(theme::size(17.))
                    .font_semibold()
                    .child(gain),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(palette().faded))
                    .child(said),
            )
            .child(
                Button::new("clear")
                    .ghost()
                    .label("Desmarcar")
                    .on_click(cx.listener(|desk, _, _, cx| {
                        desk.chosen.clear();
                        cx.notify();
                    })),
            )
            .child(
                Button::new("remove-chosen")
                    .danger()
                    .icon(Icon::from(Glyph::Trash))
                    .label(format!("Apagar {}", chosen.len()))
                    .on_click(cx.listener(move |desk, _, window, cx| {
                        desk.part(Kind::Remove, &paths, window, cx)
                    })),
            );
        Some(ui::enter("tray-in", point(px(0.), px(16.)), tray))
    }

    fn line(
        &self,
        entry: &Entry,
        heaviest: u64,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let wide = self.room.width >= ROOMY;
        let snug = self.room.width < SNUG;
        let path = entry.tree.path.clone();
        let verdict = entry.verdict();
        let standing = entry.standing.as_ref();
        let color = match (verdict, standing) {
            (Verdict::Safe, Some(standing)) if !standing.landed => palette().graphite,
            (verdict, _) => tint(verdict),
        };
        let when = standing.map(|standing| ago(standing.touched, now()));
        let two = |above: Div, below: String| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(above.truncate())
                .child(
                    div()
                        .truncate()
                        .text_size(theme::size(13.))
                        .text_color(rgb(palette().faded))
                        .child(below),
                )
        };
        let name = div()
            .text_size(theme::size(15.))
            .font_semibold()
            .child(tree::name(&path));
        let stray = verdict == Verdict::Safe && !entry.stray.is_empty();
        let below = standing.map_or_else(String::new, drift);
        let id = SharedString::from(format!("line {}", path.display()));
        let chosen = self.chosen.contains(&path);
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(if wide { px(24.) } else { px(16.) })
            .min_h(theme::size(ROW))
            .mx(px(-12.))
            .px_3()
            .rounded(px(6.))
            .border_b_1()
            .border_color(rgb(palette().desk))
            .cursor_pointer()
            .map(|this| {
                if chosen {
                    this.bg(rgb(palette().pencil).alpha(CHOSEN))
                } else {
                    this.hover(|style| style.bg(rgb(palette().hover_soft)))
                }
            })
            .child(self.pick(entry, chosen, cx))
            .child(two(name, tree::name(&entry.repo)))
            .when(wide, |this| {
                this.child(match standing {
                    Some(standing) => branch::small(standing).into_any_element(),
                    None => div().w(px(branch::WIDTH)).into_any_element(),
                })
            })
            .child(
                two(
                    div()
                        .font_medium()
                        .text_color(rgb(color))
                        .child(situation(entry)),
                    below,
                )
                .when(wide, |this| this.min_w(theme::size(SAID))),
            )
            .child(
                div()
                    .id("stray")
                    .flex_none()
                    .w(theme::size(16.))
                    .when(stray, |this| {
                        this.text_color(rgb(palette().here))
                            .child(Icon::from(Glyph::Alert).size(theme::size(15.)))
                            .tooltip(|window, cx| Tooltip::new(STRAY).build(window, cx))
                    }),
            )
            .when(!snug, |this| {
                this.child(
                    div()
                        .flex_none()
                        .w(theme::size(WHEN))
                        .text_color(rgb(palette().graphite))
                        .children(when),
                )
            })
            .child(weight(entry, heaviest))
            .on_click(cx.listener(move |desk, _, _, cx| desk.visit(&path, cx)))
    }
}

pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::size(30.))
        .font_bold()
        .line_height(theme::size(36.))
        .child(text.into())
}

fn weight(entry: &Entry, heaviest: u64) -> Div {
    let weight = entry.weight;
    let known = weight.total > 0;
    let part = |bytes: u64| relative(bytes as f32 / heaviest.max(1) as f32);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_end()
        .gap(px(6.))
        .w(theme::size(HEAVY))
        .when(!entry.tree.gone, |this| {
            this.font_semibold()
                .child(if known {
                    size(weight.total)
                } else {
                    "medindo…".to_owned()
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(rgb(palette().desk))
                        .when(known, |this| {
                            this.child(
                                div()
                                    .h_full()
                                    .w(part(weight.build))
                                    .bg(rgb(palette().outline).alpha(0.55)),
                            )
                            .child(
                                div()
                                    .h_full()
                                    .min_w(px(2.))
                                    .w(part(weight.total - weight.build))
                                    .bg(rgb(palette().graphite)),
                            )
                        }),
                )
        })
}
