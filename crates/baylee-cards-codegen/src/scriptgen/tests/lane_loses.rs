use super::lane_entries::{refused, says};

#[test]
fn a_player_who_is_named_loses_the_game() {
    let hit = |what: &str| {
        format!(
            "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | \
             CombatDamage$ True | Execute$ Lose\nSVar:Lose:DB$ LosesGame{what}"
        )
    };
    says(
        &hit(" | Defined$ TriggeredTarget"),
        &["Effect::PlayersLoseGame { who: PlayerRel::DamagedPlayer, provided: None }"],
    );
    says(&hit(" | Defined$ You"), &["&[Effect::LoseGame]"]);
    refused(&hit(""));
    refused(&hit(" | Defined$ Player.attackedBySourceThisTurn"));
    says(
        "A:AB$ LosesGame | Cost$ T | ValidTgts$ Player",
        &[
            "TargetSpec::AnyPlayer",
            "Effect::PlayersLoseGame { who: PlayerRel::Chosen, provided: None }",
        ],
    );
}

#[test]
fn each_player_with_so_much_life_loses_at_once() {
    says(
        "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | \
         Execute$ Lose\n\
         SVar:Lose:DB$ LosesGame | Defined$ Player.lifeEQ7 | SubAbility$ Life\n\
         SVar:Life:DB$ GainLife | Defined$ Player | LifeAmount$ 2",
        &["Effect::PlayersLoseGame { who: PlayerRel::EachPlayer, \
             provided: Some(&Condition::AmountCompare { \
             left: &Amount::LifeTotal(PlayerRel::EventPlayer), op: AmountCmp::Equal, \
             right: &Amount::Fixed(7) }) }"],
    );
}
