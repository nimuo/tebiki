use crate::Image;

#[derive(Clone, Debug)]
pub enum Icon {
    Text(String),
    Image(Image),
    Svg(String),
}

impl From<&str> for Icon {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Icon {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<Image> for Icon {
    fn from(image: Image) -> Self {
        Self::Image(image)
    }
}
