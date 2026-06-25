use core::fmt;

/// Error reported when a foundation primitive cannot be constructed or an
/// operation cannot preserve its documented invariants.
///
/// The foundation layer deliberately keeps errors compact and allocation-free.
/// Rich, user-facing diagnostics belong in downstream/reporting
/// crates, not in the primitive validity boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorInFoundation {
    /// No error information is available. This is the default error value.
    None,
}

impl ErrorInFoundation {
    /// Returns a stable diagnostic code for this error.
    ///
    /// Codes are intentionally independent from the display text so downstream
    /// tools can persist, group, or translate diagnostics without parsing prose.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::None => "foundation::error::none",
        }
    }
}

impl fmt::Display for ErrorInFoundation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::None => "unknown error",
        };

        formatter.write_str(message)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ErrorInFoundation {}

#[cfg(test)]
mod tests {}
