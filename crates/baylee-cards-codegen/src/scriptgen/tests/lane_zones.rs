//! Invented scripts for the zone rules: one that reads and one, a word away,
//! whose meaning differs and which stays refused.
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

const ENTERS: &str = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Do\n";

fn enters(body: &str, oracle: &str) -> String {
    format!(
        "Name:Ferryman\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n{ENTERS}SVar:Do:{body}\nOracle:{oracle}"
    )
}

fn spell(body: &str, oracle: &str) -> String {
    format!("Name:Crossing\nManaCost:2 U\nTypes:Sorcery\nA:SP$ {body}\nOracle:{oracle}")
}

#[test]
fn an_ability_that_names_no_card_moves_its_source() {
    let source = "Name:Guest\nManaCost:2 U\nTypes:Creature Spirit\nPT:2/2\nA:AB$ ChangeZone | Cost$ U | Origin$ Battlefield | Destination$ Library | Shuffle$ True\nOracle:{U}: This creature's owner shuffles it into their library.";
    assert_reads(source, &["PutSourceOnTopOfLibrary", "ShuffleLibrary"]);
    // A spell has no permanent to move, and a noun the rule does not know
    // is not its source.
    assert!(refused(&spell(
        "ChangeZone | Origin$ Battlefield | Destination$ Library | Shuffle$ True",
        "Shuffle it into its owner's library."
    )));
    assert_refused_without(
        source,
        &[("Shuffle$ True", "Shuffle$ True | Imprint$ True")],
    );
}

#[test]
fn a_card_goes_from_the_graveyard_to_the_top_of_its_library() {
    let source = "Name:Bones\nManaCost:2 B\nTypes:Creature Skeleton\nPT:2/2\nA:AB$ ChangeZone | Cost$ 3 B | Defined$ Self | Origin$ Graveyard | Destination$ Library | LibraryPosition$ 0 | ActivationZone$ Graveyard\nOracle:{3}{B}: Put this card from your graveyard on top of your library.";
    assert_reads(
        source,
        &["PutSourceOnTopOfLibrary", "ActivationZone::Graveyard"],
    );
    assert_refused_without(source, &[("LibraryPosition$ 0", "LibraryPosition$ 2")]);
}

#[test]
fn a_word_that_repeats_the_line_is_not_a_second_instruction() {
    let bounce = spell(
        "ChangeZone | ValidTgts$ Creature | ChangeNum$ 1 | Origin$ Battlefield | Destination$ Hand",
        "Return target creature to its owner's hand.",
    );
    assert_reads(&bounce, &["Effect::bounce"]);
    assert_refused_without(&bounce, &[("ChangeNum$ 1", "ChangeNum$ 2")]);
    let sacrifice = "Name:Glass\nManaCost:U\nTypes:Creature Spirit\nPT:1/1\nT:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ Spell | Execute$ Do\nSVar:Do:DB$ Sacrifice | ValidCard$ Card.Self\nOracle:When this creature becomes the target of a spell, sacrifice it.";
    assert_reads(sacrifice, &["SacrificeSelf"]);
    assert_refused_without(
        sacrifice,
        &[("ValidCard$ Card.Self", "ValidCard$ Creature.Other")],
    );
}

#[test]
fn a_search_for_a_quality_may_find_fewer() {
    // CR 701.23b, against CR 701.23d for a search that names no quality.
    let source = spell(
        "ChangeZone | Origin$ Library | Destination$ Battlefield | Tapped$ True | ChangeType$ Land.Basic | ChangeNum$ 4",
        "Search your library for four basic land cards, put them onto the battlefield tapped, then shuffle.",
    );
    let got = text(&source);
    assert_eq!(got.matches("Find::BATTLEFIELD_TAPPED").count(), 4, "{got}");
    assert!(got.contains("optional: true"), "{got}");
    assert_refused_without(
        &source,
        &[("Land.Basic", "Card"), ("ChangeNum$ 4", "ChangeNum$ Z")],
    );
}

#[test]
fn the_printed_sentence_says_whether_a_pick_is_shown() {
    let shown = enters(
        "DB$ Dig | DigNum$ 5 | ChangeNum$ 1 | ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | DestinationZone2$ Graveyard",
        "When this creature enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield tapped and the rest into your graveyard.",
    );
    assert_reads(&shown, &["reveal_all: true", "min_pick: 1"]);
    // Twice on one card, and the sentence could be about either look.
    let twice = shown.replace(
        "\nOracle:",
        "\nOracle:Look at the top card of your library.\\n",
    );
    assert!(refused(&twice));
}

#[test]
fn each_player_chooses_before_any_card_enters() {
    let may = spell(
        "ChangeZone | Origin$ Hand | Destination$ Battlefield | DefinedPlayer$ Player | ChangeType$ Creature,Land | Optional$ True",
        "Each player may put a creature or land card from their hand onto the battlefield.",
    );
    assert_reads(
        &may,
        &[
            "Effect::CaptureAffected",
            "players: PlayerRel::EachPlayer",
            "ChooseZone::Hand(PlayerRel::EventPlayer)",
            "min: 0",
            "owner_control: true",
        ],
    );
    // The sentence must say so, and an instant cannot enter.
    assert_refused_without(
        &may,
        &[
            ("Each player may put", "Each player puts"),
            ("Creature,Land", "Instant"),
        ],
    );
    let must = spell(
        "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | Hidden$ True | Mandatory$ True | DefinedPlayer$ Player | ChangeType$ Creature | ChangeNum$ 2",
        "Each player puts two creature cards from their graveyard onto the battlefield.",
    );
    assert_reads(
        &must,
        &["ZoneSel::GraveyardAll", "min: 2, max: Amount::Fixed(2)"],
    );
    assert_refused_without(
        &must,
        &[("Mandatory$ True | ", ""), ("Hidden$ True | ", "")],
    );
}

#[test]
fn as_many_as_they_hold_is_any_number() {
    let source = format!(
        "{}\nSVar:Put:DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Artifact,Land | DefinedPlayer$ Remembered | ChangeNum$ N\nSVar:N:Count$ValidHand Artifact.RememberedPlayerCtrl,Land.RememberedPlayerCtrl",
        enters(
            "DB$ RepeatEach | RepeatPlayers$ Player.Opponent | RepeatSubAbility$ Put",
            "When this creature enters, each opponent may put any number of artifact and/or land cards from their hand onto the battlefield.",
        )
    );
    assert_reads(
        &source,
        &[
            "players: PlayerRel::EachOpponent",
            "max: Amount::Fixed(255)",
        ],
    );
    assert_refused_without(&source, &[("ValidHand Artifact.", "ValidHand Creature.")]);
}

#[test]
fn each_other_player_searches_their_own_library() {
    let source = enters(
        "DB$ ChangeZone | Optional$ True | Origin$ Library | Destination$ Battlefield | ChangeType$ Land | DefinedPlayer$ Player.Other | ChangeNum$ 1 | ShuffleNonMandatory$ True",
        "When this creature enters, each other player may search their library for a land card and put that card onto the battlefield.",
    );
    assert_reads(
        &source,
        &[
            "players: PlayerRel::EachOtherPlayer",
            "owner_searches: true",
            "optional: true",
        ],
    );
    assert_refused_without(
        &source,
        &[("ChangeNum$ 1", "ChangeNum$ 2"), ("may search", "searches")],
    );
}

#[test]
fn cards_chosen_from_a_hand_go_on_top_of_that_library() {
    let yours = spell(
        "ChangeZone | ValidTgts$ Player | Origin$ Hand | Destination$ Library | ChangeType$ Card | ChangeNum$ 2 | LibraryPosition$ 0 | IsCurse$ True | Mandatory$ True",
        "Look at target player's hand and choose two cards from it. Put them on top of that player's library in any order.",
    );
    assert_reads(
        &yours,
        &[
            "chooser: PlayerRel::You, zone: ChooseZone::Hand(PlayerRel::Chosen)",
            "min: 2",
            "TopOfLibrary",
        ],
    );
    // A filtered choice would hide the rest of a hand you may look at.
    assert_refused_without(
        &yours,
        &[
            ("ChangeType$ Card", "ChangeType$ Creature"),
            ("LibraryPosition$ 0", "LibraryPosition$ 1"),
        ],
    );
    let theirs = spell(
        "ChangeZone | ValidTgts$ Player | Origin$ Hand | Destination$ Library | LibraryPosition$ 0 | ChangeType$ Card | ChangeNum$ 2 | Chooser$ Targeted | Mandatory$ True",
        "Target player puts two cards from their hand on top of their library.",
    );
    assert_reads(
        &theirs,
        &["PutFromHandOnTopFor { player: PlayerRel::Chosen, count: 2 }"],
    );
}

#[test]
fn a_card_chosen_from_a_revealed_hand_is_exiled() {
    let source = format!(
        "{}\nSVar:Take:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | DefinedPlayer$ Targeted | Chooser$ You | ChangeType$ Card.nonLand | ChangeNum$ 1 | Hidden$ True | Mandatory$ True",
        spell(
            "RevealHand | ValidTgts$ Opponent | SubAbility$ Take",
            "Target opponent reveals their hand. You choose a nonland card from it. Exile that card.",
        )
    );
    assert_reads(
        &source,
        &["Effect::RevealHand", "movement: ChooseMove::Exile"],
    );
    assert_refused_without(&source, &[(" | Mandatory$ True", "")]);
}

#[test]
fn one_search_finds_one_card_for_each_quality() {
    let source = spell(
        "ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ EACH Card.White & Card.Blue | ChangeNum$ 1",
        "Search your library for a white card and a blue card, reveal those cards, put them into your hand, then shuffle.",
    );
    assert_reads(
        &source,
        &[
            "SearchLibraryEach",
            "filters: &[&SEARCH1, &SEARCH2]",
            "Find::HAND",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("Card.White & ", "Card & "),
        ],
    );
}

#[test]
fn found_cards_go_on_top_in_any_order() {
    let source = format!(
        "{}\nSVar:N:Count$ValidLibrary Goblin+YouOwn",
        spell(
            "ChangeZone | Origin$ Library | Destination$ Library | LibraryPosition$ 0 | Reorder$ True | ChangeType$ Goblin | ChangeNum$ N",
            "Search your library for any number of Goblin cards, reveal them, then shuffle and put those cards on top in any order.",
        )
    );
    assert_reads(
        &source,
        &[
            "SearchLibraryFor",
            "Amount::Fixed(255)",
            "Find::TOP_OF_LIBRARY",
        ],
    );
    assert_refused_without(&source, &[("LibraryPosition$ 0", "LibraryPosition$ 2")]);
}

#[test]
fn another_library_is_searched_for_up_to_a_number() {
    let source = "Name:Purge\nManaCost:B B B\nTypes:Sorcery\nK:Kicker:4\nA:SP$ ChangeZone | Origin$ Library | Destination$ Exile | ValidTgts$ Player | ChangeType$ Card | ChangeNum$ X | Chooser$ You | Shuffle$ True\nSVar:X:Count$Kicked.9.2\nOracle:Kicker {4}\\nSearch target player's library for up to two cards, exile them, then that player shuffles. If this spell was kicked, instead search that player's library for up to nine cards, exile them, then that player shuffles.";
    assert_reads(
        source,
        &[
            "Effect::IfKicked { then:",
            "count: Amount::Fixed(9)",
            "count: Amount::Fixed(2)",
            "library: PlayerRel::Chosen",
        ],
    );
    // Without "up to" every card named must be found (CR 701.23d).
    assert!(refused(&source.replace("library for up to", "library for")));
}

#[test]
fn a_graveyard_choice_follows_the_printed_owner_and_word() {
    let each = "Name:Gather\nManaCost:2 G\nTypes:Sorcery\nA:SP$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Hidden$ True | ChangeType$ EACH Creature.YouOwn & Land.YouOwn\nOracle:Return up to one creature card and up to one land card from your graveyard to your hand.";
    assert_eq!(text(each).matches("Effect::ChooseCard {").count(), 2);
    assert_refused_without(
        each,
        &[("up to one land", "a land"), ("Land.YouOwn", "Land.OppOwn")],
    );
    let all = "Name:Year\nManaCost:2 G\nTypes:Sorcery\nA:SP$ ChangeZone | Origin$ Graveyard | Destination$ Library | Shuffle$ True | Hidden$ True | Mandatory$ True | DefinedPlayer$ Player | Chooser$ You | ChangeType$ Card | ChangeNum$ 3\nOracle:Choose three cards in each graveyard. Their owners shuffle those cards into their libraries.";
    assert_reads(
        all,
        &[
            "ZoneSel::GraveyardOf(PlayerRel::EventPlayer)",
            "min: 3",
            "ShuffleLibrary { who: PlayerRel::EventPlayer }",
        ],
    );
    assert_refused_without(
        all,
        &[
            ("Mandatory$ True | ", ""),
            ("Chooser$ You", "Chooser$ Player"),
        ],
    );
    let theirs = format!(
        "{}\nSVar:Take:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | Hidden$ True | ChangeType$ Artifact.OwnedBy TargetedPlayer | ChangeNum$ 1",
        spell(
            "Mill | NumCards$ 8 | ValidTgts$ Opponent | SubAbility$ Take",
            "Target opponent mills eight cards. You may put an artifact card from that player's graveyard onto the battlefield under your control.",
        )
    );
    assert_reads(
        &theirs,
        &[
            "ChooseZone::Graveyard(PlayerRel::Chosen)",
            "ChooseMove::Battlefield",
        ],
    );
    assert_refused_without(&theirs, &[("GainControl$ True | ", "")]);
}

#[test]
fn permanents_are_returned_without_targeting() {
    let source = enters(
        "DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Hidden$ True | ChangeType$ Land.YouCtrl | ChangeNum$ 2",
        "When this creature enters, return up to two lands you control to their owner's hand.",
    );
    assert_reads(
        &source,
        &[
            "min: 0, max: Amount::Fixed(2)",
            "movement: ChooseMove::Hand",
        ],
    );
    assert_reads(
        &source.replace("up to two", "a pair of"),
        &["min: 2, max: Amount::Fixed(2)"],
    );
    assert_refused_without(&source, &[("Land.YouCtrl", "Land")]);
}

#[test]
fn a_card_exiled_with_the_source_is_chosen_as_it_is_printed() {
    let source = "Name:Pen\nTypes:Land\nA:AB$ ChangeZone | Cost$ 1 T | ValidTgts$ Creature.YouOwn | Origin$ Battlefield | Destination$ Exile\nA:AB$ ChangeZone | Cost$ 2 T Sac<1/CARDNAME> | Origin$ Exile | Destination$ Battlefield | GainControl$ True | Mandatory$ True | Hidden$ True | ChangeType$ Card.ExiledWithSource\nOracle:{1}, {T}: Exile target creature you own.\\n{2}, {T}, Sacrifice this land: Return a creature card exiled with this land to the battlefield under your control.";
    assert_reads(
        source,
        &["zone: ChooseZone::LinkedExile, filter: &Filter::CREATURE, min: 1"],
    );
    assert_refused_without(
        source,
        &[("Mandatory$ True | ", ""), (".ExiledWithSource", "")],
    );
    // A graveyard is exiled without a link, so this would never find a card.
    let graveyard = format!(
        "{ENTERS}SVar:Do:DB$ ChangeZoneAll | ValidTgts$ Player | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card\nOracle:"
    );
    assert!(refused(&source.replace("Oracle:", &graveyard)));
}

#[test]
fn an_exiled_creature_returns_at_the_next_end_step() {
    let source = format!(
        "{}\nSVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | RememberObjects$ RememberedLKI | Execute$ Back | SubAbility$ Forget\nSVar:Back:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Battlefield | WithCountersType$ P1P1\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        spell(
            "ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ Later",
            "Exile target creature. At the beginning of the next end step, return that card to the battlefield under its owner's control with a +1/+1 counter on it.",
        )
    );
    assert_reads(
        &source,
        &[
            "TriggerRemember::EachExiledThisWay",
            "owner_control: true",
            "Some((CounterKind::P1P1, Amount::Fixed(1)))",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (" under its owner's control", ""),
            ("Phase$ End of Turn", "Phase$ Upkeep"),
            ("Origin$ Exile", "Origin$ Graveyard"),
        ],
    );
}

#[test]
fn an_owner_reveals_the_top_card_and_keeps_what_cannot_enter() {
    let source = format!(
        "{}\nSVar:Look:DB$ Dig | Defined$ TargetedOwner | DigNum$ 1 | Reveal$ True | ChangeNum$ All | ChangeValid$ Permanent | DestinationZone$ Battlefield | DestinationZone2$ Library | LibraryPosition2$ 0",
        spell(
            "ChangeZone | ValidTgts$ Permanent | Origin$ Battlefield | Destination$ Library | Shuffle$ True | SubAbility$ Look",
            "The owner of target permanent shuffles it into their library, then reveals the top card of their library. If it's a permanent card, they put it onto the battlefield.",
        )
    );
    assert_reads(
        &source,
        &[
            "library: PlayerRel::OwnerOfTarget",
            "RevealUntilRest::StayInLibrary",
            "under_your_control: false",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("DigNum$ 1", "DigNum$ 3"),
            ("ChangeValid$ Permanent", "ChangeValid$ Card"),
        ],
    );
    let each = spell(
        "Dig | Defined$ Player | DigNum$ 5 | Reveal$ True | ChangeNum$ All | ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | DestinationZone2$ Exile",
        "Each player reveals the top five cards of their library, puts all land cards revealed this way onto the battlefield tapped, and exiles the rest.",
    );
    assert_reads(
        &each,
        &[
            "players: PlayerRel::EachPlayer",
            "RevealUntilRest::Exile",
            "tapped: true",
        ],
    );
    assert_refused_without(&each, &[("ChangeNum$ All", "ChangeNum$ 2")]);
}

#[test]
fn any_number_of_cards_go_back_on_top() {
    let source = enters(
        "DB$ Dig | DigNum$ 4 | ChangeNum$ Any | ChangeValid$ Goblin | DestinationZone$ Library | LibraryPosition$ 0 | LibraryPosition2$ -1",
        "When this creature enters, look at the top four cards of your library, reveal any number of Goblin cards from among them, then put those cards on top of your library in any order and the rest on the bottom in any order.",
    );
    assert_reads(
        &source,
        &[
            "max_pick: u8::MAX",
            "PeekPickDest::TopOfLibrary",
            "BottomOfLibrary { random: false }",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("LibraryPosition2$ -1", "LibraryPosition2$ 0"),
            ("bottom in any", "bottom in a random"),
        ],
    );
}

#[test]
fn a_hand_is_looked_at_and_up_to_some_cards_are_discarded() {
    let source = spell(
        "Discard | ValidTgts$ Opponent | Mode$ LookYouChoose | Optional$ True | NumCards$ 2",
        "Look at target opponent's hand and choose up to two cards from it. That player discards those cards.",
    );
    assert_reads(
        &source,
        &[
            "LookAtChosenHand",
            "min: 0, max: Amount::Fixed(2)",
            "DiscardDefined",
        ],
    );
    // The script's target against the printed one, and a choice that is not
    // printed as one.
    assert_refused_without(
        &source,
        &[
            ("target opponent's", "target player's"),
            ("choose up to two", "choose two"),
        ],
    );
}

#[test]
fn the_chosen_creature_is_destroyed_not_sacrificed() {
    let source = spell(
        "Sacrifice | ValidTgts$ Opponent | SacValid$ Creature | Destroy$ True",
        "Target opponent chooses a creature they control. Destroy that creature.",
    );
    assert_reads(
        &source,
        &[
            "chooser: PlayerRel::Chosen",
            "Filter::ControlledByChooser",
            "Effect::Destroy",
        ],
    );
    assert_refused_without(&source, &[("Destroy$ True", "Destroy$ True | Amount$ 2")]);
}

#[test]
fn a_look_at_a_hand_is_yours_alone() {
    let source = "Name:Spy\nManaCost:1 U\nTypes:Creature Human\nPT:1/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Do\nSVar:Do:DB$ RevealHand | Defined$ TriggeredTarget | Look$ True\nOracle:Whenever this creature deals combat damage to a player, look at that player's hand.";
    let got = text(source);
    assert!(got.contains(
        "LookAtRandomFromHand { who: PlayerRel::DamagedPlayer, count: Amount::Fixed(255) }"
    ));
    assert!(!got.contains("RevealHand"));
    assert_refused_without(source, &[("Defined$ TriggeredTarget", "Defined$ Opponent")]);
}

#[test]
fn the_top_cards_are_put_back_in_any_order() {
    let source = "Name:Seer\nManaCost:1 U\nTypes:Creature Wizard\nPT:1/1\nA:AB$ RearrangeTopOfLibrary | Cost$ T | Defined$ You | NumCards$ X\nSVar:X:Count$Valid Wizard\nOracle:{T}: Look at the top X cards of your library, where X is the number of Wizards on the battlefield, then put them back in any order.";
    assert_reads(
        source,
        &[
            "count: Amount::CountOf",
            "PeekRestDest::TopAnyOrder",
            "max_pick: 0",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("Defined$ You", "Defined$ Opponent"),
            ("NumCards$ X", "NumCards$ X | MayShuffle$ True"),
        ],
    );
}
