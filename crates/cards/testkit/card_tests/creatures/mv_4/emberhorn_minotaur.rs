//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn emberhorn_minotaur_exerts_as_it_attacks() {
    exert_as_attacker(card_index("c2d258be-8634-4534-bb09-c064329f0940"));
}
