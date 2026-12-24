use std::time::Duration;

use gpui_kit::*;

const ENTER: Duration = Duration::from_millis(200);

pub fn enter<E>(id: impl Into<ElementId>, from: Point<Pixels>, element: E) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    let motion = Animation::new(ENTER).with_easing(|time| 1. - (1. - time).powi(3));
    element
        .with_animation(id, motion, move |element, time| {
            let left = 1. - time;
            element
                .relative()
                .left(from.x * left)
                .top(from.y * left)
                .opacity(time)
        })
        .into_any_element()
}
