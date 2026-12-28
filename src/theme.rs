use nimuo::{Color, rgb, rgba};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

pub(crate) struct Palette {
    pub(crate) background: [Color; 3],
    pub(crate) aurora: [Color; 4],
    pub(crate) glow: Color,
    pub(crate) highlight: Color,
    pub(crate) shadow: Color,
    pub(crate) overlay: Color,
    pub(crate) acrylic: [Color; 3],
    pub(crate) panel_border: Color,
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
                background: [rgb(0xffd9e6), rgb(0xffeee4), rgb(0xdcd6ff)],
                aurora: [rgb(0xffabd5), rgb(0xffdec4), rgb(0xc6b3ff), rgb(0x92dcff)],
                glow: rgba(0x8ef5fffa),
                highlight: rgba(0xfffcf4ed),
                shadow: rgba(0x7343652e),
                overlay: rgba(0xfff9f6ad),
                acrylic: [rgba(0xffffffac), rgba(0xeff8ff69), rgba(0xfff2fd87)],
                panel_border: rgba(0xf5fdffed),
                primary: rgb(0x242428),
                secondary: rgb(0x383642),
                accent: rgb(0x98506d),
                accent_background: rgb(0xfdf0f5),
                border: rgba(0xffffff99),
            },
            Theme::Dark => Self {
                background: [rgb(0x593249), rgb(0x292038), rgb(0x1c2949)],
                aurora: [rgb(0x100e22), rgb(0x542346), rgb(0x39276e), rgb(0x123f63)],
                glow: rgba(0x236587cc),
                highlight: rgba(0xffccf34a),
                shadow: rgba(0x09061755),
                overlay: rgba(0x191628b8),
                acrylic: [rgba(0x302a40d0), rgba(0x181b30a8), rgba(0x281c34bc)],
                panel_border: rgba(0xd5eaff45),
                primary: rgb(0xf4f4f5),
                secondary: rgb(0xd9d7e1),
                accent: rgb(0xf2a7c3),
                accent_background: rgb(0x332830),
                border: rgba(0xffe3f324),
            },
        }
    }
}
