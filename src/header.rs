use crate::theme::Theme;
use gpui::{FontWeight, IntoElement, MouseButton, div, prelude::*, px};
use gpui_icons::LucideIcon;

pub fn header() -> impl IntoElement {
    div()
        .w_full()
        .h(px(48.0))
        .flex()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .gap(px(16.0))
        .pl(px(96.0))
        .pr(px(20.0))
        .bg(Theme::background())
        .text_size(px(14.0))
        .text_color(Theme::text())
        .child(menu_button())
        .child(separator())
        .child(
            div()
                .text_color(Theme::text_secondary())
                .child("Production"),
        )
        .child(div().text_color(Theme::text_muted()).child("/"))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .font_weight(FontWeight::MEDIUM)
                .child("Inventory")
                .child(
                    LucideIcon::ChevronsUpDown
                        .element()
                        .size(px(16.0))
                        .text_color(Theme::text_secondary()),
                ),
        )
        .child(drag_area())
}

fn menu_button() -> impl IntoElement {
    div()
        .size(px(32.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.0))
        .border_1()
        .border_color(Theme::border())
        .rounded(px(6.0))
        .hover(|style| style.bg(Theme::hover()))
        .child(
            LucideIcon::Menu
                .element()
                .size(px(18.0))
                .text_color(Theme::text()),
        )
}

fn separator() -> impl IntoElement {
    div().w(px(1.0)).h(px(18.0)).bg(Theme::border())
}

fn drag_area() -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .on_mouse_down(MouseButton::Left, |event, window, _cx| {
            if event.click_count == 2 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
}
