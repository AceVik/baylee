//! Structural filters only. The profiles are synthetic and need no catalog.
use super::{BTreeMap, CardIndex, CardProfile, Roles, structural_choices};
use baylee_cards::deckgen::profile::ROLE_CARD_DRAW;
use baylee_core::color::ColorSet;
use baylee_core::types::{SupertypeSet, TypeSet};

fn profile(id: u32) -> CardProfile {
    CardProfile {
        card: CardIndex::new(id),
        mana_value: 2,
        pips: [0; 6],
        produced_colors: ColorSet::EMPTY,
        produces_colorless: false,
        identity: ColorSet::EMPTY,
        types: TypeSet::CREATURE,
        supertypes: SupertypeSet::EMPTY,
        land: false,
        basic: false,
        creature: true,
        leader: false,
        enters_tapped: false,
        roles: ROLE_CARD_DRAW,
        subtypes: vec![],
        named_partners: vec![],
        has_external_named_dependency: false,
        cares_about_snow: false,
        is_equipment_or_aura: false,
        dsl_vec: [0.0; 48],
    }
}

#[test]
fn structural_controls_preserve_order_and_require_a_surviving_named_partner() {
    let cut = profile(1);
    let proposed = profile(2);
    let kept = profile(3);
    let plain = profile(5);
    let mut dependent = profile(4);
    dependent.has_external_named_dependency = true;
    let counts = BTreeMap::from([(cut.card, 1), (kept.card, 1)]);
    let mut roles = Roles::default();
    roles.add(&cut, 1);
    roles.add(&kept, 1);
    let choices = |candidate: &CardProfile| {
        let cards = [&plain, &proposed, candidate, &kept, &cut]
            .into_iter()
            .map(|card| (card.card, card))
            .collect();
        structural_choices(&cards, &counts, roles, cut.card, proposed.card, 1)
    };
    dependent.named_partners = vec![kept.card];
    assert_eq!(choices(&dependent), [dependent.card, plain.card]);
    dependent.named_partners.push(cut.card);
    assert_eq!(choices(&dependent), [plain.card]);
    dependent.named_partners = vec![proposed.card];
    assert_eq!(choices(&dependent), [plain.card]);
}

#[test]
fn structural_controls_preserve_the_cut_role_and_require_the_proposed_mana_value() {
    let cut = profile(1);
    let proposed = profile(2);
    let counts = BTreeMap::from([(cut.card, 1)]);
    let mut roles = Roles::default();
    roles.add(&cut, 1);
    let mut lost_draw = profile(3);
    lost_draw.roles = 0;
    let mut adjacent = profile(4);
    adjacent.mana_value += 1;
    let mut land = profile(5);
    land.land = true;
    let valid = profile(6);
    let cards = [&cut, &proposed, &lost_draw, &adjacent, &land, &valid]
        .into_iter()
        .map(|card| (card.card, card))
        .collect();
    assert_eq!(
        structural_choices(&cards, &counts, roles, cut.card, proposed.card, 4),
        [valid.card]
    );
}
