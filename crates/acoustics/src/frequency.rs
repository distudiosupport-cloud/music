// crates/acoustics/src/frequency.rs

/// Error returned when a [`Frequency`] cannot be constructed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrequencyError {
    /// The supplied value is `NaN` or infinite.
    NonFinite,

    /// The supplied value is zero or negative.
    NonPositive,
}

/// Positive finite acoustic frequency.
///
/// The value is measured in hertz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frequency {
    value: f64,
}

impl Frequency {
    /// Creates a frequency from a positive finite value measured in hertz.
    pub fn new(value: f64) -> Result<Self, FrequencyError> {
        if !value.is_finite() {
            return Err(FrequencyError::NonFinite);
        }

        if value <= 0.0 {
            return Err(FrequencyError::NonPositive);
        }

        Ok(Self { value })
    }

    /// Returns the frequency value measured in hertz.
    #[must_use]
    pub const fn value(self) -> f64 {
        self.value
    }
}
