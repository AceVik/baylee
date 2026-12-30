//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn devoted_crop_mate_exerts_as_it_attacks() {
    exert_as_attacker(card_index("fcde4643-a212-4a9e-94c3-0a0a95841bc6"));
}
