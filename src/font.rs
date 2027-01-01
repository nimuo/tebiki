use std::cell::RefCell;

use nimuo::Fonts;

use crate::Result;

const NUNITO: &str = "Nunito";
const NUNITO_SANS: &str = "Nunito Sans";
const NOTO_SANS_SC: &str = "Noto Sans SC";

pub(crate) const HEADING_FONTS: [&str; 2] = [NUNITO, NOTO_SANS_SC];
pub(crate) const BODY_FONTS: [&str; 2] = [NUNITO_SANS, NOTO_SANS_SC];

thread_local! {
    static FONTS: RefCell<Option<Fonts>> = const { RefCell::new(None) };
}

pub fn fonts() -> Result<Fonts> {
    if let Some(fonts) = FONTS.with_borrow(Clone::clone) {
        return Ok(fonts);
    }

    let fonts = Fonts::builder()
        .font(
            NUNITO,
            include_bytes!("../assets/fonts/Nunito-SemiBold.ttf").as_slice(),
        )
        .font(
            NUNITO_SANS,
            include_bytes!("../assets/fonts/NunitoSans-Regular.ttf").as_slice(),
        )
        .font(
            NUNITO_SANS,
            include_bytes!("../assets/fonts/NunitoSans-Medium.ttf").as_slice(),
        )
        .font(
            NOTO_SANS_SC,
            include_bytes!("../assets/fonts/NotoSansSC-Regular.ttf").as_slice(),
        )
        .font(
            NOTO_SANS_SC,
            include_bytes!("../assets/fonts/NotoSansSC-Medium.ttf").as_slice(),
        )
        .font(
            NOTO_SANS_SC,
            include_bytes!("../assets/fonts/NotoSansSC-SemiBold.ttf").as_slice(),
        )
        .build()?;
    FONTS.set(Some(fonts.clone()));
    Ok(fonts)
}
