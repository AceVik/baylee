//! Rhoda, Geist Avenger — {3}{W} — Legendary Creature — Human Soldier
//! Oracle: Partner with Timin, Youthful Geist (When this creature enters, target player may put Timin into their hand from their library, then shuffle.)
//! Oracle: Vigilance
//! Oracle: Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, put a +1/+1 counter on Rhoda.
//! Set: VOC #8 — Crimson Vow Commander | Scryfall ID: c434e774-c908-46b9-ba18-52e1efe092de | Oracle ID: 3579e40c-6ec5-4927-8252-5a188db400ab
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TIMIN: Filter = Filter::Named("Timin, Youthful Geist");

card!(
    index = index::RHODA_GEIST_AVENGER,
    oracle_id = "3579e40c-6ec5-4927-8252-5a188db400ab",
    scryfall_id = "c434e774-c908-46b9-ba18-52e1efe092de",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::PartnerWith(index::TIMIN_YOUTHFUL_GEIST),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rhoda, Geist Avenger",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibraryOf {
                library: PlayerRel::Chosen,
                owner_searches: true,
                filter: &TIMIN,
                mana_value: None,
                finds: &[Find::HAND],
                optional: true
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::BecomesTappedNotAttacking(&Filter::OPPONENT_CREATURE),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
