//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn tah_crop_elite_exerts_as_it_attacks() {
    exert_as_attacker(card_index("9af1750e-90cc-446a-9ba2-d44e03c9d01b"));
}
