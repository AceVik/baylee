//! A token named after a card has that card's mana cost (CR 111.11); every
//! other token has none, and so a mana value of 0 (CR 202.3b).

use super::*;
use baylee_cards_dsl::{Amount, CopyCleanup, Filter, PlayerRel, TargetSpec, TokenDef, activated};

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
    activated!(
        Cost::FREE,
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None,
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
];

fn forge(seed: u64) -> (Bench, ObjectId) {
    let forge = card(
        FORGE,
        face("Forge", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        FORGES,
    );
    let mut engine = bench(seed, vec![forge], [Seat::with(&[FORGE]), Seat::default()]);
    to_main(&mut engine, me());
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    (engine, forge)
}

/// The mana values of the tokens on the battlefield.
fn mana_values(engine: &Bench) -> Vec<u32> {
    let state = engine.state();
    let all = state.zones.list(ZoneLocation::Battlefield);
    all.iter()
        .filter_map(|&id| state.object(id))
        .filter(|o| o.card.is_none())
        .map(|o| o.characteristics().mana_cost.cmc())
        .collect()
}

#[test]
fn a_token_named_after_a_card_has_its_mana_value() {
    let (mut engine, forge) = forge(780);
    for ability in [0, 1, 2] {
        activate(&mut engine, me(), forge, ability);
        settle(&mut engine, me());
    }
    let left = mana_values(&engine);
    assert_eq!(left, [3], "only the one without a cost was cheap enough");
}

/// The mana cost is a copiable value (CR 707.2), of a token too.
#[test]
fn a_copy_of_such_a_token_has_the_mana_cost() {
    let (mut engine, forge) = forge(781);
    activate(&mut engine, me(), forge, 0);
    settle(&mut engine, me());
    let state = engine.state();
    let badger = *state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .find(|&&id| state.object(id).is_some_and(|o| o.card.is_none()))
        .expect("the token");
    activate(&mut engine, me(), forge, 3);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![badger],
                players: vec![],
            },
        )
        .expect("a legal target");
    settle(&mut engine, me());
    assert_eq!(mana_values(&engine), [3, 3]);
    activate(&mut engine, me(), forge, 2);
    settle(&mut engine, me());
    assert_eq!(mana_values(&engine), [3, 3], "neither is cheap enough");
}

/// The structure keys of the trained AI and the replay identities are made of
/// these; a token without a cost keeps the ones it had.
#[test]
fn a_token_without_a_cost_is_written_as_before() {
    assert!(!format!("{PLAIN:?}").contains("mana_cost"));
    assert!(format!("{NAMED:?}").contains("mana_cost"));
}
