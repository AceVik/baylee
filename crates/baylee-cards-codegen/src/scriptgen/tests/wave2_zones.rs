use super::*;

#[test]
fn battlefield_source_move_and_owner_shuffle_are_separate() {
    let body = read(
        "Name:Storm Courier\nTypes:Creature Wizard\nPT:2/1\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | Execute$ Recycle\n\
         SVar:Recycle:DB$ ChangeZone | Defined$ Self | Origin$ Battlefield | Destination$ Library | Shuffle$ True\n\
         Oracle:At the beginning of the end step, Storm Courier's owner shuffles it into their library.",
    );
    let ability = &body.abilities[0];
    assert!(
        ability.contains("whose: PlayerRel::EachPlayer"),
        "{ability}"
    );
    assert!(!ability.contains("targets ="), "{ability}");
    assert!(
        ability.contains(
            "Effect::IfCondition { \
             condition: Condition::SourceInZone(ZoneRef::Battlefield), \
             then: &[Effect::PutSourceOnTopOfLibrary], otherwise: &[] }, \
             Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }]"
        ),
        "{ability}"
    );
}

#[test]
fn battlefield_source_owner_draws_after_shuffling() {
    let body = read(
        "Name:Study Messenger\nTypes:Creature Wizard\nPT:2/2\n\
         A:AB$ ChangeZone | Cost$ 3 | Defined$ Self | Origin$ Battlefield | Destination$ Library | Shuffle$ True | SubAbility$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ CardOwner | NumCards$ 2\n\
         Oracle:{3}: Study Messenger's owner shuffles it into their library and draws two cards.",
    );
    let ability = &body.abilities[0];
    assert!(
        ability.contains(
            "then: &[Effect::PutSourceOnTopOfLibrary], otherwise: &[] }, \
             Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }, \
             Effect::DrawCardsFor { amount: Amount::Fixed(2), who: PlayerRel::OwnerOfSource }]"
        ),
        "{ability}"
    );
}

#[test]
fn battlefield_target_library_positions_can_explicitly_preserve_order() {
    for (position, effect) in [
        ("0", "Effect::PutTargetOnTopOfLibrary"),
        ("-1", "Effect::PutTargetOnBottomOfLibrary"),
        (
            "1",
            "Effect::PutTargetIntoLibraryBeneathTop { count: Amount::Fixed(1) }",
        ),
    ] {
        let body = read(&format!(
            "Name:Library Transfer\nTypes:Sorcery\n\
             A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Library | ValidTgts$ Creature | LibraryPosition$ {position} | Shuffle$ False"
        ));
        let ability = &body.abilities[0];
        assert!(ability.contains(effect), "{ability}");
        assert!(!ability.contains("Effect::Shuffle"), "{ability}");
    }
}

#[test]
fn unsupported_library_choices_and_dynamic_target_bounds_remain_refused() {
    let placed = "Name:Library Placement\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Library | ValidTgts$ Creature | LibraryPosition$ 1 | DestinationAlternative$ Library | LibraryPositionAlternative$ -1 | AlternativeDecider$ TargetedOwner";
    let abilities = read(placed).abilities.join("");
    assert!(
        abilities.contains("Effect::OwnerPutsSecondFromTopOrBottom"),
        "{abilities}"
    );
    assert!(refused(
        &placed.replace("LibraryPosition$ 1", "LibraryPosition$ 2")
    ));
    assert!(refused(
        "Name:Quiet Archive\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card | ChangeNum$ 1 | Shuffle$ False"
    ));
    assert!(refused(
        "Name:Verse of Homecoming\nTypes:Enchantment\n\
         A:AB$ ChangeZone | Cost$ 2 | Origin$ Battlefield | Destination$ Hand | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ N\n\
         SVar:N:Count$CardCounters.VERSE"
    ));
}
