//! Exiling the Rector pays for the search.
use super::{academy_rector, exile_after_death};

#[test]
fn academy_rector_must_be_available_to_exile() {
    exile_after_death(academy_rector());
}
