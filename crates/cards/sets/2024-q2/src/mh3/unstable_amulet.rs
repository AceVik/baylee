//! Unstable Amulet — {1}{R} — Artifact
//! Oracle: When this artifact enters, you get {E}{E} (two energy counters).
//! Oracle: Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to each opponent.
//! Oracle: {T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another card with this artifact.
//! Set: MH3 #142 — Modern Horizons 3 | Scryfall ID: 9d9949f5-8d6c-4ea9-b203-99e8a57a6c60 | Oracle ID: f3d4f5ab-0ff4-48e1-8cf0-163b290804a5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_FROM_YOUR_HAND: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::UNSTABLE_AMULET,
    oracle_id = "f3d4f5ab-0ff4-48e1-8cf0-163b290804a5",
    scryfall_id = "9d9949f5-8d6c-4ea9-b203-99e8a57a6c60",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Unstable Amulet",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB(Filter::This),
            &[Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(2)
            }]
        ),
        triggered!(
            Trigger::SpellCast(&NOT_FROM_YOUR_HAND),
            &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::Player(PlayerRel::EachOpponent)
            }]
        ),
        activated!(
            cost!(TapSelf, PayEnergy(2)),
            &[Effect::ExileTopWithPermission {
                who: PlayerRel::You,
                count: Amount::Fixed(1),
                permission: ExilePermission::play(PlayWindow::UntilAnotherExiledWithSource),
            }]
        ),
    ],
);
