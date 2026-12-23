//! Mythos of Snapdax — {2}{W}{W} — Sorcery
//! Oracle: Each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest. If {B}{R} was spent to cast this spell, you choose the permanents for each player instead.
//! Set: IKO #24 — Ikoria: Lair of Behemoths | Scryfall ID: 2712a1a3-dd28-44c8-a661-5bcf68d3acaa | Oracle ID: 4b0b4d16-1d2b-497e-a1ae-bfb89eece665
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ARTIFACT: Filter = Filter::And(&[Filter::ARTIFACT, Filter::NONLAND]);
static CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::NONLAND]);
static ENCHANTMENT: Filter = Filter::And(&[Filter::ENCHANTMENT, Filter::NONLAND]);
static PLANESWALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::NONLAND]);

static ONE_OF_EACH: &[GroupPick] = &[
    GroupPick::one(&ARTIFACT),
    GroupPick::one(&CREATURE),
    GroupPick::one(&ENCHANTMENT),
    GroupPick::one(&PLANESWALKER),
];

static THEY_CHOOSE: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: false,
    picks: ONE_OF_EACH,
    falls_on: FallsOn::TheRest(&Filter::NONLAND),
    fate: Fate::Sacrifice,
};

/// With {B}{R}: "you choose the permanents for each player instead".
static YOU_CHOOSE: GroupChoice = GroupChoice {
    you_choose: true,
    ..THEY_CHOOSE
};

card!(
    index = index::MYTHOS_OF_SNAPDAX,
    oracle_id = "4b0b4d16-1d2b-497e-a1ae-bfb89eece665",
    scryfall_id = "2712a1a3-dd28-44c8-a661-5bcf68d3acaa",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mythos of Snapdax",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::IfCondition {
        condition: Condition::All(&[
            Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Black), 1),
            Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Red), 1)
        ]),
        then: &[Effect::ChooseThenAllAtOnce(&YOU_CHOOSE)],
        otherwise: &[Effect::ChooseThenAllAtOnce(&THEY_CHOOSE)]
    }]),],
);
