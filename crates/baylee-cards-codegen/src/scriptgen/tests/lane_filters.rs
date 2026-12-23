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
        ("cmcEven", "Filter::ManaValueParity { odd: false }"),
        ("cmcOdd", "Filter::ManaValueParity { odd: true }"),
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

#[test]
fn words_about_attacks_attachments_and_symbols() {
    for (word, filter) in [
        ("attackingAlone", "Filter::AttackingAlone"),
        (
            "!dealtCombatDamagetoAny",
            "Filter::Not(&Filter::HasDealtCombatDamage)",
        ),
        (
            "ManaCostPartialBlue",
            "Filter::ColorInManaCost(Color::Blue)",
        ),
        ("AttachedByValid Clue", "Filter::HasAttached(&"),
    ] {
        let text = written(&format!(
            "Name:Sweep\nManaCost:B B\nTypes:Sorcery\nA:SP$ DestroyAll | ValidCards$ Creature.{word}"
        ));
        assert!(text.contains(filter), "{word}: {text}");
    }
    assert!(refused(
        "Name:Sweep\nManaCost:B B\nTypes:Sorcery\n\
         A:SP$ DestroyAll | ValidCards$ Creature.AttachedByValid Clue.YouCtrl"
    ));
    let mut kinds = super::cats();
    kinds.creature.push("Villain".into());
    kinds.normalize();
    let sweep = super::parse(
        "Name:Sweep\nManaCost:B B\nTypes:Sorcery\nA:SP$ DestroyAll | ValidCards$ Creature.Worthy",
    );
    let body = super::transcode(&sweep, &kinds, None).expect("it is read");
    let text = format!("{}{}", body.statics, body.abilities.join(" "));
    assert!(
        text.contains("Filter::Or(&[") && text.contains("VILLAIN"),
        "{text}"
    );
}

/// "While you control another creature with a Clue attached to it" is asked
/// as it attacks and not again on resolution: part of the event.
#[test]
fn while_you_control_another_with_one_attached_belongs_to_the_attack() {
    let text = written(
        "Name:Scout\nManaCost:1 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Card.Clue+AttachedTo Creature.Other+YouCtrl | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw",
    );
    assert!(text.contains("Trigger::Attacks(&"), "{text}");
    assert!(text.contains("Filter::ControllerControls(&"), "{text}");
    assert!(text.contains("Filter::HasAttached(&"), "{text}");
    assert!(!text.contains("condition ="), "{text}");
}

const FORESTS: &str = "Name:Canopy\nManaCost:2 G\nTypes:Enchantment\n\
     T:Mode$ ChangesZone | ValidCard$ Forest.YouCtrl | Origin$ Any | Destination$ Battlefield | TriggerZones$ Battlefield | Execute$ TrigGain | IsPresent$ Forest.YouCtrl | PresentCompare$ GE6 | NoResolvingCheck$ True\n\
     SVar:TrigGain:DB$ GainLife | LifeAmount$ 3 | ConditionPresent$ Forest.YouCtrl+!TriggeredCard | ConditionCompare$ ";

/// Six when it enters and five others on resolution are one intervening "if";
/// any other pair of numbers is not that sentence.
#[test]
fn at_least_five_others_is_one_intervening_if() {
    let text = written(&format!("{FORESTS}GE5"));
    assert!(
        text.contains("Condition::ControlCountExceptEvent(&") && text.contains(", 5)"),
        "{text}"
    );
    assert!(refused(&format!("{FORESTS}GE4")));
}

#[test]
fn numbers_an_event_carries() {
    let trigger = |mode: &str, amount: &str| {
        written(&format!(
            "Name:Count\nManaCost:2\nTypes:Artifact\n\
             T:Mode$ {mode} | TriggerZones$ Battlefield | Execute$ TrigGain\n\
             SVar:TrigGain:DB$ GainLife | LifeAmount$ X\nSVar:X:{amount}"
        ))
    };
    let cast = "SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You";
    for (mode, amount, read) in [
        (cast, "TriggeredCard$CardNumColors", "Amount::EventColors"),
        (
            cast,
            "TriggeredCard$ChromaSource.Blue",
            "Amount::EventManaSymbols(Color::Blue)",
        ),
        (
            "CounterAddedOnce | ValidCard$ Creature.YouCtrl | CounterType$ P1P1 | ValidSource$ You",
            "TriggerCount$Amount",
            "Amount::EventAmount",
        ),
    ] {
        let text = trigger(mode, amount);
        assert!(text.contains(read), "{amount}: {text}");
    }
    let turns = written(
        "Name:Turns\nManaCost:2\nTypes:Sorcery\nA:SP$ GainLife | LifeAmount$ X\nSVar:X:Count$YourExtraTurns",
    );
    assert!(turns.contains("Amount::ExtraTurnsBegun"), "{turns}");
}

/// A parameter whose bar lost a space is still a parameter; a bar inside a
/// value is not the end of one.
#[test]
fn a_parameter_may_lack_a_space_before_or_after_its_bar() {
    let parts = super::super::lane_filters::parameters;
    let whole = ["Dig", "Num$ 4", "Optional$ True"];
    for line in [
        "Dig | Num$ 4 | Optional$ True",
        "Dig | Num$ 4 |Optional$ True",
        "Dig | Num$ 4| Optional$ True",
    ] {
        assert_eq!(parts(line), whole, "{line}");
    }
    for line in ["Words$ one|two", "Words$ one |two", "Words$ one|Two$ x"] {
        assert_eq!(parts(line), [line]);
    }
}

/// Every loss is counted before anybody loses life, and the gain is one gain
/// of all of it.
#[test]
fn each_loses_life_and_you_gain_what_was_lost() {
    let script = |gain: &str| {
        format!(
            "Name:Prefect\nManaCost:4 B\nTypes:Sorcery\n\
             A:SP$ RepeatEach | RepeatPlayers$ Player.Opponent | RepeatSubAbility$ Lose\n\
             SVar:Lose:DB$ LoseLife | Defined$ Remembered | LifeAmount$ X | SubAbility$ Gain\n\
             SVar:X:PlayerCountRemembered$LifeLostThisTurn\n\
             SVar:Gain:DB$ GainLife | Defined$ {gain} | LifeAmount$ AFLifeLost\n\
             SVar:AFLifeLost:Number$0"
        )
    };
    let text = written(&script("You"));
    assert!(
        text.contains(
            "Effect::LoseLife { amount: Amount::LifeLostThisTurn(PlayerRel::Recipient), \
             target: PlayerRel::EachOpponent }, \
             Effect::GainLife { amount: Amount::ThisWay(ThisWay::LifeLost) }"
        ),
        "{text}"
    );
    assert!(refused(&script("Remembered")));
}

const PAIR: &str = "Name:Pair\nManaCost:1 U R\nTypes:Enchantment\n\
     SVar:TrigPump:DB$ Pump | Defined$ TriggeredAttackers | KW$ First Strike | SubAbility$ DBDraw\n\
     SVar:DBDraw:DB$ Draw | SubAbility$ DBEffect\n\
     SVar:DBEffect:DB$ Effect | Triggers$ DamageTrigger | RememberObjects$ TriggeredAttackers | Duration$ UntilEndOfCombat\n\
     SVar:DamageTrigger:Mode$ DamageDone | ValidSource$ Creature.IsRemembered | ValidTarget$ Player | Execute$ TrigCounter | CombatDamage$ True\n\
     SVar:TrigCounter:DB$ PutCounter | Defined$ TriggeredSourceLKICopy | CounterType$ P1P1 | CounterNum$ 1\n";

/// The number of attacking creatures belongs to the event, and "those
/// creatures" are the ones of that attack.
#[test]
fn whenever_you_attack_with_exactly_two_creatures() {
    let attack = |present: &str| {
        format!(
            "{PAIR}T:Mode$ AttackersDeclared | ValidAttackers$ Creature | IsPresent$ {present} | PresentCompare$ EQ2 | NoResolvingCheck$ True | Execute$ TrigPump | TriggerZones$ Battlefield"
        )
    };
    let text = written(&attack("Creature.attacking+YouCtrl"));
    assert!(text.contains("Trigger::AttackWithExactly(2)"), "{text}");
    assert!(
        text.contains("Trigger::DealsCombatDamageToPlayer(&Filter::This)")
            && text.contains("watch: TriggerRemember::EventObject")
            && text.contains("DelayedDuration::ThisCombat"),
        "{text}"
    );
    assert!(
        text.contains("Effect::AddCounterFilter { filter: &Filter::Reference"),
        "it is the creature that dealt the damage: {text}"
    );
    assert!(text.contains("Effect::draw(1)"), "{text}");
    assert!(refused(&attack("Creature.attacking+OppCtrl")));
}

/// One of the discarded cards, taken from the graveyard: the ability is the
/// one that says "you may", and what follows is about exactly that card.
#[test]
fn one_of_the_discarded_cards_is_exiled_and_comes_back() {
    let discard = |decider: &str| {
        format!(
            "Name:Taker\nManaCost:1 R G\nTypes:Creature Shark\nPT:3/4\n\
             T:Mode$ DiscardedAll | ValidPlayer$ You | ValidCard$ Land | TriggerZones$ Battlefield | Execute$ TrigExile{decider}\n\
             SVar:TrigExile:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card.TriggeredCards | ChangeNum$ 1 | Hidden$ True | RememberChanged$ True | SubAbility$ DBDelTrig\n\
             SVar:DBDelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ TrigReturn | RememberObjects$ RememberedLKI | SubAbility$ DBCleanup\n\
             SVar:TrigReturn:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Battlefield | Tapped$ True\n\
             SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True"
        )
    };
    let text = written(&discard(" | OptionalDecider$ You"));
    for piece in [
        "Trigger::OneOrMoreCardsDiscarded",
        "Effect::MayDo",
        "zone: ChooseZone::Found",
        "filter: &Filter::InZone(ZoneRef::Graveyard)",
        "movement: ChooseMove::Exile",
        "step: DelayedStep::EndStep",
        "remember: TriggerRemember::EventObject",
    ] {
        assert!(text.contains(piece), "{piece} in {text}");
    }
    assert!(refused(&discard("")));
}

/// "Whenever you play a card" is no copy that is cast, and "whenever you cast
/// a spell" is; the script's words are the same.
#[test]
fn a_card_that_is_played_is_no_copy() {
    let watcher = |text: &str| {
        written(&format!(
            "Name:Watcher\nManaCost:4 G G\nTypes:Enchantment\n\
             T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
             SVar:TrigDraw:DB$ Draw\n\
             Oracle:Whenever you {text}, draw a card."
        ))
    };
    let played = watcher("play a card");
    assert!(played.contains("Filter::Not(&Filter::IsToken)"), "{played}");
    let cast = watcher("cast a spell");
    assert!(!cast.contains("Filter::IsToken"), "{cast}");
}
