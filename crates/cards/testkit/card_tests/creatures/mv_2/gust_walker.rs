//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn gust_walker_exerts_as_it_attacks() {
    exert_as_attacker(card_index("48bf69ec-0030-44ee-9fbd-6c204b64da7d"));
}
