//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn nef_crop_entangler_exerts_as_it_attacks() {
    exert_as_attacker(card_index("04dc245b-011f-4207-ab5c-1528037200f5"));
}
