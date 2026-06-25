// crates/acoustics/src/interval.rs

use crate::Frequency;

/// Directed acoustic interval between two positive finite frequencies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    first: Frequency,
    second: Frequency,
}

impl Interval {
    /// Creates the directed acoustic interval from `first` to `second`.
    #[must_use]
    pub const fn between(first: Frequency, second: Frequency) -> Self {
        Self { first, second }
    }

    /// Returns the first frequency supplied to this interval.
    #[must_use]
    pub const fn first(self) -> Frequency {
        self.first
    }

    /// Returns the second frequency supplied to this interval.
    #[must_use]
    pub const fn second(self) -> Frequency {
        self.second
    }

    /// Returns the directed frequency ratio `second / first`.
    #[must_use]
    pub fn ratio(self) -> f64 {
        self.second.value() / self.first.value()
    }

    /// Returns the directed interval size in cents.
    #[must_use]
    pub fn cents(self) -> f64 {
        1200.0 * self.ratio().log2()
    }
}
