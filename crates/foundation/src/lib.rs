// crates/foundation/src/lib.rs
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]
#![warn(rustdoc::bare_urls)]

//! Foundation primitives for a scientific music-theory workspace.
//!
//! This crate intentionally owns no musical concepts.
//!
//! It provides the low-level, domain-neutral building blocks required by the
//! higher-level music-theory crates:
//!
//! - exact numeric primitives;
//! - bounded scalar values;
//! - finite floating-point wrappers;
//! - modular arithmetic;
//! - explicit tolerance policies;
//! - shared validation and arithmetic error contracts.
//!
//! Musical concepts such as pitch, interval, duration, meter, frequency, cents,
//! tuning, notation, harmony, counterpoint, form, MIDI, `MusicXML`, and audio
//! buffers belong in downstream crates. Keeping this crate non-musical prevents
//! symbolic, acoustic, notational, and style-specific responsibilities from
//! leaking into the foundation layer.
//!
//! The architectural rule is simple: values exported by this crate must be
//! valid after construction and must not require repeated defensive validity
//! checks by consumers.

/// The foundation layer deliberately keeps errors compact and allocation-free.
pub mod error;

pub use error::ErrorInFoundation;
