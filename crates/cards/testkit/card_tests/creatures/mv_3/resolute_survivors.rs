//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn resolute_survivors_exerts_as_it_attacks() {
    exert_as_attacker(card_index("3d699db7-cc52-4ee3-947b-0ba291bf037a"));
}
