use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::diff::{Diff, DiffFile, DiffHunkSeparator, DiffMode, DiffState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tri_core::detail::{Change, Commit, Detail, Kind as Fate, Lines};
use tri_core::entry::{Entry, Verdict};
use tri_core::port::Git as _;
use tri_core::stray::gather;
use tri_core::tree;
use tri_core::weight::Weight;
use tri_infra::git::Cli;

use super::Desk;
use super::board::heading;
use super::farewell::Kind;
use crate::theme::{self, palette};
use crate::ui::{self, Glyph, branch, soft, tint};
use crate::words::{ago, drift, many, now, reason, shared, short, size, title, upper};

const EDGE: Pixels = px(32.);
const ASIDE: Pixels = px(272.);
const SPLIT: Pixels = px(48.);
const ROOMY: Pixels = px(840.);
const FILES: usize = 60;
const CODE: f32 = 12.5;
const LETTER: f32 = 0.6;
const GUTTER: f32 = 72.;
const PAD: f32 = 16.;
const TALLEST: Pixels = px(560.);
const SPLITTABLE: Pixels = px(700.);
const COMMITS: usize = 40;
const STRAYS: usize = 12;

pub struct Page {
    pub path: PathBuf,
    detail: Option<Result<Detail, String>>,
    patches: HashMap<PathBuf, Patch>,
    files: usize,
    reading: Option<Task<()>>,
}

#[cfg(test)]
impl Page {
    pub fn files_read(&self) -> Option<usize> {
        let detail = self.detail.as_ref()?.as_ref().ok()?;
        Some(detail.changes.len())
    }
}

enum Patch {
    Reading(#[allow(dead_code)] Task<()>),
    Ready(Entity<DiffState>, Rows),
    Failed(String),
}

enum Row {
    Same(usize),
    Pair(usize, usize),
}

struct Rows(Vec<Row>);

impl Rows {
    fn split(&self, columns: usize) -> usize {
        let lines = |length: usize| length.div_ceil(columns.max(1)).max(1);
        let rows = self.0.iter();
        rows.map(|row| match *row {
            Row::Same(length) => lines(length),
            Row::Pair(old, new) => lines(old).max(lines(new)),
        })
        .sum()
    }

    fn single(&self, columns: usize) -> usize {
        let lines = |length: usize| length.div_ceil(columns.max(1));
        let rows = self.0.iter();
        rows.map(|row| match *row {
            Row::Same(length) => lines(length),
            Row::Pair(old, new) => lines(old) + lines(new),
        })
        .sum()
    }
}

impl Desk {
    pub fn visit(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.page = Some(Page {
            path: path.to_owned(),
            detail: None,
            patches: HashMap::new(),
            files: FILES,
            reading: None,
        });
        if let Some(repo) = self.shown().map(|entry| entry.repo.clone()) {
            self.folded.remove(&repo);
        }
        self.reread(cx);
        cx.notify();
    }

    pub fn reread(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.shown().cloned() else {
            return;
        };
        let machine = self.machine.clone();
        let path = entry.tree.path.clone();
        let read = cx.background_spawn(async move {
            machine
                .survey()
                .detail(&entry)
                .map_err(|error| error.to_string())
        });
        let reading = cx.spawn(async move |desk, cx| {
            let detail = read.await;
            desk.update(cx, |desk, cx| {
                let page = desk.page.as_mut().filter(|page| page.path == path);
                if let Some(page) = page {
                    if page.detail.as_ref() != Some(&detail) {
                        page.patches.clear();
                    }
                    page.detail = Some(detail);
                    page.reading = None;
                    cx.notify();
                }
            })
            .ok();
        });
        if let Some(page) = &mut self.page {
            page.reading = Some(reading);
        }
    }

    fn unfold(&mut self, change: &Change, cx: &mut Context<Self>) {
        let root = self
            .shown()
            .and_then(|entry| Some(entry.standing.as_ref()?.root.clone()));
        let (Some(root), Some(page)) = (root, &mut self.page) else {
            return;
        };
        cx.notify();
        if page.patches.remove(&change.path).is_some() {
            return;
        }
        let (tree, asked) = (page.path.clone(), change.clone());
        let read = cx.background_spawn(async move {
            let patch = Cli
                .patch(&tree, &root, &asked)
                .map_err(|error| format!("O git respondeu: {error}"))?;
            let files = DiffFile::parse(&patch)
                .map_err(|error| format!("Não foi possível mostrar as linhas: {error}"))?;
            Ok::<_, String>((files, rows(&patch)))
        });
        let (tree, file) = (page.path.clone(), change.path.clone());
        let task = cx.spawn(async move |desk, cx| {
            let patch = read.await;
            desk.update(cx, |desk, cx| {
                let patch = match patch {
                    Ok((_, rows)) if rows.0.is_empty() => {
                        Patch::Failed("Arquivo binário ou sem linhas para mostrar.".to_owned())
                    }
                    Ok((files, rows)) => {
                        let state =
                            cx.new(|cx| DiffState::new(files, cx).with_mode(DiffMode::Split));
                        Patch::Ready(state, rows)
                    }
                    Err(error) => Patch::Failed(error),
                };
                let page = desk.page.as_mut().filter(|page| page.path == tree);
                if let Some(slot) = page.and_then(|page| page.patches.get_mut(&file)) {
                    *slot = patch;
                    cx.notify();
                }
            })
            .ok();
        });
        page.patches
            .insert(change.path.clone(), Patch::Reading(task));
    }

    pub fn page(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let full = self.room.width - EDGE * 2.;
        let wide = full >= ROOMY;
        let detail = self.page.as_ref().and_then(|page| page.detail.as_ref());
        let main = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_8()
            .child(self.answer(entry))
            .when_some(entry.standing.as_ref(), |this, standing| {
                this.child(branch::large(standing))
            })
            .child(facts(entry));
        let builds = match detail {
            Some(Ok(detail)) => detail.builds.as_slice(),
            _ => &[],
        };
        let aside = self
            .aside(entry, builds, cx)
            .when(wide, |this| this.w(ASIDE).flex_none());
        let body = div()
            .flex()
            .flex_col()
            .gap_8()
            .w(full)
            .ml(EDGE)
            .pt_8()
            .pb_12()
            .child(self.head(entry, cx))
            .child(
                div()
                    .flex()
                    .map(|this| {
                        if wide {
                            this.gap(SPLIT).items_start()
                        } else {
                            this.flex_col().gap_8()
                        }
                    })
                    .child(main)
                    .child(aside),
            )
            .map(|this| match detail {
                _ if entry.standing.is_none() => this,
                None => this.child(faded("Lendo mudanças e commits…")),
                Some(Err(error)) => this.child(faded(format!("O git respondeu: {error}"))),
                Some(Ok(detail)) => this
                    .child(self.changes(entry, detail, full, cx))
                    .child(commits(entry, &detail.commits)),
            });
        let id = SharedString::from(format!("page {}", entry.tree.path.display()));
        div()
            .id(id.clone())
            .size_full()
            .overflow_y_scrollbar()
            .child(ui::enter(id, point(px(0.), px(8.)), body))
            .into_any_element()
    }

    fn head(&self, entry: &Entry, cx: &mut Context<Self>) -> Div {
        let path = entry.tree.path.clone();
        let paths = [path.clone()];
        let gone = entry.tree.gone;
        let safe = entry.verdict() == Verdict::Safe;
        let label = match (gone, safe && self.weighed) {
            (true, _) => "Limpar do git".to_owned(),
            (_, true) => format!("Apagar e liberar {}", size(entry.weight.freed())),
            _ => "Apagar".to_owned(),
        };
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .min_w_0()
                    .child(heading(tree::name(&path)))
                    .child(code(short(&path, &self.machine.home.root))),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .when(!gone, |this| {
                        this.child(
                            Button::new("open")
                                .ghost()
                                .icon(Icon::from(Glyph::Folder))
                                .label("Abrir pasta")
                                .on_click(move |_, _, cx| cx.open_with_system(&path)),
                        )
                    })
                    .child(
                        Button::new("remove")
                            .map(|this| if safe { this.primary() } else { this.outline() })
                            .icon(Icon::from(Glyph::Trash))
                            .label(label)
                            .on_click(cx.listener(move |desk, _, window, cx| {
                                desk.part(Kind::Remove, &paths, window, cx)
                            })),
                    ),
            )
    }

    fn answer(&self, entry: &Entry) -> Div {
        let verdict = entry.verdict();
        let glyph = match verdict {
            Verdict::Safe => Glyph::Check,
            Verdict::Here | Verdict::Gone => Glyph::Alert,
            Verdict::Busy => Glyph::Tree,
        };
        div()
            .flex()
            .gap_3()
            .p_4()
            .rounded(px(10.))
            .bg(rgb(soft(verdict)))
            .child(
                Icon::from(glyph)
                    .size(theme::size(16.))
                    .mt(px(3.))
                    .text_color(rgb(tint(verdict))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(theme::size(17.))
                            .font_semibold()
                            .child(title(verdict)),
                    )
                    .child(
                        div()
                            .text_color(rgb(palette().graphite))
                            .child(upper(&reason(entry))),
                    ),
            )
    }

    fn changes(&self, entry: &Entry, detail: &Detail, full: Pixels, cx: &mut Context<Self>) -> Div {
        let base = entry.standing.as_ref().and_then(|one| one.base.as_deref());
        let name = match base {
            Some(base) => format!("Mudanças em relação à {base}"),
            None => "Mudanças sem commit".to_owned(),
        };
        let block = div().flex().flex_col().gap_3();
        if detail.changes.is_empty() {
            return block.child(topic(name)).child(faded("Nenhuma."));
        }
        let shown = self.page.as_ref().map_or(FILES, |page| page.files);
        let total = detail.changes.len();
        let rows = detail.changes.iter().take(shown).enumerate();
        let rows = rows
            .map(|(index, change)| self.file(index, change, full, cx).into_any_element())
            .collect::<Vec<_>>();
        block
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap_3()
                    .child(topic(name))
                    .child(faded(many(total, "arquivo")))
                    .child(tally(Some(detail.lines()))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgb(palette().line))
                    .overflow_hidden()
                    .children(rows)
                    .when(total > shown, |this| {
                        this.child(
                            div()
                                .p_2()
                                .border_t_1()
                                .border_color(rgb(palette().line))
                                .child(
                                    Button::new("more")
                                        .ghost()
                                        .label(format!(
                                            "Mostrar mais {}",
                                            (total - shown).min(FILES)
                                        ))
                                        .on_click(cx.listener(|desk, _, _, cx| {
                                            if let Some(page) = &mut desk.page {
                                                page.files += FILES;
                                            }
                                            cx.notify();
                                        })),
                                ),
                        )
                    }),
            )
    }

    fn file(&self, index: usize, change: &Change, full: Pixels, cx: &mut Context<Self>) -> Div {
        let patch = self
            .page
            .as_ref()
            .and_then(|page| page.patches.get(&change.path));
        let kind = match change.kind {
            Fate::New => Some("novo"),
            Fate::Changed => None,
            Fate::Removed => Some("apagado"),
        };
        let asked = change.clone();
        let arrow = if patch.is_some() {
            Glyph::Down
        } else {
            Glyph::Right
        };
        div()
            .when(index > 0, |this| {
                this.border_t_1().border_color(rgb(palette().line))
            })
            .child(
                div()
                    .id(("file", index))
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_h(theme::size(38.))
                    .px_3()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(palette().hover_soft)))
                    .child(
                        Icon::from(arrow)
                            .size(theme::size(14.))
                            .text_color(rgb(palette().faded)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(theme::CODE)
                            .text_size(theme::size(13.))
                            .child(change.path.display().to_string()),
                    )
                    .children(kind.map(|kind| faded(kind).text_size(theme::size(12.))))
                    .child(tally(change.lines))
                    .on_click(cx.listener(move |desk, _, _, cx| desk.unfold(&asked, cx))),
            )
            .children(patch.map(|patch| {
                let body = div().border_t_1().border_color(rgb(palette().line));
                match patch {
                    Patch::Reading(_) => body.p_3().child(faded("Lendo…")),
                    Patch::Failed(error) => body.p_3().child(faded(error.clone())),
                    Patch::Ready(state, rows) => {
                        let split = full >= SPLITTABLE;
                        let letter = f32::from(theme::pixels(CODE * LETTER, cx));
                        let side = f32::from(full) / if split { 2. } else { 1. } - GUTTER;
                        let columns = (side / letter) as usize;
                        let (mode, rows) = match split {
                            true => (DiffMode::Split, rows.split(columns)),
                            false => (DiffMode::Unified, rows.single(columns)),
                        };
                        if state.read(cx).mode() != mode {
                            state.update(cx, |state, cx| state.set_mode(mode, cx));
                        }
                        let tall = theme::pixels(CODE * 1.6, cx) * rows as f32 + px(PAD);
                        body.child(
                            Diff::new(state)
                                .header_visible(false)
                                .hunk_separator(DiffHunkSeparator::Simple)
                                .soft_wrap(true)
                                .text_size(theme::size(CODE))
                                .h(tall.min(TALLEST)),
                        )
                    }
                }
            }))
    }

    fn aside(&self, entry: &Entry, builds: &[(PathBuf, Weight)], cx: &mut Context<Self>) -> Div {
        let tree = &entry.tree;
        let block = || div().flex().flex_col().gap_2().min_w_0();
        let strays = gather(&entry.stray);
        let more = strays.len().saturating_sub(STRAYS);
        div()
            .flex()
            .flex_col()
            .gap_8()
            .min_w_0()
            .when(!tree.gone, |this| {
                this.child(self.weight(entry, builds, cx))
            })
            .when(!strays.is_empty(), |this| {
                this.child(
                    block()
                        .child(topic("Ignorados pelo git"))
                        .children(strays.iter().take(STRAYS).map(|stray| {
                            let inner = stray.path.strip_prefix(&tree.path).unwrap_or(&stray.path);
                            let name = inner.display().to_string();
                            match stray.count {
                                1 => code(name),
                                count => code(format!("{name} ({})", many(count, "arquivo"))),
                            }
                        }))
                        .when(more > 0, |this| {
                            this.child(faded(format!("e mais {}", many(more, "item"))))
                        })
                        .child(faded(
                            "Não têm cópia no repositório. Apagar a worktree apaga junto.",
                        )),
                )
            })
    }

    fn weight(&self, entry: &Entry, builds: &[(PathBuf, Weight)], cx: &mut Context<Self>) -> Div {
        let weight = entry.weight;
        let path = entry.tree.path.clone();
        let row = |name: Div, bytes: u64| {
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap_3()
                .min_h(theme::size(26.))
                .child(name.flex_1().min_w_0().truncate())
                .child(div().flex_none().child(size(bytes)))
        };
        let build: Weight = builds.iter().map(|(_, weight)| *weight).sum();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .mb_1()
                    .text_size(theme::size(22.))
                    .font_bold()
                    .child("Tamanho")
                    .child(if weight.total > 0 {
                        size(weight.total)
                    } else {
                        "medindo…".to_owned()
                    }),
            )
            .when(!builds.is_empty(), |this| {
                let paths = [path.clone()];
                this.children(builds.iter().map(|(folder, weight)| {
                    let inner = folder.strip_prefix(&path).unwrap_or(folder);
                    row(code(inner.display().to_string()), weight.total)
                }))
                .child(row(
                    div().child("Código e outros"),
                    weight.total.saturating_sub(weight.build),
                ))
                .child(
                    Button::new("clean")
                        .mt_3()
                        .map(|this| match entry.verdict() {
                            Verdict::Safe => this.outline(),
                            _ => this.primary(),
                        })
                        .icon(Icon::from(Glyph::Broom))
                        .label(format!("Liberar {}", size(build.freed())))
                        .on_click(cx.listener(move |desk, _, window, cx| {
                            desk.part(Kind::Clean, &paths, window, cx)
                        })),
                )
                .child(
                    faded("Apaga só as pastas acima que dá para gerar de novo. O código fica.")
                        .mt_2(),
                )
                .children(shared(build).map(|text| faded(text).mt_2()))
            })
    }
}

fn commits(entry: &Entry, commits: &[Commit]) -> Div {
    let standing = entry.standing.as_ref();
    let landed = standing.is_some_and(|standing| standing.landed);
    let name = match standing.and_then(|standing| standing.base.as_deref()) {
        Some(base) if landed && !commits.is_empty() => {
            format!("Commits com conteúdo que já está na {base}")
        }
        Some(base) => format!("Commits que não estão na {base}"),
        None => "Commits sem push".to_owned(),
    };
    let more = commits.len().saturating_sub(COMMITS);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_3()
                .child(topic(name))
                .when(!commits.is_empty(), |this| {
                    this.child(faded(commits.len().to_string()))
                }),
        )
        .when(commits.is_empty(), |this| this.child(faded("Nenhum.")))
        .child(div().children(commits.iter().take(COMMITS).map(|commit| {
            let place = match (landed, commit.alone) {
                (true, _) => None,
                (_, true) => Some(("sem push", palette().here)),
                (_, false) => Some(("com push", palette().faded)),
            };
            div()
                .flex()
                .items_baseline()
                .gap_3()
                .py_2()
                .border_b_1()
                .border_color(rgb(palette().desk))
                .child(code(commit.hash.clone()).flex_none())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(commit.subject.clone()),
                )
                .children(place.map(|(text, color)| {
                    div()
                        .flex_none()
                        .font_medium()
                        .text_color(rgb(color))
                        .child(text)
                }))
        })))
        .when(more > 0, |this| {
            this.child(faded(format!("e mais {}", many(more, "commit"))))
        })
}

fn facts(entry: &Entry) -> Div {
    let block = |name: &'static str| div().flex_1().min_w_0().child(topic(name).mb_2());
    div()
        .flex()
        .gap_8()
        .children(entry.standing.as_ref().map(|standing| {
            block("Última mudança")
                .child(upper(&ago(standing.touched, now())))
                .child(faded(upper(&drift(standing))))
        }))
        .child(block("Branch").child(match &entry.tree.branch {
            Some(branch) => code(branch.clone()),
            None => faded("Nenhum (detached HEAD)"),
        }))
        .when(!entry.users.is_empty(), |this| {
            this.child(block("Programas abertos").child(entry.users.join(", ")))
        })
}

fn rows(patch: &str) -> Rows {
    let mut rows = Vec::new();
    let (mut old, mut new) = (Vec::new(), Vec::new());
    let mut inside = false;
    for line in patch.lines().chain([""]) {
        let (mark, length) = (line.as_bytes().first(), line.chars().count());
        match mark {
            Some(b'-') if inside => old.push(length),
            Some(b'+') if inside => new.push(length),
            Some(b'\\') => {}
            _ => {
                let tall = old.len().max(new.len());
                old.resize(tall, 0);
                new.resize(tall, 0);
                rows.extend(
                    old.drain(..)
                        .zip(new.drain(..))
                        .map(|(old, new)| Row::Pair(old, new)),
                );
                inside = matches!(mark, Some(b'@')) || inside && matches!(mark, Some(b' '));
                if inside && mark == Some(&b' ') {
                    rows.push(Row::Same(length));
                }
            }
        }
    }
    Rows(rows)
}

fn topic(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::size(17.))
        .font_semibold()
        .child(text.into())
}

fn faded(text: impl Into<SharedString>) -> Div {
    div().text_color(rgb(palette().faded)).child(text.into())
}

fn code(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(theme::CODE)
        .text_size(theme::size(13.))
        .text_color(rgb(palette().faded))
        .child(text.into())
}

fn tally(lines: Option<Lines>) -> Div {
    let part = |text: String, color: u32| div().text_color(rgb(color)).child(text);
    let Lines { added, removed } = lines.unwrap_or_default();
    div()
        .flex()
        .flex_none()
        .gap_2()
        .font_family(theme::CODE)
        .text_size(theme::size(12.))
        .when(added > 0, |this| {
            this.child(part(format!("+{added}"), palette().safe))
        })
        .when(removed > 0, |this| {
            this.child(part(format!("-{removed}"), palette().loss))
        })
}

#[cfg(test)]
mod tests {
    use super::rows;

    #[test]
    fn a_patch_is_as_tall_as_its_tallest_side() {
        let patch = "diff --git a/a b/a\n--- a/a\n+++ b/a\n\
                     @@ -10,4 +10,3 @@ fn\n same\n-old\n-older\n+new\n same\n\
                     @@ -30 +29,2 @@\n+more\n\\ No newline at end of file\n";
        let rows = rows(patch);
        assert_eq!(rows.split(80), 5);
        assert_eq!(rows.single(80), 6);
        assert_eq!(rows.split(3), 10);
    }

    #[test]
    fn a_binary_file_has_no_rows() {
        assert!(rows("Binary files a and b differ\n").0.is_empty());
    }
}
