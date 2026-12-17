use gpui::{Hsla, rgb};

pub struct Theme;

impl Theme {
    // Background
    pub fn background() -> Hsla {
        rgb(0xffffff).into()
    }

    pub fn surface() -> Hsla {
        rgb(0xfafafb).into()
    }

    pub fn hover() -> Hsla {
        rgb(0xf4f4f6).into()
    }

    pub fn selected() -> Hsla {
        rgb(0xebebef).into()
    }

    // Text
    pub fn text() -> Hsla {
        rgb(0x18181b).into()
    }

    pub fn text_secondary() -> Hsla {
        rgb(0x484850).into()
    }

    pub fn text_muted() -> Hsla {
        rgb(0x85858d).into()
    }

    // Borders
    pub fn border() -> Hsla {
        rgb(0xe4e4e7).into()
    }

    // Accent
    pub fn accent() -> Hsla {
        rgb(0x4bb3c5).into()
    }

    pub fn accent_subtle() -> Hsla {
        rgb(0xecf9fb).into()
    }
}
