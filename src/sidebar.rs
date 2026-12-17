use crate::theme::Theme;
use gpui::{IntoElement, div, prelude::*, px};

pub fn sidebar() -> impl IntoElement {
    div()
        .w(px(260.0))
        .h_full()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .bg(Theme::surface())
        .border_r_1()
        .border_color(Theme::border())
        .p(px(16.0))
        .child("Connections")
}
