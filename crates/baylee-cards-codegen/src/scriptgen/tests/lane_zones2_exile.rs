//! Invented scripts for cards in exile as targets and for suspended cards:
//! what reads, and what a word away does not.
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
    format!("Name:Sundial\nManaCost:1 U\nTypes:Instant\nA:SP$ {body}\nOracle:{oracle}")
}

const EITHER: &str =
    "ValidTgts$ Permanent.inZoneBattlefield,Card.suspended | TgtZone$ Battlefield,Exile";

#[test]
fn a_permanent_or_a_suspended_card_is_the_target() {
    let off = spell(
        &format!("RemoveCounter | {EITHER} | CounterType$ TIME | CounterNum$ 3"),
        "Remove three time counters from target permanent or suspended card.",
    );
    assert_reads(
        &off,
        &[
            "TargetSpec::ObjectOrCardInExile(&Filter::Any, &Filter::Suspended)",
            "RemoveCounterSubject::Targets",
            "RemoveCounterCount::Exact(Amount::Fixed(3))",
        ],
    );
    assert_refused_without(
        &off,
        &[
            // Each half has to say where it is.
            ("Permanent.inZoneBattlefield", "Permanent"),
            ("Card.suspended", "Card.YouOwn"),
            ("Battlefield,Exile", "Battlefield,Graveyard"),
        ],
    );
    let on = spell(
        "PutCounter | ValidTgts$ Permanent.counters_GE1_TIME+inZoneBattlefield,Card.suspended+YouOwn | TgtZone$ Battlefield,Exile | CounterType$ TIME | CounterNum$ 1",
        "Put a time counter on target permanent with a time counter on it or suspended card you own.",
    );
    assert_reads(
        &on,
        &[
            "Filter::CountersAtLeast(CounterKind::Time, 1)",
            "Filter::OwnedByYou",
            "Effect::AddCounter { kind: CounterKind::Time, amount: Amount::Fixed(1) }",
        ],
    );
    let back = spell(
        &format!("ChangeZone | {EITHER} | Destination$ Hand"),
        "Return target permanent or suspended card to its owner's hand.",
    );
    assert_reads(
        &back,
        &["TargetSpec::ObjectOrCardInExile(", "Effect::bounce("],
    );
    assert_refused_without(&back, &[("Destination$ Hand", "Destination$ Library")]);
}

#[test]
fn a_time_counter_comes_off_or_another_goes_on() {
    let source = "Name:Ticker\nManaCost:2\nTypes:Artifact\nA:AB$ AddOrRemoveCounter | Cost$ T | CounterNum$ 1 | CounterType$ TIME | ValidTgts$ Permanent.inZoneBattlefield+YouCtrl,Card.suspended+YouOwn | TgtZone$ Battlefield,Exile | ConditionDefined$ Targeted | ConditionPresent$ Card.counters_GE1_TIME\nOracle:{T}: Choose target permanent you control or suspended card you own. If that permanent or card has a time counter on it, you may remove a time counter from it or put another time counter on it.";
    assert_reads(
        source,
        &[
            "Effect::IfTargetMatches { filter: &Filter::HasCounter(CounterKind::Time)",
            "Effect::MayDoElse { then: &[Effect::RemoveCounters",
            "otherwise: &[Effect::MayDo { effects: &[Effect::AddCounter",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("CounterNum$ 1", "CounterNum$ 2"),
            (" | ConditionPresent$ Card.counters_GE1_TIME", ""),
            ("you may remove", "remove"),
        ],
    );
}

#[test]
fn every_suspended_card_is_wound_forward_or_back() {
    let off = spell(
        "RemoveCounterAll | ValidCards$ Card.suspended | CounterType$ TIME | CounterNum$ 2 | ValidZone$ Exile",
        "Remove two time counters from each suspended card.",
    );
    assert_reads(
        &off,
        &[
            "zone: ZoneSel::ExileAll",
            "RemoveCounterSubject::Event",
            "RemoveCounterCount::Exact(Amount::Fixed(2))",
        ],
    );
    let on = off.replace("RemoveCounterAll", "PutCounterAll");
    assert_reads(
        &on,
        &["Effect::SuspendCard { target: TargetSpec::EventObject, counters: Amount::Fixed(2) }"],
    );
    // Time counters suspend nothing by themselves (CR 702.62b).
    assert_refused_without(
        &on,
        &[
            ("Card.suspended", "Card.YouOwn"),
            ("TIME", "P1P1"),
            ("ValidZone$ Exile", "ValidZone$ Graveyard"),
        ],
    );
    let one = "Name:Rider\nManaCost:2 R\nTypes:Creature Human\nPT:2/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Off\nSVar:Off:DB$ RemoveCounter | Choices$ Card.suspended+YouOwn | ChoiceZone$ Exile | CounterType$ TIME | CounterNum$ X\nSVar:X:TriggerCount$DamageAmount\nOracle:Whenever this creature deals combat damage to a player, choose a suspended card you own and remove that many time counters from it.";
    assert_reads(
        one,
        &[
            "zone: ChooseZone::Exile(PlayerRel::EachPlayer)",
            "RemoveCounterCount::Exact(Amount::EventAmount)",
        ],
    );
    assert_refused_without(one, &[("ChoiceZone$ Exile", "ChoiceZone$ Graveyard")]);
}

#[test]
fn a_suspended_card_counts_for_itself() {
    let source = "Name:Leviathan\nManaCost:7 U\nTypes:Creature Whale\nPT:6/6\nK:Suspend:6:U\nT:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Opponent | TriggerZones$ Exile | IsPresent$ Card.Self+suspended | PresentZone$ Exile | Execute$ Off\nSVar:Off:DB$ RemoveCounter | Defined$ Self | CounterType$ TIME | CounterNum$ 1\nOracle:Suspend 6—{U}\\nWhenever an opponent casts a spell, if this card is suspended, remove a time counter from it.";
    assert_reads(
        source,
        &[
            "TriggerZone::Exile",
            "Filter::And(&[Filter::InZone(ZoneRef::Exile), Filter::Suspended])",
            "Effect::RemoveCounterSelf { kind: CounterKind::Time, n: 1 }",
        ],
    );
    let on = source.replace("DB$ RemoveCounter", "DB$ PutCounter");
    assert_reads(
        &on,
        &["Effect::SuspendCard { target: TargetSpec::ThisObject, counters: Amount::Fixed(1) }"],
    );
    // On the battlefield the same line puts a counter on a permanent.
    let there = on
        .replace("TriggerZones$ Exile", "TriggerZones$ Battlefield")
        .replace(" | IsPresent$ Card.Self+suspended | PresentZone$ Exile", "");
    let got = text(&there);
    assert!(!got.contains("SuspendCard"), "{got}");
}
