// crates/acoustics/tests/interval_usage.rs

//! Public usage and invariant tests for directed acoustic intervals.

use acoustics::{Frequency, FrequencyError, Interval};

const FLOAT_TOLERANCE: f64 = 0.000_000_000_001;

fn assert_approximately_equal(actual: f64, expected: f64) {
    let difference = (actual - expected).abs();

    assert!(
        difference <= FLOAT_TOLERANCE,
        "expected {expected}, got {actual}, difference {difference}"
    );
}

#[test]
fn interval_preserves_supplied_direction() -> Result<(), FrequencyError> {
    let first = Frequency::new(440.0)?;
    let second = Frequency::new(660.0)?;

    let interval = Interval::between(first, second);

    assert_eq!(interval.first(), first);
    assert_eq!(interval.second(), second);

    Ok(())
}

#[test]
fn ascending_interval_ratio_is_second_frequency_divided_by_first_frequency()
-> Result<(), FrequencyError> {
    let first = Frequency::new(440.0)?;
    let second = Frequency::new(660.0)?;

    let interval = Interval::between(first, second);

    assert_approximately_equal(interval.ratio(), 1.5);

    Ok(())
}

#[test]
fn descending_interval_ratio_is_second_frequency_divided_by_first_frequency()
-> Result<(), FrequencyError> {
    let first = Frequency::new(660.0)?;
    let second = Frequency::new(440.0)?;

    let interval = Interval::between(first, second);

    assert_approximately_equal(interval.ratio(), 2.0 / 3.0);

    Ok(())
}

#[test]
fn reversed_intervals_have_reciprocal_ratios() -> Result<(), FrequencyError> {
    let lower = Frequency::new(440.0)?;
    let higher = Frequency::new(660.0)?;

    let ascending = Interval::between(lower, higher);
    let descending = Interval::between(higher, lower);

    assert_approximately_equal(ascending.ratio() * descending.ratio(), 1.0);

    Ok(())
}

#[test]
fn identical_frequencies_form_unison_ratio() -> Result<(), FrequencyError> {
    let frequency = Frequency::new(440.0)?;

    let interval = Interval::between(frequency, frequency);

    assert_approximately_equal(interval.ratio(), 1.0);

    Ok(())
}

#[test]
fn identical_frequencies_form_zero_cents() -> Result<(), FrequencyError> {
    let frequency = Frequency::new(440.0)?;

    let interval = Interval::between(frequency, frequency);

    assert_approximately_equal(interval.cents(), 0.0);

    Ok(())
}

#[test]
fn octave_up_is_twelve_hundred_cents() -> Result<(), FrequencyError> {
    let first = Frequency::new(440.0)?;
    let second = Frequency::new(880.0)?;

    let interval = Interval::between(first, second);

    assert_approximately_equal(interval.ratio(), 2.0);
    assert_approximately_equal(interval.cents(), 1200.0);

    Ok(())
}

#[test]
fn octave_down_is_negative_twelve_hundred_cents() -> Result<(), FrequencyError> {
    let first = Frequency::new(880.0)?;
    let second = Frequency::new(440.0)?;

    let interval = Interval::between(first, second);

    assert_approximately_equal(interval.ratio(), 0.5);
    assert_approximately_equal(interval.cents(), -1200.0);

    Ok(())
}

#[test]
fn perfect_fifth_frequency_relation_is_about_seven_hundred_two_cents() -> Result<(), FrequencyError>
{
    let first = Frequency::new(440.0)?;
    let second = Frequency::new(660.0)?;

    let interval = Interval::between(first, second);

    assert_approximately_equal(interval.ratio(), 1.5);
    assert_approximately_equal(interval.cents(), 701.955_000_865_387_4);

    Ok(())
}
