// crates/notation/src/lib.rs

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]
#![warn(rustdoc::bare_urls)]

//! Notation-domain concepts for scientific music theory.
//!
//! This crate owns symbolic written-music concepts. It does not own acoustic
//! frequency, acoustic intervals, tuning policy, harmony, MIDI, `MusicXML`, or
//! score rendering.

mod pitch;

pub use pitch::{Accidental, LetterName, Octave, Pitch};
