//! Triggers on moves from a zone, each source of damage, energy, blockers
//! counted and exhaust ([`super::super::lane_entries`]).

use super::read;

#[track_caller]
pub(super) fn says(lines: &str, needles: &[&str]) {
    let body = read(&format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}"
    ));
    let said = format!("{}{}", body.statics, body.abilities.join("\n"));
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
pub(super) fn refused(lines: &str) {
    let script =
        format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}");
    assert!(super::refused(&script), "{lines}");
}

const LIFE: &str = "SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ 1";

#[test]
fn a_move_onto_the_battlefield_names_where_from() {
    for from in ["Graveyard", "Exile"] {
        says(
            &format!(
                "T:Mode$ ChangesZone | Origin$ {from} | Destination$ Battlefield | \
                 ValidCard$ Creature.YouOwn | TriggerZones$ Battlefield | Execute$ Life\n{LIFE}"
            ),
            &[&format!(
                "Trigger::EntersFrom {{ from: ZoneRef::{from}, filter: &TRIGGER"
            )],
        );
    }
    refused(&format!(
        "T:Mode$ ChangesZone | Origin$ Hand | Destination$ Battlefield | \
         ValidCard$ Creature.YouOwn | TriggerZones$ Battlefield | Execute$ Life\n{LIFE}"
    ));
}

#[test]
fn a_source_that_deals_damage_is_named_by_its_controller() {
    let line = "T:Mode$ DamageDone | ValidTarget$ Card.Self | TriggerZones$ Battlefield | \
                Execute$ Do\nSVar:X:TriggerCount$DamageAmount\nSVar:Do:DB$ ";
    for (body, needle) in [
        (
            "Mill | Defined$ TriggeredSourceController | NumCards$ X",
            "PlayerRel::EventPlayer",
        ),
        (
            "GainControl | Defined$ Self | NewController$ TriggeredSourceController",
            "PlayerRel::EventPlayer",
        ),
    ] {
        says(
            &format!("{line}{body}"),
            &[
                "Trigger::DamagedBySource { source: &Filter::Any, recipient: &Filter::This }",
                needle,
            ],
        );
    }
    // Nothing asks for the source: the older trigger.
    says(
        &format!("{line}Draw"),
        &["Trigger::DealsDamageToObject { source: &Filter::Any"],
    );
}

#[test]
fn a_kind_of_source_that_deals_damage_is_named_or_its_controller_is() {
    let line = |source: &str, target: &str, body: &str| {
        format!(
            "T:Mode$ DamageDone | ValidSource$ {source} | ValidTarget$ {target} | \
             TriggerZones$ Battlefield | Execute$ Do\n\
             SVar:X:TriggerCount$DamageAmount\nSVar:Do:DB$ {body}"
        )
    };
    let creature = "Creature.inZoneBattlefield";
    says(
        &line(
            creature,
            "Card.Self",
            "Destroy | Defined$ TriggeredSourceLKICopy",
        ),
        &[
            "Trigger::DamageAtOnce { source: &",
            "to: DealtTo::Permanent(&Filter::This), combat: None, once: OncePer::Source }",
        ],
    );
    says(
        &line(
            "Instant,Sorcery",
            "Card.Self",
            "DealDamage | Defined$ TriggeredSourceController | NumDmg$ X",
        ),
        &[
            "Filter::InZone(ZoneRef::Stack)",
            "Trigger::DamagedBySource { source: &",
            "recipient: &Filter::This }",
            "PlayerRel::EventPlayer",
        ],
    );
    // Of any number of permanents that die of it nothing is known.
    refused(&line(
        creature,
        "Creature.YouCtrl",
        "Destroy | Defined$ TriggeredSourceLKICopy",
    ));
}

#[test]
fn energy_a_player_gets_is_a_trigger() {
    let line = |more: &str| {
        format!(
            "T:Mode$ CounterAddedOnce | {more} | TriggerZones$ Battlefield | Execute$ Life\n{LIFE}"
        )
    };
    says(
        &line("ValidPlayer$ You | CounterType$ ENERGY"),
        &["Trigger::PlayerGetsCounters { who: PlayerRel::You, kind: CounterKind::Energy }"],
    );
    refused(&line("ValidPlayer$ You | CounterType$ POISON"));
    refused(&line("ValidPlayer$ Opponent | CounterType$ ENERGY"));
}

#[test]
fn blockers_are_counted() {
    let line = |more: &str| {
        format!(
            "T:Mode$ AttackerBlocked | {more} | TriggerZones$ Battlefield | Execute$ Do\n\
             SVar:Do:DB$ Pump | Defined$ TriggeredAttacker | KW$ Deathtouch"
        )
    };
    says(
        &line("ValidCard$ Creature.Other | ValidBlocker$ Creature | ValidBlockerAmount$ GE2"),
        &[
            "Trigger::BlockedByAtLeast { attacker: &",
            "at_least: 2 }",
            "EventObject",
        ],
    );
    says(
        &line("ValidCard$ Creature.Other | ValidBlocker$ Creature.Colorless"),
        &["at_least: 1 }"],
    );
    refused(&line(
        "ValidCard$ Creature.Other | ValidBlocker$ Creature | ValidBlockerAmount$ EQ2",
    ));
}

#[test]
fn an_exhaust_ability_is_a_trigger() {
    says(
        &format!(
            "T:Mode$ AbilityCast | ValidActivatingPlayer$ You | ValidSA$ Activated.Exhaust | \
             TriggerZones$ Battlefield | Execute$ Life\n{LIFE}"
        ),
        &[
            "Trigger::Performs { action: KeywordAction::ActivateExhaust, who: PlayerRel::You, \
           filter: &Filter::Any }",
        ],
    );
}

#[test]
fn a_counter_of_any_kind_is_the_price_of_a_reflexive_trigger() {
    let line = |what: &str| {
        format!(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | \
             Execute$ Do\n\
             SVar:Do:AB$ ImmediateTrigger | Cost$ RemoveAnyCounter<{what}> | Execute$ Aim\n\
             SVar:Aim:DB$ Destroy | ValidTgts$ Creature"
        )
    };
    says(
        &line("1/Any/CARDNAME/this creature"),
        &[
            "Effect::MayDo { effects: &[Effect::RemoveCounters { \
             subject: RemoveCounterSubject::Source, kind: None",
            "when: ReflexiveWhen::Number(Amount::ThisWay(ThisWay::CountersRemovedAny))",
        ],
    );
    refused(&line("3/QUEST/Permanent/permanents"));
}
