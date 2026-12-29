use serde::Deserialize;

pub type Result<T> = std::result::Result<T, Error>;

/// Why blank refused a call, or why the extension's own code failed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Error {
    /// A code of blank's; empty for an error the extension made.
    pub code: String,
    pub message: String,
}

impl Error {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self { code: String::new(), message: message.into() }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.code.is_empty() { formatter.write_str(&self.message) } else { write!(formatter, "{} ({})", self.message, self.code) }
    }
}

impl std::error::Error for Error {}
