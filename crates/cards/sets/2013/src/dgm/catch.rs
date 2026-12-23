//! Catch // Release — {1}{U}{R} — Sorcery // Sorcery
//! Oracle: Gain control of target permanent until end of turn. Untap it. It gains haste until end of turn.
//! Oracle: Fuse (You may cast one or both halves of this card from your hand.)
//! Oracle: Each player sacrifices an artifact, a creature, an enchantment, a land, and a planeswalker of their choice.
//! Oracle: Fuse (You may cast one or both halves of this card from your hand.)
//! Set: DGM #125 — Dragon's Maze | Scryfall ID: 29968873-56f3-4528-ab0b-f11dd67dd162 | Oracle ID: a7df5dc0-2564-4288-bc53-59affd896f79
//! Face: Catch — {1}{U}{R} — Sorcery
//! Face: Release — {4}{R}{W} — Sorcery
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// Five of each player's permanents, each for one of the five words only.
static ONE_OF_EACH: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: false,
    picks: &[
        GroupPick::one(&Filter::ARTIFACT),
        GroupPick::one(&Filter::CREATURE),
        GroupPick::one(&Filter::ENCHANTMENT),
        GroupPick::one(&Filter::LAND),
        GroupPick::one(&Filter::PLANESWALKER),
    ],
    falls_on: FallsOn::Chosen,
    fate: Fate::Sacrifice,
};

card!(
    index = index::CATCH,
    oracle_id = "a7df5dc0-2564-4288-bc53-59affd896f79",
    scryfall_id = "29968873-56f3-4528-ab0b-f11dd67dd162",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    fuse = true,
    faces = &[
        face!(
            name = "Catch",
            mana_cost = mana!("{1}{U}{R}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[
                    Effect::continuous(
                        &Filter::This,
                        Modifier::GainControl,
                        Duration::UntilEndOfTurn
                    ),
                    Effect::UntapTarget,
                    Effect::PumpTarget {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::HASTE,
                        duration: Duration::UntilEndOfTurn
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
            ),],
        ),
        face!(
            name = "Release",
            mana_cost = mana!("{4}{R}{W}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(&[Effect::ChooseThenAllAtOnce(&ONE_OF_EACH)]),],
        ),
    ],
);
