use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, StyledExt as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tri_core::entry::Entry;
use tri_core::removal::{Block, Order};
use tri_core::stray::gather;
use tri_core::survey::Spot;
use tri_core::tree;
use tri_core::weight::Weight;

use super::{Desk, Working, rest};
use crate::machine::Machine;
use crate::theme::{self, palette};
use crate::words::{barrier, loss, many, reason, shared, situation, size, trouble, upper};

const TALLEST: Pixels = px(360.);
const STRAYS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Remove,
    Clean,
}

enum Stage {
    Reading,
    Asking,
    Working(usize),
    Ended(Vec<String>),
}

struct Item {
    entry: Entry,
    builds: Vec<(PathBuf, Weight)>,
    chosen: bool,
}

pub struct Farewell {
    kind: Kind,
    machine: Machine,
    desk: WeakEntity<Desk>,
    items: Vec<Item>,
    branch: bool,
    stage: Stage,
}

impl Farewell {
    pub fn new(
        kind: Kind,
        machine: Machine,
        spots: Vec<Spot>,
        desk: WeakEntity<Desk>,
        cx: &mut Context<Self>,
    ) -> Self {
        let reader = machine.clone();
        let several = spots.len() > 1;
        let read = cx.background_spawn(async move {
            let survey = reader.survey();
            let entries = survey.entries(&spots);
            entries
                .into_iter()
                .map(|entry| Item {
                    builds: match entry.tree.gone {
                        true => Vec::new(),
                        false if several => Vec::new(),
                        false => survey.heavy(&entry.tree.path),
                    },
                    chosen: !several || Order::default().block(&entry).is_none(),
                    entry,
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |farewell, cx| {
            let items = read.await;
            farewell
                .update(cx, |farewell, cx| {
                    farewell.items = items;
                    farewell.stage = Stage::Asking;
                    cx.notify();
                })
                .ok();
        })
        .detach();
        Self {
            kind,
            machine,
            desk,
            items: Vec::new(),
            branch: false,
            stage: Stage::Reading,
        }
    }

    fn order(&self, lose: bool) -> Order {
        Order {
            lose,
            branch: self.branch,
        }
    }

    fn chosen(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| item.chosen)
    }

    fn remove(&mut self, lose: bool, cx: &mut Context<Self>) {
        let order = self.order(lose);
        let entries: Vec<Entry> = self.chosen().map(|item| item.entry.clone()).collect();
        let (machine, desk) = (self.machine.clone(), self.desk.clone());
        self.stage = Stage::Working(0);
        cx.default_global::<Working>().0 += 1;
        cx.notify();
        cx.spawn(async move |farewell, cx| {
            let mut failed = Vec::new();
            for (index, entry) in entries.into_iter().enumerate() {
                let machine = machine.clone();
                let name = tree::name(&entry.tree.path);
                let done = cx
                    .background_spawn(async move { machine.survey().remove(&entry, order) })
                    .await;
                if let Err(why) = done {
                    failed.push(format!("{name} {}", trouble(&why)));
                }
                farewell
                    .update(cx, |farewell, cx| {
                        farewell.stage = Stage::Working(index + 1);
                        cx.notify();
                    })
                    .ok();
            }
            finish(&farewell, &desk, failed, cx);
        })
        .detach();
    }

    fn clean(&mut self, cx: &mut Context<Self>) {
        let jobs: Vec<(Entry, Vec<PathBuf>)> = self
            .chosen()
            .map(|item| {
                let paths = item.builds.iter().map(|(path, _)| path.clone());
                (item.entry.clone(), paths.collect())
            })
            .collect();
        let (machine, desk) = (self.machine.clone(), self.desk.clone());
        self.stage = Stage::Working(0);
        cx.default_global::<Working>().0 += 1;
        cx.notify();
        cx.spawn(async move |farewell, cx| {
            let cleaned = cx.background_spawn(async move {
                let survey = machine.survey();
                jobs.iter()
                    .flat_map(|(entry, paths)| survey.clean(entry, paths))
                    .map(|(path, error)| format!("{} não foi apagada: {error}", path.display()))
                    .collect()
            });
            let failed = cleaned.await;
            finish(&farewell, &desk, failed, cx);
        })
        .detach();
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        match &self.stage {
            Stage::Reading => div().child(faded("Conferindo o estado atual…")),
            Stage::Working(done) => div().child(faded(match (self.kind, self.chosen().count()) {
                (Kind::Remove, count) if count > 1 => format!("Apagando, {done} de {count}…"),
                _ => "Apagando…".to_owned(),
            })),
            Stage::Ended(failed) if failed.is_empty() => div(),
            Stage::Ended(failed) => div()
                .flex()
                .flex_col()
                .gap_2()
                .children(failed.iter().map(|text| div().child(text.clone()))),
            Stage::Asking => match (self.kind, self.items.as_slice()) {
                (Kind::Clean, items) => div().children(items.first().map(cleaning)),
                (Kind::Remove, [item]) => self.single(item, cx),
                (Kind::Remove, items) => self.several(items),
            },
        }
    }

    fn single(&self, item: &Item, cx: &mut Context<Self>) -> Div {
        let entry = &item.entry;
        let order = self.order(false);
        let block = order.block(entry);
        let lost = loss(entry, order);
        let strays = gather(&entry.stray);
        let more = strays.len().saturating_sub(STRAYS);
        let standing = entry.standing.as_ref();
        let alone = standing.map_or(0, |standing| standing.alone);
        let branch = entry.tree.branch.clone();
        let base = standing.and_then(|standing| standing.base.clone());
        let droppable = alone == 0 && standing.is_some() && branch != base;
        let hard = matches!(block, Some(Block::Locked | Block::Busy(_)));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().child(match &block {
                Some(block) => upper(&format!("A worktree {}", barrier(block))),
                None => upper(&reason(entry)),
            }))
            .when(!lost.is_empty() && !hard, |this| {
                this.child(
                    note(palette().loss_soft)
                        .child(strong("Você vai perder"))
                        .children(lost.into_iter().map(|text| div().child(text))),
                )
            })
            .when(alone > 0 && !hard, |this| {
                this.children(
                    branch.as_ref().map(|branch| {
                        div().child(format!("Os commits continuam no branch {branch}."))
                    }),
                )
            })
            .when(!strays.is_empty() && !hard, |this| {
                this.child(
                    note(palette().desk)
                        .child(strong("Vão ser apagados junto, sem cópia no repositório"))
                        .children(strays.iter().take(STRAYS).map(|stray| {
                            let inner = stray.path.strip_prefix(&entry.tree.path);
                            let name = inner.unwrap_or(&stray.path).display().to_string();
                            code(match stray.count {
                                1 => name,
                                count => format!("{name} ({})", many(count, "arquivo")),
                            })
                        }))
                        .when(more > 0, |this| {
                            this.child(faded(format!("e mais {}", many(more, "item"))))
                        }),
                )
            })
            .children(shared(entry.weight).map(faded))
            .when(droppable && !hard, |this| {
                this.children(branch.map(|branch| {
                    Checkbox::new("branch")
                        .label(format!("Apagar também o branch local {branch}"))
                        .checked(self.branch)
                        .on_change(cx.listener(|farewell, on: &bool, _, cx| {
                            farewell.branch = *on;
                            cx.notify();
                        }))
                }))
            })
    }

    fn several(&self, items: &[Item]) -> Div {
        let rows = items.iter().map(|item| {
            let entry = &item.entry;
            let strays = gather(&entry.stray);
            let more = strays.len().saturating_sub(STRAYS);
            let below = match self.order(false).block(entry) {
                Some(block) => format!("Vai ficar: {}", barrier(&block)),
                None => format!("{}, {}", tree::name(&entry.repo), situation(entry)),
            };
            div()
                .flex()
                .items_start()
                .gap_3()
                .py_2()
                .border_b_1()
                .border_color(rgb(palette().desk))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .font_semibold()
                                .child(tree::name(&entry.tree.path)),
                        )
                        .child(faded(below).truncate())
                        .when(item.chosen && !strays.is_empty(), |this| {
                            let names = strays.iter().take(STRAYS).map(|stray| {
                                let inner = stray.path.strip_prefix(&entry.tree.path);
                                inner.unwrap_or(&stray.path).display().to_string()
                            });
                            let mut names = names.collect::<Vec<_>>().join(", ");
                            if more > 0 {
                                names.push_str(&format!(" e mais {}", many(more, "item")));
                            }
                            this.child(
                                div()
                                    .text_size(theme::size(13.))
                                    .text_color(rgb(palette().here))
                                    .child(format!("Ignorados pelo git: {names}")),
                            )
                        }),
                )
                .when(!entry.tree.gone, |this| {
                    this.child(div().flex_none().child(size(entry.weight.freed())))
                })
        });
        let stray = items
            .iter()
            .any(|item| item.chosen && !item.entry.stray.is_empty());
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(if stray {
                "Os branches ficam. Os arquivos ignorados pelo git não têm cópia no repositório e são apagados junto."
            } else {
                "Os branches ficam."
            })
            .child(
                div()
                    .id("items")
                    .max_h(TALLEST)
                    .overflow_y_scrollbar()
                    .child(div().pr_4().children(rows)),
            )
    }

    fn title(&self) -> String {
        let name = self
            .items
            .first()
            .map(|item| tree::name(&item.entry.tree.path))
            .unwrap_or_default();
        match (&self.stage, self.kind, self.items.len()) {
            (Stage::Ended(failed), _, _) if !failed.is_empty() => {
                "Algumas coisas não foram apagadas".to_owned()
            }
            (_, Kind::Remove, 0) => "Apagar worktree".to_owned(),
            (_, Kind::Clean, 0) => "Liberar espaço".to_owned(),
            (_, Kind::Clean, _) => format!("Liberar espaço em {name}"),
            (_, Kind::Remove, 1) if self.items[0].entry.tree.gone => {
                format!("Limpar {name} do git")
            }
            (_, Kind::Remove, 1) => format!("Apagar {name}?"),
            (_, Kind::Remove, count) => format!("Apagar {count} worktrees?"),
        }
    }

    fn foot(&self, cx: &mut Context<Self>) -> Div {
        let row = div().flex().flex_wrap().justify_end().gap_2();
        let close = |label: &'static str| {
            Button::new("close")
                .ghost()
                .label(label)
                .on_click(|_, window, cx| window.close_dialog(cx))
        };
        match &self.stage {
            Stage::Working(_) => row,
            Stage::Reading => row.child(close("Cancelar")),
            Stage::Ended(_) => row.child(close("Fechar")),
            Stage::Asking => {
                let order = self.order(false);
                let blocks: Vec<Block> = self
                    .chosen()
                    .filter_map(|item| order.block(&item.entry))
                    .collect();
                let count = self.chosen().count();
                let freed = self.freed();
                if self.kind == Kind::Clean {
                    let label = format!("Liberar {}", size(freed));
                    return row.child(close("Cancelar")).child(
                        Button::new("clean-now")
                            .primary()
                            .label(label)
                            .on_click(cx.listener(|farewell, _, _, cx| farewell.clean(cx))),
                    );
                }
                match (self.items.as_slice(), blocks.first()) {
                    ([_], Some(Block::Locked | Block::Busy(_) | Block::Base(_))) => {
                        row.child(close("Fechar"))
                    }
                    ([item], Some(_)) => {
                        let builds: Weight = item.builds.iter().map(|(_, weight)| *weight).sum();
                        row.child(close("Cancelar"))
                            .child(
                                Button::new("lose")
                                    .outline()
                                    .label("Apagar mesmo assim")
                                    .text_color(rgb(palette().loss))
                                    .on_click(
                                        cx.listener(|farewell, _, _, cx| farewell.remove(true, cx)),
                                    ),
                            )
                            .when(builds.freed() > 0, |this| {
                                let label = format!("Só liberar {}", size(builds.freed()));
                                this.child(Button::new("instead").primary().label(label).on_click(
                                    cx.listener(|farewell, _, _, cx| {
                                        farewell.kind = Kind::Clean;
                                        cx.notify();
                                    }),
                                ))
                            })
                    }
                    _ => {
                        let gone = self.items.iter().all(|item| item.entry.tree.gone);
                        let label = match (gone, count) {
                            (true, _) => "Limpar".to_owned(),
                            (_, 0 | 1) => format!("Apagar e liberar {}", size(freed)),
                            _ => format!("Apagar {count} e liberar {}", size(freed)),
                        };
                        row.child(close("Cancelar")).child(
                            Button::new("remove-now")
                                .map(|this| if gone { this.primary() } else { this.danger() })
                                .label(label)
                                .disabled(count == 0)
                                .on_click(
                                    cx.listener(|farewell, _, _, cx| farewell.remove(false, cx)),
                                ),
                        )
                    }
                }
            }
        }
    }

    fn freed(&self) -> u64 {
        self.chosen()
            .map(|item| match self.kind {
                Kind::Remove => item.entry.weight.freed(),
                Kind::Clean => item.builds.iter().map(|(_, weight)| weight.freed()).sum(),
            })
            .sum()
    }
}

impl Render for Farewell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if matches!(&self.stage, Stage::Ended(failed) if failed.is_empty()) {
            window.defer(cx, |window, cx| window.close_dialog(cx));
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .text_size(theme::size(14.))
            .font(theme::font(theme::TEXT, FontWeight::NORMAL))
            .text_color(rgb(palette().graphite))
            .child(
                div()
                    .text_size(theme::size(17.))
                    .font_semibold()
                    .text_color(rgb(palette().ink))
                    .child(self.title()),
            )
            .child(self.body(cx))
            .child(self.foot(cx))
    }
}

fn finish(
    farewell: &WeakEntity<Farewell>,
    desk: &WeakEntity<Desk>,
    failed: Vec<String>,
    cx: &mut AsyncApp,
) {
    farewell
        .update(cx, |farewell, cx| {
            farewell.stage = Stage::Ended(failed);
            cx.notify();
        })
        .ok();
    desk.update(cx, |desk, cx| desk.load(cx)).ok();
    cx.update(|cx| {
        cx.default_global::<Working>().0 -= 1;
        rest(cx);
    });
}

fn cleaning(item: &Item) -> Div {
    let entry = &item.entry;
    let total: Weight = item.builds.iter().map(|(_, weight)| *weight).sum();
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child("Estas pastas dá para gerar de novo. O código não é alterado.")
        .child(
            note(palette().desk).children(item.builds.iter().map(|(path, weight)| {
                let inner = path.strip_prefix(&entry.tree.path).unwrap_or(path);
                div()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .child(code(inner.display().to_string()).min_w_0().truncate())
                    .child(div().flex_none().child(size(weight.total)))
            })),
        )
        .children(shared(total).map(faded))
        .when(!entry.users.is_empty(), |this| {
            this.child(note(palette().here_soft).child(format!(
                "Aberta em {}. Apagar agora pode causar erros nesses programas.",
                entry.users.join(", ")
            )))
        })
}

fn note(wash: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded(px(6.))
        .bg(rgb(wash))
}

fn strong(text: &'static str) -> Div {
    div()
        .font_semibold()
        .text_color(rgb(palette().ink))
        .child(text)
}

fn faded(text: impl Into<SharedString>) -> Div {
    div().text_color(rgb(palette().faded)).child(text.into())
}

fn code(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(theme::CODE)
        .text_size(theme::size(13.))
        .child(text.into())
}
