use gpui_kit::*;
use tri_core::standing::Standing;

use crate::theme::{self, palette};
use crate::words::{fork, own};

const DOTS: usize = 5;
const COUNTED: usize = 80;
const STALE: f32 = 15.;

#[derive(Clone, Copy)]
struct Scale {
    high: f32,
    low: f32,
    bend: f32,
    step: f32,
    dot: f32,
}

const ROW: Scale = Scale {
    high: 7.,
    low: 21.,
    bend: 14.,
    step: 10.,
    dot: 3.5,
};

const PAGE: Scale = Scale {
    high: 34.,
    low: 78.,
    bend: 40.,
    step: 24.,
    dot: 5.5,
};

pub const HEIGHT: f32 = 28.;
pub const WIDTH: f32 = 160.;
const TALL: f32 = 100.;
const LABEL: f32 = 13.;

#[derive(Clone, Debug, PartialEq)]
struct Shape {
    tip: f32,
    fork: f32,
    dots: Vec<f32>,
    loose: Option<f32>,
    back: Option<f32>,
}

pub fn small(standing: &Standing) -> impl IntoElement + use<> {
    let standing = standing.clone();
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let shape = shape(&standing, bounds.size.width.into(), ROW);
            paint(&shape, &standing, bounds.origin, ROW, window);
        },
    )
    .w(px(WIDTH))
    .h(px(HEIGHT))
    .flex_none()
}

pub fn large(standing: &Standing) -> impl IntoElement + use<> {
    let standing = standing.clone();
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| {
            let wide = bounds.size.width.into();
            let shape = shape(&standing, wide, PAGE);
            commits(&shape, &standing, bounds.origin, window);
            paint(&shape, &standing, bounds.origin, PAGE, window);
            labels(&shape, &standing, bounds, window, cx);
        },
    )
    .w_full()
    .h(px(TALL))
    .flex_none()
}

fn shape(standing: &Standing, wide: f32, scale: Scale) -> Shape {
    let edge = scale.dot + 2.;
    let commits = standing.ahead.min(DOTS);
    let loose = standing.loose > 0;
    let steps = commits + usize::from(loose);
    let back = standing.landed && commits > 0 && !loose;
    let reach = match steps {
        0 => 0.,
        steps => scale.bend * if back { 2. } else { 1. } + scale.step * steps as f32,
    };
    let last = wide - edge;
    let room = (last - reach).max(edge);
    let stale = (standing.behind as f32).sqrt() * STALE * wide / WIDTH;
    let fork = match standing.behind {
        0 => (wide * 0.65).min(room),
        _ => (last - scale.step - stale).clamp(edge + scale.step, room.max(edge + scale.step)),
    };
    let spot = |index: usize| fork + scale.bend + scale.step * (index as f32 + 0.5);
    Shape {
        tip: if standing.behind == 0 { fork } else { last },
        fork,
        dots: (0..commits).map(spot).collect(),
        loose: loose.then(|| spot(commits)),
        back: back.then_some(fork + reach),
    }
}

fn paint(
    shape: &Shape,
    standing: &Standing,
    origin: Point<Pixels>,
    scale: Scale,
    window: &mut Window,
) {
    let at = |x: f32, y: f32| origin + point(px(x), px(y));
    let main = rgb(palette().line);
    let own = rgb(match standing {
        _ if standing.loose > 0 || standing.alone > 0 => palette().here,
        _ if standing.landed => palette().safe,
        _ => palette().outline,
    });
    let mut line = PathBuilder::stroke(px(2.));
    line.move_to(at(2., scale.high));
    line.line_to(at(shape.tip, scale.high));
    draw(line, main, window);
    dot(
        at(shape.tip, scale.high),
        scale.dot,
        rgb(palette().outline),
        window,
    );

    let ends = shape.dots.last().copied();
    let ends = shape.loose.map(|x| x - scale.dot).or(ends);
    let Some(end) = ends else {
        dot(at(shape.fork, scale.high), scale.dot, own, window);
        return;
    };
    let half = scale.bend / 2.;
    let mut line = PathBuilder::stroke(px(2.));
    line.move_to(at(shape.fork, scale.high));
    line.cubic_bezier_to(
        at(shape.fork + scale.bend, scale.low),
        at(shape.fork + half * 1.4, scale.high),
        at(shape.fork + half * 0.6, scale.low),
    );
    line.line_to(at(end, scale.low));
    if let Some(back) = shape.back {
        let start = back - scale.bend;
        line.line_to(at(start, scale.low));
        line.cubic_bezier_to(
            at(back, scale.high),
            at(start + half * 1.4, scale.low),
            at(start + half * 0.6, scale.high),
        );
    }
    draw(line, own, window);
    let sent = shape.dots.len().saturating_sub(standing.alone);
    for (index, x) in shape.dots.iter().enumerate() {
        let color = match index {
            index if index >= sent => rgb(palette().here),
            _ if standing.landed => rgb(palette().safe),
            _ => rgb(palette().outline),
        };
        dot(at(*x, scale.low), scale.dot, color, window);
    }
    if let Some(x) = shape.loose {
        ring(at(x, scale.low), scale.dot + 0.5, window);
    }
}

fn commits(shape: &Shape, standing: &Standing, origin: Point<Pixels>, window: &mut Window) {
    if !(2..=COUNTED).contains(&standing.behind) {
        return;
    }
    let step = (shape.tip - shape.fork) / standing.behind as f32;
    for index in 1..standing.behind {
        let x = shape.fork + step * index as f32;
        dot(
            origin + point(px(x), px(PAGE.high)),
            2.5,
            rgb(palette().outline),
            window,
        );
    }
}

fn labels(
    shape: &Shape,
    standing: &Standing,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let above = shaped(fork(standing), palette().faded, window);
    let left = (px(shape.tip) - above.width).max(px(0.));
    let at = bounds.origin + point(left, px(0.));
    let height = px(LABEL * 1.4);
    above
        .paint(at, height, TextAlign::Left, None, window, cx)
        .ok();
    let Some(text) = own(standing) else {
        return;
    };
    let below = shaped(text, palette().ink, window);
    let end = shape
        .back
        .or(shape.loose)
        .or(shape.dots.last().copied())
        .unwrap_or(shape.fork);
    let after = px(end + PAGE.dot + 12.);
    let left = if after + below.width <= bounds.size.width {
        after
    } else {
        (px(shape.fork - 4.) - below.width).max(px(0.))
    };
    let at = bounds.origin + point(left, px(PAGE.low) - height / 2.);
    below
        .paint(at, height, TextAlign::Left, None, window, cx)
        .ok();
}

fn shaped(text: String, color: u32, window: &mut Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: theme::font(theme::TEXT, FontWeight::MEDIUM),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.into(), px(LABEL), &[run], None)
}

fn draw(line: PathBuilder, color: Rgba, window: &mut Window) {
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

fn dot(center: Point<Pixels>, radius: f32, color: Rgba, window: &mut Window) {
    window.paint_quad(fill(circle(center, radius), color).corner_radii(px(radius)));
}

fn ring(center: Point<Pixels>, radius: f32, window: &mut Window) {
    window.paint_quad(quad(
        circle(center, radius),
        px(radius),
        rgb(palette().paper),
        px(1.75),
        rgb(palette().here),
        BorderStyle::Dashed,
    ));
}

fn circle(center: Point<Pixels>, radius: f32) -> Bounds<Pixels> {
    let half = point(px(radius), px(radius));
    Bounds::from_corners(center - half, center + half)
}

#[cfg(test)]
mod tests {
    use tri_core::standing::Standing;

    use super::{PAGE, ROW, WIDTH, shape};

    fn standing(behind: usize, ahead: usize, loose: usize, landed: bool) -> Standing {
        Standing {
            behind,
            ahead,
            loose,
            landed,
            ..Standing::default()
        }
    }

    #[test]
    fn a_staler_tree_leaves_main_further_to_the_left() {
        let fork = |behind| shape(&standing(behind, 1, 0, false), WIDTH, ROW).fork;
        assert!(fork(2) > fork(20) && fork(20) > fork(60));
        assert!(fork(5000) > 0.);
    }

    #[test]
    fn everything_fits_the_width_it_was_given() {
        for (behind, ahead, loose, landed) in [
            (0, 9, 3, false),
            (1, 9, 0, true),
            (243, 2, 1, false),
            (0, 0, 0, true),
        ] {
            for (wide, scale) in [(WIDTH, ROW), (760., PAGE), (300., PAGE)] {
                let shape = shape(&standing(behind, ahead, loose, landed), wide, scale);
                let marks = shape.dots.iter().chain(&shape.loose).chain(&shape.back);
                let most = marks.chain([&shape.tip]).copied().fold(0., f32::max);
                assert!(most <= wide, "{shape:?}");
            }
        }
    }

    #[test]
    fn only_what_landed_returns_to_main() {
        assert!(shape(&standing(5, 2, 0, true), WIDTH, ROW).back.is_some());
        assert!(shape(&standing(5, 2, 0, false), WIDTH, ROW).back.is_none());
        assert!(shape(&standing(5, 2, 1, true), WIDTH, ROW).back.is_none());
    }
}
