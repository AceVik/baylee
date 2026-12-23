//! Witch-king, Sky Scourge — {5}{B}{R} — Legendary Creature — Wraith Noble
//! Oracle: Flying
//! Oracle: Whenever you attack with one or more Wraiths, exile the top X cards of your library, where X is their total power. You may play those cards this turn.
//! Oracle: Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
//! Set: LTC #511 — Tales of Middle-earth Commander | Scryfall ID: 0cd26961-ed53-417c-8a1e-2641d5f05640 | Oracle ID: 84137013-7a23-4bc8-b855-04889373fdae
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_WRAITHS: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::WRAITH),
]);

card!(
    index = index::WITCH_KING_SKY_SCOURGE,
    oracle_id = "84137013-7a23-4bc8-b855-04889373fdae",
    scryfall_id = "0cd26961-ed53-417c-8a1e-2641d5f05640",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::UNDYING),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Witch-king, Sky Scourge",
        mana_cost = mana!("{5}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::WRAITH, subtypes::creature::NOBLE],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::AtOnce {
            what: AtOnce::Attack(AttackedTargetKind::Any),
            filter: &YOUR_WRAITHS
        },
        &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::RememberedPower,
            permission: ExilePermission::play(PlayWindow::ThisTurn)
        }]
    )],
);
