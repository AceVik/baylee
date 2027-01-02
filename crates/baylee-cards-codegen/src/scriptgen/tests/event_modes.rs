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
