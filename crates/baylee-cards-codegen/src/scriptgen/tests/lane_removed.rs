//! Triggers on counters that come off, a Vehicle that becomes crewed, a card
//! foretold and a creature that fights ([`super::super::lane_removed`]).

use super::lane_entries::{refused, says};

const LIFE: &str = "SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ 1";

fn when(event: &str) -> String {
    format!("T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Life\n{LIFE}")
}

#[test]
fn removed_counters_are_heard_once_or_one_by_one() {
    says(
        &format!(
            "T:Mode$ CounterRemovedOnce | ValidCard$ Card.Self | CounterType$ P1P1 | \
             TriggerZones$ Battlefield | Execute$ Burn\n\
             SVar:Burn:DB$ DealDamage | ValidTgts$ Player | NumDmg$ X\n\
             SVar:X:TriggerCount$Amount"
        ),
        &[
            "Trigger::CountersRemoved { kind: CounterKind::P1P1, filter: &Filter::This, \
             each: false }",
            "Amount::EventAmount",
        ],
    );
    says(
        &when("CounterRemoved | ValidCard$ Card.Self | CounterType$ P1P1"),
        &["each: true }"],
    );
    refused(&when("CounterRemoved | ValidCard$ Card.Self"));
}

#[test]
fn the_last_counter_needs_no_zone_but_a_time_counter_does() {
    let last = |kind: &str| {
        format!(
            "T:Mode$ CounterRemoved | ValidCard$ Card.Self | CounterType$ {kind} | \
             NewCounterAmount$ 0 | Execute$ Life\n{LIFE}"
        )
    };
    says(
        &last("ORE"),
        &["Trigger::LastCounterRemoved { kind: counters::ORE, by: None }"],
    );
    refused(&last("TIME"));
}

#[test]
fn life_lost_at_one_time_may_have_to_be_an_exact_amount() {
    for (each, exactly) in [("", "None"), ("ValidAmountEach$ EQ1 | ", "Some(1)")] {
        says(
            &format!(
                "T:Mode$ LifeLostAll | ValidPlayer$ Opponent | {each}TriggerZones$ Battlefield | \
                 Execute$ Life\n{LIFE}"
            ),
            &[&format!(
                "Trigger::LifeLostAtOnce {{ who: PlayerRel::EachOpponent, exactly: {exactly} }}"
            )],
        );
    }
    refused(&when(
        "LifeLostAll | ValidPlayer$ Opponent | ValidAmountEach$ GE2",
    ));
}

#[test]
fn excess_damage_is_that_of_one_permanent_or_of_all_at_once() {
    says(
        &format!(
            "T:Mode$ ExcessDamage | ValidTarget$ Creature.OppCtrl | CombatDamage$ False | \
             TriggerZones$ Battlefield | Execute$ Life\n\
             SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ X\n\
             SVar:X:TriggerCount$DamageAmount"
        ),
        &[
            "combat: Some(false), together: false }",
            "Amount::EventAmount",
        ],
    );
    says(
        &when("ExcessDamageAll | ValidTarget$ Creature.OppCtrl"),
        &["combat: None, together: true }"],
    );
}

#[test]
fn attackers_at_you_or_your_planeswalkers_are_counted() {
    let line = "T:Mode$ AttackersDeclared | AttackingPlayer$ Player.Opponent | CheckSVar$ X | \
                SVarCompare$ GE2 | TriggerZones$ Battlefield | Execute$ Life\nSVar:X:Count$ValidAll ";
    says(
        &format!("{line}Creature.attackingYouOrYourPWLKI\n{LIFE}"),
        &[
            "Trigger::AttackersNumber { attackers: &TRIGGER",
            "min: 2, max: None }",
            "Filter::AttackingYouOrYourPlaneswalker",
        ],
    );
    refused(&format!("{line}Creature.attackingTheirPWLKI\n{LIFE}"));
}

#[test]
fn cards_leaving_two_zones_at_one_time_are_heard_once() {
    for (origin, pair) in [
        ("Library,Graveyard", "ZoneRef::LibraryOrGraveyard"),
        ("Battlefield,Graveyard", "ZoneRef::BattlefieldOrGraveyard"),
    ] {
        says(
            &when(&format!(
                "ChangesZoneAll | ValidCards$ Card.!token+YouOwn | Origin$ {origin} | \
                 Destination$ Exile"
            )),
            &[&format!(
                "Trigger::ChangesZoneAll {{ origin: Some({pair}), destination: \
                 Some(ZoneRef::Exile)"
            )],
        );
    }
    refused(&when(
        "ChangesZoneAll | ValidCards$ Card.YouOwn | Origin$ Hand,Library | Destination$ Exile",
    ));
}

#[test]
fn final_chapters_trigger_and_resolve() {
    says(
        &when(
            "AbilityTriggered | ValidMode$ CounterAdded | ValidSource$ Enchantment.YouCtrl | \
             ValidSpellAbility$ Triggered.LastChapter",
        ),
        &[
            "Trigger::Performs { action: KeywordAction::FinalChapterTrigger, who: PlayerRel::EachPlayer",
        ],
    );
    says(
        "Name:Test Bard\nManaCost:2\nTypes:Creature Bard\nPT:2/2\n\
         T:Mode$ AbilityResolves | ValidSource$ Enchantment.YouCtrl | \
         ValidSpellAbility$ Triggered.LastChapter | TriggerZones$ Battlefield | Execute$ Life\n\
         SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ X\n\
         SVar:X:TriggeredSpellAbility$CardManaCost",
        &[
            "action: KeywordAction::FinalChapterResolve",
            "Effect::GainLife { amount: Amount::EventManaValue }",
        ],
    );
    refused(&when(
        "AbilityTriggered | ValidMode$ ChangesZone | ValidDestination$ Battlefield",
    ));
    refused(&when(
        "AbilityResolves | ValidSource$ Enchantment.YouCtrl | ValidSpellAbility$ Triggered.Chapter",
    ));
}

#[test]
fn deeds_are_heard_of_whom_the_script_names() {
    for (event, needle) in [
        (
            "BecomesCrewed | ValidCard$ Card.Self",
            "KeywordAction::BecomeCrewed, who: PlayerRel::EachPlayer, filter: &Filter::This",
        ),
        (
            "BecomesCrewed | ValidCard$ Card.Self | FirstTimeCrewed$ True",
            "KeywordAction::BecomeCrewedFirst,",
        ),
        (
            "Foretell | ValidPlayer$ You",
            "KeywordAction::Foretell, who: PlayerRel::You, filter: &Filter::Any",
        ),
        (
            "Fight | ValidCard$ Creature.YouCtrl",
            "KeywordAction::Fight, who: PlayerRel::EachPlayer, filter: &Filter::YOUR_CREATURE",
        ),
    ] {
        says(&when(event), &[needle]);
    }
    refused(&when(
        "BecomesCrewed | ValidCard$ Card.Self | FirstTimeCrewed$ True | ValidCrewAmount$ 2",
    ));
}

#[test]
fn the_attacking_player_is_another_one_than_the_attacked() {
    let taunt = |body: &str| {
        format!(
            "Name:Test Taunt\nManaCost:2\nTypes:Enchantment\n\
             T:Mode$ AttackersDeclaredOneTarget | AttackingPlayer$ Player.Opponent | \
             AttackedTarget$ Opponent | TriggerZones$ Battlefield | Execute$ Do\n\
             SVar:Do:{body}\n\
             SVar:Lose:DB$ LoseLife | Defined$ TriggeredAttackedTarget | LifeAmount$ 1"
        )
    };
    says(
        &taunt("DB$ Draw | NumCards$ 1 | Defined$ TriggeredAttackingPlayer | SubAbility$ Lose"),
        &[
            "Trigger::AttackersDeclaredAtTarget",
            "PlayerRel::ActivePlayer",
            "Effect::LoseLife { target: PlayerRel::EventPlayer",
        ],
    );
    says(
        &taunt("DB$ Draw | NumCards$ 1 | Defined$ TriggeredAttackingPlayer & You"),
        &["who: PlayerRel::YouAndActivePlayer"],
    );
    says(
        &taunt("DB$ LoseLife | LifeAmount$ 1 | Defined$ You & TriggeredAttackedTarget"),
        &[
            "target: PlayerRel::You }",
            "target: PlayerRel::EventPlayer }",
        ],
    );
    refused(&taunt(
        "DB$ Draw | NumCards$ 1 | Defined$ TriggeredPlayer | SubAbility$ Lose",
    ));
}
