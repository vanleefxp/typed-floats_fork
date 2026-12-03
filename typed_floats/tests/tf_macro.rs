//! Tests for the `tf!` macro re-exported by `typed_floats`.

use typed_floats::tf;
use typed_floats::tf64::StrictlyPositiveFinite;

const VALUE: StrictlyPositiveFinite = tf!(3.0f64 as StrictlyPositiveFinite);

#[test]
fn tf_is_available_from_the_typed_floats_root() {
    assert_eq!(VALUE.get(), 3.0);
}
