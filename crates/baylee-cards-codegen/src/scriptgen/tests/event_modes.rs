//! Trigger modes that name one event.

use super::{read, refused};

fn watcher(trigger: &str, effect: &str) -> String {
    format!(
        "Name:Hark\nManaCost:2 G\nTypes:Creature Elf\nPT:1/3\n\
         T:{trigger} | TriggerZones$ Battlefield | Execute$ TrigDo\nSVar:TrigDo:{effect}"
    )
}

const DRAW: &str = "DB$ Draw";

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let body = read(script);
    let said = format!("{}{}", body.statics, body.abilities.join("\n"));
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[test]
fn exploring_and_what_was_revealed() {
    for (explored, action) in [
        ("", "KeywordAction::Explore,"),
        (" | ValidExplored$ Land", "KeywordAction::ExploreLand,"),
        (
            " | ValidExplored$ Card.nonLand",
            "KeywordAction::ExploreNonland,",
        ),
    ] {
        says(
            &watcher(
                &format!("Mode$ Explores | ValidCard$ Creature.YouCtrl{explored}"),
                DRAW,
            ),
            &[action, "who: PlayerRel::EachPlayer"],
        );
    }
    assert!(refused(&watcher(
        "Mode$ Explores | ValidCard$ Creature | ValidExplored$ Artifact",
        DRAW
    )));
}

/// The player whose spell or library it was is the one the effect names.
#[test]
fn that_player_of_a_shuffle_and_of_a_copied_spell() {
    says(
        &watcher(
            "Mode$ Shuffled | ValidPlayer$ Player | ShuffleFromEffect$ True",
            "DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ 2",
        ),
        &[
            "Trigger::ShufflesLibrary(PlayerRel::EachPlayer)",
            "PlayerRel::EventPlayer",
        ],
    );
    says(
        &watcher(
            "Mode$ SpellCopy | ValidCard$ Instant | ValidActivatingPlayer$ Opponent",
            "DB$ LoseLife | Defined$ TriggeredActivator | LifeAmount$ 1",
        ),
        &["Trigger::SpellCopied(", "PlayerRel::EventPlayer"],
    );
}

#[test]
fn each_counter_and_not_each_time() {
    says(
        &watcher(
            "Mode$ CounterAdded | ValidCard$ Card.Self | CounterType$ P1P1",
            DRAW,
        ),
        &[
            "Trigger::EachCounterPut { filter: &Filter::This, kind: Some(CounterKind::P1P1), by: PlayerRel::EachPlayer }",
        ],
    );
    says(
        &watcher(
            "Mode$ CounterAdded | ValidCard$ Creature.YouCtrl | ValidSource$ You | ActivationLimit$ 1",
            DRAW,
        ),
        &["kind: None, by: PlayerRel::You", "once_per_turn = true"],
    );
    assert!(refused(&watcher(
        "Mode$ CounterAdded | ValidCard$ Creature | CounterType$ P1P1 | CounterAmount$ EQ3",
        DRAW
    )));
}

/// Cast or copied is one ability, as it is printed; copied alone is another
/// event.
#[test]
fn a_copied_spell() {
    let copy = "Mode$ SpellCopy | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ Opponent";
    says(&watcher(copy, DRAW), &["Trigger::SpellCopied(&TRIGGER"]);
    let both = format!(
        "{}\nT:{copy} | TriggerZones$ Battlefield | Execute$ TrigDo | Secondary$ True",
        watcher(
            "Mode$ SpellCast | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ Opponent",
            DRAW
        )
    );
    let body = read(&both);
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    assert!(
        body.abilities[0].contains("Trigger::SpellCastOrCopied("),
        "{:?}",
        body.abilities
    );
}

#[test]
fn a_shuffled_library() {
    says(
        &watcher("Mode$ Shuffled | ValidPlayer$ Opponent", DRAW),
        &["Trigger::ShufflesLibrary(PlayerRel::EachOpponent)"],
    );
    assert!(refused(&watcher(
        "Mode$ Shuffled | ValidPlayer$ Player | ShuffleFromEffect$ True | ShuffleBySelfControlled$ True",
        DRAW
    )));
}

#[test]
fn a_creature_from_a_graveyard() {
    says(
        &watcher(
            "Mode$ ChangesZone | Origin$ Graveyard | Destination$ Battlefield | ValidCard$ Creature.YouOwn+Other",
            DRAW,
        ),
        &[
            "Trigger::EntersFrom { from: ZoneRef::Graveyard, filter: &TRIGGER",
            "Filter::OwnedByYou",
        ],
    );
}

/// "If 4 or more damage was dealt to it this turn", of the creature that died.
#[test]
fn a_question_to_the_card_that_died() {
    let script = format!(
        "{}\nSVar:X:Count$TotalDamageReceivedThisTurn",
        watcher(
            "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | CheckOnTriggeredCard$ X GE4",
            DRAW
        )
    );
    says(
        &script,
        &[
            "Trigger::Dies(&Filter::This)",
            "Amount::DamageThisTurn { to: DamageTo::Source, by: &Filter::Any, combat: None }",
            "4)",
        ],
    );
    // Of another card it is not the source that is asked.
    assert!(refused(&script.replace("Card.Self", "Creature.OppCtrl")));
}

/// One action of a player or a permanent, each with its own word.
#[test]
fn one_action_of_a_player() {
    for (mode, action) in [
        (
            "Mode$ Proliferate | ValidPlayer$ You",
            "action: KeywordAction::Proliferate, who: PlayerRel::You,",
        ),
        (
            "Mode$ DungeonCompleted | ValidPlayer$ You",
            "action: KeywordAction::CompleteDungeon, who: PlayerRel::You,",
        ),
        (
            "Mode$ BecomeMonarch | ValidPlayer$ Opponent",
            "action: KeywordAction::BecomeMonarch, who: PlayerRel::EachOpponent,",
        ),
        (
            "Mode$ Milled | ValidPlayer$ Player | ValidCard$ Card.nonLand",
            "action: KeywordAction::Mill, who: PlayerRel::EachPlayer,",
        ),
        (
            "Mode$ BecomeRenowned | ValidCard$ Card.Self",
            "action: KeywordAction::BecomeRenowned, who: PlayerRel::EachPlayer, filter: &Filter::This",
        ),
        (
            "Mode$ Countered | ValidCause$ SpellAbility.YouCtrl | ValidSA$ Spell",
            "action: KeywordAction::CounterSpell, who: PlayerRel::You,",
        ),
        (
            "Mode$ Taps | ValidCard$ Creature.OppCtrl | ValidPlayer$ You",
            "action: KeywordAction::Tap, who: PlayerRel::You,",
        ),
        (
            "Mode$ CounterAddedOnce | ValidPlayer$ You | CounterType$ ENERGY",
            "Trigger::GetsPlayerCounters { who: PlayerRel::You, kind: CounterKind::Energy }",
        ),
        (
            "Mode$ RingTemptsYou | ValidCard$ Creature.YouCtrl+Other",
            "Trigger::RingBearerChosen(",
        ),
        (
            "Mode$ AbilityCast | ValidActivatingPlayer$ You | ValidSA$ Activated.Exhaust",
            "kind: Some(ActivatedAbilityKind::Exhaust)",
        ),
        (
            "Mode$ TokenCreated | ValidPlayer$ You | ValidToken$ Card.token+YouCtrl",
            "Trigger::EntersBattlefield(",
        ),
        (
            "Mode$ TokenCreatedOnce | ValidToken$ Creature.YouOwn",
            "Trigger::ChangesZoneAll { origin: None, destination: Some(ZoneRef::Battlefield)",
        ),
    ] {
        says(&watcher(mode, DRAW), &[action]);
    }
    for mode in [
        // My own permanents are tapped by costs and attacks too.
        "Mode$ Taps | ValidCard$ Creature.YouCtrl | ValidPlayer$ You",
        "Mode$ Taps | ValidCard$ Creature.OppCtrl | ValidPlayer$ Opponent",
        "Mode$ Countered | ValidCause$ SpellAbility.YouCtrl",
        "Mode$ TokenCreated | ValidPlayer$ Opponent | ValidToken$ Card.token",
        "Mode$ RingTemptsYou | ValidCard$ Creature",
    ] {
        assert!(refused(&watcher(mode, DRAW)), "must refuse: {mode}");
    }
}

/// "That source's controller": any source that deals damage to this.
#[test]
fn whoever_deals_damage_to_this() {
    says(
        &watcher(
            "Mode$ DamageDone | ValidTarget$ Card.Self",
            "DB$ Mill | Defined$ TriggeredSourceController | NumCards$ X\n\
             SVar:X:TriggerCount$DamageAmount",
        ),
        &[
            "Trigger::DamageAtOnce { source: &Filter::Any, to: DealtTo::Permanent(&Filter::This), combat: None, once: OncePer::Source }",
            "Amount::EventAmount",
        ],
    );
}

/// "Two or more creatures you control attack a player": counted for each
/// player who is attacked, as it triggers.
#[test]
fn two_or_more_attack_one_player() {
    says(
        &watcher(
            "Mode$ AttackersDeclaredOneTarget | AttackedTarget$ Player | \
             ValidAttackers$ Creature.YouCtrl | ValidAttackersAmount$ GE2 | AttackingPlayer$ You",
            DRAW,
        ),
        &[
            "Trigger::AttackersDeclaredAtTarget",
            "Condition::AmountAtLeast(Amount::EventAmount, 2)",
        ],
    );
}

/// The counters a creature had, of one kind and of every kind.
#[test]
fn the_counters_of_what_died() {
    for (count, amount) in [
        ("ALL", "Amount::EventCountersTotal"),
        ("P1P1", "Amount::EventCounters(CounterKind::P1P1)"),
    ] {
        says(
            &watcher(
                "Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | \
                 ValidCard$ Creature.YouCtrl",
                &format!("DB$ Draw | NumCards$ X\nSVar:X:TriggeredCard$CardCounters.{count}"),
            ),
            &[amount],
        );
    }
}

/// An ability of a card that waits in the graveyard.
#[test]
fn from_the_graveyard() {
    says(
        "Name:Hark\nManaCost:B\nTypes:Creature Zombie\nPT:2/1\n\
         T:Mode$ DungeonCompleted | ValidPlayer$ You | TriggerZones$ Graveyard | Execute$ TrigDo\n\
         SVar:TrigDo:DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Defined$ Self",
        &[
            "KeywordAction::CompleteDungeon",
            "zone = TriggerZone::Graveyard",
        ],
    );
}

/// An effect is no card, so its own trigger about itself never happens: only
/// the one the creature is given counts.
#[test]
fn an_effects_trigger_about_itself() {
    let line = |last: &str| {
        format!(
            "Name:Lend\nManaCost:3 G\nTypes:Creature Turtle\nPT:2/5\n\
             A:AB$ Pump | Cost$ 2 U | ValidTgts$ Creature.YouCtrl | NumAtt$ +1 | SubAbility$ Hold\n\
             SVar:Hold:DB$ Effect | RememberObjects$ Targeted | Triggers$ Hits | StaticAbilities$ Free | \
             ForgetOnMoved$ Battlefield{last}\n\
             SVar:Free:Mode$ CanAttackDefender | ValidCard$ Card.IsRemembered\n\
             SVar:Lent:DB$ Animate | Defined$ Targeted | Triggers$ Hits\n\
             SVar:Hits:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | \
             CombatDamage$ True | Execute$ Cards\n\
             SVar:Cards:DB$ Draw | NumCards$ 1"
        )
    };
    let given = read(&line(" | SubAbility$ Lent")).abilities.join("\n");
    assert!(given.contains("GrantTriggeredDefinition"), "{given}");
    assert!(!given.contains("RegisterDelayedTrigger"), "{given}");
    assert!(refused(
        &line("").replace("SVar:Lent:DB$ Animate", "SVar:Lent:DB$ Pump")
    ));
}
