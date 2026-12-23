//! Invented scripts for looks whose cards count once they have moved.
use super::*;

fn assert_reads(script: &str, parts: &[&str], swaps: &[(&str, &str)]) {
    let card = read(script);
    let got = format!("{}\n{}", card.statics, card.abilities.join("\n"));
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn symbols_of_the_cards_shown_mill() {
    assert_reads(
        &format!(
            "Name:Grind\nManaCost:U U\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 6 | Reveal$ True | ChangeNum$ 0 | RememberRevealed$ True | SubAbility$ Mill\nSVar:Mill:DB$ Mill | NumCards$ X | ValidTgts$ Opponent | SubAbility$ Forget\n{FORGET}\nSVar:X:Remembered$ChromaSource.Red\nOracle:Chroma — Reveal the top six cards of your library. For each red mana symbol in the mana costs of the revealed cards, target opponent mills a card. Then put the cards you revealed this way on the bottom of your library in any order."
        ),
        &[
            "count: Amount::Fixed(6), reveal_all: true",
            "Effect::Mill { amount: Amount::RememberedManaSymbols(ColorSet::of(Color::Red)), target: PlayerRel::Chosen }",
            "not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder",
        ],
        &[
            ("in any order", "in a random order"),
            ("ChromaSource.Red", "ChromaSource"),
        ],
    );
}

#[test]
fn symbols_of_the_cards_revealed_give_life() {
    assert_reads(
        &format!(
            "Name:Glow\nManaCost:2 G\nTypes:Instant\nA:SP$ Reveal | AnyNumber$ True | RememberRevealed$ True | SubAbility$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ X | SubAbility$ Forget\n{FORGET}\nSVar:X:Remembered$ChromaSource.Green\nOracle:Chroma — Reveal any number of cards in your hand. You gain 1 life for each green mana symbol in those cards' mana costs."
        ),
        &[
            "min: 0, max: Amount::Fixed(u32::MAX), if_revealed: &[]",
            "Amount::RememberedManaSymbols(ColorSet::of(Color::Green))",
        ],
        &[("AnyNumber$ True", "AnyNumber$ False")],
    );
}

#[test]
fn the_greatest_power_buried_gives_life() {
    assert_reads(
        &format!(
            "Name:Taste\nManaCost:2 B\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 3 | DestinationZone2$ Graveyard | NoReveal$ True | RememberMovedToZone$ 2 | SubAbility$ Gain\nSVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ X | SubAbility$ Forget\n{FORGET}\nSVar:X:Count$ValidGraveyard Creature.IsRemembered$GreatestCardPower\nOracle:Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard. You gain life equal to the greatest power among creature cards put into your graveyard this way."
        ),
        &[
            "count: Amount::Fixed(3), reveal_all: false",
            "min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Hand",
            "Amount::GreatestPowerAmong(&",
        ],
        &[
            ("RememberMovedToZone$ 2", "RememberMovedToZone$ 1"),
            ("GreatestCardPower", "GreatestCardToughness"),
        ],
    );
}

#[test]
fn a_cheap_instant_is_cast_and_anything_else_is_kept() {
    assert_reads(
        &format!(
            "Name:Find\nManaCost:2 U\nTypes:Sorcery\nA:SP$ Dig | Defined$ You | DigNum$ 4 | DestinationZone$ Exile | ExileFaceDown$ True | RememberChanged$ True | RestRandomOrder$ True | SubAbility$ Cast\nSVar:Cast:DB$ Play | Optional$ True | Defined$ Remembered | ValidSA$ Instant.cmcLE3 | WithoutManaCost$ True | ForgetPlayed$ True | SubAbility$ Keep\nSVar:Keep:DB$ ChangeZone | Origin$ Exile | Destination$ Hand | Defined$ Remembered | ForgetChanged$ True\nOracle:Look at the top four cards of your library. Exile one of them face down and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost if it's an instant spell with mana value 3 or less. If you don't, put that card into your hand."
        ),
        &[
            "min_pick: 1, max_pick: 1, picked: PeekPickDest::ExileFaceDown { seen_by: Some(PlayerRel::You) }",
            "Filter::And(&[Filter::INSTANT, Filter::CmcAtMost(3)])",
            "cost: PlayCostMode::WithoutPayingManaCost",
            "not_chosen_movement: ChooseMove::Hand",
        ],
        &[
            ("Instant.cmcLE3", "Instant.cmcLE4"),
            ("ExileFaceDown$ True | ", ""),
        ],
    );
}

#[test]
fn an_opponent_casts_the_card_they_take() {
    assert_reads(
        &format!(
            "Name:Lure\nManaCost:3 R\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 5 | Reveal$ True | Choser$ Opponent | SetChosenPlayer$ True | ChangeNum$ 1 | ChangeValid$ Card.nonLand | DestinationZone$ Exile | DestinationZone2$ Hand | RememberChanged$ True | SubAbility$ Cast\nSVar:Cast:DB$ Play | WithoutManaCost$ True | Controller$ ChosenPlayer | Optional$ True | Defined$ Remembered | SubAbility$ Forget\n{FORGET} | ClearChosenPlayer$ True\nOracle:Reveal the top five cards of your library. An opponent exiles a nonland card from among them, then you put the rest into your hand. That opponent may cast the exiled card without paying its mana cost."
        ),
        &[
            "count: Amount::Fixed(5), reveal_all: true",
            "chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered, filter: &Filter::NONLAND, min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Exile",
            "controller: PlayerRel::Chosen, count: PlayCount::One, cost: PlayCostMode::WithoutPayingManaCost",
        ],
        &[
            ("Controller$ ChosenPlayer", "Controller$ You"),
            (
                "put the rest into your hand",
                "put the rest into your graveyard",
            ),
        ],
    );
}

#[test]
fn any_number_with_a_total_comes_back() {
    let script = "Name:Fixer\nManaCost:4 B\nTypes:Artifact Creature Wizard\nPT:3/3\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Back\nSVar:Back:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | WithTotalCMC$ 5 | ChangeNum$ X | Hidden$ True | AnyNumber$ True | ChangeType$ Artifact.Creature+YouOwn\nSVar:X:Count$ValidGraveyard Artifact.Creature+YouOwn\nOracle:When Fixer enters, return any number of artifact creature cards with total mana value 5 or less from your graveyard to the battlefield.";
    assert_reads(
        script,
        &[
            "most: Some((ChosenTotal::ManaValue, Amount::Fixed(5)))",
            "zone: ChooseZone::Graveyard(PlayerRel::You)",
            "max: Amount::Fixed(u32::MAX), reveal_chosen: false, movement: ChooseMove::Battlefield { tapped: false }",
        ],
        &[
            (
                "Count$ValidGraveyard Artifact.Creature+YouOwn",
                "Count$ValidGraveyard Artifact.YouOwn",
            ),
            ("from your graveyard", "from a graveyard"),
        ],
    );
}
