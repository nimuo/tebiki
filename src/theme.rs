use nimuo::{Color, rgb};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

pub(crate) struct Palette {
    pub(crate) background: Color,
    pub(crate) surface: Color,
    pub(crate) primary: Color,
    pub(crate) secondary: Color,
    pub(crate) accent: Color,
    pub(crate) accent_background: Color,
    pub(crate) border: Color,
}

impl From<Theme> for Palette {
    fn from(theme: Theme) -> Self {
        match theme {
            Theme::Light => Self {
                background: rgb(0xfafafa),
                surface: rgb(0xffffff),
                primary: rgb(0x242428),
                secondary: rgb(0x62626c),
                accent: rgb(0x98506d),
                accent_background: rgb(0xfdf0f5),
                border: rgb(0xe4e4e7),
            },
            Theme::Dark => Self {
                background: rgb(0x18181b),
                surface: rgb(0x222225),
                primary: rgb(0xf4f4f5),
                secondary: rgb(0xc4c4cc),
                accent: rgb(0xf2a7c3),
                accent_background: rgb(0x332830),
                border: rgb(0x36363b),
            },
        }
    }
}
