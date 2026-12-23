//! Invented scripts for two piles a card makes and somebody chooses between.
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

const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True";

#[test]
fn a_pile_is_turned_up_and_an_opponent_chooses() {
    assert_reads(
        &format!(
            "Name:Bargain\nManaCost:2 B\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | ExileFaceDown$ True | SubAbility$ Next\nSVar:Next:DB$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True | ExileFaceDown$ True | SubAbility$ Mine\nSVar:Mine:DB$ TwoPiles | Zone$ Exile | DefinedPiles$ Remembered,Imprinted | ChosenPile$ Up | SubAbility$ Theirs | KeepRemembered$ True\nSVar:Up:DB$ SetState | Defined$ Remembered | Mode$ TurnFaceUp\nSVar:Theirs:DB$ TwoPiles | Zone$ Exile | DefinedPiles$ Remembered,Imprinted | Chooser$ Opponent | ChosenPile$ Keep | UnchosenPile$ Bury | SubAbility$ Forget\nSVar:Keep:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Hand\nSVar:Bury:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Graveyard\n{FORGET}\nOracle:Exile the top two cards of your library in a face-down pile, then exile the next top two cards of your library in another face-down pile. Look at the cards in each pile, then turn a pile of your choice face up. An opponent chooses one of those piles. Put all cards in the chosen pile into your hand and the rest into your graveyard."
        ),
        &[
            "count: Amount::Fixed(4), reveal_all: false",
            "PeekPickDest::ExileFaceDown { seen_by: Some(PlayerRel::You) }",
            "Effect::ChooseGivenPile { pile_chooser: PlayerRel::You, first: GivenPile::First(2)",
            "Effect::ChooseGivenPile { pile_chooser: PlayerRel::EachOpponent, first: GivenPile::FaceDown",
        ],
        &[
            (
                "Defined$ Remembered | Origin$ Exile | Destination$ Hand",
                "Defined$ Remembered | Origin$ Exile | Destination$ Library",
            ),
            ("Mode$ TurnFaceUp", "Mode$ TurnFaceDown"),
            ("Chooser$ Opponent | ", ""),
        ],
    );
}

#[test]
fn a_hidden_pile_and_an_open_one_are_offered() {
    assert_reads(
        &format!(
            "Name:Show\nManaCost:4 U\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | ExileFaceDown$ True | SubAbility$ Next\nSVar:Next:DB$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True | SubAbility$ Theirs\nSVar:Theirs:DB$ TwoPiles | Zone$ Exile | DefinedPiles$ Remembered,Imprinted | Chooser$ Opponent | ChosenPile$ Bury | UnchosenPile$ Cast | SubAbility$ Forget\nSVar:Bury:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Graveyard\nSVar:Cast:DB$ Play | Defined$ Remembered | ValidSA$ Spell | WithoutManaCost$ True | Optional$ True | Amount$ 1 | ForgetPlayed$ True | SubAbility$ Rest\nSVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Exile | Destination$ Hand\n{FORGET}\nOracle:Exile the top two cards of your library in a face-down pile, then exile the top two cards of your library in a face-up pile. An opponent chooses one of those piles. Put that pile into your graveyard. Look at the cards in the other pile. You may cast a spell from among them without paying its mana cost. Put the rest into your hand."
        ),
        &[
            "PeekPickDest::ExileFaceDown { seen_by: None }",
            "Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(2) }",
            "Effect::ChooseGivenPile { pile_chooser: PlayerRel::EachOpponent, first: GivenPile::FaceDown",
            "StateTransition::LookedAt",
            "Effect::Play { source: PlaySource::Remembered",
        ],
        &[
            ("ForgetPlayed$ True | ", ""),
            ("Look at the cards in the other pile. ", ""),
        ],
    );
}
