//! Small, invented scripts isolate each reader decision.
use super::*;

#[test]
fn own_library_is_narrower_than_any_search() {
    let source = "Name:Clerk\nTypes:Creature Wizard\nPT:2/2\nT:Mode$ SearchedLibrary | ValidPlayer$ You | Execute$ Learn\nSVar:Learn:DB$ Draw";
    assert!(read(source).abilities[0].contains("SearchesLibrary("));
    let restricted = source.replace("You |", "You | SearchOwnLibrary$ True |");
    assert!(read(&restricted).abilities[0].contains("SearchesOwnLibrary("));
    assert!(refused(&restricted.replace("True", "False")));
}

#[test]
fn optional_copy_combines_a_subtype_keyword_and_spending_bound() {
    let source = "Name:Echo\nManaCost:2 B\nTypes:Creature Goblin\nPT:1/1\nK:ETBReplacement:Copy:Shape:Optional\nSVar:Shape:DB$ Clone | Choices$ Creature.cmcLEPaid | AddKeywords$ Haste | AddTypes$ Wizard\nSVar:Paid:Count$CastTotalManaSpent";
    let card = read(source);
    assert!(card.statics.contains("ManaSpentToCast"));
    assert!(card.abilities[0].contains("AddSubtype(subtypes::creature::WIZARD)"));
    assert!(card.abilities[0].contains("AddKeyword(KeywordSet::HASTE)"));
    assert!(refused(
        &source.replace("AddTypes$ Wizard", "AddTypes$ NotAType")
    ));
}

#[test]
fn a_delayed_instruction_must_belong_to_the_inserted_turn() {
    let source = "Name:Hour\nTypes:Sorcery\nManaCost:3 R\nA:SP$ AddTurn | ExtraTurnDelayedTriggerExecute$ Cost | ExtraTurnDelayedTrigger$ At | NumTurns$ 1\nSVar:At:Mode$ Phase | Phase$ End of Turn | ThisTurn$ True | Execute$ Cost\nSVar:Cost:DB$ LosesGame | Defined$ You";
    assert!(read(source).abilities[0].contains("ExtraTurnWithEndStep"));
    assert!(refused(&source.replace("True", "False")));
    assert!(refused(
        &source.replace("Execute$ Cost\n", "Execute$ Other\n")
    ));
    assert!(refused(
        &source.replace("Defined$ You", "Defined$ Opponent")
    ));
}

#[test]
fn activation_restrictions_refer_to_the_actor_and_keep_the_source_filter() {
    let source = "Name:Quiet\nManaCost:2 U\nTypes:Enchantment\nS:Mode$ CantBeActivated | Activator$ Opponent | AffectedZone$ Battlefield | ValidCard$ Creature";
    let card = read(source);
    assert!(card.abilities[0].contains("OpponentsCantActivate"));
    assert!(!card.abilities[0].contains("ControlledByOpponent"));
    assert!(refused(&source.replace("Battlefield", "Hand")));
}
