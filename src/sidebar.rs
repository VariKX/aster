use crate::app::Aster;
use crate::theme::Theme;
use gpui::{Context, IntoElement, div, prelude::*, px};
use gpui_icons::LucideIcon;

impl Aster {
    pub fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tables = div()
            .flex()
            .flex_col()
            .children(self.tables.iter().map(|table| {
                let name = &table.name;

                let cols = self.branch(
                    format!("columns:{name}"),
                    "Columns".into(),
                    LucideIcon::Columns3,
                    columns(table),
                    cx,
                );

                let indexes = div()
                    .flex()
                    .flex_col()
                    .children(table.indexes.iter().map(|index| {
                        div()
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .child(index.name.clone())
                    }));

                let indexes = self.branch(
                    format!("indexes:{name}"),
                    "Indexes".into(),
                    LucideIcon::KeyRound,
                    indexes,
                    cx,
                );

                self.branch(
                    format!("table:{name}"),
                    name.clone(),
                    LucideIcon::Table2,
                    div().flex().flex_col().child(cols).child(indexes),
                    cx,
                )
            }));

        div()
            .w(px(300.0))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(Theme::background())
            .border_r_1()
            .border_color(Theme::border())
            .p(px(16.0))
            .text_size(px(13.0))
            .child(self.branch(
                "tables".into(),
                "Tables".into(),
                LucideIcon::Table2,
                tables,
                cx,
            ))
    }

    fn branch<T: IntoElement>(
        &self,
        id: String,
        label: String,
        icon: LucideIcon,
        content: T,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<T> {
        let closed = self.collapsed.contains(&id);

        let arrow = if closed {
            LucideIcon::ChevronRight
        } else {
            LucideIcon::ChevronDown
        };

        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id(gpui::SharedString::from(id.clone()))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(Theme::hover()))
                    .child(
                        arrow
                            .element()
                            .size(px(14.0))
                            .text_color(Theme::text_secondary()),
                    )
                    .child(
                        icon.element()
                            .size(px(16.0))
                            .text_color(Theme::text_secondary()),
                    )
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_branch(&id);
                        cx.notify();
                    })),
            )
            .when(!closed, |el| {
                el.child(
                    div()
                        .ml(px(7.0))
                        .pl(px(12.0))
                        .border_l_1()
                        .border_color(Theme::border())
                        .child(content),
                )
            })
    }
}

fn columns(table: &crate::models::Table) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_col()
        .children(table.columns.iter().map(|column| {
            let primary = column.primary_key;

            let icon = if primary {
                LucideIcon::KeyRound
            } else {
                LucideIcon::Columns3
            };

            let color = if primary {
                Theme::accent()
            } else {
                Theme::text_muted()
            };

            div()
                .w_full()
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(icon.element().size(px(14.0)).text_color(color))
                        .child(column.name.clone()),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(Theme::text_muted())
                        .child(column.data_type.clone()),
                )
        }))
}
