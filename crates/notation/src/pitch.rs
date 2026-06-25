// crates/notation/src/pitch.rs

/// Letter name used by pitch notation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LetterName {
    /// C.
    C,

    /// D.
    D,

    /// E.
    E,

    /// F.
    F,

    /// G.
    G,

    /// A.
    A,

    /// B.
    B,
}

/// Accidental applied to a letter name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Accidental {
    /// Double-flat accidental.
    DoubleFlat,

    /// Flat accidental.
    Flat,

    /// Natural accidental.
    Natural,

    /// Sharp accidental.
    Sharp,

    /// Double-sharp accidental.
    DoubleSharp,
}

/// Octave number used by pitch notation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Octave {
    number: i32,
}

impl Octave {
    /// Creates an octave number.
    #[must_use]
    pub const fn new(number: i32) -> Self {
        Self { number }
    }

    /// Returns the octave number.
    #[must_use]
    pub const fn number(self) -> i32 {
        self.number
    }
}

/// Notated pitch identity.
///
/// `Pitch` identifies a written pitch by letter name, accidental, and octave.
/// It does not contain acoustic frequency, tuning policy, MIDI identity, or
/// perceived pitch information.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pitch {
    letter_name: LetterName,
    accidental: Accidental,
    octave: Octave,
}

impl Pitch {
    /// Creates a notated pitch identity.
    #[must_use]
    pub const fn new(letter_name: LetterName, accidental: Accidental, octave: Octave) -> Self {
        Self {
            letter_name,
            accidental,
            octave,
        }
    }

    /// Returns the letter name.
    #[must_use]
    pub const fn letter_name(self) -> LetterName {
        self.letter_name
    }

    /// Returns the accidental.
    #[must_use]
    pub const fn accidental(self) -> Accidental {
        self.accidental
    }

    /// Returns the octave number.
    #[must_use]
    pub const fn octave(self) -> Octave {
        self.octave
    }
}
