//! Targets somebody else than the controller chooses.

use super::{read, refused};

fn creature(rules: &str) -> String {
    format!("Name:Test Chooser\nManaCost:3\nTypes:Artifact Creature Golem\nPT:3/3\n{rules}")
}

#[track_caller]
fn names(rules: &str, pieces: &[&str]) {
    let text = read(&creature(rules)).abilities.join("\n");
    for piece in pieces {
        assert!(text.contains(piece), "`{piece}` is not in {text}");
    }
    assert!(!text.contains("chosen: "), "{text}");
}

/// "Target creature of an opponent's choice": on an ability and on a trigger;
/// "they control" takes the chooser's own, and only an ability has that.
#[test]
fn an_opponents_choice() {
    names(
        "A:AB$ Destroy | Cost$ 2 T | ValidTgts$ Creature | TargetingPlayer$ Player.Opponent",
        &["TargetReq::one(TargetSpec::Object(&Filter::CREATURE)).chosen_by_opponent()"],
    );
    names(
        "A:AB$ Tap | Cost$ 2 T | ValidTgts$ Creature | TargetingPlayer$ Player.Opponent \
         | TargetingPlayerControls$ True",
        &[
            "TargetReq::one(TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE)).chosen_by_opponent()",
        ],
    );
    let enters = |more: &str| {
        format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
             | Execute$ Trig | TriggerDescription$ When this enters, destroy target creature.\n\
             SVar:Trig:DB$ Destroy | ValidTgts$ Creature | TargetingPlayer$ Opponent{more}"
        )
    };
    names(&enters(""), &[".chosen_by_opponent()"]);
    assert!(refused(&creature(&enters(
        " | TargetingPlayerControls$ True"
    ))));
}

/// The second of two targets is the one an opponent offers.
#[test]
fn a_second_target_of_an_opponents_choice() {
    names(
        "A:AB$ Tap | Cost$ 3 T | ValidTgts$ Creature.YouCtrl | SubAbility$ Theirs\n\
         SVar:Theirs:DB$ Tap | TargetingPlayer$ Player.Opponent | TargetingPlayerControls$ True \
         | ValidTgts$ Creature",
        &[
            "target = Some(TargetSpec::Object(&Filter::YOUR_CREATURE))",
            "second_targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(\
             &Filter::CREATURE)).chosen_by_opponent())",
        ],
    );
}

/// The player a trigger is about, and the one who is attacked.
#[test]
fn a_player_of_the_event_chooses() {
    names(
        "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True \
         | Execute$ Trig | TriggerDescription$ Whenever this deals combat damage to a player, \
         destroy target land of that player's choice.\n\
         SVar:Trig:DB$ Destroy | TargetingPlayer$ TriggeredTarget | ValidTgts$ Land",
        &[".chosen_by_event_player()"],
    );
    names(
        "T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Trig \
         | TriggerDescription$ Whenever this attacks, put a +1/+1 counter on target creature of \
         defending player's choice.\n\
         SVar:Trig:DB$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 1 \
         | TargetingPlayer$ TriggeredDefendingPlayer",
        &[".chosen_by_defending_player()"],
    );
}

/// The player whose upkeep it is names an opponent who has more than they do.
#[test]
fn a_standing_between_players_is_a_kind_of_target() {
    let oath = |standing: &str| {
        format!(
            "T:Mode$ Phase | Phase$ Upkeep | Execute$ Trig | TriggerZones$ Battlefield \
             | TriggerDescription$ At the beginning of each player's upkeep, that player chooses.\n\
             SVar:Trig:DB$ DealDamage | TargetingPlayer$ TriggeredPlayer | NumDmg$ 1 \
             | ValidTgts$ Player.OpponentOf TriggeredPlayer+{standing}"
        )
    };
    names(
        &oath("hasMoreLifeThanTriggeredPlayer"),
        &[
            "TargetSpec::OpponentAgainst(Standing::MoreLife, None)",
            ".chosen_by_event_player()",
        ],
    );
    assert!(refused(&creature(&oath(
        "hasMorePoisonThanTriggeredPlayer"
    ))));
}
