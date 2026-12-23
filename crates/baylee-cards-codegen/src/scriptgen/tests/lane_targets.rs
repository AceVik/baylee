//! What the lane "targets" of December 2026 reads (`scriptgen/lane_targets.rs`).

use super::{read, refused};

const THEIRS: &str = "Filter::ControlledBy(PlayerRel::Chosen)";

/// "Put a +1/+1 counter on each creature target player controls", as a
/// trigger, as the first of two sentences with targets and as the second.
#[test]
fn counters_on_what_the_targeted_player_controls() {
    let trigger = read(
        "Name:Test Engine\nManaCost:6\nTypes:Artifact\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigCounters | TriggerDescription$ When this enters, put a -1/-1 counter on \
         each creature target player controls.\n\
         SVar:TrigCounters:DB$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature \
         | IsCurse$ True | CounterType$ M1M1 | CounterNum$ 1",
    );
    let text = format!("{:?}", (&trigger.statics, &trigger.abilities));
    assert!(text.contains(THEIRS), "{text}");
    assert!(
        text.contains("Effect::AddCounterFilter { filter: &")
            && text.contains("targets = Some(TargetReq::one(TargetSpec::AnyPlayer))"),
        "{text}"
    );

    let first = read(
        "Name:Test Offense\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature | CounterType$ P1P1 \
         | CounterNum$ 1 | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | ValidTgts$ Creature | KW$ Lifelink",
    );
    let text = format!("{:?}", (&first.statics, &first.abilities));
    assert!(text.contains(THEIRS), "{text}");
    assert!(
        text.contains("second_targets = Some(TargetReq::one(TargetSpec::Object("),
        "{text}"
    );

    let second = read(
        "Name:Test Fates\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Permanent.nonLand | SubAbility$ DBCounters\n\
         SVar:DBCounters:DB$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature \
         | CounterType$ P1P1 | CounterNum$ 1",
    );
    let text = format!("{:?}", (&second.statics, &second.abilities));
    assert!(text.contains(THEIRS), "{text}");
    assert!(
        text.contains("Effect::WithSecondTarget(&[Effect::AddCounterFilter {")
            && text.contains("second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer))"),
        "{text}"
    );

    // Creatures you control beside a player who is only targeted.
    assert!(refused(
        "Name:Test Other\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature.YouCtrl \
         | CounterType$ P1P1 | CounterNum$ 1"
    ));
}

/// "Destroy target artifact or land. Distribute three +1/+1 counters among up
/// to three other target creatures. They gain trample": the second group has
/// its own sentences.
#[test]
fn a_second_group_of_targets_shares_counters() {
    let script = "Name:Test Trampler\nManaCost:4 G G\nTypes:Creature Human\nPT:7/6\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigDestroy | TriggerDescription$ When this enters, destroy target artifact \
         or land. Distribute three +1/+1 counters among up to three other target creatures. They \
         gain trample until end of turn.\n\
         SVar:TrigDestroy:DB$ Destroy | ValidTgts$ Artifact,Land | SubAbility$ DBCounters\n\
         SVar:DBCounters:DB$ PutCounter | ValidTgts$ Creature.Other | CounterType$ P1P1 \
         | CounterNum$ 3 | TargetMin$ 0 | TargetMax$ 3 | DividedAsYouChoose$ 3 | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | KW$ Trample | Defined$ ParentTarget";
    let read = read(script).abilities.join("\n");
    assert!(
        read.contains("targets = Some(TargetReq::one(TargetSpec::Object("),
        "{read}"
    );
    assert!(
        read.contains("second_targets = Some(TargetReq::up_to(TargetSpec::Object(")
            && read.contains(", 3))"),
        "{read}"
    );
    let (_, second) = read
        .split_once("Effect::WithSecondTarget(&[")
        .expect("the counters are the second group's");
    assert!(
        second.contains("Effect::PutCountersDivided {") && second.contains("TRAMPLE"),
        "{read}"
    );
    // A total no target could have its share of.
    assert!(refused(&script.replace("TargetMax$ 3", "TargetMax$ 4")));
}

/// "If X is 10 or more, double the number of +1/+1 counters on any number of
/// other target creatures", as a second group that is counted.
#[test]
fn a_second_group_of_targets_doubles_its_counters() {
    let read = read(
        "Name:Test Ooze\nManaCost:X G\nTypes:Creature Ooze\nPT:0/0\n\
         K:etbCounter:P1P1:X\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigDestroy | TriggerDescription$ When this creature enters, destroy up to \
         one target artifact. If X is 10 or more, double the number of +1/+1 counters on any \
         number of other target creatures.\n\
         SVar:TrigDestroy:DB$ Destroy | TargetMin$ 0 | TargetMax$ 1 | ValidTgts$ Artifact \
         | SubAbility$ DBDouble\n\
         SVar:DBDouble:DB$ MultiplyCounter | ConditionCheckSVar$ X | ConditionSVarCompare$ GE10 \
         | ValidTgts$ Creature.Other | CounterType$ P1P1 | TargetMin$ 0 | TargetMax$ MaxTgt\n\
         SVar:X:Count$xPaid\n\
         SVar:MaxTgt:Count$Valid Creature.Other",
    )
    .abilities
    .join("\n");
    assert!(
        read.contains("second_targets = Some(TargetReq::up_to"),
        "{read}"
    );
    assert!(
        read.contains("Effect::WithSecondTarget(&[")
            && read.contains("Effect::DoubleCountersFilter"),
        "{read}"
    );
}

/// "Counter up to two target spells", and spells with abilities beside a
/// second group; a price or a memory is still one spell's.
#[test]
fn a_counter_takes_several_targets() {
    let spells = "Name:Test Negative\nManaCost:U U R\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | TargetMin$ 0 | TargetMax$ 2";
    let text = read(spells).abilities.join("\n");
    assert!(
        text.contains("Effect::CounterTargetSpell]")
            && text.contains("targets = Some(TargetReq::up_to(TargetSpec::Spell(")
            && text.contains(", 2))"),
        "{text}"
    );
    let text = read(
        "Name:Test Reversal\nManaCost:2 U U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell,Activated,Triggered | ValidTgts$ Card,Emblem \
         | TargetMin$ 0 | TargetMax$ 4 | SubAbility$ DBUntap\n\
         SVar:DBUntap:DB$ Untap | ValidTgts$ Artifact,Creature | TargetMin$ 0 | TargetMax$ 4",
    )
    .abilities
    .join("\n");
    assert!(
        text.contains("Effect::CounterTargetSpellOrAbility")
            && text.contains("second_targets = Some(TargetReq::up_to("),
        "{text}"
    );
    assert!(refused(&format!("{spells} | UnlessCost$ 2")));
    assert!(refused(&format!("{spells} | RememberCountered$ True")));
}

/// "Target creature …. If this spell was kicked, each creature target player
/// controls … instead": one requirement for each way it was cast.
#[test]
fn a_kicked_spell_has_another_target_instead() {
    let script = "Name:Test Dismissal\nManaCost:W\nTypes:Instant\nK:Kicker:2 W\n\
         A:SP$ Phases | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X | IsCurse$ True \
         | SubAbility$ DBAll\n\
         SVar:DBAll:DB$ Phases | ValidTgts$ Player | TargetMin$ Y | TargetMax$ Y \
         | AllValid$ Creature.TargetedPlayerCtrl | Condition$ Kicked\n\
         SVar:X:Count$Kicked.0.1\nSVar:Y:Count$Kicked.1.0";
    let body = read(script);
    let text = format!("{:?}", (&body.statics, &body.abilities));
    assert_eq!(
        body.kicked_targets.as_deref(),
        Some("Some(TargetReq::one(TargetSpec::AnyPlayer))")
    );
    assert!(
        text.contains("Effect::IfKicked { then: &[Effect::PhaseOutFilter(&")
            && text.contains("otherwise: &[Effect::PhaseOut {")
            && text.contains(THEIRS),
        "{text}"
    );
    let text = read(
        "Name:Test Intrusion\nManaCost:1 U B\nTypes:Sorcery\nK:Kicker:4 U B\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature.OppCtrl | TargetMin$ X | TargetMax$ X \
         | AddKeywords$ Menace | SubAbility$ DBCopy\n\
         SVar:DBCopy:DB$ CopyPermanent | ValidTgts$ Opponent | Defined$ Valid \
         Creature.TargetedPlayerCtrl | TargetMin$ Y | TargetMax$ Y | AddKeywords$ Menace\n\
         SVar:X:Count$Kicked.0.1\nSVar:Y:Count$Kicked.1.0",
    )
    .abilities
    .join("\n");
    assert_eq!(text.matches("MENACE").count(), 2, "{text}");
    // Both of them when kicked is two targets, not one instead of the other.
    assert!(refused(&script.replace("Kicked.0.1", "Kicked.1.1")));
}

/// "Two target players exchange life totals" is read for exactly two.
#[test]
fn two_target_players_exchange_life() {
    let script = "Name:Test Conduit\nManaCost:6\nTypes:Artifact\n\
         A:AB$ ExchangeLife | Cost$ 6 T | ValidTgts$ Player | TargetMin$ 2 | TargetMax$ 2";
    let text = read(script).abilities.join("\n");
    assert!(
        text.contains("Effect::TargetPlayersExchangeLifeTotals")
            && text.contains("TargetReq::exactly(TargetSpec::AnyPlayer, 2)"),
        "{text}"
    );
    assert!(refused(&script.replace("TargetMin$ 2", "TargetMin$ 0")));
    assert!(refused(&script.replace("$ 2", "$ 3")));
}

/// "Divided … among X target creatures", and a total counted as the spell is
/// cast.
#[test]
fn a_division_counts_its_targets_or_its_damage() {
    let text = read(
        "Name:Test Swarm\nManaCost:X R R R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Creature,Planeswalker | NumDmg$ 8 | TargetMin$ X \
         | TargetMax$ X | DividedAsYouChoose$ 8\nSVar:X:Count$xPaid",
    )
    .abilities
    .join("\n");
    assert!(
        text.contains("DivisionAmount::Fixed(8)") && text.contains("TargetReq::x_targets("),
        "{text}"
    );
    let body = read(
        "Name:Test Wind\nManaCost:4 R R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ N | TargetMin$ 0 | TargetMax$ N \
         | DividedAsYouChoose$ N\nSVar:N:Count$LastStateBattlefieldWithFallback Creature",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains("DivisionAmount::Counted(&Amount::CountOf { filter: &")
            && text.contains("TargetReq::up_to("),
        "{text}"
    );
}

/// "Up to two target players each draw a card" as the second group.
#[test]
fn a_second_group_may_be_several_players() {
    let script = "Name:Test Lesson\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ Tap | TargetMin$ 0 | TargetMax$ 2 | ValidTgts$ Creature | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | ValidTgts$ Player | TargetMin$ 0 | TargetMax$ 2";
    let text = read(script).abilities.join("\n");
    assert!(
        text.contains("Effect::WithSecondTarget(&[Effect::DrawCardsFor {")
            && text.contains("second_targets = Some(TargetReq::up_to(TargetSpec::AnyPlayer, 2))"),
        "{text}"
    );
}

/// "You may discard any number of cards. When you do, up to that many target
/// creatures …": the remembered number, where every card counts.
#[test]
fn up_to_that_many_reads_the_remembered_number() {
    let script = "Name:Test Demon\nManaCost:4 B B\nTypes:Creature Demon\nPT:5/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigDiscard | TriggerDescription$ When this enters, you may discard any \
         number of cards. When you do, up to that many target creatures each get -2/-2.\n\
         SVar:TrigDiscard:DB$ Discard | DiscardValid$ Card | AnyNumber$ True | Optional$ True \
         | Mode$ TgtChoose | RememberDiscarded$ True | SubAbility$ TrigImmediateTrig\n\
         SVar:TrigImmediateTrig:DB$ ImmediateTrigger | ConditionDefined$ Remembered \
         | ConditionPresent$ Card | ConditionCompare$ GE1 | RememberObjects$ Remembered \
         | Execute$ TrigPump | SubAbility$ DBCleanup\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X \
         | NumAtt$ -2 | NumDef$ -2 | IsCurse$ True\n\
         SVar:X:TriggerRemembered$Amount\nSVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True";
    let text = read(script).abilities.join("\n");
    assert!(text.contains("Amount::EventAmount"), "{text}");
}

/// A bar without the space before it still separates two parameters; one in
/// the middle of a sentence does not.
#[test]
fn a_bar_without_its_space_still_separates() {
    let script = |bar: &str| {
        format!(
            "Name:Test Mage\nManaCost:1 U\nTypes:Creature Wizard\nPT:1/1\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
             | Execute$ TrigDraw{bar}TriggerDescription$ When this enters, draw a card.\n\
             SVar:TrigDraw:DB$ Draw | NumCards$ 1{bar}SubAbility$ DBTap\n\
             SVar:DBTap:DB$ Tap | ValidTgts$ Creature"
        )
    };
    assert_eq!(
        read(&script("| ")).abilities,
        read(&script(" | ")).abilities
    );
    let prose = "Draw$ 1 | Description$ a| b $ c";
    assert_eq!(super::super::lane_effects::bars_apart(prose), prose);
}

/// "Target land that player controls. That land doesn't untap …", and "that
/// player loses 1 life and you put a counter on up to one target creature
/// they control": the player is the event's, and the target stays the one the
/// following sentences speak of.
#[test]
fn a_target_of_the_events_player_carries_what_follows() {
    let skimmer = read(
        "Name:Test Skimmer\nManaCost:3 B\nTypes:Creature Leech\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | Execute$ TapTarget \
         | TriggerZones$ Battlefield | TriggerDescription$ Whenever this deals damage to a \
         player, tap target land that player controls. That land doesn't untap.\n\
         SVar:TapTarget:DB$ Tap | ValidTgts$ Land | TargetsWithDefinedController$ \
         TriggeredTarget | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | Defined$ Targeted | KW$ HIDDEN This card doesn't untap during \
         your next untap step. | Duration$ Permanent",
    );
    let text = format!("{:?}", (&skimmer.statics, &skimmer.abilities));
    let tap = text.find("Effect::TapTarget").expect("the tap");
    let stun = text.rfind("ntap").expect("the untap step");
    assert!(tap < stun, "{text}");
    assert!(
        text.contains(
            "targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(&Filter::LAND)))"
        ),
        "{text}"
    );

    let constrictor = read(
        "Name:Test Constrictor\nManaCost:4 B\nTypes:Creature Zombie Snake\nPT:5/3\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Opponent | Execute$ TrigLoseLife \
         | TriggerZones$ Battlefield | TriggerDescription$ At the beginning of each opponent's \
         upkeep, they lose 1 life and you put a -1/-1 counter on up to one target creature they \
         control.\n\
         SVar:TrigLoseLife:DB$ LoseLife | LifeAmount$ 1 | Defined$ TriggeredPlayer \
         | SubAbility$ DBPutCounter\n\
         SVar:DBPutCounter:DB$ PutCounter | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 1 \
         | CounterType$ M1M1 | CounterNum$ 1 | TargetsWithDefinedController$ TriggeredPlayer",
    );
    let text = format!("{:?}", (&constrictor.statics, &constrictor.abilities));
    for part in [
        "whose: PlayerRel::Opponent",
        "Effect::LoseLife { amount: Amount::Fixed(1), target: PlayerRel::ActivePlayer }",
        "targets = Some(TargetReq::up_to_one(TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE)))",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
}
