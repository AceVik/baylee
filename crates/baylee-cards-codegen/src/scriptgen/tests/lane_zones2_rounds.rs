//! Invented scripts for looks whose cards are dealt with in rounds.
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
fn one_is_taken_and_lands_are_put_down() {
    assert_reads(
        "Name:Digger\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\nT:Mode$ AttackersDeclared | ValidAttackers$ Goblin.YouCtrl | Execute$ Look | TriggerZones$ Battlefield\nSVar:Look:DB$ Dig | DigNum$ N | ChangeNum$ 1 | Optional$ True | ChangeValid$ Card | DestinationZone$ Hand | DestinationZone2$ Library | LibraryPosition2$ 0 | SkipReorder$ True | RememberChanged$ True | SubAbility$ Rest\nSVar:Rest:DB$ Dig | DigNum$ Left | ChangeNum$ Any | ChangeValid$ Land | Tapped$ True | DestinationZone$ Battlefield | DestinationZone2$ Graveyard | SubAbility$ Forget\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:N:TriggerObjectsAttackers$Amount\nSVar:Left:SVar$N/Minus.Taken\nSVar:Taken:Remembered$Amount\nOracle:Whenever one or more Goblins you control attack, look at that many cards from the top of your library. You may put one of them into your hand. Then put any number of land cards from among them onto the battlefield tapped and the rest into your graveyard.",
        &[
            "count: Amount::EventAmount, reveal_all: false",
            "max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Hand",
            "movement: ChooseMove::Battlefield { tapped: true }",
            "not_chosen_movement: ChooseMove::Graveyard",
        ],
        &[
            ("SVar$N/Minus.Taken", "SVar$N/Plus.Taken"),
            ("Tapped$ True | ", ""),
            (
                "and the rest into your graveyard",
                "and the rest on the bottom of your library",
            ),
        ],
    );
}

#[test]
fn an_opponent_and_you_take_turns() {
    assert_reads(
        "Name:Bargain\nManaCost:2 U\nTypes:Sorcery\nA:SP$ Dig | DigNum$ 5 | Reveal$ True | ChangeNum$ 1 | ChangeValid$ Card | DestinationZone$ Hand | DestinationZone2$ Library | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ B\nSVar:B:DB$ Dig | DigNum$ 4 | Reveal$ True | Choser$ Opponent | SetChosenPlayer$ True | DestinationZone$ Library | LibraryPosition$ -1 | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ C\nSVar:C:DB$ Dig | DigNum$ 3 | Reveal$ True | ChangeNum$ 1 | ChangeValid$ Card | DestinationZone$ Hand | DestinationZone2$ Library | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ D\nSVar:D:DB$ Dig | DigNum$ 2 | Reveal$ True | Choser$ ChosenPlayer | DestinationZone$ Library | LibraryPosition$ -1 | DestinationZone2$ Hand | SubAbility$ E\nSVar:E:DB$ Cleanup | ClearChosenPlayer$ True\nOracle:Reveal the top five cards of your library. Put one of them into your hand. Then choose an opponent. They put one on the bottom of your library. Then you put one into your hand. Then they put one on the bottom of your library. Put the other into your hand.",
        &[
            "count: Amount::Fixed(5), reveal_all: true",
            "Effect::ChoosePlayerEx { chooser: PlayerRel::You",
            "chooser: PlayerRel::Chosen, zone: ChooseZone::Found, filter: &Filter::Any, min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::BottomOfLibrary, not_chosen_movement: ChooseMove::Hand",
        ],
        &[
            ("DigNum$ 3", "DigNum$ 2"),
            ("Choser$ ChosenPlayer", "Choser$ Opponent"),
            ("Put the other into your hand", "Exile the other"),
        ],
    );
}

#[test]
fn one_card_of_each_color_pair_is_taken() {
    let script = "Name:Guildmaster\nManaCost:3 G\nTypes:Creature Wizard\nPT:3/3\nT:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ Look\nSVar:Look:DB$ Dig | DigNum$ 8 | Reveal$ True | ForEachColorPair$ True | RestRandomOrder$ True\nOracle:When Guildmaster enters, reveal the top eight cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.";
    let card = read(script);
    let got = format!("{}\n{}", card.statics, card.abilities.join("\n"));
    assert_eq!(
        got.matches("movement: ChooseMove::Hand, ").count(),
        10,
        "{got}"
    );
    assert_eq!(got.matches("min: 1, max: Amount::Fixed(1)").count(), 10);
    assert!(got.contains("not_chosen_movement: ChooseMove::BottomOfLibraryRandom"));
    assert!(got.contains("count: Amount::Fixed(8), reveal_all: true"));
    assert!(refused(&script.replace(
        "For each color pair, choose",
        "For each color pair, you may choose"
    )));
}

#[test]
fn life_buys_the_top_card_off_a_library() {
    assert_reads(
        "Name:Rod\nManaCost:2\nTypes:Artifact\nA:AB$ PeekAndReveal | Cost$ T | ValidTgts$ Player | NoReveal$ True | RememberPeeked$ True | SubAbility$ Throw\nSVar:Throw:DB$ Dig | Defined$ Targeted | DestinationZone$ Graveyard | DigNum$ 1 | ChangeNum$ All | ConditionDefined$ Remembered | ConditionPresent$ Card.Creature | ConditionCompare$ GE1 | UnlessPayer$ You | UnlessCost$ PayLife<3> | UnlessSwitched$ True | SubAbility$ Forget\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True\nOracle:{T}: Look at the top card of target player's library. If it's a creature card, you may pay 3 life. If you do, put it into that player's graveyard.",
        &[
            "Effect::PeekAndReveal { library: PlayerRel::Chosen, count: Amount::Fixed(1), reveal_all: false",
            "Effect::PlayerMayPayLifeThen { player: PlayerRel::You, life: Amount::Fixed(3)",
            "not_chosen_movement: ChooseMove::Graveyard",
        ],
        &[
            ("PayLife<3>", "PayLife<2>"),
            ("UnlessSwitched$ True | ", ""),
            ("NoReveal$ True | ", ""),
        ],
    );
}
