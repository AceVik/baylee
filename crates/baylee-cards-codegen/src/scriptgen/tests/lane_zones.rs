//! Invented scripts for the zone rules: one that reads and one, a word away,
//! whose meaning differs and which stays refused.
use super::*;

/// The abilities of a card that must read, one per line.
fn text(script: &str) -> String {
    let card = read(script);
    format!("{}\n{}", card.statics, card.abilities.join("\n"))
}

pub(super) fn assert_reads(script: &str, parts: &[&str]) {
    let got = text(script);
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
}

pub(super) fn assert_refused_without(script: &str, swaps: &[(&str, &str)]) {
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

const ENTERS: &str = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Do\n";

pub(super) fn enters(body: &str, oracle: &str) -> String {
    format!(
        "Name:Ferryman\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n{ENTERS}SVar:Do:{body}\nOracle:{oracle}"
    )
}

pub(super) fn spell(body: &str, oracle: &str) -> String {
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
fn players_who_may_search_all_decide_first() {
    let source = enters(
        "DB$ ChangeZone | Optional$ True | Origin$ Library | Destination$ Battlefield | ChangeType$ Land | DefinedPlayer$ Player.Other | ChangeNum$ 1 | ShuffleNonMandatory$ True",
        "When this creature enters, each other player may search their library for a land card and put that card onto the battlefield. Then each player who searched their library this way shuffles.",
    );
    assert_reads(
        &source,
        &[
            "first: &[Effect::AskPlayers { players: PlayerRel::EachOtherPlayer, needs: AskNeeds::Search }]",
            "Effect::PlayersSearch { players: PlayerRel::RememberedPlayer",
            "count: Amount::Fixed(1), find: &Find::BATTLEFIELD, shuffle: SearchShuffle::Searched }",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("may search", "searches"),
            (" | ShuffleNonMandatory$ True", ""),
        ],
    );
    let several = with(
        &spell(
            "ChangeZone | Origin$ Library | Destination$ Hand | DefinedPlayer$ Player | ChangeType$ Artifact | Reveal$ True | Optional$ True | ShuffleNonMandatory$ True | ChangeNum$ X",
            "Each player may search their library for up to X artifact cards, reveal those cards, put them into their hand, then shuffle.",
        )
        .replace("ManaCost:2 U", "ManaCost:X U"),
        &[("X", "Count$xPaid")],
    );
    assert_reads(
        &several,
        &["count: Amount::X, find: &Find::HAND, shuffle: SearchShuffle::Searched }"],
    );
    assert_refused_without(
        &several,
        &[("for up to X artifact cards", "for X artifact cards")],
    );
}

/// A reminder speaks of "their graveyards" and says nothing about who chooses:
/// the sentence before it lets one player take one card.
#[test]
fn a_reminder_does_not_say_whose_graveyard_a_card_leaves() {
    let line = "DB$ ChangeZone | ChangeType$ Card | Origin$ Graveyard | Optional$ True | Hidden$ True | Destination$ Exile";
    for reminder in ["", " (Cards in their graveyards count as well.)"] {
        assert_reads(
            &enters(
                line,
                &format!(
                    "When this creature enters, you may exile a card from a graveyard.{reminder}"
                ),
            ),
            &["chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::EachPlayer)"],
        );
    }
    assert_reads(
        &enters(
            line,
            "When this creature enters, each player may exile a card from their graveyard.",
        ),
        &[
            "RepeatDomain::EachPlayer",
            "chooser: PlayerRel::EventPlayer, zone: ChooseZone::Graveyard(PlayerRel::EventPlayer)",
        ],
    );
}

/// The trigger's own "you may" and the one its line reads from the same
/// sentence are one question.
#[test]
fn a_card_you_may_exile_from_your_hand_is_asked_for_once() {
    let source = enters(
        "DB$ ChangeZone | Imprint$ True | Origin$ Hand | Destination$ Exile | ChangeType$ Creature | ChangeNum$ 1",
        "Imprint — When this creature enters, you may exile a creature card from your hand.",
    )
    .replace("Execute$ Do", "OptionalDecider$ You | Execute$ Do");
    assert_reads(
        &source,
        &[
            "&[Effect::MayDo { effects: &[Effect::ExileChosenFromHandWithSource(&Filter::CREATURE)] }]",
        ],
    );
    assert_eq!(text(&source).matches("Effect::MayDo {").count(), 1);
}

/// "You may … . If you do" is the payment's own question. "You may … unless
/// you pay" is a decision beside the payment, and the reader keeps both.
#[test]
fn a_payment_is_the_question_only_where_it_brings_the_effect() {
    let upkeep = |switched: &str, sentence: &str| {
        text(&format!(
            "Name:Ferryman\nManaCost:2 W\nTypes:Creature Wizard\nPT:2/2\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Do | OptionalDecider$ You | TriggerDescription$ {sentence}\n\
             SVar:Do:DB$ GainLife | LifeAmount$ 2 | UnlessCost$ PayLife<1> | UnlessPayer$ You{switched}\n\
             Oracle:{sentence}"
        ))
    };
    for (got, asked) in [
        (
            upkeep(
                " | UnlessSwitched$ True",
                "At the beginning of your upkeep, you may pay 1 life. If you do, you gain 2 life.",
            ),
            0,
        ),
        (
            upkeep(
                "",
                "At the beginning of your upkeep, you may gain 2 life unless you pay 1 life.",
            ),
            1,
        ),
    ] {
        assert!(got.contains("Effect::PlayerMayPay"), "{got}");
        assert_eq!(got.matches("Effect::MayDo {").count(), asked, "{got}");
    }
}

/// "A Goblin card" is any card of that kind, a kindred instant too; the script
/// says `Creature.Goblin` for it.
#[test]
fn a_card_of_a_kind_is_revealed_whether_it_is_a_creature_or_not() {
    for (noun, creature) in [("Goblin card", false), ("Goblin creature card", true)] {
        let got = text(&format!(
            "Name:Ferryman\nManaCost:2 W\nTypes:Creature Wizard\nPT:2/2\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Do | OptionalDecider$ You | TriggerDescription$ At the beginning of your upkeep, you may reveal a {noun} from your hand. If you do, you gain 2 life.\n\
             SVar:Do:DB$ GainLife | LifeAmount$ 2 | UnlessCost$ Reveal<1/Creature.Goblin> | UnlessPayer$ You | UnlessSwitched$ True\n\
             Oracle:At the beginning of your upkeep, you may reveal a {noun} from your hand. If you do, you gain 2 life."
        ));
        assert!(got.contains("creature::GOBLIN"), "{got}");
        assert_eq!(got.contains("Filter::CREATURE"), creature, "{noun}: {got}");
    }
}

/// A creature exiled instead of dying was destroyed all the same, and the
/// script remembers it either way. The printed verb decides.
#[test]
fn a_creature_that_dies_this_way_is_asked_whether_it_died() {
    let purge = |condition: &str, sentence: &str| {
        text(&format!(
            "Name:Purge\nManaCost:B R\nTypes:Sorcery\n\
             A:SP$ Destroy | ValidTgts$ Creature | RememberLKI$ True | SubAbility$ Hurt | SpellDescription$ Destroy target creature. {sentence}\n\
             SVar:Hurt:DB$ DealDamage | Defined$ RememberedController | NumDmg$ Z | {condition} | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True\n\
             SVar:Y:Remembered$Amount\n\
             SVar:Z:RememberedLKI$CardPower\n\
             Oracle:Destroy target creature. {sentence}"
        ))
    };
    let died = "Amount::ThisWay(ThisWay::Died(&Filter::CREATURE))";
    let counted = "ConditionCheckSVar$ Y";
    let got = purge(
        counted,
        "If that creature dies this way, Purge deals damage equal to its power to its controller.",
    );
    assert!(
        got.contains(died) && !got.contains("RememberedCount"),
        "{got}"
    );
    let got = purge(
        counted,
        "If that creature is destroyed this way, Purge deals damage equal to its power to its controller.",
    );
    assert!(
        !got.contains("Died") && got.contains("RememberedCount"),
        "{got}"
    );
    // A condition of its own stands inside the question.
    let got = purge(
        "ConditionDefined$ RememberedLKI | ConditionPresent$ Creature.White",
        "If a white creature dies this way, Purge deals damage equal to its power to its controller.",
    );
    assert!(got.contains(died) && got.contains("Color::White"), "{got}");
}

/// "If a creature card is put into a graveyard this way" leaves a token out;
/// "if a nonred permanent is dealt damage this way", "if a Goblin is sacrificed
/// this way" and "if you do" count it. The script writes the same condition for
/// all of them.
#[test]
fn a_token_counts_unless_the_sentence_asks_for_a_card() {
    let reads = |first: &str, then: &str, clause: &str| {
        text(&format!(
            "Name:Crossing\nManaCost:2 B\nTypes:Sorcery\n\
             A:SP$ {first} | SubAbility$ Then\n\
             SVar:Then:DB$ {then} | ConditionDefined$ Remembered | SubAbility$ End\n\
             SVar:End:DB$ Cleanup | ClearRemembered$ True\n\
             Oracle:{clause}"
        ))
    };
    let returned = |clause: &str| {
        reads(
            "Destroy | ValidTgts$ Creature | RememberDestroyed$ True",
            "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | Defined$ Remembered | GainControl$ True | ConditionPresent$ Card.Creature",
            &format!(
                "Destroy target creature. {clause}, return it to the battlefield under your control."
            ),
        )
    };
    let burnt = |clause: &str| {
        reads(
            "DealDamage | ValidTgts$ Creature | NumDmg$ 4 | RememberDamaged$ True",
            "Sacrifice | SacValid$ Land | Defined$ You | ConditionPresent$ Card.nonRed | ConditionCompare$ GE1",
            &format!("Crossing deals 4 damage to target creature. {clause}, you sacrifice a land."),
        )
    };
    let sacrificed = |clause: &str| {
        reads(
            "Sacrifice | ValidTgts$ Player | SacValid$ Creature | RememberSacrificed$ True",
            "LoseLife | Defined$ Targeted | LifeAmount$ 2 | ConditionPresent$ Card.Goblin | ConditionCompare$ GE1",
            &format!("Target player sacrifices a creature. {clause}, that player loses 2 life."),
        )
    };
    for (got, leaves_tokens_out) in [
        (
            returned("If a creature card is put into a graveyard this way"),
            true,
        ),
        (
            burnt("If a nonred permanent card is dealt damage this way"),
            true,
        ),
        (
            burnt("If a nonred permanent is dealt damage this way"),
            false,
        ),
        (
            sacrificed("If a Goblin card is put into a graveyard this way"),
            true,
        ),
        (sacrificed("If a Goblin is sacrificed this way"), false),
        (sacrificed("If you do"), false),
    ] {
        assert!(got.contains("Effect::ForEachRemembered"), "{got}");
        assert_eq!(
            got.contains("NONTOKEN") || got.contains("IsToken"),
            leaves_tokens_out,
            "{got}"
        );
    }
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
    // The cards of a graveyard are exiled with it as well.
    let graveyard = format!(
        "{ENTERS}SVar:Do:DB$ ChangeZoneAll | ValidTgts$ Player | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card\nOracle:"
    );
    assert_reads(
        &source.replace("Oracle:", &graveyard),
        &["then: &[Effect::LinkRemembered]"],
    );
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

/// A script with the steps its first line names.
pub(super) fn with(script: &str, steps: &[(&str, &str)]) -> String {
    let mut out = script.to_string();
    for (name, body) in steps {
        out = format!("{out}\nSVar:{name}:{body}");
    }
    out
}

#[test]
fn an_opponent_is_ahead_in_lands_or_life() {
    let lands = with(
        &spell(
            "ChangeZone | ConditionPresent$ Land.YouCtrl | ConditionCompare$ LTX | Origin$ Library | Destination$ Hand | ChangeType$ Forest | ChangeNum$ 2",
            "If an opponent controls more lands than you, search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle.",
        ),
        &[("X", "Count$Valid Land.OppCtrl")],
    );
    assert_reads(
        &lands,
        &[
            "Condition::OpponentControlsMore(&Filter::LAND)",
            "Find::HAND",
        ],
    );
    // Another comparison, and a count of something else.
    assert_refused_without(
        &lands,
        &[
            ("LTX", "LEX"),
            ("Valid Land.OppCtrl", "Valid Creature.OppCtrl"),
        ],
    );
    let life = with(
        &spell(
            "GainLife | LifeAmount$ 3 | SubAbility$ Back",
            "You gain 3 life. Then if an opponent has more life than you, return Crossing to its owner's hand.",
        ),
        &[
            (
                "Back",
                "DB$ ChangeZone | ConditionLifeTotal$ You | ConditionLifeAmount$ LTX | Defined$ Parent | Origin$ Stack | Destination$ Hand",
            ),
            ("X", "PlayerCountOpponents$HighestLifeTotal"),
        ],
    );
    assert_reads(
        &life,
        &["LifeTotal(PlayerRel::MostLifeOrTied), op: AmountCmp::GreaterThan"],
    );
    assert_refused_without(&life, &[("LTX", "LEX")]);
}

#[test]
fn a_price_of_several_permanents_keeps_the_creature() {
    let source = enters(
        "DB$ Sacrifice | UnlessCost$ Sac<2/Island> | UnlessPayer$ You",
        "When this creature enters, sacrifice it unless you sacrifice two Islands.",
    );
    assert_reads(
        &source,
        &[
            "PlayerMaySacrificeNOr",
            "count: 2, effect: &Effect::SacrificeSelf",
        ],
    );
    assert_refused_without(
        &source,
        &[("UnlessPayer$ You", "UnlessPayer$ TriggeredPlayer")],
    );
}

#[test]
fn a_price_in_cards_is_offered_to_who_can_pay_it() {
    let source = enters(
        "AB$ ChangeZone | Cost$ Discard<2/Card> | Origin$ Graveyard | Destination$ Hand | ChangeType$ Creature.YouOwn | ChangeNum$ 1 | Hidden$ True | Mandatory$ True",
        "When this creature enters, you may discard two cards. If you do, return a creature card from your graveyard to your hand.",
    );
    assert_reads(
        &source,
        &[
            // Who has fewer cards is not asked (`resolve::price_together`).
            "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::You, cost: cost!(Discard(&Filter::Any), Discard(&Filter::Any)), paid: &[Effect::ChooseFromYourGraveyard",
            "unpaid: &[] }",
        ],
    );
    assert_refused_without(&source, &[("If you do, return", "Return")]);
    let mill = source
        .replace("Discard<2/Card>", "Mill<3>")
        .replace("discard two cards", "mill three cards");
    // Nor who has fewer cards to mill (`engine::cost_deeds`).
    assert_reads(
        &mill,
        &["cost: cost!(Do(CostDeed::Mill(3))), paid: &[Effect::ChooseFromYourGraveyard"],
    );
}

#[test]
fn a_card_moves_with_its_target() {
    let source = "Name:Silt\nManaCost:2 G\nTypes:Creature Elemental\nPT:2/2\nA:AB$ ChangeZone | Cost$ 2 G | Origin$ Graveyard | Destination$ Battlefield | ActivationZone$ Graveyard | ValidTgts$ Land.YouOwn | ThisDefinedAndTgts$ Self | Tapped$ True\nOracle:{2}{G}: Return this card and target land card from your graveyard to the battlefield tapped.";
    assert_reads(
        source,
        &[
            "subject: MoveSubject::SourceAndTargets(TargetSpec::CardInGraveyard(",
            "expected_origin: Some(ZoneRef::Graveyard), blink: false, owner_control: false, tapped: true",
        ],
    );
    assert_refused_without(
        source,
        &[("Tapped$ True", "Tapped$ True | WithCountersType$ P1P1")],
    );
    let shuffled = "Name:Eddy\nManaCost:2 U\nTypes:Creature Elemental\nPT:2/2\nA:AB$ ChangeZone | Cost$ 2 U T | ValidTgts$ Creature | ThisDefinedAndTgts$ Self | Origin$ Battlefield | Destination$ Library | LibraryPosition$ 0 | Shuffle$ True\nOracle:{2}{U}, {T}: Put Eddy and target creature on top of their owners' libraries, then those players shuffle.";
    assert_reads(
        shuffled,
        &["Effect::ShuffleSourceAndTargetsIntoOwnersLibraries"],
    );
    assert_refused_without(shuffled, &[(" | Shuffle$ True", "")]);
}

#[test]
fn a_source_and_a_graveyard_go_into_one_library() {
    let source = "Name:Urn\nManaCost:1\nTypes:Artifact\nA:AB$ ChangeZone | Cost$ 2 T | Defined$ Valid Card.Self & ValidGraveyard Card.YouOwn | Destination$ Library | Shuffle$ True\nOracle:{2}, {T}: Shuffle Urn and your graveyard into their owner's library.";
    assert_reads(
        source,
        &["PutSourceOnBottomOfLibrary", "hand: false, graveyard: true"],
    );
    assert_refused_without(source, &[("Card.YouOwn", "Creature.YouOwn")]);
}

#[test]
fn a_creature_and_a_land_enter_together() {
    let source = enters(
        "DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ EACH Creature & Land | Optional$ True",
        "When this creature enters, you may put a creature card and/or a land card from your hand onto the battlefield.",
    );
    assert_reads(
        &source,
        &["Effect::PickEach { from: PickFrom::Zone(ChooseZone::Hand(PlayerRel::You))"],
    );
    assert_refused_without(&source, &[("& Land", "& Instant"), ("and/or a", "or a")]);
}

#[test]
fn a_search_costs_the_searcher_its_place() {
    let source = with(
        &enters(
            "DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | Tapped$ True | ChangeType$ Land.Basic | NoShuffle$ True | SubAbility$ Under",
            "When this creature enters, you may search your library for a basic land card and put it onto the battlefield tapped. If you search your library this way, put this creature on the bottom of its owner's library, then shuffle.",
        ),
        &[(
            "Under",
            "DB$ ChangeZone | Origin$ Battlefield | Destination$ Library | LibraryPosition$ -1 | Shuffle$ True",
        )],
    );
    assert_reads(
        &source,
        &["SearchLibraryBeforeShuffle", "PutSourceOnBottomOfLibrary"],
    );
    assert_refused_without(&source, &[("LibraryPosition$ -1", "LibraryPosition$ 0")]);
}

#[test]
fn a_card_at_random_comes_from_the_targets_graveyard() {
    let source = enters(
        "DB$ ChangeZone | ValidTgts$ Opponent | ChangeType$ Creature.OppOwn | ChangeNum$ 1 | Hidden$ True | Origin$ Graveyard | AtRandom$ True | Destination$ Battlefield | GainControl$ True",
        "When this creature enters, choose a creature card at random from target opponent's graveyard. Put that card onto the battlefield under your control.",
    );
    assert_reads(
        &source,
        &[
            "at_random: true",
            "ChooseZone::Graveyard(PlayerRel::Chosen)",
        ],
    );
    // Your own card does not lie in the target's graveyard.
    assert_refused_without(
        &source,
        &[
            ("Creature.OppOwn", "Creature.YouOwn"),
            ("GainControl$ True", "Tapped$ True"),
        ],
    );
}

#[test]
fn another_player_picks_from_a_graveyard() {
    let theirs = with(
        &enters(
            "DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | SubAbility$ Pick",
            "When this creature enters, choose an opponent. That player returns a card from their graveyard to their hand.",
        ),
        &[(
            "Pick",
            "DB$ ChangeZone | Hidden$ True | Mandatory$ True | ChangeType$ Card.ChosenCtrl | DefinedPlayer$ ChosenPlayer | Chooser$ ChosenPlayer | Origin$ Graveyard | Destination$ Hand",
        )],
    );
    assert_reads(
        &theirs,
        &[
            "ChoosePlayerFrom { among: PlayerRel::EachOpponent }",
            "chooser: PlayerRel::Chosen, zone: ChooseZone::Graveyard(PlayerRel::Chosen)",
        ],
    );
    assert_refused_without(&theirs, &[("Card.ChosenCtrl", "Card.YouOwn")]);
    let yours = enters(
        "DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | DefinedPlayer$ You | Chooser$ Opponent | Hidden$ True | Mandatory$ True | ChangeType$ Creature.YouOwn",
        "When this creature enters, return a creature card of an opponent's choice from your graveyard to your hand.",
    );
    assert_reads(
        &yours,
        &["chooser: PlayerRel::Chosen, zone: ChooseZone::Graveyard(PlayerRel::You)"],
    );
    assert_refused_without(&yours, &[("Mandatory$ True | ", "")]);
}

#[test]
fn returning_an_enchantment_saves_the_creature() {
    let source = with(
        &enters(
            "DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Hidden$ True | ChangeType$ Artifact | RememberChanged$ True | SubAbility$ Lose",
            "When this creature enters, sacrifice it unless you return an artifact to its owner's hand.",
        ),
        &[
            (
                "Lose",
                "DB$ Sacrifice | Defined$ Self | ConditionCheckSVar$ X | ConditionSVarCompare$ LT1",
            ),
            ("X", "Remembered$Amount"),
        ],
    );
    assert_reads(
        &source,
        &[
            "ThisWay::ReturnedToHand",
            "otherwise: &[Effect::SacrificeSelf]",
        ],
    );
    assert_refused_without(&source, &[("LT1", "GE1"), ("$Amount", "$CardPower")]);
}

#[test]
fn a_creature_that_was_a_wizard_draws_as_it_was() {
    let was = with(
        &spell(
            "ChangeZone | ValidTgts$ Creature.YouCtrl | Origin$ Battlefield | Destination$ Exile | RememberLKI$ True | Imprint$ True | SubAbility$ Back",
            "Exile target creature you control, then return it to the battlefield under its owner's control. If a Wizard was exiled this way, draw a card.",
        ),
        &[
            (
                "Back",
                "DB$ ChangeZone | Defined$ Imprinted | Origin$ All | Destination$ Battlefield | SubAbility$ Draw",
            ),
            (
                "Draw",
                "DB$ Draw | ConditionDefined$ RememberedLKI | ConditionPresent$ Wizard | SubAbility$ End",
            ),
            (
                "End",
                "DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            ),
        ],
    );
    let got = text(&was);
    assert_eq!(got.matches("Effect::Blink").count(), 2, "{got}");
    assert_refused_without(
        &was,
        &[(
            "ConditionDefined$ RememberedLKI",
            "ConditionDefined$ Imprinted",
        )],
    );
    let is = was
        .replace("RememberLKI$ True | Imprint$ True", "RememberTargets$ True")
        .replace("Defined$ Imprinted | Origin$ All", "Defined$ Remembered | Origin$ Exile | RememberChanged$ True | ForgetOtherRemembered$ True")
        .replace("$ RememberedLKI", "$ Remembered");
    let got = text(&is);
    assert!(
        got.contains("blink: true") && got.contains("Effect::ForEachRemembered { filter: &WAS"),
        "the new object is asked: {got}"
    );
}

#[test]
fn a_land_on_top_may_enter() {
    let source = with(
        &enters(
            "DB$ PeekAndReveal | PeekAmount$ 1 | NoReveal$ True | RememberPeeked$ True | SubAbility$ Put",
            "When this creature enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield.",
        ),
        &[(
            "Put",
            "DB$ ChangeZone | Optional$ True | Origin$ Library | Destination$ Battlefield | Defined$ Remembered | ConditionDefined$ Remembered | ConditionPresent$ Land | ConditionCompare$ GE1",
        )],
    );
    assert_reads(
        &source,
        &[
            "min_pick: 0, max_pick: 1",
            "rest: PeekRestDest::StayInOrder",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Optional$ True | ", ""),
            ("ConditionPresent$ Land", "ConditionPresent$ Instant"),
        ],
    );
}

#[test]
fn the_owner_of_the_card_mills() {
    let source = with(
        &spell(
            "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | ValidTgts$ Creature.OppOwn | SubAbility$ Mill",
            "Put target creature card from an opponent's graveyard onto the battlefield under your control. Then that player mills two cards.",
        ),
        &[("Mill", "DB$ Mill | NumCards$ 2 | Defined$ TargetedOwner")],
    );
    assert_reads(&source, &["target: PlayerRel::OwnerOfTarget"]);
    assert_refused_without(&source, &[("TargetedOwner", "ChosenPlayer")]);
}

#[test]
fn every_hand_is_discarded_before_anyone_draws() {
    let each = with(
        &spell(
            "RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Empty",
            "Each player discards all the cards in their hand, then draws that many cards minus two.",
        ),
        &[
            (
                "Empty",
                "DB$ Discard | Defined$ Player.IsRemembered | Mode$ Hand | RememberDiscarded$ True | SubAbility$ Fill",
            ),
            (
                "Fill",
                "DB$ Draw | NumCards$ X | Defined$ Player.IsRemembered | SubAbility$ End",
            ),
            ("End", "DB$ Cleanup | ClearRemembered$ True"),
            ("X", "Remembered$Amount/Minus.2"),
        ],
    );
    assert_reads(
        &each,
        &[
            "Effect::DiscardHand { who: PlayerRel::EachPlayer }, Effect::ForEachPlayer",
            "who: PlayerRel::EventPlayer }, subtract: 2",
        ],
    );
    assert_refused_without(
        &each,
        &[
            ("/Minus.2", "/Times.2"),
            ("RepeatPlayers$ Player", "RepeatPlayers$ Opponent"),
        ],
    );
    let may = with(
        &spell(
            "Discard | Mode$ Hand | Defined$ Player | Optional$ True | RememberDiscardingPlayers$ True | SubAbility$ Fill",
            "Each player may discard their hand and draw five cards.",
        ),
        &[("Fill", "DB$ Draw | Defined$ Remembered | NumCards$ 5")],
    );
    assert_reads(
        &may,
        &[
            "first: &[Effect::AskPlayers { players: PlayerRel::EachPlayer, needs: AskNeeds::Draw(5) }]",
            "then: &[Effect::DiscardHand { who: PlayerRel::RememberedPlayer }, Effect::DrawCardsFor {",
        ],
    );
    assert_refused_without(
        &may,
        &[("Draw | Defined$ Remembered", "Draw | Defined$ You")],
    );
    let hurts = with(
        &spell(
            "Discard | Mode$ Hand | Defined$ Player | Optional$ True | RememberDiscardingPlayers$ True | SubAbility$ Fill",
            "Each player may discard their hand and draw five cards. Then Crossing deals 4 damage to each opponent who discarded their hand this way.",
        ),
        &[
            (
                "Fill",
                "DB$ Draw | Defined$ Remembered | NumCards$ 5 | SubAbility$ Burn",
            ),
            (
                "Burn",
                "DB$ DamageAll | ValidPlayers$ Opponent.IsRemembered | NumDmg$ 4",
            ),
        ],
    );
    assert_reads(
        &hurts,
        &["target: TargetSpec::Player(PlayerRel::RememberedOpponent)"],
    );
    assert_refused_without(&hurts, &[("Opponent.IsRemembered", "Player.IsRemembered")]);
}

#[test]
fn each_opponent_may_scry() {
    let source = enters(
        "DB$ Scry | ScryNum$ 1 | Defined$ Opponent | Optional$ True",
        "When this creature enters, each opponent may scry 1.",
    );
    assert_reads(
        &source,
        &[
            "Effect::AskPlayers { players: PlayerRel::EachOpponent, needs: AskNeeds::Nothing }",
            "Effect::PlayerScries { player: PlayerRel::EventPlayer, amount: Amount::Fixed(1) }",
        ],
    );
    assert_refused_without(&source, &[(" | Optional$ True", "")]);
}

/// Sentences the engine gets wrong keep the whole card closed.
#[test]
fn a_rule_here_does_not_complete_a_card_with_a_known_fault() {
    let good = enters(
        "DB$ Scry | ScryNum$ 1 | Defined$ Opponent | Optional$ True",
        "When this creature enters, each opponent may scry 1.",
    );
    assert!(!refused(&good));
    for more in [
        "\\n{T}: Add {C}. When you do, mill two cards.",
        "\\nEach artifact creature you control gets +1/+1 for each other artifact creature you control.",
    ] {
        assert!(refused(&format!("{good}{more}")), "{more}");
    }
}

#[test]
fn a_revealed_hand_loses_a_chosen_card_or_something_else_happens() {
    let source = with(
        &spell(
            "RevealHand | ValidTgts$ Opponent | RememberRevealed$ True | SubAbility$ Pick",
            "Target opponent reveals their hand. You may choose a nonland card from it. If you do, that player discards that card. If you don't, that player discards two cards.",
        ),
        &[
            (
                "Pick",
                "DB$ ChooseCard | ChoiceZone$ Hand | Amount$ 1 | Choices$ Card.nonLand+IsRemembered | SubAbility$ Fork",
            ),
            (
                "Fork",
                "DB$ Branch | BranchConditionSVar$ Count$ChosenSize | TrueSubAbility$ One | FalseSubAbility$ Two",
            ),
            (
                "One",
                "DB$ Discard | DefinedCards$ ChosenCard | Defined$ Targeted | Mode$ Defined | SubAbility$ End",
            ),
            (
                "Two",
                "DB$ Discard | Defined$ Targeted | NumCards$ 2 | Mode$ TgtChoose | SubAbility$ End",
            ),
            (
                "End",
                "DB$ Cleanup | ClearRemembered$ True | ClearChosenCard$ True",
            ),
        ],
    );
    assert_reads(
        &source,
        &[
            "then: &[Effect::DiscardDefined { cards: DefinedObjects::Found }]",
            "otherwise: &[Effect::DiscardForPlayers { who: PlayerRel::Chosen, count: 2 }]",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Amount$ 1", "Amount$ 1 | Mandatory$ True"),
            ("Card.nonLand+IsRemembered", "Card.nonLand"),
        ],
    );
}

#[test]
fn two_kinds_of_card_are_chosen_from_a_revealed_hand() {
    let source = with(
        &spell(
            "RevealHand | ValidTgts$ Opponent | RememberRevealed$ True | SubAbility$ Low",
            "Target opponent reveals their hand. You choose from it a creature card and a card with mana value 5 or greater. That player discards those cards.",
        ),
        &[
            (
                "Low",
                "DB$ ChooseCard | Choices$ Card.IsRemembered+Creature | ChoiceZone$ Hand | Mandatory$ True | ForgetChosen$ True | SubAbility$ High",
            ),
            (
                "High",
                "DB$ ChooseCard | Choices$ Card.IsRemembered+cmcGE5 | ChoiceZone$ Hand | Mandatory$ True | ForgetChosen$ True | SubAbility$ Lose",
            ),
            (
                "Lose",
                "DB$ Discard | Mode$ Defined | DefinedCards$ ValidHand Card.!IsRemembered+OwnedBy Targeted | Defined$ Targeted",
            ),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::CaptureAffected",
            "DiscardDefined { cards: DefinedObjects::AllInZone { zone: ZoneSel::HandOf(PlayerRel::Chosen)",
        ],
    );
    assert_refused_without(
        &source,
        &[("Card.!IsRemembered+OwnedBy", "Card.IsRemembered+OwnedBy")],
    );
    let exiled = with(
        &spell(
            "RevealHand | ValidTgts$ Opponent | ImprintRevealed$ True | RememberTargets$ True | SubAbility$ Held",
            "Target opponent reveals their hand. You choose a creature card from it, then choose a creature card from their graveyard. Exile the chosen cards.",
        ),
        &[
            (
                "Held",
                "DB$ ChooseCard | ChoiceZone$ Hand | Choices$ Creature.IsImprinted | RememberChosen$ True | Mandatory$ True | SubAbility$ Dead",
            ),
            (
                "Dead",
                "DB$ ChooseCard | ChoiceZone$ Graveyard | Choices$ Creature.RememberedPlayerOwn | RememberChosen$ True | Mandatory$ True | SubAbility$ Gone",
            ),
            (
                "Gone",
                "DB$ ChangeZone | Defined$ RememberedCard | Origin$ Graveyard,Hand | Destination$ Exile",
            ),
        ],
    );
    assert_reads(
        &exiled,
        &[
            "ChooseZone::Hand(PlayerRel::Chosen)",
            "ChooseZone::Graveyard(PlayerRel::Chosen)",
        ],
    );
    assert_refused_without(&exiled, &[("Destination$ Exile", "Destination$ Library")]);
}

#[test]
fn a_card_found_on_top_enters_attacking() {
    let source = "Name:Vanguard\nManaCost:2 R\nTypes:Creature Human\nPT:2/2\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Do\nSVar:Do:DB$ Dig | DigNum$ 4 | ChangeNum$ 1 | ChangeValid$ Creature | DestinationZone$ Battlefield | Tapped$ True | Attacking$ True | RestRandomOrder$ True | Optional$ True\nOracle:Whenever Vanguard attacks, look at the top four cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order.";
    assert_reads(
        source,
        &[
            "Effect::PutOntoBattlefieldAttacking",
            "BottomOfLibrary { random: true }",
        ],
    );
    assert_refused_without(source, &[("Tapped$ True | ", "")]);
}

#[test]
fn an_exiled_creature_is_remembered_by_its_target() {
    let source = with(
        &spell(
            "ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature | RememberTargets$ True | ForgetOtherTargets$ True | SubAbility$ Later",
            "Exile target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.",
        ),
        &[
            (
                "Later",
                "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Back",
            ),
            (
                "Back",
                "DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield",
            ),
        ],
    );
    assert_reads(&source, &["TriggerRemember::EachExiledThisWay"]);
    assert_refused_without(
        &source,
        &[("Defined$ Remembered", "Defined$ DelayTriggerRemembered")],
    );
}

#[test]
fn cards_go_back_on_top_from_a_graveyard() {
    let source = enters(
        "DB$ ChangeZone | ChangeType$ Card.YouOwn | ChangeNum$ 3 | Origin$ Graveyard | Destination$ Library | Hidden$ True | Reorder$ True | Mandatory$ True",
        "When this creature enters, put three cards from your graveyard on top of your library in any order.",
    );
    assert_reads(
        &source,
        &["min: 3, max: Amount::Fixed(3), movement: ChooseMove::TopOfLibrary"],
    );
    assert_refused_without(
        &source,
        &[("Mandatory$ True", "LibraryPosition$ -1 | Mandatory$ True")],
    );
}

pub(super) fn dies(body: &str, oracle: &str) -> String {
    format!(
        "Name:Keeper\nManaCost:2 B\nTypes:Creature Cleric\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.Other+YouCtrl+nonToken | TriggerZones$ Battlefield | Execute$ Do\nSVar:Do:{body}\nOracle:{oracle}"
    )
}

pub(super) fn strikes(body: &str, oracle: &str) -> String {
    format!(
        "Name:Raider\nManaCost:2 B\nTypes:Creature Rogue\nPT:2/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | TriggerZones$ Battlefield | Execute$ Do\nSVar:Do:{body}\nOracle:{oracle}"
    )
}

pub(super) fn attacks(body: &str, oracle: &str) -> String {
    format!(
        "Name:Drover\nManaCost:2 R\nTypes:Creature Human\nPT:2/2\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Do\nSVar:Do:{body}\nOracle:{oracle}"
    )
}

#[test]
fn a_word_nobody_acts_on_is_not_a_question() {
    let mill = spell(
        "Mill | ValidTgts$ Player | NumCards$ 2 | Mode$ TgtChoose",
        "Target player mills two cards.",
    );
    assert_reads(&mill, &["Effect::Mill"]);
    assert_refused_without(&mill, &[("Mode$ TgtChoose", "Mode$ Defined")]);
    let search = spell(
        "ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Land.Basic | NumCards$ 1",
        "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
    );
    assert_reads(&search, &["Effect::SearchLibrary"]);
    assert_refused_without(&search, &[("NumCards$ 1", "NumCards$ 2")]);
    let own = "Name:Drifter\nManaCost:1 U\nTypes:Artifact\nA:AB$ ChangeZone | Cost$ U | Defined$ Self | Origin$ Battlefield | Destination$ Hand | Hidden$ True\nOracle:{U}: Return this artifact to its owner's hand.";
    assert_reads(own, &["TargetSpec::ThisObject"]);
    assert_refused_without(own, &[("Hidden$ True", "Hidden$ True | Chooser$ Opponent")]);
    let herd = with(
        &spell(
            "TargetOnly | ValidTgts$ Opponent | Choices$ Player | SubAbility$ Beasts",
            "Choose target opponent. You draw a card for each artifact that player controls.",
        ),
        &[
            ("Beasts", "DB$ Draw | NumCards$ X"),
            ("X", "Count$Valid Artifact.TargetedPlayerCtrl"),
        ],
    );
    assert_reads(&herd, &["who: PlayerRel::Chosen"]);
    assert_refused_without(&herd, &[("Choices$ Player", "Choices$ Creature")]);
}

#[test]
fn a_return_you_may_make_carries_what_follows_with_it() {
    let source = with(
        &attacks(
            "DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn | Optional$ True | RememberChanged$ True | SubAbility$ Quick",
            "Whenever this creature attacks, you may return target creature card from your graveyard to the battlefield. It gains haste until end of turn.",
        ),
        &[
            (
                "Quick",
                "DB$ Pump | Defined$ Remembered | KW$ Haste | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &["Effect::MayDo { effects: &[Effect::MoveAndModify"],
    );
    // What does not depend on the return would stand behind the choice too.
    assert_refused_without(
        &source,
        &[("Defined$ Remembered | KW", "Defined$ Self | KW")],
    );
    assert_refused_without(&source, &[("you may return target", "return target")]);
}

#[test]
fn an_attacker_taps_others_for_its_effect() {
    let source = attacks(
        "AB$ Pump | Cost$ tapXType<2/Creature> | Defined$ Self | NumAtt$ +2",
        "Whenever this creature attacks, you may tap two other untapped creatures you control. If you do, this creature gets +2/+0 until end of turn.",
    );
    assert_reads(
        &source,
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::You, cost: cost!(TapOther(&COST1), TapOther(&COST1)), paid: &[Effect::PumpFilter",
            "Filter::Another",
        ],
    );
    assert_refused_without(&source, &[("tapXType<2/Creature>", "tapXType<X/Creature>")]);
    assert_refused_without(&source, &[("you may tap", "tap")]);
}

#[test]
fn a_card_put_under_the_library_buys_the_effect() {
    let source = attacks(
        "AB$ Draw | Cost$ PutCardToLibFromGrave<1/-1/Creature> | NumCards$ 1",
        "Whenever this creature attacks, you may put a creature card from your graveyard on the bottom of your library. If you do, draw a card.",
    );
    assert_reads(
        &source,
        &[
            "ChooseZone::Graveyard(PlayerRel::You)",
            "ChooseMove::BottomOfLibrary",
        ],
    );
    // One put on top is a cost and no choice of this rule.
    assert_reads(
        &source.replace("<1/-1/", "<1/0/"),
        &["CostPart::MoveCard(&MoveCost { from: CostFrom::YourGraveyard, to: CostTo::LibraryTop"],
    );
    // Two cards are one price of two parts.
    assert_reads(
        &source.replace("<1/-1/", "<2/-1/"),
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether",
            "to: CostTo::LibraryBottom",
        ],
    );
}

#[test]
fn a_dead_creature_is_exiled_from_its_graveyard_and_copied() {
    let source = with(
        &dies(
            "DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Exile | RememberChanged$ True | SubAbility$ Copy",
            "Whenever another nontoken creature you control dies, exile it. If you do, create a token that's a copy of that creature.",
        ),
        &[
            (
                "Copy",
                "DB$ CopyPermanent | Defined$ TriggeredCardLKICopy | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    // By then the event's object is the card in exile, and "that creature" is
    // what died: a copy of something else, where it was one.
    assert_reads(
        &source,
        &[
            "Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any))",
            "Effect::CreateTokenCopyOfDeparted { amount: Amount::Fixed(1), mods: &[] }",
        ],
    );
    assert_refused_without(
        &source,
        &[("a copy of that creature", "a copy of that card")],
    );
    let plain = dies(
        "DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Exile",
        "Whenever another nontoken creature you control dies, exile it.",
    );
    assert_reads(&plain, &["Effect::ExileEventCardFromGraveyard"]);
    assert_refused_without(&plain, &[("Origin$ Graveyard", "Origin$ Hand")]);
}

#[test]
fn a_card_you_leave_in_the_graveyard_goes_to_hand() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Creature.YouOwn | Origin$ Graveyard | Destination$ Battlefield | Optional$ True | ConditionDefined$ Targeted | ConditionPresent$ Card.cmcLE2 | RememberChanged$ True | SubAbility$ Hand",
            "Choose target creature card in your graveyard. If it has mana value 2 or less, you may put it onto the battlefield. If you don't put it onto the battlefield, put it into your hand.",
        ),
        &[
            (
                "Hand",
                "DB$ ChangeZone | Defined$ Targeted | Origin$ Graveyard | Destination$ Hand | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::IfTargetMatchesElse",
            "Effect::MayDo",
            "GraveyardToHand",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (
                "ConditionPresent$ Card.cmcLE2",
                "ConditionPresent$ Card.IsPlotted",
            ),
            ("you may put it onto", "put it onto"),
        ],
    );
}

#[test]
fn a_struck_player_gives_up_a_card_you_may_play() {
    let source = with(
        &strikes(
            "DB$ ChangeZone | Origin$ Hand | Destination$ Exile | DefinedPlayer$ TriggeredTarget | Chooser$ TriggeredTarget | Hidden$ True | Mandatory$ True | ChangeType$ Card | ChangeNum$ 1 | RememberChanged$ True | SubAbility$ Play",
            "Whenever this creature deals combat damage to a player, that player exiles a card from their hand. You may play that card for as long as it remains exiled.",
        ),
        &[
            (
                "Play",
                "DB$ Effect | StaticAbilities$ May | RememberObjects$ Remembered | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Done",
            ),
            (
                "May",
                "Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "chooser: PlayerRel::DamagedPlayer, zone: ChooseZone::Hand(PlayerRel::DamagedPlayer)",
            "PlayWindow::WhileExiled",
        ],
    );
    assert_refused_without(&source, &[(" | Mandatory$ True", "")]);
}

#[test]
fn a_struck_player_returns_a_permanent_of_their_own() {
    let source = strikes(
        "DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Hidden$ True | ChangeType$ Creature.ControlledBy TriggeredTarget | ChangeNum$ 1 | Chooser$ TriggeredTarget | Mandatory$ True",
        "Whenever this creature deals combat damage to a player, that player returns a creature they control to its owner's hand.",
    );
    assert_reads(
        &source,
        &[
            "chooser: PlayerRel::DamagedPlayer",
            "Filter::ControlledByChooser",
        ],
    );
    assert_refused_without(
        &source,
        &[("Creature.ControlledBy TriggeredTarget", "Creature.YouCtrl")],
    );
}

#[test]
fn a_card_put_from_their_hand_is_yours_for_a_turn() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Opponent | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature | ChangeNum$ 1 | Chooser$ You | GainControl$ True | IsCurse$ True | RememberChanged$ True | SubAbility$ Quick",
            "Target opponent reveals their hand. You may put a creature card from it onto the battlefield under your control. That creature gains haste.",
        ),
        &[
            (
                "Quick",
                "DB$ Animate | Defined$ Remembered | Keywords$ Haste | Duration$ Permanent | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::RevealHand { who: PlayerRel::Chosen }, Effect::CaptureAffected",
            "ChooseMove::Battlefield { tapped: false }",
        ],
    );
    assert_refused_without(&source, &[("GainControl$ True | ", "")]);
}

#[test]
fn a_discard_you_may_ask_for_is_answered_with_a_card() {
    let source = with(
        &enters(
            "DB$ Discard | ValidTgts$ Player | Mode$ LookYouChoose | NumCards$ 1 | Optional$ True | RememberDiscarded$ True | SubAbility$ Draw",
            "When this creature enters, look at target player's hand. You may choose a card from it. If you do, that player discards that card, then draws a card.",
        ),
        &[
            (
                "Draw",
                "DB$ Draw | Defined$ Targeted | NumCards$ 1 | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::LookAtChosenHand, Effect::CaptureAffected",
            "DrawCardsFor",
        ],
    );
    assert_refused_without(&source, &[(" | Optional$ True", " | Optional$ Player")]);
}

#[test]
fn a_kind_of_card_returns_with_more_on_it() {
    let source = with(
        &spell(
            "Effect | RememberObjects$ Targeted | ReplacementEffects$ Enters | ExileOnMoved$ Graveyard | SubAbility$ Back",
            "Return target artifact or creature card from your graveyard to the battlefield. If a creature enters this way, it enters with an additional +1/+1 counter on it.",
        ),
        &[
            (
                "Enters",
                "Event$ Moved | ValidCard$ Creature.IsRemembered | Destination$ Battlefield | ReplaceWith$ More | ReplacementResult$ Updated",
            ),
            (
                "More",
                "DB$ PutCounter | Defined$ ReplacedCard | ETB$ True | CounterType$ P1P1 | CounterNum$ 1",
            ),
            (
                "Back",
                "DB$ ChangeZone | ValidTgts$ Artifact.YouOwn,Creature.YouOwn | Origin$ Graveyard | Destination$ Battlefield",
            ),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::EntersWith { filter: &Filter::CREATURE, kind: CounterKind::P1P1, amount: Amount::Fixed(1), effects: &[Effect::MoveAndModify",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (
                "Destination$ Battlefield | ReplaceWith",
                "Destination$ Hand | ReplaceWith",
            ),
            ("Updated", "Replaced"),
        ],
    );
}

#[test]
fn the_mana_spent_decides_how_a_card_returns() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Creature.YouOwn | Origin$ Graveyard | Destination$ Battlefield | ConditionManaNotSpent$ R | SubAbility$ More",
            "Return target creature card from your graveyard to the battlefield. If {R} was spent to cast this spell, that creature enters with an additional +1/+1 counter on it.",
        ),
        &[(
            "More",
            "DB$ ChangeZone | Defined$ Targeted | Origin$ Graveyard | Destination$ Battlefield | ConditionManaSpent$ R | WithCountersType$ P1P1",
        )],
    );
    assert_reads(
        &source,
        &["Amount::ManaColorSpentToCast(ManaColor::Red), 1"],
    );
    // Two colours would leave a case in which both returns run, or neither.
    assert_refused_without(
        &source,
        &[("ConditionManaSpent$ R", "ConditionManaSpent$ G")],
    );
}

#[test]
fn a_milled_card_taken_or_a_counter_instead() {
    let source = with(
        &enters(
            "DB$ Mill | NumCards$ 3 | Defined$ You | Imprint$ True | SubAbility$ Take",
            "When this creature enters, mill three cards. You may put a land card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature.",
        ),
        &[
            (
                "Take",
                "DB$ ChangeZone | Origin$ Graveyard,Exile | Destination$ Hand | ChangeType$ Land.IsImprinted+YouOwn | ChangeNum$ 1 | Hidden$ True | Optional$ True | RememberChanged$ True | SubAbility$ Grow",
            ),
            (
                "Grow",
                "DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | ConditionDefined$ Remembered | ConditionNotPresent$ Card | SubAbility$ Done",
            ),
            (
                "Done",
                "DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            ),
        ],
    );
    assert_reads(
        &source,
        &[
            "ChooseZone::Remembered",
            "Amount::RememberedCount",
            "Effect::AddCounter",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Land.IsImprinted+YouOwn", "Land.YouOwn"),
            ("ConditionNotPresent$ Card", "ConditionPresent$ Card"),
        ],
    );
}

#[test]
fn a_hand_goes_under_the_library_and_as_many_are_drawn() {
    let each = "Name:Sieve\nManaCost:4\nTypes:Artifact\nT:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | Execute$ Do\nSVar:Do:DB$ ChangeZoneAll | Defined$ TriggeredPlayer | DefinedPlayer$ TriggeredPlayer | ChangeType$ Card | Origin$ Hand | Destination$ Library | LibraryPosition$ -1 | RememberChanged$ True | SubAbility$ Draw\nSVar:Draw:DB$ Draw | Defined$ TriggeredPlayer | NumCards$ X | SubAbility$ Done\nSVar:X:Remembered$Amount\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:At the beginning of each player's upkeep, that player puts the cards in their hand on the bottom of their library in any order, then draws that many cards.";
    assert_reads(
        each,
        &[
            "ChooseMove::BottomOfLibraryChosenOrder",
            "ThisWay::PutIntoLibraryFromHand",
        ],
    );
    assert_refused_without(each, &[("Remembered$Amount", "Remembered$Amount/Plus.1")]);
    let some = with(
        &spell(
            "ChangeZone | Origin$ Hand | Destination$ Library | LibraryPosition$ -1 | ChangeType$ Card | ChangeNum$ Count$ValidHand Card.YouOwn | RememberChanged$ True | SubAbility$ Draw",
            "Put any number of cards from your hand on the bottom of your library, then draw that many cards plus one.",
        ),
        &[
            (
                "Draw",
                "DB$ Draw | NumCards$ Count$RememberedSize/Plus.1 | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(&some, &["Effect::PutAnyFromHandOnBottom", "offset: 1"]);
    assert_refused_without(&some, &[("/Plus.1", "/Plus.2"), ("/Plus.1", "")]);
}

#[test]
fn the_owner_of_a_countered_spell_gets_a_creature() {
    let source = with(
        &spell(
            "Counter | TargetType$ Spell | ValidTgts$ Card | RememberCountered$ True | SubAbility$ Put",
            "Counter target spell. If that spell is countered this way, its controller may put an artifact card from their hand onto the battlefield.",
        ),
        &[
            (
                "Put",
                "DB$ ChangeZone | DefinedPlayer$ TargetedController | Origin$ Hand | Destination$ Battlefield | ChangeType$ Artifact | ChangeNum$ 1 | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Amount::ThisWay(ThisWay::Countered)",
            "ChooseZone::Hand(PlayerRel::ControllerOfTarget)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeType$ Artifact", "ChangeType$ Instant"),
            (
                "DefinedPlayer$ TargetedController",
                "DefinedPlayer$ TargetedOwner",
            ),
        ],
    );
}

#[test]
fn a_card_you_do_not_put_goes_to_hand() {
    let source = with(
        &enters(
            "DB$ PeekAndReveal | PeekAmount$ 1 | NoReveal$ True | RememberPeeked$ True | SubAbility$ Put",
            "When this creature enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.",
        ),
        &[
            (
                "Put",
                "DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Battlefield | Optional$ True | ForgetChanged$ True | ConditionDefined$ Remembered | ConditionPresent$ Land | ConditionCompare$ GE1 | SubAbility$ Take",
            ),
            (
                "Take",
                "DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Hand | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(&source, &["rest: PeekRestDest::Hand"]);
    assert_refused_without(
        &source,
        &[(
            "Origin$ Library | Destination$ Hand",
            "Origin$ Library | Destination$ Exile",
        )],
    );
}

#[test]
fn an_exiled_card_returns_if_it_was_of_a_kind() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile | RememberTargets$ True | SubAbility$ Back",
            "Exile target creature. If that creature's mana value was 2 or less, return it to the battlefield tapped under your control. Exile it at the beginning of the next end step.",
        ),
        &[
            (
                "Back",
                "DB$ ChangeZone | Defined$ Remembered | ConditionDefined$ Targeted | ConditionPresent$ Permanent.cmcLE2 | Origin$ All | Destination$ Battlefield | GainControl$ True | Tapped$ True | AtEOT$ Exile | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::IfTargetMatchesElse",
            "blink: true",
            "tapped: true",
            "Effect::exile(",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("AtEOT$ Exile", "AtEOT$ Sacrifice"),
            ("GainControl$ True | ", ""),
        ],
    );
}

#[test]
fn a_card_taken_from_a_reveal_gains_life() {
    let source = with(
        &spell(
            "Dig | DigNum$ 4 | Reveal$ True | SkipReorder$ True | ChangeNum$ 1 | ChangeValid$ Card | LibraryPosition2$ 0 | RememberRevealed$ True | Imprint$ True | SubAbility$ Life",
            "Reveal the top four cards of your library and put one of them into your hand. You gain life equal to that card's mana value. Put all other cards revealed this way into your graveyard.",
        ),
        &[
            ("Life", "DB$ GainLife | LifeAmount$ X | SubAbility$ Rest"),
            (
                "Rest",
                "DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Library | Destination$ Graveyard | SubAbility$ Done",
            ),
            (
                "Done",
                "DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            ),
            ("X", "Imprinted$CardManaCost"),
        ],
    );
    assert_reads(
        &source,
        &["Amount::EventManaValue", "PeekRestDest::Graveyard"],
    );
    assert_refused_without(&source, &[("Destination$ Graveyard", "Destination$ Exile")]);
}

#[test]
fn each_player_pays_life_for_the_top_card() {
    let source = with(
        &enters(
            "DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Top",
            "When this creature enters, each player reveals the top card of their library, loses life equal to that card's mana value, then puts it into their hand.",
        ),
        &[
            (
                "Top",
                "DB$ Dig | Defined$ Remembered | DigNum$ 1 | Reveal$ True | ChangeNum$ All | ChangeValid$ Card | DestinationZone$ Hand | Imprint$ True | SubAbility$ Lose",
            ),
            (
                "Lose",
                "DB$ LoseLife | Defined$ Remembered | LifeAmount$ X | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearImprinted$ True"),
            ("X", "Imprinted$CardManaCost"),
        ],
    );
    assert_reads(
        &source,
        &["Effect::ForEachPlayer", "amount: Amount::EventManaValue"],
    );
    assert_refused_without(
        &source,
        &[("RepeatPlayers$ Player", "RepeatPlayers$ Player.Opponent")],
    );
}

#[test]
fn a_card_of_two_zones_is_asked_zone_by_zone() {
    let source = attacks(
        "DB$ ChangeZone | Origin$ Hand,Graveyard | Destination$ Battlefield | ChangeType$ Land.YouOwn | ChangeNum$ 1 | Hidden$ True | Tapped$ True",
        "Whenever this creature attacks, you may put a land card from your hand or graveyard onto the battlefield tapped.",
    );
    assert_reads(
        &source,
        &[
            "zone: ChooseZone::Hand(PlayerRel::You)",
            "otherwise: &[Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::You)",
            "min: 0",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("you may put", "put"),
            ("Destination$ Battlefield", "Destination$ Library"),
            ("ChangeType$ Land.YouOwn", "ChangeType$ Goblin.YouOwn"),
        ],
    );
    let kind = source.replace("ChangeType$ Land", "ChangeType$ Clue");
    assert_reads(&kind, &["subtypes::artifact::CLUE"]);
}

#[test]
fn a_card_of_two_zones_is_exiled_and_played() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Opponent | Origin$ Hand,Graveyard | Destination$ Exile | DefinedPlayer$ Targeted | Chooser$ You | ChangeType$ Card.nonLand | ChangeNum$ 1 | RememberChanged$ True | SubAbility$ Play",
            "Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it. You may play that card for as long as it remains exiled.",
        ),
        &[
            (
                "Play",
                "DB$ Effect | StaticAbilities$ May | RememberObjects$ Remembered | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Done",
            ),
            (
                "May",
                "Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::RevealHand { who: PlayerRel::Chosen }",
            "zone: ZoneSel::GraveyardOf(PlayerRel::Chosen)",
            "min: 1",
            "PlayWindow::WhileExiled",
        ],
    );
    assert_refused_without(&source, &[("Chooser$ You", "Chooser$ Targeted")]);
}

#[test]
fn an_owner_may_keep_a_permanent_on_top() {
    let source = with(
        &spell(
            "ChangeZone | ValidTgts$ Permanent.nonLand | Origin$ Battlefield | Destination$ Library | Optional$ True | DefinedPlayer$ TargetedOwner | Chooser$ TargetedOwner | LibraryPosition$ 0 | RememberChanged$ True | SubAbility$ Pay",
            "Choose target nonland permanent. Its owner may put it on the top of their library. If they do, they lose 2 life. If they didn't put the card on top of their library, they put it on the bottom.",
        ),
        &[
            (
                "Pay",
                "DB$ LoseLife | Defined$ TargetedOwner | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Under",
            ),
            (
                "Under",
                "DB$ ChangeZone | Defined$ Targeted | Origin$ Battlefield | Destination$ Library | LibraryPosition$ -1 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "Effect::MayDoFor { player: PlayerRel::OwnerOfTarget",
            "Effect::PutTargetOnBottomOfLibrary",
        ],
    );
    assert_refused_without(
        &source,
        &[("Chooser$ TargetedOwner", "Chooser$ TargetedController")],
    );
}

#[test]
fn a_group_leaves_and_comes_back_together() {
    let source = with(
        &spell(
            "ChangeZoneAll | ChangeType$ Creature.YouCtrl | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ Later",
            "Exile each creature you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.",
        ),
        &[
            (
                "Later",
                "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Back | RememberObjects$ RememberedLKI | SubAbility$ Done",
            ),
            (
                "Back",
                "DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Battlefield",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(
        &source,
        &[
            "linked: true",
            "step: DelayedStep::EndStep",
            "Effect::ReturnLinkedToBattlefield",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (
                "Origin$ Exile | Destination$ Battlefield",
                "Origin$ Exile | Destination$ Battlefield | Tapped$ True",
            ),
            ("Phase$ End of Turn", "Phase$ Upkeep"),
        ],
    );
}

#[test]
fn a_named_card_is_looked_for_in_the_hand_first() {
    let source = enters(
        "DB$ ChangeZone | Hidden$ True | Origin$ Library | OriginAlternative$ Graveyard,Hand | Destination$ Battlefield | ChangeType$ Card.YouOwn+namedOld Lantern",
        "When this creature enters, search your graveyard, hand, and/or library for a card named Old Lantern and put it onto the battlefield. If you search your library this way, shuffle.",
    );
    assert_reads(
        &source,
        &[
            "zone: ChooseZone::Hand(PlayerRel::You)",
            "Effect::SearchLibraryOrGraveyard",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (
                "OriginAlternative$ Graveyard,Hand",
                "OriginAlternative$ Exile,Hand",
            ),
            (
                "Destination$ Battlefield |",
                "Destination$ Battlefield | Tapped$ True |",
            ),
        ],
    );
}

#[test]
fn one_card_of_each_kind_is_taken_from_a_reveal() {
    let source = spell(
        "DigMultiple | DigNum$ 5 | Reveal$ True | ChangeValid$ Creature,Land | DestinationZone2$ Graveyard | Optional$ True",
        "Reveal the top five cards of your library. You may put a creature card and/or a land card from among them into your hand. Put the rest into your graveyard.",
    );
    assert_reads(
        &source,
        &[
            "Effect::PickEach { from: PickFrom::RevealedTop(Amount::Fixed(5))",
            "to: ChooseMove::Hand }], rest: ChooseMove::Graveyard }",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Reveal$ True | ", ""),
            ("Creature,Land", "Creature"),
            ("Creature,Land", "Creature,Land,Artifact"),
        ],
    );
}

#[test]
fn looked_cards_of_several_kinds_are_picked_together() {
    let three = enters(
        "DB$ DigMultiple | DigNum$ 6 | ChangeValid$ Card.Goblin,Card.Wizard,Card.Clue | SourceZone$ Library | DestinationZone$ Hand | DestinationZone2$ Library | LibraryPosition$ -1 | RestRandomOrder$ True | Optional$ True",
        "When this creature enters, look at the top six cards of your library. You may reveal a Goblin card, a Wizard card, and/or a Clue card from among them and put them into your hand. Put the rest on the bottom of your library in a random order.",
    );
    assert_reads(
        &three,
        &[
            "PickFrom::LookedTop { count: Amount::Fixed(6), reveal_picked: true }",
            "rest: ChooseMove::BottomOfLibraryRandom",
        ],
    );
    assert_refused_without(&three, &[("RestRandomOrder$ True | ", "")]);
    let hand = enters(
        "DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ EACH Creature & Land | Optional$ True",
        "When this creature enters, you may put a creature card and/or a land card from your hand onto the battlefield.",
    );
    assert_reads(
        &hand,
        &[
            "PickFrom::Zone(ChooseZone::Hand(PlayerRel::You))",
            "to: ChooseMove::Battlefield { tapped: false } }], rest: ChooseMove::None",
        ],
    );
}

#[test]
fn a_card_that_may_be_cast_is_not_played() {
    for (sentence, permission) in [
        ("You may cast that card", "Effect::ExileTopMayCast {"),
        ("You may play that card", "Effect::ExileTopToPlay {"),
    ] {
        let source = with(
            &spell(
                "Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ May",
                &format!("Exile the top card of your library. {sentence} this turn."),
            ),
            &[
                (
                    "May",
                    "DB$ Effect | StaticAbilities$ Play | RememberObjects$ Remembered | ForgetOnMoved$ Exile | SubAbility$ Done",
                ),
                (
                    "Play",
                    "Mode$ Continuous | Affected$ Card.IsRemembered | MayPlay$ True | AffectedZone$ Exile",
                ),
                ("Done", "DB$ Cleanup | ClearRemembered$ True"),
            ],
        );
        assert_reads(&source, &[permission]);
    }
}

#[test]
fn a_land_enters_and_another_kind_goes_to_hand() {
    let source = with(
        &spell(
            "Dig | DigNum$ 5 | Reveal$ True | ChangeNum$ 1 | Optional$ True | ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | DestinationZone2$ Library | LibraryPosition2$ 0 | SkipReorder$ True | RememberChanged$ True | SubAbility$ Again",
            "Reveal the top five cards of your library. You may put a land card from among them onto the battlefield tapped and a Goblin card from among them into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        &[
            (
                "Again",
                "DB$ Dig | DigNum$ X | ChangeNum$ 1 | Optional$ True | ChangeValid$ Goblin | RestRandomOrder$ True | SubAbility$ Done",
            ),
            ("Done", "DB$ Cleanup | ClearRemembered$ True"),
            ("X", "Count$Compare Y GE1.4.5"),
            ("Y", "Remembered$Amount"),
        ],
    );
    assert_reads(
        &source,
        &[
            "ChooseMove::Battlefield { tapped: true }",
            "ChooseMove::BottomOfLibraryRandom",
        ],
    );
    assert_refused_without(&source, &[("GE1.4.5", "GE1.5.5")]);
}

#[test]
fn an_exiled_card_put_away_buys_the_effect() {
    let source = enters(
        "AB$ ChangeZone | Cost$ ExiledMoveToGrave<1/Card.OppOwn/card an opponent owns> | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Hand",
        "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target creature to its owner's hand.",
    );
    assert_reads(
        &source,
        &[
            "ChooseZone::Exile(PlayerRel::EachOpponent)",
            "movement: ChooseMove::Graveyard, then: &[Effect::bounce(",
        ],
    );
    // Two cards are one price of two parts, and they are still an opponent's.
    assert_reads(
        &source.replace("ExiledMoveToGrave<1/", "ExiledMoveToGrave<2/"),
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether",
            "from: CostFrom::Exile",
            "PlayerRel::EachOpponent",
        ],
    );
}

#[test]
fn a_card_exiled_face_up_needs_no_reveal() {
    let source = with(
        &spell(
            "Dig | DigNum$ 1 | Reveal$ True | ChangeNum$ All | ChangeValid$ Card | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ DBEffect",
            "Exile the top card of your library. Until the end of your next turn, you may play that card.",
        ),
        &[
            (
                "DBEffect",
                "DB$ Effect | RememberObjects$ RememberedCard | StaticAbilities$ Play | Duration$ UntilTheEndOfYourNextTurn | SubAbility$ DBCleanup",
            ),
            (
                "Play",
                "Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile",
            ),
            ("DBCleanup", "DB$ Cleanup | ClearRemembered$ True"),
        ],
    );
    assert_reads(&source, &["window: PlayWindow::ThroughYourNextTurn"]);
    assert_refused_without(
        &source,
        &[(
            "DestinationZone$ Exile |",
            "DestinationZone$ Exile | ExileFaceDown$ True |",
        )],
    );
}
