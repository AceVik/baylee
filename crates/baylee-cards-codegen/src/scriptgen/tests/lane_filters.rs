//! Unit tests for the lane "filters": its filter words, amounts, hand sizes
//! and player rules, on made-up scripts.

use super::*;

fn written(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join(" "))
}

fn refused(script: &str) -> bool {
    transcode(&parse(script), &cats(), None).is_none()
}

#[test]
fn each_new_filter_word_and_its_opposite() {
    for (word, filter) in [
        ("IsGoaded", "Filter::Goaded"),
        ("IsRenowned", "Filter::Renowned"),
        ("!IsRenowned", "Filter::Not(&Filter::Renowned)"),
        ("Transformed", "Filter::Transformed"),
        ("nonTransformed", "Filter::Not(&Filter::Transformed)"),
        ("cmcEven", "Filter::EvenManaValue"),
        ("cmcOdd", "Filter::Not(&Filter::EvenManaValue)"),
    ] {
        let text = written(&format!(
            "Name:Sweep\nManaCost:B B\nTypes:Sorcery\nA:SP$ DestroyAll | ValidCards$ Creature.{word}"
        ));
        assert!(text.contains(filter), "{word}: {text}");
    }
}

/// A spell with {X} is asked about its mana value once X is chosen, and the
/// ban is asked before that (CR 601.3a): refused, not guessed.
#[test]
fn a_ban_on_casting_by_parity_is_refused() {
    assert!(refused(
        "Name:Ban\nManaCost:3\nTypes:Artifact\n\
         S:Mode$ CantBeCast | ValidCard$ Card.cmcEven | Caster$ Opponent"
    ));
}

#[test]
fn a_suspended_card_asks_about_itself_in_exile() {
    let text = written(
        "Name:Later\nManaCost:5 U\nTypes:Sorcery\nK:Suspend:4:U\n\
         A:SP$ Draw | NumCards$ 4\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Opponent | IsPresent$ Card.Self+suspended | PresentZone$ Exile | TriggerZones$ Exile | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | LifeAmount$ 1",
    );
    assert!(text.contains("Condition::SourceMatches("), "{text}");
    assert!(text.contains("Filter::Suspended"), "{text}");
}

#[test]
fn shroud_for_you_is_a_player_rule_and_ends_with_the_turn() {
    let text = written(
        "Name:Veil\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Pump | Defined$ You | KW$ Shroud",
    );
    assert!(
        text.contains("Modifier::PlayerShroud { who: PlayerRel::You }"),
        "{text}"
    );
    assert!(text.contains("Duration::UntilEndOfTurn"), "{text}");
    let text = written(
        "Name:Mask\nManaCost:2 W W\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ You | AddKeyword$ Shroud",
    );
    assert!(
        text.contains(
            "static_ability!(Filter::Any, Modifier::PlayerShroud { who: PlayerRel::You })"
        ),
        "{text}"
    );
}

fn hand_size(line: &str) -> String {
    written(&format!(
        "Name:Rule\nManaCost:2\nTypes:Artifact\nS:Mode$ Continuous | {line}"
    ))
}

#[test]
fn hand_sizes_as_numbers_say_whose_and_which_way() {
    for (line, wanted) in [
        (
            "Affected$ You | SetMaxHandSize$ 2",
            "Modifier::MaxHandSize { who: PlayerRel::You, change: HandSizeChange::Set(PtCount::Fixed(2)) }",
        ),
        (
            "Affected$ You | RaiseMaxHandSize$ 1",
            "Modifier::MaxHandSize { who: PlayerRel::You, change: HandSizeChange::Plus(1) }",
        ),
        (
            "Affected$ Opponent | RaiseMaxHandSize$ -7",
            "Modifier::MaxHandSize { who: PlayerRel::EachOpponent, change: HandSizeChange::Minus(7) }",
        ),
        (
            "Affected$ Player | SetMaxHandSize$ Unlimited",
            "Modifier::MaxHandSize { who: PlayerRel::EachPlayer, change: HandSizeChange::Unlimited }",
        ),
        // The reading older cards have stays what it was.
        (
            "Affected$ You | SetMaxHandSize$ Unlimited",
            "Modifier::NoMaxHandSize",
        ),
    ] {
        let text = hand_size(line);
        assert!(text.contains(wanted), "{line}: {text}");
    }
}

#[test]
fn a_hand_size_no_number_says_is_refused() {
    for line in [
        "Affected$ You | RaiseMaxHandSize$ 0",
        "Affected$ You | RaiseMaxHandSize$ X",
        "Affected$ Creature | SetMaxHandSize$ 2",
    ] {
        assert!(
            refused(&format!(
                "Name:Rule\nManaCost:2\nTypes:Artifact\nS:Mode$ Continuous | {line}"
            )),
            "{line}"
        );
    }
}

fn power(count: &str, more: &str) -> String {
    format!(
        "Name:Sized\nManaCost:2 B\nTypes:Creature Spirit\nPT:*/3\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X\n\
         SVar:X:{count}\n{more}"
    )
}

#[test]
fn a_power_may_be_an_amount_an_effect_counts() {
    for (count, wanted) in [
        ("Count$Devotion.Black", "PtCount::Of(&Amount::Devotion {"),
        (
            "Count$YouDrewThisTurn",
            "PtCount::Of(&Amount::CardsDrawnThisTurn(PlayerRel::You))",
        ),
        (
            "PlayerCountOpponents$HighestCardsInHand",
            "PtCount::Of(&Amount::HighestOpponentHandSize)",
        ),
        ("Count$YourSpeed", "PtCount::Of(&Amount::YourSpeed)"),
    ] {
        let text = written(&power(count, ""));
        assert!(text.contains(wanted), "{count}: {text}");
    }
}

#[test]
fn two_counts_together_keep_the_graveyard_an_owners() {
    let text = written(&power(
        "Count$ValidBattlefield,Graveyard Card.Goblin+YouCtrl",
        "",
    ));
    assert!(text.contains("PtCount::Sum(&PtCount::"), "{text}");
    assert!(text.contains("PtCount::InGraveyards"), "{text}");
    let text = written(&power(
        "Count$Valid Creature.YouCtrl/Plus.Y",
        "SVar:Y:Count$ValidGraveyard Creature.YouOwn",
    ));
    assert!(text.contains("PtCount::Sum(&PtCount::"), "{text}");
}

/// A power counted from powers would be asked while it is worked out.
#[test]
fn a_power_counted_from_powers_is_refused() {
    assert!(refused(&power(
        "Count$ValidGraveyard Creature.YouOwn$GreatestCardPower",
        ""
    )));
}

/// The opponents sacrifice together, then those who sacrificed nothing
/// discard together: no loop over one opponent after another.
#[test]
fn opponents_who_cannot_sacrifice_discard_together() {
    let text = written(
        "Name:Halt\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Sacrifice | Defined$ Opponent | SacValid$ Creature | RememberSacrificed$ True | SubAbility$ DBDiscard\n\
         SVar:DBDiscard:DB$ Discard | Mode$ TgtChoose | Defined$ OppNonRememberedController | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:Each opponent sacrifices a creature. Each opponent who can't discards a card.",
    );
    assert!(!text.contains("RepeatEach"), "{text}");
    assert!(
        text.contains("Effect::SacrificeFilter { who: PlayerRel::EachOpponent, filter:"),
        "{text}"
    );
    assert!(
        text.contains("Amount::ConstantMinus { constant: 1, subtract: &Amount::ThisWayBy"),
        "{text}"
    );
}
