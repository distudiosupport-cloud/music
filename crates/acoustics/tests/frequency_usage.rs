// crates/acoustics/tests/frequency_usage.rs

//! Public usage and invariant tests for acoustic frequency values.

use acoustics::{Frequency, FrequencyError};

fn assert_frequency_value(value: f64) {
    assert_eq!(
        Frequency::new(value).map(|frequency| frequency.value().to_bits()),
        Ok(value.to_bits())
    );
}

#[test]
fn frequency_accepts_positive_finite_value() {
    assert_frequency_value(440.0);
}

#[test]
fn frequency_accepts_smallest_positive_subnormal_value() {
    assert_frequency_value(f64::from_bits(1));
}

#[test]
fn frequency_accepts_smallest_positive_normal_value() {
    assert_frequency_value(f64::MIN_POSITIVE);
}

#[test]
fn frequency_accepts_maximum_finite_value() {
    assert_frequency_value(f64::MAX);
}

#[test]
fn frequency_rejects_zero() {
    assert_eq!(Frequency::new(0.0), Err(FrequencyError::NonPositive));
}

#[test]
fn frequency_rejects_negative_zero() {
    assert_eq!(Frequency::new(-0.0), Err(FrequencyError::NonPositive));
}

#[test]
fn frequency_rejects_negative_value() {
    assert_eq!(Frequency::new(-1.0), Err(FrequencyError::NonPositive));
}

#[test]
fn frequency_rejects_nan() {
    assert_eq!(Frequency::new(f64::NAN), Err(FrequencyError::NonFinite));
}

#[test]
fn frequency_rejects_positive_infinity() {
    assert_eq!(
        Frequency::new(f64::INFINITY),
        Err(FrequencyError::NonFinite)
    );
}

#[test]
fn frequency_rejects_negative_infinity() {
    assert_eq!(
        Frequency::new(f64::NEG_INFINITY),
        Err(FrequencyError::NonFinite)
    );
}
