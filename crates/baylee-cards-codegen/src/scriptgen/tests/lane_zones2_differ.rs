//! Invented scripts for any number of cards that differ in one respect.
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

#[test]
fn cards_with_different_mana_values_return() {
    assert_reads(
        "Name:Years\nManaCost:3 G\nTypes:Sorcery\nA:SP$ ChangeZone | ChangeType$ Creature.YouOwn | Hidden$ True | Origin$ Graveyard | Destination$ Hand | DifferentCMC$ True | ChangeNum$ X\nSVar:X:Count$ValidGraveyard Creature.YouOwn\nOracle:Return any number of cards with different mana values from your graveyard to your hand.",
        &[
            "from: PickFrom::Zone(ChooseZone::Graveyard(PlayerRel::You))",
            "to: ChooseMove::Hand }, differ: SearchDistinct::ManaValues, rest: ChooseMove::None",
        ],
        &[
            (
                "SVar:X:Count$ValidGraveyard Creature.YouOwn",
                "SVar:X:Number$2",
            ),
            ("DifferentCMC$ True", "DifferentCMC$ True | Tapped$ True"),
            ("Return any number of", "Return up to two"),
        ],
    );
}

#[test]
fn cards_with_different_powers_are_taken() {
    assert_reads(
        "Name:Scout\nManaCost:2 G\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 5 | ChangeNum$ Any | WithDifferentPowers$ True | ChangeValid$ Creature | RestRandomOrder$ True | ForceRevealToController$ True\nOracle:Reveal the top five cards of your library. Put any number of creature cards with different powers from among them into your hand. Put the rest on the bottom of your library in a random order.",
        &[
            "from: PickFrom::RevealedTop(Amount::Fixed(5))",
            "to: ChooseMove::Hand }, differ: SearchDistinct::Powers, rest: ChooseMove::BottomOfLibraryRandom",
        ],
        &[
            ("RestRandomOrder$ True | ", ""),
            ("ChangeNum$ Any", "ChangeNum$ 2"),
            ("Oracle:Reveal", "Oracle:Look at"),
        ],
    );
}

#[test]
fn tokens_with_different_names_are_copied() {
    assert_reads(
        "Name:Muster\nManaCost:2 G\nTypes:Sorcery\nA:SP$ CopyPermanent | Choices$ Creature.token+YouCtrl | WithDifferentNames$ True\nOracle:Choose any number of creature tokens you control with different names. For each of them, create a token that's a copy of it.",
        &[
            "Effect::CaptureAffected { first: &[Effect::PickDifferent { from: PickFrom::Zone(ChooseZone::Battlefield)",
            "to: ChooseMove::None }, differ: SearchDistinct::Names, rest: ChooseMove::None }]",
            "Effect::ForEachRemembered { filter: &Filter::Any, effects: &[Effect::CreateTokenCopy { target: TargetSpec::EventObject",
        ],
        &[
            (
                "For each of them, create a token",
                "For one of them, create a token",
            ),
            (
                "WithDifferentNames$ True",
                "WithDifferentNames$ True | NumCopies$ 2",
            ),
        ],
    );
}
