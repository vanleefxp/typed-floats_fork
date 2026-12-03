//! Integration tests for the `tf!` macro.

use typed_floats::tf32::{
    PositiveFinite as PositiveFinite32, StrictlyPositiveFinite as StrictlyPositiveFinite32,
};
use typed_floats::tf64::{StrictlyNegativeFinite, StrictlyPositiveFinite};
use typed_floats_literals::tf;

const VALUE: StrictlyPositiveFinite = tf!(2.0f64 as StrictlyPositiveFinite);
const NEGATIVE: StrictlyNegativeFinite = tf!(-2.0f64 as StrictlyNegativeFinite);
const F32_VALUE: StrictlyPositiveFinite32 = tf!(2.0f32 as StrictlyPositiveFinite32);
const ZERO: PositiveFinite32 = tf!(0.0f32 as PositiveFinite32);

#[test]
fn creates_checked_values_at_compile_time() {
    assert_eq!(VALUE.get(), 2.0);
    assert_eq!(NEGATIVE.get(), -2.0);
    assert_eq!(F32_VALUE.get(), 2.0);
    assert_eq!(ZERO.get(), 0.0);
}

#[test]
fn works_in_const_contexts() {
    const IN_ARRAY: [StrictlyPositiveFinite; 2] = [tf!(1.0f64 as StrictlyPositiveFinite), VALUE];
    assert_eq!(IN_ARRAY[0].get(), 1.0);
    assert_eq!(IN_ARRAY[1].get(), 2.0);
}
