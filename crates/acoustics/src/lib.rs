// crates/acoustics/src/lib.rs

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]
#![warn(rustdoc::bare_urls)]

//! Acoustic quantities and relations for scientific music theory.
//!
//! This crate owns physical sound-domain concepts only. It does not own
//! notation, pitch spelling, tuning policy, harmony, MIDI, `MusicXML`, or score
//! representation.

mod frequency;
mod interval;

pub use frequency::{Frequency, FrequencyError};
pub use interval::Interval;
