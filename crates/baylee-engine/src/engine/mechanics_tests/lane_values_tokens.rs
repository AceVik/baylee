//! A token named after a card has that card's mana cost (CR 111.11); every
//! other token has none, and so a mana value of 0 (CR 202.3b).

use super::*;
use baylee_cards_dsl::{Filter, TokenDef, activated};

const FORGE: u32 = 99_780;

static NAMED: TokenDef = TokenDef {
    name: "Moss Badger",
    types: TypeSet::CREATURE,
    power: Some(2),
    toughness: Some(2),
    mana_cost: baylee_cards_dsl::mana!("{1}{G}{G}"),
    ..TokenDef::DEFAULT
};
static PLAIN: TokenDef = TokenDef {
    mana_cost: baylee_core::mana::ManaCost::ZERO,
    ..NAMED
};
static FORGES: &[AbilityDef] = &[
    activated!(Cost::FREE, &[Effect::CreateToken { token: &NAMED }]),
    activated!(Cost::FREE, &[Effect::CreateToken { token: &PLAIN }]),
    activated!(
        Cost::FREE,
        &[Effect::DestroyAll {
            filter: &Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(2)]),
            no_regen: false
        }]
    ),
];

#[test]
fn a_token_named_after_a_card_has_its_mana_value() {
    let forge = card(
        FORGE,
        face("Forge", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        FORGES,
    );
    let mut engine = bench(780, vec![forge], [Seat::with(&[FORGE]), Seat::default()]);
    to_main(&mut engine, me());
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    for ability in [0, 1, 2] {
        activate(&mut engine, me(), forge, ability);
        settle(&mut engine, me());
    }
    let left: Vec<u32> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| engine.state().object(id))
        .filter(|o| o.card.is_none())
        .map(|o| o.characteristics().mana_cost.cmc())
        .collect();
    assert_eq!(left, [3], "only the one without a cost was cheap enough");
}

/// The structure keys of the trained AI and the replay identities are made of
/// these; a token without a cost keeps the ones it had.
#[test]
fn a_token_without_a_cost_is_written_as_before() {
    assert!(!format!("{PLAIN:?}").contains("mana_cost"));
    assert!(format!("{NAMED:?}").contains("mana_cost"));
}
