//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn ahn_crop_crasher_exerts_as_it_attacks() {
    exert_as_attacker(card_index("5b3ef91a-5804-43cc-a947-f25f33b7b88c"));
}
