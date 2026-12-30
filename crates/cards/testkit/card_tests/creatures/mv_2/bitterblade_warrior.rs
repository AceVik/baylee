//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn bitterblade_warrior_exerts_as_it_attacks() {
    exert_as_attacker(card_index("55b308b2-6e5b-438e-afee-d9b7d4960322"));
}
