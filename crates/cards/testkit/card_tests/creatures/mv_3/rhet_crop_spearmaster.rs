//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn rhet_crop_spearmaster_exerts_as_it_attacks() {
    exert_as_attacker(card_index("4853bb11-2994-4caf-9981-8a480d472004"));
}
