//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn ahn_crop_champion_exerts_as_it_attacks() {
    exert_as_attacker(card_index("c03d073e-ea59-4873-952a-bcf2730f1115"));
}
