//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn khenra_scrapper_exerts_as_it_attacks() {
    exert_as_attacker(card_index("6ab8958b-10a2-4601-a609-7a372a47f36c"));
}
