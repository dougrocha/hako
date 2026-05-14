use std::{io::Write, path::Path, process::{Command, Stdio}};

use crate::mime_type::{MimeType, MimeTypeError};

pub trait Clipboard {
    fn write(&self, text: &str) -> Result<(), ClipboardError>;
    fn write_image(&self, path: &Path) -> Result<(), ClipboardError>;
}

pub struct ClipboardContext {
    inner: Box<dyn Clipboard>,
}

impl ClipboardContext {
    pub fn new() -> Result<Self, ClipboardError> {
        #[cfg(target_os = "linux")]
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            return Ok(Self { inner: Box::new(WaylandClipboard) });
        }

        Err(ClipboardError::UnsupportedPlatform)
    }

    pub fn write(&self, text: &str) -> Result<(), ClipboardError> {
        self.inner.write(text)
    }

    pub fn write_image(&self, path: &Path) -> Result<(), ClipboardError> {
        self.inner.write_image(path)
    }
}

pub struct WaylandClipboard;

impl Clipboard for WaylandClipboard {
    fn write(&self, text: &str) -> Result<(), ClipboardError> {
        let mut child = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .spawn()?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }

        Ok(())
    }

    fn write_image(&self, path: &Path) -> Result<(), ClipboardError> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or(ClipboardError::MissingExtension)?;

        let mime = MimeType::from_extension(ext)?;
        let data = std::fs::read(path)?;

        let mut child = Command::new("wl-copy")
            .arg("--type")
            .arg(mime.as_str())
            .stdin(Stdio::piped())
            .spawn()?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(&data)?;
        }

        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error("file has no extension")]
    MissingExtension,
    #[error(transparent)]
    MimeType(#[from] MimeTypeError),
    #[error("no supported clipboard backend for this platform")]
    UnsupportedPlatform,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
