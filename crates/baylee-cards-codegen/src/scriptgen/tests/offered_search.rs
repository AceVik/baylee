//! "May search" is asked before the search ([`super::super::offered_search`]).

use super::read;

/// The abilities of a creature that enters with `line`, printed as `oracle`.
fn said(line: &str, oracle: &str) -> String {
    read(&format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Seek | TriggerDescription$ {oracle}\n\
         SVar:Seek:DB$ ChangeZone | Origin$ Library | {line}\n\
         Oracle:{oracle}"
    ))
    .abilities
    .join("\n")
}

#[test]
fn a_search_its_player_may_decline_is_asked_for_first() {
    let text = said(
        "Destination$ Hand | ChangeType$ Goblin | ChangeNum$ 1 | Optional$ True",
        "When CARDNAME enters, you may search your library for a Goblin card, reveal it, put it into your hand, then shuffle.",
    );
    assert_eq!(text.matches("Effect::MayDo {").count(), 1, "{text}");
    assert!(text.contains("optional: false"), "{text}");
}

#[test]
fn up_to_two_is_no_question() {
    let text = said(
        "Destination$ Hand | ChangeType$ Goblin | ChangeNum$ 2 | Optional$ True",
        "When CARDNAME enters, search your library for up to two Goblin cards, reveal them, put them into your hand, then shuffle.",
    );
    assert!(!text.contains("Effect::MayDo"), "{text}");
}

#[test]
fn each_player_answers_for_their_own_library() {
    let text = said(
        "Destination$ Battlefield | DefinedPlayer$ Player | ChangeType$ Land.Basic | ChangeNum$ 1 | Optional$ True",
        "When CARDNAME enters, each player may search their library for a basic land card, put it onto the battlefield, then shuffle.",
    );
    assert!(
        text.contains("Effect::MayDoFor { player: PlayerRel::EventPlayer, effects: &[Effect::SearchLibraryOf {"),
        "{text}"
    );
}

/// The trigger is already declined as a whole, so the search inside it is
/// not asked for a second time.
#[test]
fn a_trigger_that_asks_is_not_asked_twice() {
    let text = read(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | OptionalDecider$ You | Execute$ Seek | TriggerDescription$ When CARDNAME enters, you may search your library for a Goblin card, reveal it, put it into your hand, then shuffle.\n\
         SVar:Seek:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Goblin | ChangeNum$ 1\n\
         Oracle:When CARDNAME enters, you may search your library for a Goblin card, reveal it, put it into your hand, then shuffle.",
    )
    .abilities
    .join("\n");
    assert_eq!(text.matches("Effect::MayDo").count(), 1, "{text}");
}
