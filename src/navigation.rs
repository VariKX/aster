use gpui_icons::LucideIcon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    Explorer,
    Diagram,
    Query,
    History,
}

impl Navigation {
    pub const ALL: [Self; 4] = [Self::Explorer, Self::Diagram, Self::Query, Self::History];

    pub fn label(self) -> &'static str {
        match self {
            Self::Explorer => "Explorer",
            Self::Diagram => "Diagram",
            Self::Query => "Query",
            Self::History => "History",
        }
    }

    pub fn icon(self) -> LucideIcon {
        match self {
            Self::Explorer => LucideIcon::Table2,
            Self::Diagram => LucideIcon::Network,
            Self::Query => LucideIcon::SquareTerminal,
            Self::History => LucideIcon::Clock,
        }
    }
}
