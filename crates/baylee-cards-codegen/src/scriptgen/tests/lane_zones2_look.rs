//! Invented scripts for looks at the top of a library: who picks, how many,
//! up to what total, and what the next steps say of the cards picked.
use super::*;

/// The abilities of a card that must read, one per line.
fn text(script: &str) -> String {
    let card = read(script);
    format!("{}\n{}", card.statics, card.abilities.join("\n"))
}

fn assert_reads(script: &str, parts: &[&str]) {
    let got = text(script);
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
}

fn assert_refused_without(script: &str, swaps: &[(&str, &str)]) {
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

fn spell(body: &str, oracle: &str) -> String {
    format!("Name:Lookout\nManaCost:X 2 U\nTypes:Sorcery\nA:SP$ {body}\nOracle:{oracle}")
}

#[test]
fn a_total_bounds_the_cards_picked() {
    let any = spell(
        "Dig | DigNum$ 6 | WithTotalCMC$ 5 | ChangeNum$ Any | ChangeValid$ Artifact | DestinationZone$ Battlefield | DestinationZone2$ Library | RestRandomOrder$ True",
        "Look at the top six cards of your library. Put any number of artifact cards with total mana value 5 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
    );
    assert_reads(
        &any,
        &[
            "Effect::ChooseWith { by: PlayerRel::You, count: None, most: Some((ChosenTotal::ManaValue, Amount::Fixed(5)))",
            "min_pick: 0, max_pick: u8::MAX",
            "picked: PeekPickDest::Battlefield { tapped: false }",
            "rest: PeekRestDest::BottomOfLibrary { random: true }",
        ],
    );
    assert_refused_without(
        &any,
        &[
            ("with total mana value 5 or less ", ""),
            ("RestRandomOrder$ True", "RestRandomOrder$ False"),
            ("ChangeNum$ Any", "ChangeNum$ All"),
            ("Look at the top", "Look at and reveal the top"),
        ],
    );
    let two = any
        .replace("ChangeNum$ Any", "ChangeNum$ 2 | Optional$ True")
        .replace("any number of", "up to two");
    assert_reads(&two, &["min_pick: 0, max_pick: 2", "Effect::ChooseWith"]);
    assert_refused_without(&two, &[("up to two", "two")]);
}

#[test]
fn another_player_picks() {
    let source = spell(
        "Dig | DigNum$ 4 | Reveal$ True | ChangeNum$ 1 | ChangeValid$ Card | DestinationZone$ Graveyard | DestinationZone2$ Hand | Choser$ Player.Opponent",
        "Reveal the top four cards of your library. An opponent chooses one of them. Put that card into your graveyard and the rest into your hand.",
    );
    assert_reads(
        &source,
        &[
            "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }, Effect::ChooseWith { by: PlayerRel::Chosen, count: None, most: None",
            "reveal_all: true",
            "picked: PeekPickDest::Graveyard, rest: PeekRestDest::Hand",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Reveal the top", "Look at the top"),
            ("An opponent chooses", "You choose"),
            ("Choser$ Player.Opponent", "Choser$ Player.Other"),
        ],
    );
    let target = spell(
        "Dig | ValidTgts$ Player | DigNum$ 3 | ChangeNum$ 1 | Choser$ Targeted | DestinationZone$ Library | LibraryPosition$ 0 | DestinationZone2$ Exile",
        "Target player looks at the top three cards of their library, puts one of them back on top of their library, then exiles the rest.",
    );
    assert_reads(
        &target,
        &[
            "by: PlayerRel::Chosen",
            "library: PlayerRel::Chosen",
            "picked: PeekPickDest::TopOfLibrary, rest: PeekRestDest::Exile",
        ],
    );
}

#[test]
fn a_counted_number_is_picked() {
    let source = spell(
        "Dig | DigNum$ Y | ChangeNum$ X | DestinationZone2$ Graveyard | SubAbility$ Pay\nSVar:Pay:DB$ LoseLife | LifeAmount$ X\nSVar:X:Count$xPaid\nSVar:Y:Count$xPaid/Twice",
        "Look at twice X cards from the top of your library. Put X cards from among them into your hand and the rest into your graveyard. You lose X life.",
    );
    assert_reads(
        &source,
        &[
            "count: Some(ChosenCount::Of(Amount::X))",
            "picked: PeekPickDest::Hand, rest: PeekRestDest::Graveyard",
            "Effect::LoseLife",
        ],
    );
    let up_to = spell(
        "Dig | DigNum$ 7 | ChangeNum$ X | Optional$ True | ChangeValid$ Creature.cmcLE3 | DestinationZone$ Battlefield | RestRandomOrder$ True\nSVar:X:Count$xPaid",
        "Look at the top seven cards of your library. Put up to X creature cards with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
    );
    assert_reads(&up_to, &["count: Some(ChosenCount::UpTo(Amount::X))"]);
    // A creature card may always be missed in secret.
    assert_refused_without(&up_to, &[(" | Optional$ True", "")]);
}

#[test]
fn what_was_picked_attacks_and_is_spoken_of() {
    let source = "Name:Vanguard\nManaCost:2 R W\nTypes:Creature Human\nPT:3/3\nT:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Find\nSVar:Find:DB$ Dig | DigNum$ 5 | ChangeNum$ 1 | Optional$ True | Reveal$ False | ChangeValid$ Creature.White | DestinationZone$ Battlefield | DestinationZone2$ Library | LibraryPosition$ -1 | RestRandomOrder$ True | Tapped$ True | Attacking$ True | RememberChanged$ True | SubAbility$ Pump\nSVar:Pump:DB$ Pump | Defined$ Remembered | KW$ Indestructible | SubAbility$ Done\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:Whenever this creature attacks, look at the top five cards of your library. You may put a white creature card from among them onto the battlefield tapped and attacking. It gains indestructible until end of turn. Put the rest of the cards on the bottom of your library in a random order.";
    assert_reads(
        source,
        &[
            "Effect::CaptureAffected { first: &[Effect::PeekAndReveal",
            "Effect::PutOntoBattlefieldAttacking",
            "INDESTRUCTIBLE",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("T:Mode$ Attacks", "T:Mode$ BecomesTarget"),
            ("Tapped$ True | Attacking$ True", "Attacking$ True"),
        ],
    );
}

#[test]
fn a_total_bounds_a_return_and_a_search() {
    let up_to_two = spell(
        "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.YouOwn | ChangeNum$ 2 | Hidden$ True | WithTotalCMC$ 5",
        "Return up to two creature cards with total mana value 5 or less from your graveyard to the battlefield.",
    );
    assert_reads(
        &up_to_two,
        &[
            "Effect::ChooseWith { by: PlayerRel::You, count: None, most: Some((ChosenTotal::ManaValue, Amount::Fixed(5))), effect: &Effect::Choose",
            "min: 0, max: Amount::Fixed(2)",
        ],
    );
    assert_refused_without(
        &up_to_two,
        &[
            ("with total mana value 5 or less ", ""),
            ("up to two", "two"),
            ("WithTotalCMC$ 5", "WithTotalCMC$ 5 | WithTotalPower$ 5"),
        ],
    );
    let search = format!(
        "{}\nSVar:N:Count$ValidLibrary Creature.YouOwn",
        spell(
            "ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Creature.YouOwn | ChangeNum$ N | WithTotalCMC$ 7",
            "Search your library for any number of creature cards with total mana value 7 or less, put them onto the battlefield, then shuffle.",
        )
    );
    assert_reads(
        &search,
        &["most: Some((ChosenTotal::ManaValue, Amount::Fixed(7))), effect: &Effect::SearchLibrary"],
    );
}

#[test]
fn every_player_keeps_what_the_total_allows() {
    let source = "Name:Lookout\nManaCost:2 W\nTypes:Sorcery\nA:SP$ ChooseCard | Defined$ Player | WithTotalPower$ 4 | Reveal$ True | SubAbility$ Rest\nSVar:Rest:DB$ SacrificeAll | ValidCards$ Creature.!ChosenCard\nOracle:Each player chooses any number of creatures they control with total power 4 or less, then sacrifices all other creatures they control.";
    assert_reads(
        source,
        &[
            "Effect::CaptureAffected { first: &[Effect::ForEachPlayer { players: PlayerRel::EachPlayer",
            "most: Some((ChosenTotal::Power, Amount::Fixed(4)))",
            "Effect::SacrificeAll",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("Creature.!ChosenCard", "Creature.ChosenCard"),
            ("Defined$ Player", "Defined$ Player.Opponent"),
        ],
    );
}

/// A script marks the cards picked with the word it uses for all of them; the
/// card says which it is, and one that only looks shows nobody the rest.
#[test]
fn a_look_never_shows_every_card() {
    let sorcery = |oracle: &str| {
        format!(
            "Name:Seeker\nManaCost:2 U\nTypes:Sorcery\n\
             A:SP$ Dig | DigNum$ 4 | Reveal$ True | ChangeValid$ Artifact | ChangeNum$ Any | DestinationZone$ Hand | DestinationZone2$ Library | RestRandomOrder$ True\nOracle:{oracle}"
        )
    };
    let enters = |oracle: &str| {
        format!(
            "Name:Seeker\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Dig\n\
             SVar:Dig:DB$ Dig | DigNum$ 6 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Artifact,Enchantment | RestRandomOrder$ True | Reveal$ True\nOracle:{oracle}"
        )
    };
    for (script, public) in [
        (
            sorcery(
                "Look at the top four cards of your library. You may reveal any number of artifact cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order.",
            ),
            false,
        ),
        (
            enters(
                "When Seeker enters, look at the top six cards of your library. You may reveal an artifact or enchantment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
            ),
            false,
        ),
        (
            sorcery(
                "Reveal the top four cards of your library. You may put any number of artifact cards from among them into your hand. Put the rest on the bottom of your library in a random order.",
            ),
            true,
        ),
        (
            enters(
                "When Seeker enters, reveal the top six cards of your library. You may put an artifact or enchantment card from among them into your hand. Put the rest on the bottom of your library in a random order.",
            ),
            true,
        ),
    ] {
        let card = read(&script);
        let text = card.abilities.join("\n");
        assert_eq!(
            text.contains("reveal_all: true"),
            public,
            "{script}\n{text}"
        );
    }
}

/// Whatever rule reads the line: a card that says "look at" is refused rather
/// than shown to everybody.
#[test]
fn a_look_read_as_a_reveal_is_refused() {
    let card = |oracle: &str| {
        format!(
            "Name:Seeker\nManaCost:U\nTypes:Sorcery\nA:SP$ PeekAndReveal | PeekAmount$ 2\nOracle:{oracle}"
        )
    };
    let shown = read(&card("Reveal the top two cards of your library."));
    assert!(shown.abilities[0].contains("Effect::RevealTop {"));
    assert!(refused(&card("Look at the top two cards of your library.")));
}
