//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn hooded_brawler_exerts_as_it_attacks() {
    exert_as_attacker(card_index("4e40a68a-5e0c-4f4f-9757-02f8139797e2"));
}
