# Music Theory

Scientific music-theory workspace written in Rust.

This repository models music-theory concepts as precise domain types instead of loosely typed helpers. The goal is to keep acoustic, notation, tuning, harmonic, and analytical responsibilities separate while preserving correctness at each boundary.

## Workspace

```text
crates/
├── acoustics
├── foundation
└── notation
```

## Crates

### `acoustics`

Physical sound-domain concepts.

Current public API:

```rust
use acoustics::{Frequency, Interval};

let first = Frequency::new(440.0)?;
let second = Frequency::new(660.0)?;

let interval = Interval::between(first, second);

assert_eq!(interval.ratio(), 1.5);
```

Responsibilities:

* positive finite acoustic frequency values;
* directed acoustic intervals between two frequencies;
* interval ratio;
* interval size in cents.

Non-responsibilities:

* notation;
* symbolic pitch spelling;
* tuning policy;
* MIDI;
* MusicXML;
* harmony;
* score rendering.

### `notation`

Symbolic written-music concepts.

Current public API:

```rust
use notation::{Accidental, LetterName, Octave, Pitch};

let pitch = Pitch::new(
    LetterName::A,
    Accidental::Natural,
    Octave::new(4),
);
```

Responsibilities:

* notated pitch identity;
* letter name;
* accidental;
* octave number.

Non-responsibilities:

* acoustic frequency;
* tuning policy;
* pitch realization;
* MIDI identity;
* perceived pitch.

### `foundation`

Reserved for domain-neutral primitives shared across multiple scientific music-theory crates.

This crate intentionally remains small. Concepts are not moved into `foundation` unless they are proven reusable across concrete domain crates.

## Development

Required Rust toolchain:

```text
Rust 1.96.0
Edition 2024
```

Common checks:

```powershell
cargo check-all
cargo test-all
cargo clippy-all
cargo fmt-check
```

Formatting:

```powershell
cargo fmt --all
```

## Design Rules

* Model the scientific concept first.
* Do not introduce helper abstractions before a real API requires them.
* Keep acoustic, notation, tuning, and analysis boundaries separate.
* Do not collapse frequency, pitch, notation, and tuning into one type.
* Avoid speculative generic systems.
* Avoid public invalid states.
* Prefer small, explicit APIs over broad convenience surfaces.
* Add tests for normal cases, edge cases, and invariants when a concept is introduced.

## License

Creative Commons Attribution 4.0 International (`CC-BY-4.0`).
