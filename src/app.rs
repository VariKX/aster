use crate::demo;
use crate::header::header;
use crate::models::Table;
use crate::navigation::Navigation;
use crate::theme::Theme;
use gpui::{Context, Window, div, prelude::*, px};
use std::collections::HashSet;

pub struct Aster {
    active_navigation: Navigation,
    pub(crate) tables: Vec<Table>,
    pub(crate) collapsed: HashSet<String>,
}

impl Aster {
    pub fn new() -> Self {
        Self {
            active_navigation: Navigation::Explorer,
            tables: demo::tables(),
            collapsed: HashSet::new(),
        }
    }

    pub(crate) fn toggle_branch(&mut self, id: &str) {
        if !self.collapsed.remove(id) {
            self.collapsed.insert(id.to_owned());
        }
    }

    fn navigation_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .h(px(44.0))
            .flex()
            .flex_row()
            .flex_shrink_1()
            .px(px(20.0))
            .gap(px(28.0))
            .children(
                Navigation::ALL
                    .into_iter()
                    .map(|item| self.navigation_item(item, cx)),
            )
    }

    fn navigation_item(
        &self,
        item: Navigation,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let active = self.active_navigation == item;

        let color = if active {
            Theme::text()
        } else {
            Theme::text_secondary()
        };

        div()
            .id(item.label())
            .h_full()
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(14.0))
            .text_color(color)
            .cursor_pointer()
            .border_b_2()
            .border_color(if active {
                Theme::text()
            } else {
                Theme::background()
            })
            .child(item.icon().element().size(px(16.0)).text_color(color))
            .child(item.label())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_navigation = item;
                cx.notify()
            }))
    }
}

impl Render for Aster {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(Theme::background())
            .text_color(Theme::text())
            .child(header())
            .child(self.navigation_bar(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .border_t_1()
                    .border_color(Theme::border())
                    .child(self.sidebar(cx))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.active_navigation.label()),
                    ),
            )
    }
}
