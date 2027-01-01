use crate::{Color, Image};

#[derive(Clone, Debug)]
pub enum Background {
    Solid(Color),
    Linear { angle: f32, colors: Vec<Color> },
    Image(Image),
    Svg(String),
}

impl From<Color> for Background {
    fn from(color: Color) -> Self {
        Self::Solid(color)
    }
}

impl From<Image> for Background {
    fn from(image: Image) -> Self {
        Self::Image(image)
    }
}

impl Background {
    pub fn linear<A: Into<f64>, I: IntoIterator<Item = Color>>(angle: A, colors: I) -> Self {
        Self::Linear {
            angle: angle.into() as f32,
            colors: colors.into_iter().collect(),
        }
    }
}
