//! Éowyn, Fearless Knight — {2}{R}{W} — Legendary Creature — Human Knight
//! Oracle: Haste
//! Oracle: When Éowyn enters, exile target creature an opponent controls with greater power. Legendary creatures you control gain protection from each of that creature's colors until end of turn.
//! Set: LTR #201 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: adffb389-c9a3-41c4-b078-292a2bcf870d | Oracle ID: dcc349e9-399d-4f33-8131-d1801272466a
// IMPLEMENTED — The colors are read before the creature is exiled: they are the same it last
// had, and nobody acts between the two.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static STRONGER: Filter = Filter::And(&[
    Filter::OPPONENT_CREATURE,
    Filter::Not(&Filter::PowerAtMostSourcePower),
]);
static LEGENDS: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
]);

card!(
    index = index::EOWYN_FEARLESS_KNIGHT,
    oracle_id = "dcc349e9-399d-4f33-8131-d1801272466a",
    scryfall_id = "adffb389-c9a3-41c4-b078-292a2bcf870d",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::HASTE,
    faces = &[face!(
        name = "Éowyn, Fearless Knight",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::continuous(
                &LEGENDS,
                Modifier::AsItBegins(AtTheStart::ProtectionFromColorsOf(Whose::Target)),
                Duration::UntilEndOfTurn
            ),
            Effect::exile(TargetSpec::Object(&STRONGER)),
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&STRONGER)))
    ),],
);
