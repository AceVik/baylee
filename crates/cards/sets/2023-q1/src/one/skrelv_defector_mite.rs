//! Skrelv, Defector Mite — {W} — Legendary Artifact Creature — Phyrexian Mite
//! Oracle: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! Oracle: Skrelv can't block.
//! Oracle: {W/P}, {T}: Choose a color. Another target creature you control gains toxic 1 and hexproof from that color until end of turn. It can't be blocked by creatures of that color this turn. ({W/P} can be paid with either {W} or 2 life.)
//! Set: ONE #33 — Phyrexia: All Will Be One | Scryfall ID: 60b565da-a49b-479c-b0c4-8ff3dd20cc0b | Oracle ID: 20053847-6623-493c-8cdb-a69cda3b1577
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);
static WHITE: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::White]));
static BLUE: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Blue]));
static BLACK: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black]));
static RED: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red]));
static GREEN: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Green]));

/// "Hexproof from that color until end of turn. It can't be blocked by
/// creatures of that color this turn."
const fn out_of_reach(of: &'static Filter) -> [Effect; 2] {
    [
        Effect::ModifyTargets {
            modifier: Modifier::HexproofFrom(of),
            duration: Duration::UntilEndOfTurn,
        },
        Effect::ModifyTargets {
            modifier: Modifier::CantBeBlockedBy(of),
            duration: Duration::UntilEndOfTurn,
        },
    ]
}

const fn if_chosen(color: Color, then: &'static [Effect]) -> Effect {
    Effect::IfCondition {
        condition: Condition::ChosenColorIs(color),
        then,
        otherwise: &[],
    }
}

static OF_WHITE: [Effect; 2] = out_of_reach(&WHITE);
static OF_BLUE: [Effect; 2] = out_of_reach(&BLUE);
static OF_BLACK: [Effect; 2] = out_of_reach(&BLACK);
static OF_RED: [Effect; 2] = out_of_reach(&RED);
static OF_GREEN: [Effect; 2] = out_of_reach(&GREEN);

card!(
    index = index::SKRELV_DEFECTOR_MITE,
    oracle_id = "20053847-6623-493c-8cdb-a69cda3b1577",
    scryfall_id = "60b565da-a49b-479c-b0c4-8ff3dd20cc0b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::CANT_BLOCK,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Skrelv, Defector Mite",
        mana_cost = mana!("{W}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::MITE],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        AbilityDef::Toxic { poison: 1 },
        activated!(
            cost!("{W/P}", TapSelf),
            &[
                Effect::ChooseColor,
                Effect::ModifyTargets {
                    modifier: Modifier::GainToxic(1),
                    duration: Duration::UntilEndOfTurn
                },
                if_chosen(Color::White, &OF_WHITE),
                if_chosen(Color::Blue, &OF_BLUE),
                if_chosen(Color::Black, &OF_BLACK),
                if_chosen(Color::Red, &OF_RED),
                if_chosen(Color::Green, &OF_GREEN)
            ],
            target = Some(TargetSpec::Object(&ANOTHER_CREATURE))
        ),
    ],
);
