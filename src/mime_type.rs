pub enum MimeType {
    Png,
    Jpeg,
    Gif,
    WebP,
}

impl MimeType {
    pub fn from_extension(ext: &str) -> Result<Self, MimeTypeError> {
        match ext.to_ascii_lowercase().as_str() {
            "png" => Ok(Self::Png),
            "jpg" | "jpeg" => Ok(Self::Jpeg),
            "gif" => Ok(Self::Gif),
            "webp" => Ok(Self::WebP),
            other => Err(MimeTypeError::UnsupportedExtension(other.to_owned())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::WebP => "image/webp",
        }
    }

    pub fn is_animated(&self) -> bool {
        matches!(self, Self::Gif | Self::WebP)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MimeTypeError {
    #[error("unsupported image extension: {0}")]
    UnsupportedExtension(String),
}
