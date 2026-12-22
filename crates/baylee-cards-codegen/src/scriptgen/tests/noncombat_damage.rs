use super::{cats, parse, read, refusal_reason};

/// A trigger line on an enchantment, whose effect is `reward`.
fn script(trigger: &str, reward: &str) -> String {
    format!(
        "Name:Test Listener\nManaCost:2 R\nTypes:Enchantment\n\
         T:Mode$ {trigger} | TriggerZones$ Battlefield | Execute$ Reward\n\
         SVar:Reward:{reward}"
    )
}

fn trigger_of(trigger: &str, reward: &str) -> String {
    let body = read(&script(trigger, reward));
    assert_eq!(body.abilities.len(), 1, "{body:?}");
    body.abilities[0].clone()
}

const DRAW: &str = "DB$ Draw | NumCards$ 1";

#[test]
fn noncombat_damage_to_a_player_is_its_own_trigger() {
    for (source, target, expected) in [
        (
            "Card.YouCtrl",
            "Opponent",
            "source: &Filter::ControlledByYou, player: PlayerRel::EachOpponent",
        ),
        (
            "Card.Self",
            "Player",
            "source: &Filter::This, player: PlayerRel::EachPlayer",
        ),
        (
            "Card",
            "You",
            "source: &Filter::Any, player: PlayerRel::You",
        ),
        (
            "Card",
            "Player.Other",
            "source: &Filter::Any, player: PlayerRel::EachOtherPlayer",
        ),
    ] {
        let ability = trigger_of(
            &format!(
                "DamageDone | ValidSource$ {source} | ValidTarget$ {target} | CombatDamage$ False"
            ),
            DRAW,
        );
        assert!(
            ability.contains(&format!(
                "Trigger::DealsNoncombatDamageToPlayer {{ {expected} }}"
            )),
            "{ability}"
        );
    }
}

#[test]
fn that_player_and_that_much_are_read_off_the_noncombat_trigger() {
    let ability = trigger_of(
        "DamageDone | ValidSource$ Card | ValidTarget$ Opponent | CombatDamage$ False",
        "DB$ LoseLife | Defined$ TriggeredTarget | LifeAmount$ X\n\
         SVar:X:TriggerCount$DamageAmount",
    );
    assert!(ability.contains("amount: Amount::EventAmount"), "{ability}");
    assert!(ability.contains("PlayerRel::DamagedPlayer"), "{ability}");
}

#[test]
fn a_player_dealt_noncombat_damage_at_once_is_the_players_side() {
    for source in ["ValidSource$ Card | ", ""] {
        let ability = trigger_of(
            &format!("DamageDoneOnce | {source}ValidTarget$ Opponent | CombatDamage$ False"),
            DRAW,
        );
        assert!(
            ability.contains("Trigger::PlayerDealtNoncombatDamage(PlayerRel::EachOpponent)"),
            "{ability}"
        );
    }
}

#[test]
fn combat_damage_to_a_player_or_battle_is_read_in_either_order() {
    for target in ["Player,Battle", "Battle,Player"] {
        let ability = trigger_of(
            &format!(
                "DamageDone | ValidSource$ Creature.YouCtrl | ValidTarget$ {target} | \
                 CombatDamage$ True"
            ),
            DRAW,
        );
        assert!(
            ability.contains("Trigger::DealsCombatDamageToPlayerOrBattle(&Filter::YOUR_CREATURE)"),
            "{ability}"
        );
    }
}

/// Nothing narrower than the printed sentence is dropped: noncombat damage
/// with no trigger of its own never becomes "any damage".
#[test]
fn a_noncombat_or_battle_sentence_without_its_trigger_is_refused() {
    for (trigger, reward, reason) in [
        (
            "DamageDone | ValidSource$ Card.YouCtrl | ValidTarget$ Creature | CombatDamage$ False",
            DRAW,
            "noncombat damage dealt to `Creature`",
        ),
        (
            "DamageDone | ValidTarget$ Card.Self | CombatDamage$ False",
            DRAW,
            "`ValidSource$`",
        ),
        (
            "DamageDoneOnce | ValidSource$ Card | ValidTarget$ Card.Self | CombatDamage$ False",
            DRAW,
            "noncombat damage dealt to `Card.Self` at once",
        ),
        (
            "DamageDoneOnce | ValidSource$ Creature | ValidTarget$ Opponent | CombatDamage$ False",
            DRAW,
            "noncombat damage dealt to `Opponent` at once",
        ),
        (
            "DamageDealtOnce | ValidSource$ Card.Self | CombatDamage$ False",
            DRAW,
            "noncombat damage in a `DamageDealtOnce` trigger",
        ),
        (
            "DamageDone | ValidSource$ Card.Self | ValidTarget$ Player,Battle",
            DRAW,
            "damage dealt to `Player,Battle`",
        ),
        (
            "DamageDone | ValidSource$ Card.Self | ValidTarget$ Player,Battle | CombatDamage$ True",
            "DB$ LoseLife | Defined$ TriggeredTarget | LifeAmount$ 1",
            "the player or battle that was dealt the damage",
        ),
    ] {
        let refusal =
            refusal_reason(&parse(&script(trigger, reward)), &cats(), None).expect("refused");
        assert!(refusal.contains(reason), "{trigger}: {refusal}");
    }
}
