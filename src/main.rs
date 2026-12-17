mod app;
mod demo;
mod header;
mod models;
mod navigation;
mod sidebar;
mod theme;

use app::Aster;
use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, prelude::*, px, size,
};
use gpui_icons::LucideAssetSource;
use gpui_platform::application;

fn main() {
    application()
        .with_assets(LucideAssetSource)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Aster".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(16.0), px(17.0))),
                    }),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Aster::new()),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        })
}
