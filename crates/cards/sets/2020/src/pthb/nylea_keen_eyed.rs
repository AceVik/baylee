//! Nylea, Keen-Eyed — {3}{G} — Legendary Enchantment Creature — God
//! Oracle: Indestructible
//! Oracle: As long as your devotion to green is less than five, Nylea isn't a creature.
//! Oracle: Creature spells you cast cost {1} less to cast.
//! Oracle: {2}{G}: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, you may put it into your graveyard.
//! Set: THB #185 — Theros Beyond Death | Scryfall ID: bdf894d4-1a06-4952-a481-22786ab87a73 | Oracle ID: 642bbdf6-9a8c-4158-83c8-d59feb49101b
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_STILL_REVEALED: Filter =
    Filter::And(&[Filter::CREATURE, Filter::InZone(ZoneRef::Library)]);
static NONCREATURE_STILL_REVEALED: Filter =
    Filter::And(&[Filter::NONCREATURE, Filter::InZone(ZoneRef::Library)]);

card!(
    index = index::NYLEA_KEEN_EYED,
    oracle_id = "642bbdf6-9a8c-4158-83c8-d59feb49101b",
    scryfall_id = "bdf894d4-1a06-4952-a481-22786ab87a73",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::INDESTRUCTIBLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nylea, Keen-Eyed",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOD],
        power = Some(5),
        toughness = Some(6),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::AmountAtLeast(
                Amount::Devotion {
                    who: PlayerRel::You,
                    colors: ColorSet::from_slice(&[Color::Green])
                },
                5
            )))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
            Modifier::SpellsCostLess(1)
        ),
        activated!(
            cost!("{2}{G}"),
            &[Effect::CaptureAffected {
                first: &[Effect::RevealTop {
                    player: PlayerRel::You,
                    count: Amount::Fixed(1),
                    filter: &Filter::Any,
                    if_matches: &[],
                    otherwise: &[]
                }],
                then: &[
                    // The creature is put into the hand, nobody choosing.
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &CREATURE_STILL_REVEALED,
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::Hand,
                        then: &[],
                        for_unchosen: &[]
                    },
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &NONCREATURE_STILL_REVEALED,
                        min: 0,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::Graveyard,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }
                ]
            }]
        ),
    ],
);
