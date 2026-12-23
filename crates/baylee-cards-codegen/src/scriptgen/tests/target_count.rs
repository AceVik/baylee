//! A number of targets that is a count (`TargetReq::counted`): which bounds
//! are read, and which are refused because nothing knows them when the
//! targets are chosen.

use super::*;

/// The one ability of an enchantment that taps `bounds` creatures for {2}.
fn taps(bounds: &str, svars: &str) -> Option<String> {
    let script = format!(
        "Name:X\nManaCost:2\nTypes:Enchantment\n\
         A:AB$ Tap | Cost$ 2 | ValidTgts$ Creature | {bounds}\n{svars}\n"
    );
    transcode(&parse(&script), &cats(), None).map(|body| body.abilities.join("\n"))
}

#[test]
fn a_maximum_that_is_counted_reads_as_its_amount() {
    for (count, amount) in [
        (
            "Count$CardCounters.CHARGE",
            "Amount::CountersOnSource(CounterKind::Charge)",
        ),
        (
            "PlayerCountOpponents$Amount",
            "Amount::Players(PlayerRel::Opponent)",
        ),
    ] {
        let read = taps("TargetMin$ 0 | TargetMax$ X", &format!("SVar:X:{count}"))
            .unwrap_or_else(|| panic!("{count} is read"));
        assert!(
            read.contains(&format!(
                "targets = Some(TargetReq::up_to_amount(TargetSpec::Object(&Filter::CREATURE), \
                 &{amount}))"
            )),
            "{read}"
        );
    }
}

/// A number only the resolution, a payment or a target answers is no bound:
/// it would read 0 while the targets are chosen.
#[test]
fn a_count_unknown_at_announcement_is_refused() {
    for count in [
        "Count$CardPower",
        "Sacrificed$CardPower",
        "Targeted$CardPower",
        "Remembered$Amount",
    ] {
        assert_eq!(
            taps("TargetMin$ 0 | TargetMax$ X", &format!("SVar:X:{count}")),
            None,
            "{count}"
        );
    }
    // Two plain numbers stay with the ordinary reader.
    assert!(taps("TargetMin$ 0 | TargetMax$ 2", "").is_some_and(|read| {
        read.contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)")
    }));
}

const GIFT: &str = "K:Gift\nSVar:GiftAbility:DB$ Draw | Defined$ Promised | \
                    GiftDescription$ a card\n";

#[test]
fn a_gift_changes_an_exact_number_of_targets() {
    let body = read(&format!(
        "Name:X\nManaCost:1 G\nTypes:Sorcery\n{GIFT}\
         A:SP$ Destroy | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X\n\
         SVar:X:Count$PromisedGift.2.1\n"
    ));
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "TargetReq::exactly_amount(TargetSpec::Object(&Filter::CREATURE), \
             &Amount::IfCondition { condition: &Condition::GiftWasPromised, \
             then: &Amount::Fixed(2), otherwise: &Amount::Fixed(1) })"
        ),
        "{read}"
    );
}

/// "Counter target creature spell. If the gift was promised, instead counter
/// target spell": two instances of "target", of which each cast has one.
#[test]
fn a_gift_takes_one_target_for_another() {
    let body = read(&format!(
        "Name:X\nManaCost:U U\nTypes:Instant\n{GIFT}\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X \
         | SubAbility$ Other\n\
         SVar:Other:DB$ Counter | TargetType$ Spell | ValidTgts$ Card | TargetMin$ Y | \
         TargetMax$ Y\n\
         SVar:X:Count$PromisedGift.0.1\n\
         SVar:Y:Count$PromisedGift.1.0\n"
    ));
    let read = body.abilities.join("\n");
    let bound = |then, otherwise| {
        format!(
            "&Amount::IfCondition {{ condition: &Condition::GiftWasPromised, \
             then: &Amount::Fixed({then}), otherwise: &Amount::Fixed({otherwise}) }})"
        )
    };
    let (first, second) = read
        .split_once("second_targets = ")
        .unwrap_or_else(|| panic!("two instances: {read}"));
    assert!(first.contains(&bound(0, 1)), "{read}");
    assert!(second.contains(&bound(1, 0)), "{read}");
}

/// "If you cast this spell during your main phase, up to one other": a least
/// and a most that differ, and a condition the announcement can answer.
#[test]
fn a_main_phase_adds_an_optional_target() {
    let body = read(
        "Name:X\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Artifact | \
         TargetMin$ 1 | TargetMax$ X\n\
         SVar:X:Count$IfCastInOwnMainPhase.2.1\n",
    );
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "TargetReq::counted(TargetSpec::Object(&Filter::ARTIFACT), &Amount::Fixed(1)"
        ),
        "{read}"
    );
    assert!(read.contains("Condition::YourTurn"), "{read}");
    assert!(!read.contains("SourceWasCastByYou"), "{read}");
}

/// "If this spell was kicked, … another target creature": kicker keeps its own
/// requirement (`FaceDef::kicked_targets`), and an effect that remembers its
/// targets reaches every one of them.
#[test]
fn a_kicked_effect_line_reaches_both_targets() {
    let body = read(
        "Name:X\nManaCost:2 G\nTypes:Instant\nK:Kicker:2\n\
         A:SP$ Effect | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X | \
         ReplacementEffects$ RPrevent | RememberObjects$ Targeted | ForgetOnMoved$ Battlefield\n\
         SVar:RPrevent:Event$ DamageDone | Prevent$ True | IsCombat$ True | \
         ValidSource$ Card.IsRemembered\n\
         SVar:X:Count$Kicked.2.1\n",
    );
    assert_eq!(
        body.kicked_targets.as_deref(),
        Some("Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2))")
    );
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "&[Effect::ModifyTargets { modifier: Modifier::PreventDamageFromIt, \
             duration: Duration::UntilEndOfTurn }], \
             targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))"
        ),
        "{read}"
    );
}

/// Counts that are of something else than the targets: a maximum of its own,
/// and not the number of legal targets.
#[test]
fn a_maximum_counts_whatever_its_script_counts() {
    for (line, svars, req) in [
        (
            "A:SP$ ChangeZone | ValidTgts$ Creature.YouOwn | TgtZone$ Graveyard | TargetMin$ 0 | TargetMax$ X | Origin$ Graveyard | Destination$ Exile",
            "SVar:X:Count$ValidGraveyard Artifact.YouOwn",
            "TargetReq::up_to_amount(TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), \
             &Amount::CountOf { filter: &Filter::ARTIFACT, zone: ZoneSel::GraveyardOf(PlayerRel::You) })",
        ),
        (
            "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | TargetMin$ 0 | TargetMax$ Y | ValidTgts$ Creature.YouOwn+cmcLEX | TargetsWithDifferentCMC$ True",
            "SVar:X:Count$xPaid\nSVar:Y:Count$ValidGraveyard Artifact.YouOwn",
            "TargetReq { distinct_mana_values: true, ..TargetReq::up_to_amount(TargetSpec::CardInGraveyard(",
        ),
        (
            "A:SP$ ChangeZone | ValidTgts$ Creature.counters_GE1_M1M1 | TargetMin$ 0 | TargetMax$ X | Origin$ Battlefield | Destination$ Exile",
            "SVar:X:Count$Valid Creature.counters_GE2_M1M1",
            "TargetReq::up_to_amount(TargetSpec::Object(&TARGET1), &Amount::CountOf { filter: &COUNT2,",
        ),
    ] {
        let body = read(&format!(
            "Name:X\nManaCost:X B\nTypes:Sorcery\n{line}\n{svars}"
        ));
        assert!(
            body.abilities[0].contains(req),
            "{req} in {:?}",
            body.abilities
        );
    }
    let gained = read(
        "Name:X\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ LifeGained | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ P\n\
         SVar:P:DB$ PutCounter | CounterNum$ 1 | CounterType$ P1P1 | TargetMin$ 0 | TargetMax$ X | ValidTgts$ Creature\n\
         SVar:X:TriggerCount$LifeAmount",
    );
    assert!(
        gained.abilities[0].contains(
            "TargetReq::up_to_amount(TargetSpec::Object(&Filter::CREATURE), &Amount::EventAmount)"
        ),
        "{:?}",
        gained.abilities
    );
}

/// Damage to the target and to each creature is dealt at once, and the engine
/// pairs the two only without a target.
#[test]
fn damage_at_once_beside_a_counted_target_is_refused() {
    let script = |map: &str| {
        format!(
            "Name:X\nManaCost:1 R\nTypes:Sorcery\nK:Gift\n\
             SVar:GiftAbility:DB$ Draw | Defined$ Promised | GiftDescription$ a card\n\
             A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 1 | TargetMin$ X | TargetMax$ X{map}\n\
             SVar:X:Count$PromisedGift.1.0"
        )
    };
    assert!(!refused(&script("")));
    assert!(refused(&script(" | DamageMap$ True")));
}

/// An enters trigger knows the X its permanent was cast with. A reflexive one
/// of a spell with an X carries none, and would count 0.
#[test]
fn an_x_is_counted_only_where_its_trigger_has_one() {
    const TAP: &str = "Tap | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ Twice";
    const COUNT: &str = "SVar:Twice:Count$xPaid/Twice";
    let enters = read(&format!(
        "Name:X\nManaCost:X G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ T\n\
         SVar:T:DB$ {TAP}\n{COUNT}"
    ));
    assert!(
        enters.abilities[0].contains("&Amount::DoubleX"),
        "{:?}",
        enters.abilities
    );
    assert!(!refused(&format!(
        "Name:X\nManaCost:X G\nTypes:Sorcery\nA:SP$ {TAP}\n{COUNT}"
    )));
    assert!(refused(&format!(
        "Name:X\nManaCost:X G\nTypes:Sorcery\n\
         A:SP$ Draw | SubAbility$ R\n\
         SVar:R:DB$ ImmediateTrigger | Execute$ T\nSVar:T:DB$ {TAP}\n{COUNT}"
    )));
}

/// "When you discard one or more nonland cards this way, tap up to that many
/// target creatures": the reflexive trigger carries the number, and only the
/// number of what set it off.
#[test]
fn a_reflexive_trigger_counts_what_was_done_this_way() {
    let script = |counted: &str| {
        format!(
            "Name:X\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
             | Execute$ TrigDraw | TriggerDescription$ When this creature enters, draw a card, \
             then discard two cards. When you discard one or more nonland cards this way, tap up \
             to that many target creatures and put a stun counter on each of them.\n\
             SVar:TrigDraw:DB$ Draw | NumCards$ 1 | SubAbility$ DBDiscard\n\
             SVar:DBDiscard:DB$ Discard | NumCards$ 2 | Mode$ TgtChoose \
             | RememberDiscarded$ True | SubAbility$ DBTrigger\n\
             SVar:DBTrigger:DB$ ImmediateTrigger | ConditionDefined$ Remembered \
             | RememberObjects$ RememberedCard | ConditionPresent$ Card.nonLand \
             | Execute$ TrigTap | SubAbility$ DBCleanup | TriggerDescription$ When you discard \
             one or more nonland cards this way, tap up to that many target creatures and put a \
             stun counter on each of them.\n\
             SVar:TrigTap:DB$ Tap | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X \
             | SubAbility$ DBStun\n\
             SVar:DBStun:DB$ PutCounter | Defined$ Targeted | CounterType$ STUN | CounterNum$ 1\n\
             SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
             SVar:X:TriggerRemembered$Valid {counted}\n"
        )
    };
    let read = transcode(&parse(&script("Card.nonLand")), &cats(), None)
        .expect("the count is what set the trigger off")
        .abilities
        .join("\n");
    assert!(
        read.contains(
            "targets: Some(TargetReq::up_to_amount(TargetSpec::Object(&Filter::CREATURE), \
             &Amount::EventAmount))"
        ),
        "{read}"
    );
    assert!(read.contains("once: true"), "{read}");
    assert!(
        transcode(&parse(&script("Card.Creature")), &cats(), None).is_none(),
        "another count than the one that set it off"
    );
}
