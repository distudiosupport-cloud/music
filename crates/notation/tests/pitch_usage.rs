// crates/notation/tests/pitch_usage.rs

//! Public usage and invariant tests for notated pitch identities.

use notation::{Accidental, LetterName, Octave, Pitch};

#[test]
fn pitch_preserves_letter_name_accidental_and_octave() {
    let octave = Octave::new(4);
    let pitch = Pitch::new(LetterName::A, Accidental::Natural, octave);

    assert_eq!(pitch.letter_name(), LetterName::A);
    assert_eq!(pitch.accidental(), Accidental::Natural);
    assert_eq!(pitch.octave(), octave);
}

#[test]
fn pitch_supports_flatted_pitch_identity() {
    let octave = Octave::new(3);
    let pitch = Pitch::new(LetterName::B, Accidental::Flat, octave);

    assert_eq!(pitch.letter_name(), LetterName::B);
    assert_eq!(pitch.accidental(), Accidental::Flat);
    assert_eq!(pitch.octave().number(), 3);
}

#[test]
fn pitch_supports_sharp_pitch_identity() {
    let octave = Octave::new(5);
    let pitch = Pitch::new(LetterName::F, Accidental::Sharp, octave);

    assert_eq!(pitch.letter_name(), LetterName::F);
    assert_eq!(pitch.accidental(), Accidental::Sharp);
    assert_eq!(pitch.octave().number(), 5);
}

#[test]
fn pitch_supports_double_accidental_identity() {
    let octave = Octave::new(2);

    let double_flat = Pitch::new(LetterName::E, Accidental::DoubleFlat, octave);
    let double_sharp = Pitch::new(LetterName::C, Accidental::DoubleSharp, octave);

    assert_eq!(double_flat.accidental(), Accidental::DoubleFlat);
    assert_eq!(double_sharp.accidental(), Accidental::DoubleSharp);
}

#[test]
fn octave_preserves_negative_number() {
    let octave = Octave::new(-1);

    assert_eq!(octave.number(), -1);
}

#[test]
fn octave_preserves_zero() {
    let octave = Octave::new(0);

    assert_eq!(octave.number(), 0);
}
