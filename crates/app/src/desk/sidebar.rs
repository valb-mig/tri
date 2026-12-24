use std::path::Path;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::collapsible::Collapsible;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tri_core::entry::{Entry, Verdict};
use tri_core::tree;

use super::{Desk, SIDEBAR};
use crate::theme::{self, palette};
use crate::ui::{Glyph, tint};
use crate::words::{ago, now, size};

const STEP: Pixels = px(22.);

impl Desk {
    pub fn sidebar(
        &self,
        corners: Corners<Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut repos: Vec<&Path> = self.entries.iter().map(|entry| &*entry.repo).collect();
        repos.sort_unstable_by_key(|repo| tree::name(repo).to_lowercase());
        repos.dedup();
        let all = row("all", self.page.is_none())
            .child(
                Icon::from(Glyph::All)
                    .size(theme::size(15.))
                    .text_color(rgb(palette().faded)),
            )
            .child(div().flex_1().child("Todas"))
            .when(self.weighed, |this| this.child(weight(self.total())))
            .on_click(cx.listener(|desk, _, _, cx| desk.home(cx)));
        div()
            .flex()
            .flex_col()
            .w(SIDEBAR)
            .h_full()
            .bg(theme::pane())
            .border_r_1()
            .border_color(rgba(palette().rim))
            .rounded_tl(corners.top_left)
            .rounded_bl(corners.bottom_left)
            .when(cfg!(windows), |this| {
                let drag = div().id("drag").h(px(12.)).w_full();
                this.child(drag.window_control_area(WindowControlArea::Drag))
            })
            .child(
                div()
                    .px_3()
                    .when(!cfg!(windows), |this| this.pt_3())
                    .child(all),
            )
            .child(
                div()
                    .px_5()
                    .pt_4()
                    .pb_1()
                    .text_size(theme::size(13.))
                    .font_medium()
                    .text_color(rgb(palette().faded))
                    .child("Repos com worktree"),
            )
            .child(
                div()
                    .id("repos")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_3()
                    .pb_3()
                    .gap(px(2.))
                    .children(repos.into_iter().map(|repo| self.repo(repo, cx))),
            )
            .child(self.foot(cx))
    }

    fn repo(&self, repo: &Path, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let trees = self.entries.iter().filter(|entry| entry.repo == repo);
        let open = !self.folded.contains(repo);
        let arrow = if open { Glyph::Down } else { Glyph::Right };
        let id = SharedString::from(format!("repo {}", repo.display()));
        let path = repo.to_owned();
        Collapsible::new()
            .motion_id(SharedString::from(format!("trees {}", repo.display())))
            .open(open)
            .child(
                row(id, false)
                    .role(Role::Button)
                    .aria_label(tree::name(repo))
                    .aria_expanded(open)
                    .h(theme::size(34.))
                    .mt_1()
                    .font_semibold()
                    .text_color(rgb(palette().ink))
                    .child(Icon::from(Glyph::Repo).size(theme::size(15.)))
                    .child(div().flex_1().min_w_0().truncate().child(tree::name(repo)))
                    .child(
                        Icon::from(arrow)
                            .size(theme::size(14.))
                            .text_color(rgb(palette().faded)),
                    )
                    .on_click(cx.listener(move |desk, _, _, cx| desk.fold(&path, cx)))
                    .test_support(),
            )
            .content(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .gap(px(2.))
                    .pt(px(2.))
                    .children(trees.map(|entry| self.leaf(entry, cx))),
            )
    }

    fn leaf(&self, entry: &Entry, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let path = entry.tree.path.clone();
        let here = self.page.as_ref().is_some_and(|page| page.path == path);
        let color = match entry.verdict() {
            Verdict::Safe => palette().outline,
            verdict => tint(verdict),
        };
        let id = SharedString::from(path.to_string_lossy().into_owned());
        div().pl(STEP).child(
            row(id, here)
                .child(
                    Icon::from(Glyph::Tree)
                        .size(theme::size(15.))
                        .text_color(rgb(color)),
                )
                .child(div().flex_1().min_w_0().truncate().child(tree::name(&path)))
                .when(entry.weight.total > 0, |this| {
                    this.child(weight(entry.weight.total))
                })
                .on_click(cx.listener(move |desk, _, _, cx| desk.visit(&path, cx))),
        )
    }

    fn foot(&self, cx: &mut Context<Self>) -> Div {
        let said = match (self.loading.is_some(), self.read) {
            (true, _) | (_, None) => "Lendo o disco…".to_owned(),
            (_, Some(read)) => format!("Atualizado {}", ago(read, now())),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .pl_5()
            .pr_3()
            .py_3()
            .text_size(theme::size(13.))
            .text_color(rgb(palette().faded))
            .child(said)
            .child(
                Button::new("reload")
                    .ghost()
                    .xsmall()
                    .icon(Icon::from(Glyph::Refresh))
                    .loading(self.loading.is_some())
                    .tooltip("Ler o disco de novo (Ctrl R)")
                    .on_click(cx.listener(|desk, _, _, cx| desk.load(cx))),
            )
    }
}

fn row(id: impl Into<ElementId>, here: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .h(theme::size(30.))
        .px_2()
        .rounded(px(6.))
        .cursor_pointer()
        .text_color(rgb(palette().graphite))
        .when(here, |this| {
            this.bg(rgba(palette().raised))
                .shadow_xs()
                .font_semibold()
                .text_color(rgb(palette().ink))
        })
        .when(!here, |this| {
            this.hover(|style| style.bg(rgba(palette().brush)))
        })
}

fn weight(bytes: u64) -> Div {
    div()
        .flex_none()
        .text_size(theme::size(12.))
        .font_normal()
        .text_color(rgb(palette().faded))
        .child(size(bytes))
}
