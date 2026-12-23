//! Arvinox, the Mind Flail — {4}{B}{B}{B} — Legendary Enchantment Creature — Horror
//! Oracle: Arvinox isn't a creature unless you control three or more permanents you don't own.
//! Oracle: At the beginning of your end step, exile the bottom card of each opponent's library face down. For as long as those cards remain exiled, you may look at them, you may cast permanent spells from among them, and you may spend mana as though it were mana of any color to cast those spells.
//! Set: DSC #130 — Duskmourn: House of Horror Commander | Scryfall ID: f81e3110-857c-4074-9c55-7e87c22051c9 | Oracle ID: 9abecd23-a2d9-43c7-8d01-f8afdc53026e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOU_CONTROL_AND_DO_NOT_OWN: Filter =
    Filter::And(&[Filter::Not(&Filter::OwnedByYou), Filter::ControlledByYou]);

/// What a permanent spell can be (CR 110.4a); a land is played, not cast.
const PERMANENT_SPELL: TypeSet = TypeSet::ARTIFACT
    .union(TypeSet::BATTLE)
    .union(TypeSet::CREATURE)
    .union(TypeSet::ENCHANTMENT)
    .union(TypeSet::PLANESWALKER);

card!(
    index = index::ARVINOX_THE_MIND_FLAIL,
    oracle_id = "9abecd23-a2d9-43c7-8d01-f8afdc53026e",
    scryfall_id = "f81e3110-857c-4074-9c55-7e87c22051c9",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Arvinox, the Mind Flail",
        mana_cost = mana!("{4}{B}{B}{B}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(9),
        toughness = Some(9),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::Not(&Condition::ControlCount(
                &YOU_CONTROL_AND_DO_NOT_OWN,
                3
            )))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::ExileBottomFaceDown {
                who: PlayerRel::EachOpponent,
                permission: ExilePermission::cast(PlayWindow::WhileExiled)
                    .with_spell_types(PERMANENT_SPELL)
                    .spend_mana_as_any_color(),
            }]
        ),
    ],
);
