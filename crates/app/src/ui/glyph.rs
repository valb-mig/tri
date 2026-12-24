use gpui_kit::component::Icon;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Alert,
    All,
    Broom,
    Check,
    Down,
    Folder,
    Refresh,
    Repo,
    Right,
    Sidebar,
    Trash,
    Tree,
}

impl From<Glyph> for Icon {
    fn from(glyph: Glyph) -> Self {
        Icon::empty().data(match glyph {
            Glyph::Alert => include_bytes!("../../../../assets/icons/alert.svg").as_slice(),
            Glyph::All => include_bytes!("../../../../assets/icons/all.svg"),
            Glyph::Broom => include_bytes!("../../../../assets/icons/broom.svg"),
            Glyph::Check => include_bytes!("../../../../assets/icons/check.svg"),
            Glyph::Down => include_bytes!("../../../../assets/icons/down.svg"),
            Glyph::Folder => include_bytes!("../../../../assets/icons/folder.svg"),
            Glyph::Refresh => include_bytes!("../../../../assets/icons/refresh.svg"),
            Glyph::Repo => include_bytes!("../../../../assets/icons/repo.svg"),
            Glyph::Right => include_bytes!("../../../../assets/icons/right.svg"),
            Glyph::Sidebar => include_bytes!("../../../../assets/icons/sidebar.svg"),
            Glyph::Trash => include_bytes!("../../../../assets/icons/trash.svg"),
            Glyph::Tree => include_bytes!("../../../../assets/icons/tree.svg"),
        })
    }
}
