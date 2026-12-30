//! Reading block pairs, damage triggers, "unless", charms, conditions and
//! counters.

use super::*;

#[test]
fn computed_pt_attached_colors_preserve_filter_and_bonus_halves() {
    let script = "Name:Chromatic Lens\nManaCost:3\nTypes:Artifact Equipment\nK:Equip:2\n\
                  S:Mode$ Continuous | Affected$ Creature.EquippedBy | AddPower$ AffectedX\n\
                  SVar:AffectedX:Count$CardNumColors";
    let body = read(script);
    assert!(body.abilities.iter().any(|a| a ==
        "static_ability!(Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]), \
         Modifier::ModifyPTByAmount { power: Amount::DistinctColorsAmong(&Filter::AttachedToBySource), \
         toughness: Amount::Fixed(0) })"
    ), "{:?}", body.abilities);
    let both = read(&script.replace(
        "AddPower$ AffectedX",
        "AddPower$ AffectedX | AddToughness$ AffectedX",
    ));
    assert!(
        both.abilities.iter().any(|a| a
            == "static_ability!(Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]), \
         Modifier::ModifyPTByCount(PtCount::DistinctColorsAmong(&Filter::AttachedToBySource)))"),
        "{:?}",
        both.abilities
    );
    assert!(refused(
        &script.replace("Creature.EquippedBy", "Creature.Other+YouCtrl")
    ));
    assert!(refused(&script.replace("AffectedX", "SourceColors")));
    assert!(refused(&script.replace("CardNumColors", "CardManaCost")));
}

#[test]
fn computed_pt_does_not_substitute_source_counters_for_affected_counters() {
    let script = "Name:Charge Drill\nTypes:Artifact\n\
                  S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddPower$ AffectedX | AddToughness$ AffectedX\n\
                  SVar:AffectedX:Count$CardCounters.CHARGE";
    assert_eq!(
        read(script).abilities,
        [
            "static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPTByCount(\
          PtCount::CountersOnAffected(CounterKind::Charge)))"
        ]
    );
    assert_eq!(
        read(&script.replace(
            "AddPower$ AffectedX | AddToughness$ AffectedX",
            "AddPower$ -AffectedX | AddToughness$ -AffectedX"
        ))
        .abilities,
        [
            "static_ability!(Filter::YOUR_CREATURE, Modifier::ReducePTByCount { \
          count: PtCount::CountersOnAffected(CounterKind::Charge), minimum_toughness: None })"
        ]
    );
    assert!(refused(&script.replace(
        "AddPower$ AffectedX | AddToughness$ AffectedX",
        "AddPower$ -AffectedX"
    )));
    let on_source = read(&script.replace("AffectedX", "Charge"));
    assert!(on_source.abilities.iter().any(|a| {
        a.contains("Modifier::ModifyPTByCount(PtCount::CountersOnThis(CounterKind::Charge))")
    }));
}

#[test]
fn computed_pt_equipped_mana_value_uses_the_attached_object() {
    let script = "Name:Scale Lens\nManaCost:3\nTypes:Artifact Equipment\nK:Equip:2\n\
                  S:Mode$ Continuous | Affected$ Card.EquippedBy | AddPower$ Lens | AddToughness$ Lens\n\
                  SVar:Lens:Equipped$CardManaCost";
    let body = read(script);
    assert!(
        body.abilities.iter().any(|a| {
            a == "static_ability!(Filter::AttachedToBySource, Modifier::ModifyPTByCount(\
              PtCount::GreatestManaValueAmong(&Filter::AttachedToBySource)))"
        }),
        "{:?}",
        body.abilities
    );
    assert!(refused(
        &script.replace("Card.EquippedBy", "Creature.YouCtrl")
    ));
    assert!(refused(
        &script.replace("Equipped$CardManaCost", "Count$CardManaCost")
    ));
}

#[test]
fn computed_pt_chosen_player_keeps_layer_seven_a_and_selected_zone() {
    for (count, expected) in [
        (
            "Count$Valid Land.tapped+ChosenCtrl/Plus.2",
            "PtCount::Plus { base: &PtCount::OnBattlefield(&COUNTED1), offset: 2 }",
        ),
        (
            "Count$ValidHand Card.ChosenCtrl",
            "PtCount::CardsInHand(PlayerRel::ChosenBySource)",
        ),
        (
            "Count$ValidGraveyard Creature.Green+ChosenCtrl",
            "PtCount::InGraveyards { who: PlayerRel::ChosenBySource, filter: &COUNTED1 }",
        ),
    ] {
        let script = format!(
            "Name:Chosen Archive\nTypes:Creature Wizard\nPT:*/*\n\
             K:ETBReplacement:Other:Choose\n\
             SVar:Choose:DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent\n\
             S:Mode$ Continuous | EffectZone$ Battlefield | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
             SVar:X:{count}"
        );
        let body = read(&script);
        assert_eq!(body.enter_modifiers, ["EnterModifier::ChooseOpponent"]);
        assert_eq!(
            body.abilities,
            [format!(
                "static_ability!(Filter::This, Modifier::CharacteristicPT {{ count: {expected}, toughness_plus: 0 }})"
            )]
        );
        if count.contains("Land.tapped") {
            assert!(body.statics.contains("Filter::Tapped"), "{}", body.statics);
            assert!(
                body.statics
                    .contains("Filter::ControlledBy(PlayerRel::ChosenBySource)"),
                "{}",
                body.statics
            );
        }
        if count.contains("Creature.Green") {
            assert!(
                body.statics.contains("Filter::CREATURE"),
                "{}",
                body.statics
            );
            assert!(body.statics.contains("Color::Green"), "{}", body.statics);
        }
        assert!(refused(
            &script.replace("K:ETBReplacement:Other:Choose\n", "")
        ));
        assert!(refused(
            &script.replace("EffectZone$ Battlefield", "EffectZone$ Command")
        ));
        assert!(refused(&script.replace(
            "CharacteristicDefining$ True",
            "CharacteristicDefining$ True | IsPresent$ Land.YouCtrl"
        )));
    }
}

#[test]
fn computed_pt_chosen_number_can_supply_a_cda_and_its_complement() {
    let script = "Name:Counterweight\nManaCost:4\nTypes:Artifact Creature\nPT:*/*\n\
                  K:ETBReplacement:Other:Choose\n\
                  SVar:Choose:DB$ ChooseNumber | Defined$ You | Min$ 0 | Max$ 5\n\
                  S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ Chosen | SetToughness$ Rest\n\
                  SVar:Chosen:Count$ChosenNumber\nSVar:Rest:Number$5/Minus.Chosen";
    let body = read(script);
    assert_eq!(
        body.enter_modifiers,
        ["EnterModifier::ChooseNumber { min: 0, max: 5 }"]
    );
    assert_eq!(
        body.abilities,
        [
            "static_ability!(Filter::This, Modifier::CharacteristicPTSeparate { power: PtCount::ChosenNumber, \
         toughness: PtCount::Complement { from: 5, count: &PtCount::ChosenNumber } })"
        ]
    );
    assert!(refused(
        &script.replace("K:ETBReplacement:Other:Choose\n", "")
    ));
    assert!(refused(&script.replace("Minus.Chosen", "Minus.Rest")));
}

/// "Whenever an opponent casts a spell, you may draw a card unless that
/// player pays {1}" (Rhystic Study): on a cast trigger `TriggeredActivator`
/// is the caster (`EventPlayer`), as the payer and as `Defined$`, and
/// `TriggeredCardController` the spell's controller (`ControllerOfEvent`).
/// On any other trigger the same words name nobody this reader can see.
#[test]
fn a_cast_triggers_that_player_is_the_one_who_cast() {
    let study = read(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Opponent | \
         TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | UnlessCost$ 1 | UnlessPayer$ TriggeredActivator | \
         NumCards$ 1",
    );
    let a = study.abilities.join("");
    assert!(a.contains("player: PlayerRel::EventPlayer"), "{a}");
    let ping = read(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Instant | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredActivator | NumDmg$ 1",
    );
    assert!(
        ping.abilities
            .join("")
            .contains("TargetSpec::Player(PlayerRel::EventPlayer)"),
        "{:?}",
        ping.abilities
    );
    let its_controller = read(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredCardController | NumDmg$ 1",
    );
    assert!(
        its_controller
            .abilities
            .join("")
            .contains("TargetSpec::Player(PlayerRel::ControllerOfEvent)"),
        "{:?}",
        its_controller.abilities
    );
    // The same payer on a trigger that is not a cast is refused.
    assert!(refused(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ Attacks | ValidCard$ Creature | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | UnlessCost$ 1 | UnlessPayer$ TriggeredActivator"
    ));
}

/// Cockatrice: "whenever this creature blocks or becomes blocked by a
/// non-Wall creature, destroy that creature at end of combat", written
/// by the reference as two lines, each executing a delayed trigger that
/// remembers the other creature of its side of the block.
const BLOCK_PAIR: &str = "Name:X\nTypes:Creature\nPT:2/4\n\
    T:Mode$ AttackerBlockedByCreature | ValidCard$ Creature.nonGoblin | \
    ValidBlocker$ Card.Self | Execute$ DelBlocked | TriggerDescription$ …\n\
    T:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | \
    ValidBlocker$ Creature.nonGoblin | Execute$ DelBlocker | Secondary$ True | \
    TriggerDescription$ …\n\
    SVar:DelBlocked:DB$ DelayedTrigger | Mode$ Phase | Phase$ EndCombat | \
    ValidPlayer$ Player | Execute$ TrigDestroy | \
    RememberObjects$ TriggeredAttackerLKICopy | TriggerDescription$ …\n\
    SVar:DelBlocker:DB$ DelayedTrigger | Mode$ Phase | Phase$ EndCombat | \
    ValidPlayer$ Player | Execute$ TrigDestroy | \
    RememberObjects$ TriggeredBlockerLKICopy | TriggerDescription$ …\n\
    SVar:TrigDestroy:DB$ Destroy | Defined$ DelayTriggerRememberedLKI";

/// The pair is one ability — the card prints one — about the other
/// creature, destroyed by a delayed trigger at end of combat.
#[test]
fn a_blocks_or_becomes_blocked_pair_is_one_ability_at_end_of_combat() {
    let body = read(BLOCK_PAIR);
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    let a = &body.abilities[0];
    assert!(a.contains("Trigger::BlocksOrBecomesBlockedBy(&"), "{a}");
    assert!(
        a.contains(
            "Effect::AtEndOfCombat { about: TargetSpec::EventObject, \
             effects: &[Effect::destroy(TargetSpec::EventObject)] }"
        ),
        "{a}"
    );
    assert!(
        body.statics.contains("creature::GOBLIN"),
        "{}",
        body.statics
    );
}

/// Either half alone is another sentence, and so is a pair whose halves
/// disagree; the remembered object outside a delayed body, a delayed
/// trigger remembering its own source's side, and another phase are
/// each refused.
#[test]
fn a_block_trigger_is_read_only_as_the_whole_pair() {
    let lines: Vec<&str> = BLOCK_PAIR.lines().collect();
    let without = |skip: usize| {
        lines
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != skip)
            .map(|(_, l)| *l)
            .collect::<Vec<_>>()
            .join("\n")
    };
    // The "blocks" half alone, and the "becomes blocked by" half alone.
    for skip in [3, 4] {
        let text = without(skip);
        assert!(refused(&text), "{text}");
        let reason = refusal_reason(&parse(&text), &cats(), None);
        assert!(
            reason
                .as_deref()
                .is_some_and(|r| r.contains("without its mirror")),
            "{reason:?}"
        );
    }
    for (from, to) in [
        // The halves are about different creatures.
        ("ValidBlocker$ Creature.nonGoblin", "ValidBlocker$ Creature"),
        // Both halves marked, or neither.
        (
            "Execute$ DelBlocked |",
            "Execute$ DelBlocked | Secondary$ True |",
        ),
        ("Secondary$ True | ", ""),
        // A delayed trigger about the source's own side of the block.
        (
            "RememberObjects$ TriggeredAttackerLKICopy",
            "RememberObjects$ TriggeredBlockerLKICopy",
        ),
        // Another phase.
        (
            "Phase$ EndCombat | ValidPlayer$ Player | Execute$ TrigDestroy | \
          RememberObjects$ TriggeredBlockerLKICopy",
            "Phase$ End of Turn | ValidPlayer$ Player | Execute$ TrigDestroy | \
          RememberObjects$ TriggeredBlockerLKICopy",
        ),
    ] {
        assert_eq!(BLOCK_PAIR.matches(from).count(), 1, "{from}");
        let text = BLOCK_PAIR.replace(from, to);
        assert!(refused(&text), "{from} → {to}");
    }
    // "Destroy that creature" remembered by nothing.
    assert!(refused(
        "Name:X\nTypes:Creature\nPT:2/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | \
         ValidCard$ Card.Self | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | Defined$ DelayTriggerRememberedLKI"
    ));
}

/// Hypnotic Specter and Fungusaur: damage to an opponent in or out of
/// combat, "that player" the one dealt damage, and "is dealt damage"
/// once however many sources. Damage to "a player or battle" is refused.
#[test]
fn damage_triggers_read_whose_damage_and_to_whom() {
    let specter = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Opponent | Execute$ D | \
         TriggerZones$ Battlefield\n\
         SVar:D:DB$ Discard | Defined$ TriggeredTarget | NumCards$ 1 | Mode$ Random",
    );
    let a = specter.abilities.join("");
    assert!(
        a.contains("Trigger::DealsDamageToOpponent(&Filter::This)"),
        "{a}"
    );
    assert!(a.contains("who: PlayerRel::DamagedPlayer"), "{a}");
    let combat = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True \
         | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        combat
            .abilities
            .join("")
            .contains("Trigger::DealsCombatDamageToPlayer(&Filter::This)"),
        "{:?}",
        combat.abilities
    );
    let fungusaur = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDoneOnce | ValidTarget$ Card.Self | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        fungusaur
            .abilities
            .join("")
            .contains("Trigger::DealtDamage(&Filter::This)"),
        "{:?}",
        fungusaur.abilities
    );
    let player_dealt = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDoneOnce | ValidTarget$ You | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        player_dealt
            .abilities
            .join("")
            .contains("Trigger::PlayerDealtDamage(PlayerRel::You)")
    );
    let noncombat_player = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(noncombat_player.abilities.join("").contains(
        "Trigger::DealsDamageToPlayer { source: &Filter::This, player: PlayerRel::EachPlayer }"
    ));
    let noncombat_creature = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Creature | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(noncombat_creature.abilities.join("").contains(
        "Trigger::DealsDamageToObject { source: &Filter::This, recipient: &Filter::CREATURE }"
    ));
    let combat_once = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDoneOnce | ValidTarget$ You | CombatDamage$ True | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(combat_once.abilities.join("").contains(
        "to: DealtTo::Player(PlayerRel::You), combat: Some(true), once: OncePer::Recipient }"
    ));
    assert!(refused(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player,Battle | Execute$ C\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1"
    ));
}

/// Gauntlet of Might, Manabarbs, Badgermole Cub: who tapped it is
/// `Activator$` (nobody named is anybody), "its controller" and "that
/// player" are the tapped permanent's controller, and mana for them is
/// `AddManaFor`.
#[test]
fn a_permanent_tapped_for_mana_names_who_tapped_it_and_whose_mana_it_is() {
    let gauntlet = read(
        "Name:X\nTypes:Artifact\n\
         T:Mode$ TapsForMana | ValidCard$ Mountain | Execute$ TrigMana | TriggerZones$ \
         Battlefield | Static$ True | TriggerDescription$ x\n\
         SVar:TrigMana:DB$ Mana | Produced$ R | Amount$ 1 | Defined$ TriggeredCardController",
    );
    let a = gauntlet.abilities.join("");
    assert!(a.contains("by: PlayerRel::EachPlayer"), "{a}");
    assert!(
        a.contains(
            "Effect::AddManaFor { who: PlayerRel::ControllerOfEvent, color: ManaColor::Red, \
             amount: 1 }"
        ),
        "{a}"
    );
    let barbs = read(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ TapsForMana | ValidCard$ Land | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredActivator | NumDmg$ 1",
    );
    assert!(
        barbs
            .abilities
            .join("")
            .contains("TargetSpec::Player(PlayerRel::ControllerOfEvent)"),
        "{:?}",
        barbs.abilities
    );
    let cub = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ TapsForMana | ValidCard$ Creature | Activator$ You | Execute$ M | \
         TriggerZones$ Battlefield | Static$ True\n\
         SVar:M:DB$ Mana | Produced$ G",
    );
    assert!(
        cub.abilities.join("").contains("by: PlayerRel::You"),
        "{:?}",
        cub.abilities
    );
    // "That player" of any other trigger is not the tapper.
    assert!(refused(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ Attacks | ValidCard$ Creature | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredActivator | NumDmg$ 1"
    ));
}

/// Mana Short: the line's player target is whose lands tap, and the
/// sub-line's `Defined$ Targeted` is the same player. A `Targeted` on a
/// chain that targets no player names nobody and is refused; a `TapAll`
/// that names nobody is every matching permanent.
#[test]
fn tapping_all_of_a_players_lands_and_their_mana_reads_the_chains_player() {
    let short = read(
        "Name:X\nTypes:Instant\n\
         A:SP$ TapAll | ValidTgts$ Player | ValidCards$ Land | SubAbility$ DrainMana\n\
         SVar:DrainMana:DB$ DrainMana | Defined$ Targeted",
    );
    let a = short.abilities.join("");
    assert!(
        a.contains("Effect::TapAllOf { who: PlayerRel::Chosen, filter: &Filter::LAND }"),
        "{a}"
    );
    assert!(
        a.contains("Effect::LoseUnspentMana { who: PlayerRel::Chosen }"),
        "{a}"
    );
    assert!(a.contains("TargetSpec::AnyPlayer"), "{a}");
    // `Targeted` where the chain targets no player.
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ DrainMana | Defined$ Targeted"
    ));
    // `TargetedController` of a spell target is its controller.
    let spell = read(
        "Name:X\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | SubAbility$ Drain\n\
         SVar:Drain:DB$ DrainMana | Defined$ TargetedController",
    );
    assert!(
        spell
            .abilities
            .join("")
            .contains("Effect::LoseUnspentMana { who: PlayerRel::ControllerOfTarget }"),
        "{:?}",
        spell.abilities
    );
    // Twiddle: "tap or untap" is a yes or a no around the toggle.
    let twiddle = read(
        "Name:X\nTypes:Instant\n\
         A:SP$ TapOrUntap | ValidTgts$ Artifact,Creature,Land",
    );
    assert!(
        twiddle
            .abilities
            .join("")
            .contains("Effect::MayDo { effects: &[Effect::ToggleTapTarget] }"),
        "{:?}",
        twiddle.abilities
    );
    let all = read("Name:X\nTypes:Sorcery\nA:SP$ TapAll | ValidCards$ Creature");
    assert!(
        all.abilities
            .join("")
            .contains("Effect::TapAll { filter: &Filter::CREATURE }"),
        "{:?}",
        all.abilities
    );
}

#[test]
fn complementary_tap_and_untap_sweeps_read_as_one_snapshot() {
    let toggle = read(
        "Name:X\nTypes:Sorcery\n\
         A:SP$ UntapAll | ValidCards$ Creature.tapped | RememberUntapped$ True | SubAbility$ Second\n\
         SVar:Second:DB$ TapAll | ValidCards$ Creature.untapped+!IsRemembered | SubAbility$ Finish\n\
         SVar:Finish:DB$ Cleanup | ClearRemembered$ True",
    );
    let abilities = toggle.abilities.join("");
    assert!(
        abilities.contains("Effect::ToggleTapAll { filter: &Filter::CREATURE }"),
        "{abilities}"
    );
    assert_eq!(abilities.matches("Effect::ToggleTapAll").count(), 1);
    assert!(!abilities.contains("Effect::UntapAll"), "{abilities}");
    assert!(!abilities.contains("Effect::TapAll {"), "{abilities}");

    assert!(refused(
        "Name:X\nTypes:Sorcery\n\
         A:SP$ UntapAll | ValidCards$ Creature.tapped | RememberUntapped$ True | SubAbility$ Second\n\
         SVar:Second:DB$ TapAll | ValidCards$ Land.untapped+!IsRemembered | SubAbility$ Finish\n\
         SVar:Finish:DB$ Cleanup | ClearRemembered$ True"
    ));
}

/// Pestilence, Karma, Spell Blast, Dwarven Warriors: counts of
/// everybody's permanents, the active player's permanents, a mana value
/// of exactly X, and a creature nobody can block this turn.
#[test]
fn an_unless_cost_wraps_the_line_whatever_it_says() {
    // Phantasmal Forces: a colour, printed exactly.
    let forces = read(
        "Name:X\nTypes:Creature\nPT:5/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ U | TriggerDescription$ x.\n\
         SVar:U:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ U",
    );
    assert!(
        forces.abilities[0].contains(
            "Effect::PlayerMayPayManaOr { player: PlayerRel::You, \
             cost: mana!(\"{U}\"), effect: &Effect::SacrificeSelf }"
        ),
        "{:?}",
        forces.abilities
    );
    // Force of Nature: the price is the line's, whatever the line does.
    let nature = read(
        "Name:X\nTypes:Creature\nPT:8/8\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ D | TriggerDescription$ x.\n\
         SVar:D:DB$ DealDamage | Defined$ You | NumDmg$ 8 | UnlessCost$ G G G G \
         | UnlessPayer$ You",
    );
    assert!(
        nature.abilities[0].contains("cost: mana!(\"{G}{G}{G}{G}\"), effect: &Effect::DealDamage"),
        "{:?}",
        nature.abilities
    );
    // Generic mana stays the `Amount` tax, and Mana Leak's absent payer
    // is its target's controller.
    let leak = read(
        "Name:X\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | UnlessCost$ 3",
    );
    assert!(
        leak.abilities[0].contains(
            "Effect::PlayerMayPayOr { player: PlayerRel::ControllerOfTarget, \
             mana: Amount::Fixed(3), effect: &Effect::CounterTargetSpell }"
        ),
        "{:?}",
        leak.abilities
    );
    // Switched: paying buys the effect.
    let bought = read(
        "Name:X\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ G | TriggerDescription$ x.\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1 | UnlessCost$ W | UnlessPayer$ You \
         | UnlessSwitched$ True",
    );
    assert!(
        bought.abilities[0].contains("Effect::PlayerMayPayManaThen"),
        "{:?}",
        bought.abilities
    );
    // Refused by name: a cost no player is offered, an absent payer on a line
    // with no target to take one from, and subs on one answer.
    for (line, reason) in [
        (
            "DB$ Sacrifice | UnlessPayer$ Player | UnlessCost$ Mill<1> | UnlessSwitched$ True",
            "an unless-cost paid by `Player`",
        ),
        (
            "DB$ Sacrifice | UnlessCost$ 2",
            "an unless-cost paid by `TargetedController`",
        ),
        (
            "DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ 2 | UnlessResolveSubs$ WhenNotPaid",
            "`UnlessResolveSubs$ WhenNotPaid`",
        ),
    ] {
        let script = parse(&format!(
            "Name:X\nTypes:Creature\nPT:1/1\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
             | Execute$ S | TriggerDescription$ x.\nSVar:S:{line}"
        ));
        assert_eq!(
            refusal_reason(&script, &cats(), None).as_deref(),
            Some(reason),
            "{line}"
        );
    }

    let damage_you_unless = read(
        "Name:X\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ S | TriggerDescription$ x.\n\
         SVar:S:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ DamageYou<2>",
    );
    assert!(
        damage_you_unless.abilities[0].contains("Effect::PlayerMayPayCostOr")
            && damage_you_unless.abilities[0].contains("CostPart::DealDamageToYou(2)"),
        "{:?}",
        damage_you_unless.abilities
    );
}

#[test]
fn wave7_any_player_and_pay_life_unless_costs() {
    let any_player = read(
        "Name:X\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ S | TriggerDescription$ x.\n\
         SVar:S:DB$ Sacrifice | UnlessPayer$ Player | UnlessCost$ 2",
    );
    assert!(
        any_player.abilities[0].contains(
            "Effect::AnyPlayerMayPayManaOr { cost: mana!(\"{2}\"), effects: &[Effect::SacrificeSelf] }"
        ),
        "{:?}",
        any_player.abilities
    );
    let any_player_life = read(
        "Name:X\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ S | TriggerDescription$ x.\n\
         SVar:S:DB$ Sacrifice | UnlessPayer$ Player | UnlessCost$ PayLife<5>",
    );
    assert!(
        any_player_life.abilities[0].contains(
            "Effect::AnyPlayerMayPayLifeOr { life: 5, effects: &[Effect::SacrificeSelf] }"
        ),
        "{:?}",
        any_player_life.abilities
    );
    let pay_life = read(
        "Name:X\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ S | TriggerDescription$ x.\n\
         SVar:S:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ PayLife<2>",
    );
    assert!(
        pay_life.abilities[0].contains(
            "Effect::PlayerMayPayLifeOr { player: PlayerRel::You, life: Amount::Fixed(2), effect: &Effect::SacrificeSelf }"
        ),
        "{:?}",
        pay_life.abilities
    );
}

#[test]
fn counts_bounds_and_an_unblockable_target() {
    let body = read(
        "Name:X\nManaCost:B B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | \
         IsPresent$ Creature | PresentCompare$ EQ0 | Execute$ S\nSVar:S:DB$ Sacrifice\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(
        text.contains("Condition::BattlefieldCountAtMost(&Filter::CREATURE, 0)"),
        "{text}"
    );
    // "At the beginning of the end step": everybody's, not yours.
    assert!(text.contains("whose: PlayerRel::EachPlayer"), "{text}");
    // And Pestilence's ability, whose printed recipients are a key the
    // rule reading the recipients claims.
    let body = read(
        "Name:X\nManaCost:B B\nTypes:Enchantment\n\
         A:AB$ DamageAll | Cost$ B | NumDmg$ 1 | ValidCards$ Creature | \
         ValidPlayers$ Player | ValidDescription$ each creature and each player.\n",
    );
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    // Two permanents may be two opponents' ones, so only "an opponent
    // controls one" is read: still refused.
    assert!(refused(
        "Name:X\nTypes:Enchantment\nT:Mode$ Phase | Phase$ Upkeep | \
         IsPresent$ Creature.OppCtrl | PresentCompare$ GE2 | Execute$ S\nSVar:S:DB$ Sacrifice\n"
    ));
    // An exact count above zero is two bounds; anything but it is neither.
    assert!(refused(
        "Name:X\nTypes:Enchantment\nT:Mode$ Phase | Phase$ Upkeep | \
         IsPresent$ Creature | PresentCompare$ NE2 | Execute$ S\nSVar:S:DB$ Sacrifice\n"
    ));

    let body = read(
        "Name:X\nManaCost:B B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | \
         Execute$ D\nSVar:D:DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ X\n\
         SVar:X:Count$Valid Creature.ActivePlayerCtrl\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(text.contains("Filter::ControlledByActivePlayer"), "{text}");
    assert!(text.contains("amount: Amount::CountOf"), "{text}");

    let body = read(
        "Name:X\nManaCost:U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card.cmcEQX\nSVar:X:Count$xPaid\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(text.contains("Filter::CmcExactlyX"), "{text}");
    // X that counts something else lowers to `Filter::CmcEqualsAmount`, not `CmcExactlyX`.
    let body = read(
        "Name:X\nManaCost:U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card.cmcEQX\n\
         SVar:X:Count$Valid Creature.YouCtrl\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(text.contains("Filter::CmcEqualsAmount"), "{text}");
    assert!(!text.contains("Filter::CmcExactlyX"), "{text}");

    let body = read(
        "Name:X\nManaCost:2 R\nTypes:Creature\n\
         A:AB$ Effect | Cost$ T | ValidTgts$ Creature.powerLE2 | RememberObjects$ Targeted | \
         ExileOnMoved$ Battlefield | StaticAbilities$ U\n\
         SVar:U:Mode$ CantBlockBy | ValidAttacker$ Card.IsRemembered | Description$ No.\n",
    );
    let text = body.abilities.join("\n");
    assert!(text.contains("keywords: KeywordSet::UNBLOCKABLE"), "{text}");
    assert!(text.contains("Effect::PumpTarget"), "{text}");
    // A blocker named is "can't be blocked by …", another sentence.
    assert!(refused(
        "Name:X\nTypes:Creature\n\
         A:AB$ Effect | Cost$ T | ValidTgts$ Creature | RememberObjects$ Targeted | \
         ExileOnMoved$ Battlefield | StaticAbilities$ U\n\
         SVar:U:Mode$ CantBlockBy | ValidAttacker$ Card.IsRemembered | ValidBlocker$ Wall\n"
    ));
}

/// Keldon Warlord, Plague Rats, Time Walk, Regeneration: the sentences
/// the DSL already had words for.
#[test]
fn characteristic_counts_extra_turns_and_the_enchanted_host() {
    let body = read(
        "Name:X\nManaCost:2 R R\nTypes:Creature Goblin\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X | \
         Description$ Its power.\n\
         SVar:X:Count$Valid Creature.nonWizard+YouCtrl\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(
        text.contains("count: PtCount::YouControl(&COUNTED1)"),
        "{text}"
    );
    assert!(text.contains("Filter::ControlledByYou"), "{text}");

    let body = read(
        "Name:X\nManaCost:2 B\nTypes:Creature Rat\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$Valid Creature.namedPlague Rats\n",
    );
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(text.contains("PtCount::OnBattlefield(&COUNTED1)"), "{text}");
    assert!(text.contains("Filter::Named(\"Plague Rats\")"), "{text}");

    // Somebody else's permanents, and a clause beside the count.
    assert!(refused(
        "Name:X\nTypes:Creature\nS:Mode$ Continuous | CharacteristicDefining$ True | \
         SetPower$ X | SetToughness$ X\nSVar:X:Count$Valid Forest.DefenderCtrl\n"
    ));
    assert!(refused(
        "Name:X\nTypes:Creature\nS:Mode$ Continuous | CharacteristicDefining$ True | \
         IsPresent$ Card.Self+attacking | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$Valid Forest.YouCtrl\n"
    ));

    let body = read("Name:X\nManaCost:U\nTypes:Sorcery\nA:SP$ AddTurn | NumTurns$ 1\n");
    assert_eq!(body.abilities.len(), 1);
    assert!(body.abilities[0].contains("Effect::TakeExtraTurn"));
    let two_turns = read("Name:X\nManaCost:U\nTypes:Sorcery\nA:SP$ AddTurn | NumTurns$ 2\n");
    assert!(
        two_turns.abilities[0].contains("Effect::TakeExtraTurn, Effect::TakeExtraTurn"),
        "{:?}",
        two_turns.abilities
    );
    assert!(refused(
        "Name:X\nTypes:Sorcery\nA:SP$ AddTurn | NumTurns$ X\nSVar:X:Count$xPaid\n"
    ));

    let body = read(
        "Name:X\nManaCost:1 G\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         A:AB$ Regenerate | Cost$ G | Defined$ Enchanted | SpellDescription$ Regenerate.\n",
    );
    assert!(
        body.abilities
            .join("")
            .contains("Effect::RegenerateAll { filter: &Filter::AttachedToBySource }"),
        "{:?}",
        body.abilities
    );
}

/// The Circles of Protection and Reverse Damage: a source chosen as the
/// line resolves, and a shield on you that waits for it.
#[test]
fn a_chosen_source_shield_is_one_sentence_over_three_lines() {
    const COP: &str = "Name:X\nManaCost:1 W\nTypes:Enchantment\n\
         A:AB$ ChooseSource | Cost$ 1 | Choices$ Card.RedSource | AILogic$ NeedsPrevention | \
         SubAbility$ DBEffect | SpellDescription$ The next time.\n\
         SVar:DBEffect:DB$ Effect | ReplacementEffects$ RPrevent | SubAbility$ DBCleanup | \
         ConditionDefined$ ChosenCard | ConditionPresent$ Card | ConditionCompare$ GE1\n\
         SVar:RPrevent:Event$ DamageDone | ValidSource$ Card.ChosenCardStrict+RedSource | \
         ValidTarget$ You | ReplaceWith$ ExileEffect | PreventionEffect$ True | \
         Description$ Prevent it.\n\
         SVar:ExileEffect:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
         SVar:DBCleanup:DB$ Cleanup | ClearChosenCard$ True\n";
    let body = read(COP);
    let text = format!("{}\n{}", body.abilities.join("\n"), body.statics);
    assert!(
        text.contains("Effect::PreventNextFromChosenSource { sources: &SOURCE1, combat_only: false, all_but: 0, gain_life: false }"),
        "{text}"
    );
    assert!(text.contains("Color::Red"), "{text}");

    let body = read(
        "Name:X\nManaCost:1 W W\nTypes:Instant\n\
         A:SP$ ChooseSource | Choices$ Card,Emblem | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | ReplacementEffects$ RPrevent | ConditionDefined$ ChosenCard | \
         ConditionPresent$ Card,Emblem\n\
         SVar:RPrevent:Event$ DamageDone | ValidSource$ Card.ChosenCardStrict,Emblem.ChosenCard | \
         ValidTarget$ You | ReplaceWith$ GainLifeInstead | PreventionEffect$ True\n\
         SVar:GainLifeInstead:DB$ GainLife | Defined$ You | LifeAmount$ X | SubAbility$ ExileEffect\n\
         SVar:ExileEffect:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
         SVar:X:ReplaceCount$DamageAmount\n",
    );
    assert!(
        body.abilities
            .join("\n")
            .contains("sources: &Filter::Any, combat_only: false, all_but: 0, gain_life: true"),
        "{:?}",
        body.abilities
    );

    // A replacement that does not recheck what was chosen, a delayed
    // trigger in place of the cleanup, and a chosen colour.
    assert!(refused(&COP.replace(
        "Card.ChosenCardStrict+RedSource",
        "Card.ChosenCardStrict"
    )));
    assert!(refused(&COP.replace(
        "SVar:DBCleanup:DB$ Cleanup | ClearChosenCard$ True",
        "SVar:DBCleanup:DB$ DelayedTrigger | Mode$ Phase"
    )));
    assert!(refused(
        &COP.replace("Card.RedSource", "Card.ChosenColorSource")
    ));
}

/// Samite Healer, Conservator, Fog: the shields a line names.
#[test]
fn prevention_is_a_shield_on_what_the_line_names() {
    let body = read(
        "Name:X\nManaCost:1 W\nTypes:Creature Goblin\nPT:1/1\n\
         A:AB$ PreventDamage | Cost$ T | ValidTgts$ Any | Amount$ 1 | \
         SpellDescription$ Prevent the next 1 damage.\n",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains(
            "Effect::PreventNextDamage { target: TargetSpec::AnyTarget, amount: Amount::Fixed(1) }"
        ),
        "{text}"
    );
    assert!(
        text.contains("target = Some(TargetSpec::AnyTarget)"),
        "{text}"
    );

    let body = read(
        "Name:X\nManaCost:2\nTypes:Artifact\n\
         A:AB$ PreventDamage | Cost$ 3 T | Defined$ You | Amount$ 2 | \
         SpellDescription$ Prevent the next 2 damage that would be dealt to you.\n",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains("target: TargetSpec::Player(PlayerRel::You), amount: Amount::Fixed(2)"),
        "{text}"
    );

    let body = read("Name:X\nManaCost:G\nTypes:Instant\nA:SP$ Fog | SpellDescription$ Fog.\n");
    assert!(
        body.abilities
            .join("\n")
            .contains("Effect::PreventAllCombatDamageThisTurn"),
        "{:?}",
        body.abilities
    );

    // A shield on nothing, and a Fog narrowed by a key it does not claim.
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ PreventDamage | Amount$ 2\n"
    ));
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ Fog | ValidSource$ Creature.nonBlack\n"
    ));
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ PreventDamage | ValidTgts$ Any | Amount$ 3 | \
         DividedAsYouChoose$ 3\n"
    ));
}

/// A charm is a modal spell, each mode targeting for itself.
#[test]
fn a_charm_is_a_modal_spell_whose_modes_target_for_themselves() {
    let body = read(
        "Name:X\nManaCost:U\nTypes:Instant\n\
         A:SP$ Charm | Choices$ DBCounter,DBDestroy\n\
         SVar:DBCounter:DB$ Counter | TargetType$ Spell | ValidTgts$ Card.Red | \
         SpellDescription$ Counter target red spell.\n\
         SVar:DBDestroy:DB$ Destroy | ValidTgts$ Permanent.Red | \
         SpellDescription$ Destroy target red permanent.\n",
    );
    let text = body.abilities.join("\n");
    assert!(text.contains("AbilityDef::ModalSpell"), "{text}");
    assert!(text.contains("choose: ModeCount::ONE"), "{text}");
    assert_eq!(text.matches("mode!(").count(), 2, "{text}");
    assert!(text.contains("TargetSpec::Spell("), "{text}");
    assert!(text.contains("TargetSpec::Object("), "{text}");

    // A mode the reader cannot say takes the whole card with it.
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ Charm | Choices$ DBGain,DBAnte\n\
         SVar:DBGain:DB$ GainLife | ValidTgts$ Player | LifeAmount$ 3\n\
         SVar:DBAnte:DB$ Ante\n"
    ));
    // A count it has not met.
    assert!(refused(
        "Name:X\nTypes:Instant\nA:SP$ Charm | Choices$ A,B | MinCharmNum$ Q\n\
         SVar:A:DB$ Draw | NumCards$ 1\nSVar:B:DB$ Draw | NumCards$ 2\n"
    ));
}

/// `CantBlockBy` from either side of the pairing.
#[test]
fn a_pairing_nobody_may_block_is_the_attackers_restriction() {
    // Invisibility: every creature but a Wall is refused.
    let body = read(
        "Name:X\nManaCost:U U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.EnchantedBy | \
         ValidBlocker$ Creature.nonGoblin | Description$ can't be blocked except by Goblins.\n",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains("Modifier::CantBeBlockedBy(&BLOCKER"),
        "{text}"
    );
    assert!(text.contains("Filter::AttachedToBySource"), "{text}");
    let statics = &body.statics;
    assert!(statics.contains("Not("), "{statics}");

    // Ironclaw Orcs: the source is the blocker, every big creature the
    // attacker.
    let body = read(
        "Name:X\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/2\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.powerGE2 | \
         ValidBlocker$ Creature.Self | Description$ can't block big ones.\n",
    );
    let statics = &body.statics;
    assert!(statics.contains("Filter::This"), "{statics}");

    let unblockable = read(
        "Name:X\nManaCost:G\nTypes:Creature Goblin\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.Self\n",
    );
    assert_eq!(
        unblockable.abilities,
        ["static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::UNBLOCKABLE))"]
    );

    assert!(refused(
        "Name:X\nTypes:Creature Goblin\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidBlocker$ Creature.Self\n"
    ));
}

/// "Can't be blocked" for creatures picked by their power or toughness is
/// the restriction (CR 509.1b), read against each attacker as blockers are
/// declared. As a keyword granted in layer 6 the subject read power and
/// toughness before layer 7: a 0/0 token with three +1/+1 counters still
/// counted as power 0 (report 01a23c74). A subject that reads neither keeps
/// the keyword, as do the cards already played with it.
#[test]
fn unblockable_by_power_or_toughness_is_read_as_blockers_are_declared() {
    let small = read(
        "Name:X\nManaCost:1 U\nTypes:Creature Human\nPT:1/3\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.YouCtrl+powerLE2,Creature.YouCtrl+toughnessLE2\n",
    );
    let text = small.abilities.join("\n");
    assert!(
        text.contains("Modifier::CantBeBlockedBy(&Filter::Any)"),
        "{text}"
    );
    assert!(text.contains("Filter::PowerAtMost(2)"), "{text}");
    assert!(text.contains("Filter::ToughnessAtMost(2)"), "{text}");
    assert!(!text.contains("UNBLOCKABLE"), "{text}");

    // Its own power, on the source alone.
    let own = read(
        "Name:X\nManaCost:U\nTypes:Creature Human\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.Self+powerLE1\n",
    );
    let text = own.abilities.join("\n");
    assert!(
        text.contains("Modifier::CantBeBlockedBy(&Filter::Any)"),
        "{text}"
    );
    assert!(text.contains("Filter::This"), "{text}");

    // The equipped creature, whatever its size: the keyword, unchanged.
    let cloak = read(
        "Name:X\nManaCost:3\nTypes:Artifact Equipment\nK:Equip:2\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.EquippedBy\n",
    );
    assert!(
        cloak.abilities.iter().any(|a| a
            == "static_ability!(Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]), \
                Modifier::AddKeyword(KeywordSet::UNBLOCKABLE))"),
        "{:?}",
        cloak.abilities
    );
    assert!(
        !cloak.abilities.join("\n").contains("CantBeBlockedBy"),
        "{:?}",
        cloak.abilities
    );
}

/// No `Defined$` and no target is the source too: Shivan Dragon's
/// "{R}: This creature gets +1/+0 until end of turn." A pump that
/// moves nothing stays refused, because pumping the source by nought
/// would be a card that claims to work and does nothing.
#[test]
fn a_pump_naming_nobody_is_the_sources_own() {
    let body = read(
        "Name:X\nManaCost:4 R R\nTypes:Creature Dragon\nPT:5/5\nK:Flying\n\
         A:AB$ Pump | Cost$ R | NumAtt$ +1 | SpellDescription$ gets +1/+0.\n",
    );
    let text = body.abilities.join("\n");
    assert!(text.contains("filter: &Filter::This"), "{text}");
    assert!(text.contains("power: Amount::Fixed(1)"), "{text}");

    let script = parse("Name:X\nTypes:Instant\nA:SP$ Pump | StackDescription$ None");
    assert!(transcode(&script, &cats(), None).is_none());

    // An Aura's "enchanted creature gets +1/+0" is the host, not the
    // Aura: Firebreathing.
    let body = read(
        "Name:X\nManaCost:R\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         A:AB$ Pump | Cost$ R | Defined$ Enchanted | NumAtt$ +1\n",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains("filter: &Filter::AttachedToBySource"),
        "{text}"
    );
}

/// The storage lands' own clause: `PresentDefined$ Self | IsPresent$
/// Card.tapped` as an intervening `if` about this card.
///
/// Without printed wording, the generic presence clause requires the
/// battlefield. A bare tapped check would read the last known state.
#[test]
fn a_clause_about_this_card_becomes_a_condition_on_the_trigger() {
    let body = read(
        "Name:Bottomless Vault\nManaCost:no cost\nTypes:Land\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | PresentDefined$ Self | \
         IsPresent$ Card.tapped | Execute$ TrigStore\n\
         SVar:TrigStore:DB$ PutCounter | Defined$ Self | CounterType$ STORAGE | \
         CounterNum$ 1\n",
    );
    assert_eq!(
        body.abilities,
        [concat!(
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }, ",
            "&[Effect::AddCounter { kind: counters::STORAGE, amount: Amount::Fixed(1) }], ",
            "condition = Some(Condition::SourceMatches(&CHECK1)))"
        )]
    );
    assert!(
        body.statics.contains(concat!(
            "static CHECK1: Filter = ",
            "Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);"
        )),
        "the filter it named: {}",
        body.statics
    );
}

/// The same clause written without `PresentDefined$`, which is what the
/// corpus does four times out of five: of the `T:` lines whose clause
/// is about this card, 155 pin it in the valid-string alone against 38
/// that say `PresentDefined$ Self`.
///
/// A reader that missed the pin would not refuse these — it would
/// *write* them, as a count of the permanents you control, and this one
/// says `YouCtrl` so nothing downstream could tell. That is the whole
/// argument for the case: `Card.Self` on its own would be caught by
/// `ControlCount`'s own guard, and the shape that names a player would
/// not.
///
/// It is also the splice: the zone goes in beside the clauses the
/// valid-string named, not around the pair of them.
#[test]
fn a_valid_string_that_pins_the_source_is_also_a_clause_about_this_card() {
    let body = read(
        "Name:X\nManaCost:W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | \
         IsPresent$ Card.Self+YouCtrl+YouOwn | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1\n",
    );
    assert_eq!(
        body.abilities,
        [concat!(
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }, ",
            "&[Effect::draw(1)], condition = Some(Condition::SourceMatches(&CHECK1)))"
        )]
    );
    assert!(
        body.statics.contains(concat!(
            "static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), ",
            "Filter::This, Filter::ControlledByYou, Filter::OwnedByYou]);"
        )),
        "the filter it named: {}",
        body.statics
    );
}

/// The same family on an `A:` line, where it restricts *activating*
/// rather than resolving: "Add {U}. Activate only if you control an
/// Island or a Mountain."
///
/// The verge lands are the shape worth testing, because the pool holds
/// a hand-written one — Bleachbone Verge — that says the same thing
/// with the same `Condition::ControlCount`, so this is the one place a
/// reader and a person can be held against each other.
///
/// It is also the arity trap: the one-argument `mana_ability!` takes
/// the **cost** as its only positional argument, so a condition beside
/// it has to spell `Cost::TAP` out or the effects would bind where the
/// cost goes.
#[test]
fn an_activation_clause_becomes_the_condition_on_the_ability() {
    let script = "Name:Riverpyre Verge\nManaCost:no cost\nTypes:Land\n\
         A:AB$ Mana | Cost$ T | Produced$ U | \
         IsPresent$ Island.YouCtrl,Mountain.YouCtrl | SpellDescription$ Add {U}.\n";
    let body = read(script);
    assert_eq!(
        body.abilities,
        [concat!(
            "mana_ability!(Cost::TAP, &[Effect::mana(ManaColor::Blue, 1)], ",
            "condition = Some(Condition::ControlCount(&CHECK1, 1)))"
        )]
    );
    assert!(
        body.statics.contains(concat!(
            "static CHECK1: Filter = Filter::Or(&[",
            "Filter::And(&[Filter::HasSubtype(subtypes::land::ISLAND), Filter::ControlledByYou]), ",
            "Filter::And(&[Filter::HasSubtype(subtypes::land::MOUNTAIN), Filter::ControlledByYou])]);"
        )),
        "the filter it named: {}",
        body.statics
    );

    // A spell is cast and not activated, so there is nothing for the
    // clause to restrict: `spell!` has no precondition and the line
    // refuses by name rather than casting unconditionally.
    let spell = parse(
        "Name:X\nManaCost:U\nTypes:Instant\n\
         A:SP$ Draw | NumCards$ 1 | IsPresent$ Island.YouCtrl\n",
    );
    assert!(transcode(&spell, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&spell, &cats(), None).as_deref(),
        Some("`IsPresent$` on a spell line")
    );

    // And the family's other keys are claimed only where the clause
    // itself was read: a `PresentZone$` with no `IsPresent$` beside it
    // is still an unclaimed parameter, and still refuses the card.
    let lone = parse(
        "Name:X\nManaCost:no cost\nTypes:Land\n\
         A:AB$ Mana | Cost$ T | Produced$ U | PresentZone$ Graveyard\n",
    );
    assert!(transcode(&lone, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&lone, &cats(), None).as_deref(),
        Some("unclaimed parameter `Mana.PresentZone`")
    );
}

/// A clause that counts instead: "if you control two or more
/// creatures".
///
/// `Condition::ControlCount` is only the right reading while the
/// valid-string says *whose* — the reference writes the controller into
/// the filter, and a filter that does not name one is asking whether
/// such a permanent exists at all: `Condition::BattlefieldCount`. A
/// filter naming somebody else's is a third question, refused by name.
#[test]
fn a_clause_that_counts_needs_the_filter_to_say_whose() {
    let script = "Name:X\nManaCost:G\nTypes:Creature Elf\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | \
         IsPresent$ Creature.YouCtrl | PresentCompare$ GE2 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1\n";
    let body = read(script);
    assert_eq!(
        body.abilities,
        [concat!(
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }, ",
            "&[Effect::draw(1)], ",
            "condition = Some(Condition::ControlCount(&Filter::YOUR_CREATURE, 2)))"
        )]
    );

    let anyone = read(&script.replace("Creature.YouCtrl", "Creature"));
    assert!(
        anyone.abilities[0].contains("Condition::BattlefieldCount(&Filter::CREATURE, 2)"),
        "{:?}",
        anyone.abilities
    );
    let theirs = parse(&script.replace("Creature.YouCtrl", "Creature.OppCtrl"));
    assert!(transcode(&theirs, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&theirs, &cats(), None).as_deref(),
        Some("`IsPresent$ Creature.OppCtrl`, a count of somebody else's")
    );
    let theirs_none = read(
        &script
            .replace("Creature.YouCtrl", "Creature.OppCtrl")
            .replace("PresentCompare$ GE2", "PresentCompare$ EQ0"),
    );
    assert!(
        theirs_none.abilities[0].contains("Condition::BattlefieldCountAtMost("),
        "{:?}",
        theirs_none.abilities
    );

    // An `Other+YouCtrl` count uses `BattlefieldCount` (which preserves
    // `context.source` so `Filter::Another` excludes the source itself), on a
    // trigger and on an activated ability alike.
    let another = read(&script.replace("Creature.YouCtrl", "Creature.Other+YouCtrl"));
    assert!(
        another.abilities[0].contains("Condition::BattlefieldCount(")
            && another.statics.contains("Filter::Another")
            && another.statics.contains("Filter::ControlledByYou"),
        "{:?}\n{}",
        another.abilities,
        another.statics
    );
    let another_activated = parse(
        "Name:X\nManaCost:G\nTypes:Creature Elf\nPT:1/1\n\
         A:AB$ Draw | Cost$ T | NumCards$ 1 | IsPresent$ Creature.Other+YouCtrl\n",
    );
    let another_activated = transcode(&another_activated, &cats(), None).expect("read");
    assert!(
        another_activated.abilities[0].contains("Condition::BattlefieldCount(")
            && another_activated.statics.contains("Filter::Another"),
        "{:?}\n{}",
        another_activated.abilities,
        another_activated.statics
    );
}

/// Every unmodelled key of the condition family still refuses by name, and the
/// reasons are what a worklist is made of.
#[test]
fn the_rest_of_the_condition_family_refuses_by_name() {
    let base = "Name:X\nManaCost:G\nTypes:Creature Elf\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | \
         IsPresent$ Creature.YouCtrl | {EXTRA}Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1\n";
    for (extra, reason) in [
        ("NoResolvingCheck$ False | ", "`NoResolvingCheck$ False`"),
        (
            "IsPresent2$ Card.Self | ResolvingCheck$ IsPresent2 | ",
            "a second `IsPresent2$` clause with `ResolvingCheck$`",
        ),
        ("PresentPlayer$ You | ", "`PresentPlayer$ You`"),
        ("PresentZone$ Stack | ", "`PresentZone$ Stack`"),
        ("PresentCompare$ NE2 | ", "`PresentCompare$ NE2`"),
        (
            "PresentDefined$ Remembered | ",
            "`PresentDefined$ Remembered`",
        ),
    ] {
        let parsed = parse(&base.replace("{EXTRA}", extra));
        assert!(transcode(&parsed, &cats(), None).is_none(), "{extra}");
        assert_eq!(
            refusal_reason(&parsed, &cats(), None).as_deref(),
            Some(reason),
            "{extra}"
        );
    }
    // `NoResolvingCheck$` and `IsPresent2$` remain refused on activated abilities.
    let activated_base = "Name:X\nManaCost:G\nTypes:Creature Elf\nPT:1/1\n\
         A:AB$ Draw | Cost$ T | NumCards$ 1 | IsPresent$ Creature.YouCtrl | {EXTRA}\n";
    for (extra, reason) in [
        (
            "NoResolvingCheck$ True",
            "`NoResolvingCheck$`, a clause checked once",
        ),
        ("IsPresent2$ Card.Self", "a second `IsPresent2$` clause"),
    ] {
        let parsed = parse(&activated_base.replace("{EXTRA}", extra));
        assert!(transcode(&parsed, &cats(), None).is_none(), "{extra}");
        assert_eq!(
            refusal_reason(&parsed, &cats(), None).as_deref(),
            Some(reason),
            "{extra}"
        );
    }
}

/// A trigger that fires from an unsupported zone (such as `Hand`) is
/// refused, rather than quietly relocated to the battlefield, while
/// supported non-battlefield zones (`Command`, `Battlefield,Command`)
/// emit their explicit `TriggerZone` variant.
#[test]
fn a_trigger_that_fires_from_another_zone_is_refused_rather_than_relocated() {
    let elsewhere = "Name:X\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | TriggerZones$ Hand | Origin$ Battlefield | \
         Destination$ Graveyard | ValidCard$ Creature.YouCtrl | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1\n";
    let parsed = parse(elsewhere);
    assert!(transcode(&parsed, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&parsed, &cats(), None).as_deref(),
        Some("`TriggerZones$ Hand`")
    );

    let here = parse(&elsewhere.replace("TriggerZones$ Hand", "TriggerZones$ Battlefield"));
    assert!(
        transcode(&here, &cats(), None).is_some(),
        "the same trigger on the battlefield: {:?}",
        refusal_reason(&here, &cats(), None)
    );

    let command = parse(&elsewhere.replace("TriggerZones$ Hand", "TriggerZones$ Command"));
    let cmd_body = transcode(&command, &cats(), None).expect("command trigger");
    assert!(cmd_body.abilities[0].contains("zone = TriggerZone::Command"));

    let both = parse(&elsewhere.replace("TriggerZones$ Hand", "TriggerZones$ Battlefield,Command"));
    let both_body = transcode(&both, &cats(), None).expect("battlefield-or-command trigger");
    assert!(both_body.abilities[0].contains("zone = TriggerZone::BattlefieldOrCommand"));
}

/// `Defined$ Self` on a line that also targets is the **source**, and
/// `Effect::AddCounter` cannot say so.
///
/// That effect puts its counters on the first target when there is one,
/// which is the right reading of a `PutCounter` line with no `Defined$`
/// at all and the wrong one the moment the script names a subject. Both
/// spellings were accepted and emitted identically, so Consumptive Goo —
/// "{2}{B}{B}: Target creature gets -1/-1 until end of turn. Put a +1/+1
/// counter on this creature." — put its counter on the creature it was
/// shrinking, where the two cancelled each other exactly. The card
/// compiled, claimed `Coverage::Implemented`, charged four mana and
/// changed nothing any test could see.
///
/// Both directions, because the fix is a *distinction*: the same line
/// without a target must keep the simpler spelling, or one rule would
/// have been traded for another.
#[test]
fn defined_self_beside_a_target_puts_the_counter_on_the_source() {
    let targeted = read(
        "Name:Goo\nManaCost:B B\nTypes:Creature Ooze\nPT:1/1\n\
         A:AB$ Pump | Cost$ 2 B B | ValidTgts$ Creature | NumAtt$ -1 | \
         NumDef$ -1 | SubAbility$ DBCounter\n\
         SVar:DBCounter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | \
         CounterNum$ 1\n",
    );
    let text = targeted.abilities.join("\n");
    assert!(
        text.contains("Effect::AddCounterFilter { filter: &Filter::This"),
        "the counter is the source's, not the target's: {text}"
    );
    assert!(
        !text.contains("Effect::AddCounter {"),
        "and the spelling that would land it on the target is gone: {text}"
    );

    let untargeted = read(
        "Name:Vault\nManaCost:no cost\nTypes:Land\n\
         A:AB$ PutCounter | Cost$ T | Defined$ Self | CounterType$ STORAGE | \
         CounterNum$ 1\n",
    );
    let text = untargeted.abilities.join("\n");
    assert!(
        text.contains("Effect::AddCounter {"),
        "with no target the source is already what `AddCounter` means, and \
         the simpler spelling is the one to keep: {text}"
    );
}

/// "Put a charge counter on this artifact. If you do, it deals damage … to
/// any target" declares its target on the *second* line. The first line
/// names the source (or nothing, which is the same), and `AddCounter` would
/// still read the whole ability's target as its recipient: Sphinx-Bone Wand
/// put its counters on the player it was shooting and dealt no damage.
#[test]
fn a_counter_on_the_source_before_a_later_target_stays_on_the_source() {
    for defined in ["Defined$ Self | ", ""] {
        let body = read(&format!(
            "Name:Wand\nManaCost:7\nTypes:Artifact\n\
             T:Mode$ SpellCast | ValidCard$ Instant,Sorcery | \
             ValidActivatingPlayer$ You | TriggerZones$ Battlefield | \
             Execute$ TrigCounter | OptionalDecider$ You | \
             TriggerDescription$ x\n\
             SVar:TrigCounter:DB$ PutCounter | {defined}CounterType$ CHARGE | \
             CounterNum$ 1 | SubAbility$ DBDamage\n\
             SVar:DBDamage:DB$ DealDamage | ValidTgts$ Any | \
             NumDmg$ Y\n\
             SVar:Y:Count$CardCounters.CHARGE\n"
        ));
        let text = body.abilities.join("\n");
        assert!(
            text.contains("Effect::AddCounterFilter { filter: &Filter::This"),
            "`{defined}`: the counter is the wand's, not the target's: {text}"
        );
    }
}

/// A counter word the DSL registry has an id for reaches the card as
/// the constant, on both the rules that read a counter code.
///
/// The effect and the cost are tested together on purpose: they are
/// two callers of one function precisely so that `STORAGE` cannot come
/// out as two different counters, and a test that only exercised one of
/// them would not notice if that stopped being true. No card prints
/// storage counters as a *cost* in this direction — the cost half of
/// this script is written for the shared table and not for a printing.
#[test]
fn an_assigned_counter_word_reaches_the_card_as_its_constant() {
    let body = read(
        "Name:Crucible\nManaCost:no cost\nTypes:Land\n\
         A:AB$ PutCounter | Cost$ T | CounterType$ STORAGE | CounterNum$ 1\n\
         A:AB$ Untap | Cost$ AddCounter<1/STORAGE>\n",
    );
    let text = body.abilities.join("\n");
    assert!(
        text.contains("kind: counters::STORAGE"),
        "the effect: {text}"
    );
    assert!(
        text.contains("PutCounterSelf { kind: counters::STORAGE"),
        "the cost: {text}"
    );
}

/// The one `K:` line that is a static ability rather than a bit.
///
/// The reference files "you may choose not to untap" as a keyword
/// because it takes no parameters; the rules make it a continuous
/// effect that modifies CR 502.3's turn-based action. So it lands in
/// `abilities` beside the card's own, and leaves `keywords` alone —
/// a bit there would be a keyword no engine rule reads.
#[test]
fn the_may_not_untap_keyword_is_a_static_ability_and_not_a_bit() {
    let body = read(
        "Name:Bottomless Vault\nManaCost:no cost\nTypes:Land\n\
         K:You may choose not to untap CARDNAME during your untap step.\n\
         A:AB$ Mana | Cost$ T | Produced$ B | Amount$ 1\n",
    );
    assert_eq!(
        body.abilities,
        [
            "static_ability!(Filter::This, Modifier::MayChooseNotToUntap)",
            "mana_ability!(&[Effect::mana(ManaColor::Black, 1)])",
        ]
    );
    assert!(body.keywords.is_empty(), "{:?}", body.keywords);

    // One word off the printed sentence and it is an unread keyword
    // again. The match is the whole line on purpose: every one of the
    // 45 scripts that print this writes it exactly one way, so a
    // looser reading would only ever be reading something else.
    let parsed = parse(
        "Name:X\nTypes:Land\n\
         K:You may choose not to untap CARDNAME during your upkeep.\n",
    );
    assert!(transcode(&parsed, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&parsed, &cats(), None).as_deref(),
        Some("keyword `You`")
    );
}

/// `AB$ Untap` says what it untaps by what it leaves *out*, and
/// `Cost$ AddCounter<n/KIND>` is a counter paid rather than a counter an
/// effect puts on. Devoted Druid prints both in one line, which is why
/// it is the card read here.
///
/// CR 115.1c is why the untap cannot be one rule with a self-filter: an
/// ability whose script names no `ValidTgts$` has no target, and
/// `UntapTarget` would walk an empty `res.targets` and untap nothing.
#[test]
fn an_untap_with_no_valid_string_untaps_the_source_that_paid_for_it() {
    let body = read(
        "Name:Devoted Druid\nManaCost:1 G\nTypes:Creature Elf Druid\nPT:0/2\n\
         A:AB$ Mana | Cost$ T | Produced$ G | SpellDescription$ Add {G}.\n\
         A:AB$ Untap | Cost$ AddCounter<1/M1M1> | SpellDescription$ Untap CARDNAME.\n",
    );
    assert_eq!(
        body.abilities,
        [
            "mana_ability!(&[Effect::mana(ManaColor::Green, 1)])",
            "activated!(cost!(PutCounterSelf { kind: CounterKind::M1M1, n: 1 }), \
             &[Effect::UntapSelf])",
        ]
    );
}

#[test]
fn a_single_controller_turn_skip_is_read_as_an_independent_obligation() {
    let body =
        read("Name:X\nTypes:Land\nA:AB$ SkipTurn | Cost$ U T | NumTurns$ 1 | Defined$ You\n");
    assert_eq!(body.abilities.len(), 1);
    assert!(body.abilities[0].contains("Effect::SkipNextTurn"));
    // The skip remains a subeffect of the counter ability, not a separate
    // activated ability or a replacement that exists before resolution.
    let body = read(
        "Name:X\nTypes:Land\nA:AB$ PutCounter | Cost$ U T | Defined$ Self | CounterType$ EON | CounterNum$ 1 | SubAbility$ Next\nSVar:Next:DB$ SkipTurn | NumTurns$ 1 | Defined$ You\n",
    );
    assert_eq!(body.abilities.len(), 1);
    let ability = &body.abilities[0];
    assert!(ability.contains("counters::EON"));
    assert!(ability.contains("Effect::SkipNextTurn"));
    assert!(ability.find("AddCounter").unwrap() < ability.find("SkipNextTurn").unwrap());
    let body = read(
        "Name:X\nTypes:Land\nA:AB$ AddTurn | Cost$ T SubCounter<1/EON> Return<1/CARDNAME> | NumTurns$ 1 | Defined$ You\n",
    );
    assert_eq!(body.abilities.len(), 1);
    assert!(body.abilities[0].contains("RemoveCounterSelf"));
    assert!(body.abilities[0].contains("counters::EON"));
    assert!(body.abilities[0].contains("ReturnSelfToHand"));
    assert!(body.abilities[0].contains("Effect::TakeExtraTurn"));
    for fields in [
        "NumTurns$ 2 | Defined$ You",
        "NumTurns$ X | Defined$ You",
        "NumTurns$ 0 | Defined$ You",
        "NumTurns$ 1 | Defined$ Opponent",
        "NumTurns$ 1 | Defined$ Each",
        "NumTurns$ 1 | Defined$ TriggeredActivator",
        "NumTurns$ 1",
        "Defined$ You",
        "NumTurns$ 1 | Defined$ You | ValidTgts$ Player",
        "NumTurns$ 1 | Defined$ You | Duration$ UntilEndOfTurn",
        "NumTurns$ 1 | Defined$ You | AtEOT$ True",
    ] {
        assert!(
            refused(&format!(
                "Name:X\nTypes:Land\nA:AB$ SkipTurn | Cost$ T | {fields}\n"
            )),
            "{fields}"
        );
    }
}

#[test]
fn cant_attack_after_last_own_turn_reads_only_the_exact_source_history_predicate() {
    let body = read(
        "Name:X\nTypes:Creature Wizard\nPT:2/4\nS:Mode$ CantAttack | ValidCard$ Card.Self+attackedLastTurn\n",
    );
    assert_eq!(
        body.abilities,
        [
            "static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::CANT_ATTACK), condition = Some(Condition::SourceAttackedDuringYourLastTurn))"
        ]
    );
    for valid in [
        "Card.Self+attackedThisTurn",
        "Card.Self+attackedLastCombat",
        "Card.Self+attackedLastTurn+YouCtrl",
        "Creature.attackedLastTurn",
        "Card.Self+attackedLastTurnByOpponent",
        "Card.Self+attackedLastTurn,Creature",
    ] {
        assert!(
            refused(&format!(
                "Name:X\nTypes:Creature Wizard\nS:Mode$ CantAttack | ValidCard$ {valid}\n"
            )),
            "{valid}"
        );
    }
    for extra in [
        "UnlessDefender$ controlsIsland",
        "IsPresent$ Creature.YouCtrl",
        "ValidPlayer$ Opponent",
        "Duration$ UntilEndOfTurn",
    ] {
        assert!(
            refused(&format!(
                "Name:X\nTypes:Creature Wizard\nS:Mode$ CantAttack | ValidCard$ Card.Self+attackedLastTurn | {extra}\n"
            )),
            "{extra}"
        );
    }
}

#[test]
fn combat_damage_to_creature_conditional_subability_and_graveyard_sacrifice_costs() {
    let charmer = read(
        "Name:X\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Creature | \
         CombatDamage$ True | TriggerZones$ Battlefield | Execute$ L\n\
         SVar:L:DB$ LoseLife | Defined$ TriggeredTargetController | LifeAmount$ 2 | \
         UnlessCost$ 2 | UnlessPayer$ TriggeredTargetController\n",
    );
    assert!(
        charmer.abilities[0].contains("Trigger::DealsCombatDamageToCreature(&Filter::This)")
            && charmer.abilities[0].contains("PlayerRel::ControllerOfEvent"),
        "{:?}",
        charmer.abilities
    );

    let calming = read(
        "Name:X\nTypes:Sorcery\n\
         A:SP$ DestroyAll | ValidCards$ Enchantment.YouDontCtrl | SubAbility$ Own\n\
         SVar:Own:DB$ DestroyAll | ValidCards$ Enchantment.YouCtrl | \
         ConditionPresent$ Land.untapped+YouCtrl | ConditionCompare$ GE1 | \
         ConditionDescription$ if you control an untapped land\n",
    );
    assert!(
        calming.abilities[0].contains("Effect::IfCondition")
            && calming.abilities[0].contains("Filter::Not(&Filter::ControlledByYou)"),
        "{:?} / {}",
        calming.abilities,
        calming.statics
    );

    let puppets = read(
        "Name:X\nTypes:Creature\nPT:3/3\n\
         A:AB$ ChangeZone | Cost$ Sac<2/Land> | Origin$ Graveyard | Destination$ Battlefield | \
         ActivationZone$ Graveyard | PlayerTurn$ True | ActivationPhases$ Upkeep | \
         IsPresent$ Mountain.YouCtrl\n",
    );
    assert!(
        puppets.abilities[0]
            .contains("Sacrifice(&Filter::YOUR_LAND), Sacrifice(&Filter::YOUR_LAND)")
            && puppets.abilities[0].contains("zone = ActivationZone::Graveyard")
            && puppets.abilities[0].contains("Condition::All(&[")
            && puppets.abilities[0].contains("Effect::ReturnSourceFromGraveyard"),
        "{:?}",
        puppets.abilities
    );

    let angel = read(
        "Name:X\nTypes:Artifact Creature\nPT:2/2\n\
         A:AB$ PutCounter | Cost$ T Sac<X/Land> | Defined$ Self | CounterType$ P1P1 | \
         CounterNum$ X\nSVar:X:Count$xPaid\n",
    );
    assert!(
        angel.abilities[0].contains("SacrificeX(&Filter::YOUR_LAND)")
            && angel.abilities[0].contains("amount: Amount::X"),
        "{:?}",
        angel.abilities
    );

    let citadel = read(
        "Name:X\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ X\n\
         SVar:X:Count$Valid Land.untapped+ActivePlayerCtrl\n\
         S:Mode$ Continuous | Affected$ Land | AddSVar$ AITap\n\
         SVar:AITap:SVar:AITapDown:True\n",
    );
    assert_eq!(citadel.abilities.len(), 1);
}

/// A reader that names one exact clause takes it only once it has seen that
/// clause. `CantBlockBy` with `IsPresent$ Artifact.DefenderCtrl` is "can't be
/// blocked as long as defending player controls an artifact"; the same
/// static with a defending player's untapped land is another sentence, and
/// its clause stays for the general condition reader, which refuses a count
/// of somebody else's lands. It used to be taken in the comparison and read
/// as an evasion with no condition at all.
#[test]
fn a_present_clause_of_another_value_is_not_taken_as_absent() {
    let artifact = read(
        "Name:X\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | IsPresent$ Artifact.DefenderCtrl\n",
    );
    let text = artifact.abilities.join("\n");
    assert!(
        text.contains("Condition::SomeDefendingPlayerControlsNone"),
        "{text}"
    );
    let land = transcode(
        &parse(
            "Name:X\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
             S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | \
             IsPresent$ Land.DefenderCtrl+untapped\n",
        ),
        &cats(),
        None,
    );
    assert!(
        land.as_ref()
            .is_none_or(|body| body.abilities.join("\n").contains("condition = Some(")),
        "an evasion whose condition was dropped: {:?}",
        land.map(|body| body.abilities)
    );
}

/// The same for a chain line: "if an artifact card was discarded this way,
/// untap this" is read from three exact clauses, and a line that differs in
/// one of them — here the comparison, "if it was not" — keeps all three for
/// the general reading, which refuses `ConditionDefined$ Remembered`. It
/// used to lose all three and untap unconditionally.
const CREATURE_COUNT_COMBAT: &str = "Name:X\nManaCost:3 R R\nTypes:Creature Goblin Mutant\nPT:6/6\n\
    S:Mode$ CantAttack | ValidCard$ Card.Self | UnlessDefender$ hasFewerCreaturesInPlayThanYou\n\
    S:Mode$ CantBlock | ValidCard$ Card.Self | Condition$ NotPlayerTurn | CheckSVar$ Y | SVarCompare$ GEX\n\
    SVar:X:Count$Valid Creature.YouCtrl\n\
    SVar:Y:Count$Valid Creature.ActivePlayerCtrl";

/// The exact two-count idiom becomes the general, pair-aware combat rules.
#[test]
fn creature_count_combat_restrictions_read_both_printed_sentences() {
    let body = read(CREATURE_COUNT_COMBAT);
    assert_eq!(
        body.abilities,
        [
            "static_ability!(Filter::This, Modifier::CantAttackUnlessYouControlMoreCreaturesThanDefender)",
            "static_ability!(Filter::This, Modifier::CantBlockUnlessYouControlMoreCreaturesThanAttacker)",
        ]
    );
}

/// Every nearby meaning stays a stub: neither a condition nor one side of
/// the comparison may disappear into an unconditional restriction.
#[test]
fn creature_count_combat_restrictions_refuse_every_nearby_idiom() {
    let swapped = CREATURE_COUNT_COMBAT.replace(
        "SVar:X:Count$Valid Creature.YouCtrl\nSVar:Y:Count$Valid Creature.ActivePlayerCtrl",
        "SVar:X:Count$Valid Creature.ActivePlayerCtrl\nSVar:Y:Count$Valid Creature.YouCtrl",
    );
    assert_ne!(swapped, CREATURE_COUNT_COMBAT);
    let variants = [
        CREATURE_COUNT_COMBAT.replacen(
            "S:Mode$ CantAttack | ValidCard$ Card.Self",
            "S:Mode$ CantAttack | ValidCard$ Creature.YouCtrl",
            1,
        ),
        CREATURE_COUNT_COMBAT.replace("Creature.YouCtrl", "Creature.OppCtrl"),
        CREATURE_COUNT_COMBAT.replace("Creature.ActivePlayerCtrl", "Creature.YouCtrl"),
        swapped,
        CREATURE_COUNT_COMBAT.replace("SVarCompare$ GEX", "SVarCompare$ GTX"),
        CREATURE_COUNT_COMBAT.replace("Condition$ NotPlayerTurn", "Condition$ PlayerTurn"),
        CREATURE_COUNT_COMBAT.replace("Condition$ NotPlayerTurn | ", ""),
        CREATURE_COUNT_COMBAT.replace("CheckSVar$ Y", "CheckSVar$ Y | ValidPlayer$ Opponent"),
        CREATURE_COUNT_COMBAT.replace("SVarCompare$ GEX", "SVarCompare$ GEX | Secondary$ False"),
        CREATURE_COUNT_COMBAT.replace("SVar:X:Count$Valid Creature.YouCtrl\n", ""),
        CREATURE_COUNT_COMBAT.replace(
            "hasFewerCreaturesInPlayThanYou",
            "hasFewerLandsInPlayThanYou",
        ),
    ];
    for text in variants {
        assert!(
            refused(&text),
            "a nearby idiom was silently accepted:\n{text}"
        );
    }
    let filtered_block = read(&CREATURE_COUNT_COMBAT.replace(
        "S:Mode$ CantBlock | ValidCard$ Card.Self",
        "S:Mode$ CantBlock | ValidCard$ Creature.YouCtrl",
    ));
    assert!(
        filtered_block.abilities[1].contains("Condition::Not(&Condition::YourTurn)")
            && filtered_block.abilities[1].contains("Amount::Difference"),
        "expected both YourTurn negation and Amount::Difference on filtered CantBlock: {:?}",
        filtered_block.abilities
    );
}

#[test]
fn a_discard_condition_of_another_value_is_not_taken_as_absent() {
    let script = |compare: &str| {
        format!(
            "Name:X\nManaCost:3 U\nTypes:Creature Wizard\nPT:2/2\n\
             A:AB$ Draw | Cost$ 1 T | ValidTgts$ Player | NumCards$ 1 | SubAbility$ D\n\
             SVar:D:DB$ Discard | Defined$ Targeted | NumCards$ 1 | Mode$ TgtChoose | \
             RememberDiscarded$ True | SubAbility$ U\n\
             SVar:U:DB$ Untap | Defined$ Self | ConditionDefined$ Remembered | \
             ConditionPresent$ Card.Artifact | ConditionCompare$ {compare} | SubAbility$ C\n\
             SVar:C:DB$ Cleanup | ClearRemembered$ True\n"
        )
    };
    let artifact = read(&script("EQ1"));
    let text = artifact.abilities.join("\n");
    assert!(
        text.contains("ThisWay::DiscardedMatching(&Filter::ARTIFACT)"),
        "{text}"
    );
    let other = transcode(&parse(&script("EQ0")), &cats(), None);
    assert!(
        other
            .as_ref()
            .is_none_or(|body| body.abilities.join("\n").contains("Effect::IfCondition")),
        "an untap whose condition was dropped: {:?}",
        other.map(|body| body.abilities)
    );
}

#[test]
fn raise_and_reduce_cost_support_active_player_turn_scoping_and_self_stack_taxes() {
    let grid = read(
        "Name:TaxingRelic\nManaCost:2\nTypes:Artifact\n\
         S:Mode$ RaiseCost | Activator$ Player.!Active | Type$ Spell | Amount$ 3",
    );
    assert_eq!(
        grid.abilities,
        [
            "static_ability!(Filter::Not(&Filter::ControlledByActivePlayer), Modifier::SpellsCostMore(3))"
        ]
    );

    let active_discount = read(
        "Name:SunDiscount\nManaCost:2 W\nTypes:Enchantment\n\
         S:Mode$ ReduceCost | ValidCard$ Creature | Activator$ Player.Active | Type$ Spell | Amount$ 1",
    );
    assert_eq!(
        active_discount.abilities,
        [
            "static_ability!(Filter::And(&[Filter::CREATURE, Filter::ControlledByActivePlayer]), Modifier::SpellsCostLess(1))"
        ]
    );

    let self_tax = read(
        "Name:OffTurnDelay\nManaCost:3 U U\nTypes:Instant\n\
         S:Mode$ RaiseCost | Affected$ Card.Self | Type$ Spell | Condition$ NotPlayerTurn | EffectZone$ All | Amount$ 2\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        self_tax.abilities.iter().any(|a| {
            a == "static_ability!(Filter::This, Modifier::SpellsCostMore(2), zone = ZoneRef::Stack, condition = Some(Condition::Not(&Condition::YourTurn)))"
        }),
        "{:?}",
        self_tax.abilities
    );

    for bad in [
        "Name:Bad\nTypes:Instant\nS:Mode$ RaiseCost | Affected$ Card.Self | EffectZone$ Hand | Type$ Spell | Amount$ 2\nA:SP$ Draw | NumCards$ 1",
        "Name:Bad\nTypes:Instant\nS:Mode$ RaiseCost | Affected$ Card.Self | Activator$ Opponent | Type$ Spell | EffectZone$ All | Amount$ 2\nA:SP$ Draw | NumCards$ 1",
        "Name:Bad\nTypes:Enchantment\nS:Mode$ RaiseCost | Activator$ Player.!Active | Type$ Ability | ValidCard$ Artifact | AffectedZone$ Battlefield | Amount$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave19d_raise_and_reduce_cost_zone_and_valid_spell_shapes() {
    let spell_via_valid_spell = read(
        "Name:OrderBanner\nManaCost:W\nTypes:Enchantment\n\
         S:Mode$ RaiseCost | ValidCard$ Card | Activator$ Opponent | ValidSpell$ Spell | Amount$ 1 | Condition$ PlayerTurn",
    );
    assert_eq!(
        spell_via_valid_spell.abilities,
        [
            "static_ability!(Filter::ControlledByOpponent, Modifier::SpellsCostMore(1), condition = Some(Condition::YourTurn))"
        ]
    );

    let activated_tax = read(
        "Name:TaxChariot\nManaCost:3\nTypes:Artifact\n\
         S:Mode$ RaiseCost | EffectZone$ Battlefield | ValidCard$ Card.NamedCard | ValidSpell$ Activated | Amount$ 2",
    );
    assert_eq!(
        activated_tax.abilities,
        ["static_ability!(Filter::NamedBySource, Modifier::AbilitiesCostMore(2))"]
    );

    let gy_inzone_discount = read(
        "Name:CryptChisel\nManaCost:2\nTypes:Artifact\n\
         S:Mode$ ReduceCost | ValidCard$ Creature.YouOwn+inZoneGraveyard | Type$ Ability | Amount$ 1",
    );
    assert_eq!(
        gy_inzone_discount.abilities,
        [
            "static_ability!(Filter::And(&[Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]), Filter::InZone(ZoneRef::Graveyard)]), Modifier::AbilitiesCostLess { amount: 1, minimum: 0 })"
        ]
    );

    let tapped_self_discount = read(
        "Name:TappedReader\nManaCost:3 G\nTypes:Creature\nPT:3/3\n\
         S:Mode$ ReduceCost | ValidCard$ Creature | Type$ Spell | Activator$ You | Amount$ 2 | IsPresent$ Card.Self+tapped",
    );
    assert_eq!(
        tapped_self_discount.abilities,
        [
            "static_ability!(Filter::YOUR_CREATURE, Modifier::SpellsCostLess(2), condition = Some(Condition::SourceMatches(&CHECK1)))"
        ]
    );
    assert!(
        tapped_self_discount.statics.contains(
            "static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::This, Filter::Tapped]);"
        ),
        "{}",
        tapped_self_discount.statics
    );

    for bad in [
        "Name:BadNonManaExclusion\nTypes:Artifact\nS:Mode$ RaiseCost | EffectZone$ Graveyard | ValidCard$ Card | ValidSpell$ Activated.!ManaAbility | Amount$ 2",
        "Name:BadGlobalManaLife\nTypes:Enchantment\nS:Mode$ RaiseCost | Type$ Ability | ValidSpell$ Activated.ManaAbility | ValidCard$ Land | Cost$ PayLife<1> | EffectZone$ All",
        "Name:BadInZoneLibrary\nTypes:Artifact\nS:Mode$ ReduceCost | ValidCard$ Creature.YouOwn+inZoneLibrary | Type$ Ability | Amount$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave20d_reduce_cost_valid_spell_and_gift_svar() {
    let spell_with_type = read(
        "Name:SpellWithType\nTypes:Artifact\n\
         S:Mode$ ReduceCost | ValidCard$ Artifact | Type$ Spell | ValidSpell$ Spell | Activator$ You | Amount$ 1",
    );
    assert_eq!(
        spell_with_type.abilities,
        ["static_ability!(Filter::YOUR_ARTIFACT, Modifier::SpellsCostLess(1))"]
    );

    let spell_no_type = read(
        "Name:SpellNoType\nTypes:Artifact\n\
         S:Mode$ ReduceCost | ValidSpell$ Spell | Activator$ You | Amount$ 1",
    );
    assert_eq!(
        spell_no_type.abilities,
        ["static_ability!(Filter::ControlledByYou, Modifier::SpellsCostLess(1))"]
    );

    let act_no_type = read(
        "Name:ActDiscount\nTypes:Artifact\n\
         S:Mode$ ReduceCost | ValidCard$ Artifact.YouCtrl | ValidSpell$ Activated | Amount$ 1",
    );
    assert_eq!(
        act_no_type.abilities,
        [
            "static_ability!(Filter::YOUR_ARTIFACT, Modifier::AbilitiesCostLess { amount: 1, minimum: 0 })"
        ]
    );

    let gift_discount = read(
        "Name:GiftDiscount\nManaCost:3 U\nTypes:Instant\nK:Gift\n\
         SVar:GiftAbility:DB$ Draw | Defined$ Promised | NumCards$ 1 | GiftDescription$ a card\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | EffectZone$ Stack | Type$ Spell | Amount$ 2 | \
         CheckSVar$ GiftCheck | SVarCompare$ GE1\n\
         SVar:GiftCheck:Count$PromisedGift.1.0\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        gift_discount.abilities.iter().any(|a| {
            a == "static_ability!(Filter::This, Modifier::SpellsCostLess(2), zone = ZoneRef::Stack, condition = Some(Condition::GiftWasPromised))"
        }),
        "{:?}",
        gift_discount.abilities
    );

    for bad in [
        "Name:BadActNonMana\nTypes:Artifact\nS:Mode$ ReduceCost | ValidCard$ Artifact.YouCtrl | ValidSpell$ Activated.!ManaAbility | Amount$ 1",
        "Name:BadMixedTypeSa\nTypes:Artifact\nS:Mode$ ReduceCost | ValidCard$ Artifact | Type$ Spell | ValidSpell$ Activated | Amount$ 1",
        "Name:BadUnscopedCardAct\nTypes:Artifact\nS:Mode$ ReduceCost | ValidCard$ Card | ValidSpell$ Activated | Amount$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave21d_computed_pt_counts_graveyard_self_grant_and_honest_refusals() {
    let hand_cda = read(
        "Name:Hand Avatar\nManaCost:3 U\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ Y\n\
         SVar:X:Count$ValidHand Card.YouOwn/Twice\n\
         SVar:Y:Count$ValidHand Card.OppOwn",
    );
    assert!(hand_cda.abilities.iter().any(|a| {
        a.contains("Modifier::CharacteristicPTSeparate { power: PtCount::Twice(&PtCount::CardsInHand(PlayerRel::You)), toughness: PtCount::CardsInHand(PlayerRel::EachOpponent) }")
    }));

    let self_cda = read(
        "Name:Domain Golem\nManaCost:4 G\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | Affected$ Card.Self | CharacteristicDefining$ True | SetPower$ X | SetToughness$ Y\n\
         SVar:X:Count$Domain\n\
         SVar:Y:Count$Party",
    );
    assert!(self_cda.abilities.iter().any(|a| {
        a.contains("Modifier::CharacteristicPTSeparate { power: PtCount::Domain(PlayerRel::You), toughness: PtCount::PartySize(PlayerRel::You) }")
    }));

    let opp_gy_cda = read(
        "Name:Crypt Shade\nManaCost:3 B\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | Affected$ Card.Self | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$ValidGraveyard Creature.OppOwn",
    );
    assert!(opp_gy_cda.abilities.iter().any(|a| {
        a.contains("Modifier::CharacteristicPT { count: PtCount::InGraveyards { who: PlayerRel::EachOpponent, filter: &Filter::CREATURE }, toughness_plus: 0 }")
    }));

    let non_cda_pts = read(
        "Name:Field Sculptor\nManaCost:2 U G\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | SetPower$ D | SetToughness$ D\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | SetPower$ 0 | SetToughness$ L\n\
         S:Mode$ Continuous | Affected$ Artifact.YouCtrl | SetPower$ G\n\
         S:Mode$ Continuous | Affected$ Creature.OppCtrl | SetToughness$ Y\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | SetPower$ H\n\
         SVar:D:Count$Valid Land.YouCtrl$DifferentCardNames\n\
         SVar:L:Count$YourLifeTotal\n\
         SVar:G:Count$Valid Permanent.YouCtrl$GreatestCardManaCost\n\
         SVar:Y:Count$ValidGraveyard Instant.YouOwn,Sorcery.YouOwn/Times.2\n\
         SVar:H:Count$NumInAllHands",
    );
    assert!(non_cda_pts.abilities.iter().any(|a| {
        a.contains("Modifier::SetPTToCount(PtCount::DistinctNamesAmong(&Filter::YOUR_LAND))")
    }));
    assert!(non_cda_pts.abilities.iter().any(|a| {
        a.contains("Modifier::SetPTSeparateToCount { power: PtCount::Fixed(0), toughness: PtCount::LifeTotal(PlayerRel::You) }")
    }));
    assert!(non_cda_pts.abilities.iter().any(|a| {
        a.contains(
            "Modifier::SetPowerToCount(PtCount::GreatestManaValueAmong(&Filter::ControlledByYou))",
        )
    }));
    assert!(non_cda_pts.abilities.iter().any(|a| {
        a.contains("Modifier::SetToughnessToCount(PtCount::Twice(&PtCount::InGraveyards { who: PlayerRel::You, filter: &Filter::INSTANT_OR_SORCERY }))")
    }));
    assert!(non_cda_pts.abilities.iter().any(|a| {
        a.contains("Modifier::SetPowerToCount(PtCount::CardsInHand(PlayerRel::EachPlayer))")
    }));

    let gy_self_static = read(
        "Name:Speed Reclaimer\nManaCost:1 R\nTypes:Creature\nPT:2/1\n\
         S:Mode$ Continuous | EffectZone$ Graveyard | AffectedZone$ Graveyard | Affected$ Card.Self | Condition$ MaxSpeed | AddStaticAbility$ SpeedCast\n\
         SVar:SpeedCast:Mode$ Continuous | Affected$ Card.Self | AffectedZone$ Graveyard | EffectZone$ Graveyard | MayPlay$ True | Secondary$ True",
    );
    assert_eq!(
        gy_self_static.abilities,
        [
            "static_ability!(Filter::This, Modifier::CastSpellsFromGraveyard, zone = ZoneRef::Graveyard, condition = Some(Condition::MaxSpeed))"
        ]
    );

    let devotion = read(
        "Name:DevotionPt\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$Devotion.White",
    );
    assert!(
        devotion.abilities[0].contains("PtCount::Of(&Amount::Devotion {"),
        "{} {:?}",
        devotion.statics,
        devotion.abilities
    );

    for bad in [
        "Name:BadGyGreatestMv\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$ValidGraveyard Card.YouOwn$GreatestCardManaCost",
        "Name:BadGyDistinctNames\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$ValidGraveyard Card$DifferentCardNames",
        "Name:BadHandFilter\nTypes:Creature\nPT:*/*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$ValidHand Creature.YouOwn",
        "Name:BadSourceBoundOnOther\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | SetPower$ X | SetToughness$ X\n\
         SVar:X:Count$CardCounters.P1P1",
        "Name:BadOptionalCostMode\nTypes:Enchantment\n\
         S:Mode$ OptionalCost | Cost$ 1",
        "Name:BadGyInnerKey\nTypes:Creature\nPT:2/1\n\
         S:Mode$ Continuous | EffectZone$ Graveyard | AffectedZone$ Graveyard | Affected$ Card.Self | AddStaticAbility$ SpeedCast\n\
         SVar:SpeedCast:Mode$ Continuous | Affected$ Card.Self | AffectedZone$ Graveyard | EffectZone$ Graveyard | MayPlay$ True | MayPlayWithoutManaCost$ True",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave22d_static_conditions_raise_cost_and_computed_pt() {
    let conditions = read(
        "Name:Border Scout\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 1 | AddToughness$ 1 | IsPresent$ Wizard.Other+YouCtrl\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | IsPresent$ Island.OppCtrl\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Vigilance | IsPresent$ Island.YouCtrl | IsPresent2$ Mountain.OppCtrl\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Haste | CheckSVar$ SecondSeat | SVarCompare$ GE1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Lifelink | CheckSVar$ SacClue | SVarCompare$ GE1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Trample | CheckSVar$ OtherGob | SVarCompare$ GE2\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | IsPresent$ Creature.OppCtrl | PresentCompare$ GE3\n\
         SVar:SecondSeat:Count$StartingPlayer.0.1\n\
         SVar:SacClue:PlayerCountPropertyYou$SacrificedThisTurn Clue\n\
         SVar:OtherGob:Count$Valid Goblin.Other+YouCtrl",
    );
    assert_eq!(conditions.abilities.len(), 7);
    assert!(
        conditions.abilities[0]
            .contains("Condition::AmountAtLeast(Amount::CountOf { filter: &CHECK")
            && conditions.statics.contains("Filter::Another"),
        "{}\n{:?}",
        conditions.statics,
        conditions.abilities[0]
    );
    assert!(
        conditions.abilities[1].contains("Condition::BattlefieldCount(&CHECK")
            && conditions.statics.contains("Filter::ControlledByOpponent"),
        "{}\n{:?}",
        conditions.statics,
        conditions.abilities[1]
    );
    assert!(
        conditions.abilities[2].contains("Condition::All(&[")
            && conditions.abilities[2].contains("Condition::ControlCount(")
            && conditions.abilities[2].contains("Condition::BattlefieldCount("),
        "{:?}",
        conditions.abilities[2]
    );
    assert!(
        conditions.abilities[3].contains("Condition::NotStartingPlayer"),
        "{:?}",
        conditions.abilities[3]
    );
    assert!(
        conditions.abilities[4].contains(
            "Condition::SacrificedSubtypeThisTurn { subtype: subtypes::artifact::CLUE, count: 1 }"
        ),
        "{:?}",
        conditions.abilities[4]
    );
    assert!(
        conditions.abilities[5].contains("Condition::AmountAtLeast(Amount::CountOf { filter: &")
            && conditions.abilities[5].contains(", 2)"),
        "{:?}",
        conditions.abilities[5]
    );
    assert!(
        conditions.abilities[6].contains(
            "zone = ZoneRef::Stack, condition = Some(Condition::BattlefieldCount(&Filter::OPPONENT_CREATURE, 3))"
        ),
        "{:?}",
        conditions.abilities[6]
    );

    let shard_tax = read(
        "Name:Ashen Tithe\nManaCost:2 W W\nTypes:Enchantment\n\
         S:Mode$ RaiseCost | Type$ Spell | ForEachShard$ Black | Cost$ Sac<1/Mountain>\n\
         S:Mode$ RaiseCost | Type$ Ability | ForEachShard$ Black | Cost$ Sac<1/Mountain>",
    );
    assert!(
        shard_tax.abilities[0].contains(
            "Modifier::SpellsCostSacrificePerManaSymbol { color: Color::Black, sacrifice: &SAC_COST1 }"
        ) && shard_tax.abilities[1].contains(
            "Modifier::AbilitiesCostSacrificePerManaSymbol { color: Color::Black, sacrifice: &SAC_COST1 }"
        ),
        "{:?}",
        shard_tax.abilities
    );

    let mandatory_self = read(
        "Name:Soul Graft\nManaCost:2 U U\nTypes:Sorcery\n\
         S:Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Cost$ Sac<1/Creature.YouCtrl> | EffectZone$ All\n\
         A:SP$ Draw | NumCards$ 2",
    );
    assert_eq!(
        mandatory_self.mandatory_additional_costs,
        ["CostPart::Sacrifice(&Filter::YOUR_CREATURE)"]
    );
}

#[test]
fn wave22d_computed_pt_and_static_refusals() {
    let opp_hand_and_cda = read(
        "Name:Dread Mirror\nManaCost:3 B\nTypes:Creature\nPT:*/3\n\
         S:Mode$ Continuous | Affected$ Card.Self | CharacteristicDefining$ True | SetPower$ OppLand\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ -OppHand | AddToughness$ -OppHand\n\
         SVar:OppLand:Count$Valid Land.nonBasic+OppCtrl\n\
         SVar:OppHand:PlayerCountOpponents$CardsInHand",
    );
    assert!(
        opp_hand_and_cda.abilities[0].contains("Modifier::CharacteristicPTSeparate { power: PtCount::OnBattlefield(&COUNTED1), toughness: PtCount::Fixed(3) }"),
        "{}\n{:?}",
        opp_hand_and_cda.statics,
        opp_hand_and_cda.abilities
    );
    assert!(
        opp_hand_and_cda.abilities[1].contains("Modifier::ReducePTByCount { count: PtCount::CardsInHand(PlayerRel::EachOpponent), minimum_toughness: None }"),
        "{:?}",
        opp_hand_and_cda.abilities
    );

    let attached_hand = read(
        "Name:Mind Crown\nManaCost:2 W U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         A:SP$ Attach | ValidTgts$ Creature\n\
         S:Mode$ Continuous | Affected$ Creature.EnchantedBy | AddPower$ X | AddToughness$ X\n\
         SVar:X:Count$ValidHand Card.OwnedBy EnchantedController",
    );
    assert!(
        attached_hand.abilities.iter().any(|a| a.contains(
            "Modifier::ModifyPTByCount(PtCount::CardsInHand(PlayerRel::ControllerOfAttached))"
        )),
        "{:?}",
        attached_hand.abilities
    );

    for bad in [
        "Name:BadDevotion\nTypes:Enchantment\nS:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | CheckSVar$ D | SVarCompare$ GE5\nSVar:D:Count$Devotion.Chosen",
        "Name:BadSacOpp\nTypes:Enchantment\nS:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | CheckSVar$ S | SVarCompare$ GE1\nSVar:S:PlayerCountPropertyYou$SacrificedThisTurn Artifact.OppCtrl",
        "Name:BadOppEq2\nTypes:Enchantment\nS:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | IsPresent$ Island.OppCtrl | PresentCompare$ EQ2",
        "Name:BadShardTwo\nTypes:Enchantment\nS:Mode$ RaiseCost | Type$ Spell | ForEachShard$ Black | Cost$ Sac<2/Mountain>",
        "Name:BadSelfMixedCost\nManaCost:1 U\nTypes:Sorcery\nS:Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Cost$ 1 Sac<1/Creature.YouCtrl> | EffectZone$ All\nA:SP$ Draw | NumCards$ 1",
        "Name:BadSelfCondCost\nManaCost:1 U\nTypes:Sorcery\nS:Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Cost$ Sac<1/Creature.YouCtrl> | EffectZone$ All | IsPresent$ Island.YouCtrl\nA:SP$ Draw | NumCards$ 1",
        "Name:BadMixedPtCtrl\nTypes:Creature\nPT:*/*\nS:Mode$ Continuous | Affected$ Card.Self | CharacteristicDefining$ True | SetPower$ X | SetToughness$ X\nSVar:X:Count$Valid Creature.YouCtrl+OppCtrl",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn solo_becomes_blocked_by_grants_and_turn_scalar_and_mana_color_conditions() {
    let retaliation = read(
        "Name:Retaliation\nManaCost:2 G\nTypes:Enchantment\n\
S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddTrigger$ TrigBlocked | AddSVar$ RetaliationTrigPump\n\
SVar:TrigBlocked:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | ValidBlocker$ Creature | Execute$ RetaliationTrigPump | TriggerZones$ Battlefield\n\
SVar:RetaliationTrigPump:DB$ Pump | NumAtt$ +1 | NumDef$ +1",
    );
    assert!(
        retaliation.statics.contains("Trigger::BecomesBlockedBy("),
        "{}",
        retaliation.statics
    );

    let integrant = read(
        "Name:Extraction Integrant\nManaCost:1 B\nTypes:Artifact Creature Wizard\nPT:1/1\n\
S:Mode$ Continuous | Affected$ Creature.Artifact+YouCtrl | AddKeyword$ Menace | AddTrigger$ BlockTrig\n\
SVar:BlockTrig:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | ValidBlocker$ Creature | TriggerZones$ Battlefield | Execute$ TrigPump\n\
SVar:TrigPump:DB$ Pump | Defined$ TriggeredBlockerLKICopy | NumAtt$ -1 | NumDef$ -1",
    );
    assert!(
        integrant.statics.contains("Trigger::BecomesBlockedBy(")
            && integrant.statics.contains("Effect::PumpEventObject"),
        "{}",
        integrant.statics
    );

    for bad in [
        "Name:BadOneOrMore\nManaCost:2 G\nTypes:Enchantment\n\
S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddTrigger$ Trig\n\
SVar:Trig:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | ValidBlocker$ Creature | OneOrMoreBlockers$ True | Execute$ Pump | TriggerZones$ Battlefield\n\
SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ 1 | NumDef$ 1",
        "Name:BadBlocksOnly\nManaCost:2 G\nTypes:Enchantment\n\
S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddTrigger$ Trig\n\
SVar:Trig:Mode$ AttackerBlockedByCreature | ValidCard$ Creature | ValidBlocker$ Card.Self | Execute$ Pump | TriggerZones$ Battlefield\n\
SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ 1 | NumDef$ 1",
        "Name:BadSecondaryBlock\nManaCost:2 G\nTypes:Enchantment\n\
S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddTrigger$ Trig\n\
SVar:Trig:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | ValidBlocker$ Creature | Secondary$ True | Execute$ Pump | TriggerZones$ Battlefield\n\
SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ 1 | NumDef$ 1",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }

    let channeler = read(
        "Name:Essence Channeler\nManaCost:1 W\nTypes:Creature Wizard\nPT:2/1\n\
A:AB$ Pump | Cost$ 0 | Defined$ Self | CheckSVar$ Lost | SVarCompare$ GE1 | KW$ Flying\n\
SVar:Lost:Count$LifeYouLostThisTurn",
    );
    assert!(
        channeler.abilities[0].contains("Amount::LifeLostThisTurn(PlayerRel::You)"),
        "{}",
        channeler.abilities[0]
    );

    let blast_runner = read(
        "Name:Goblin Blast-Runner\nManaCost:R\nTypes:Creature Goblin\nPT:1/2\n\
A:AB$ Pump | Cost$ 0 | Defined$ Self | CheckSVar$ Sac | SVarCompare$ GE1 | NumAtt$ 2\n\
SVar:Sac:PlayerCountPropertyYou$SacrificedThisTurn Permanent",
    );
    assert!(
        blast_runner.abilities[0].contains("Amount::PermanentsSacrificedThisTurn"),
        "{}",
        blast_runner.abilities[0]
    );

    let paragon = read(
        "Name:Paragon of Modernity\nManaCost:4\nTypes:Artifact Creature Goblin\nPT:2/2\n\
A:AB$ Branch | Cost$ 3 | BranchConditionSVar$ X | BranchConditionSVarCompare$ EQ3 | FalseSubAbility$ DBPump | TrueSubAbility$ DBPutCounter\n\
SVar:DBPump:DB$ Pump | Defined$ Self | NumAtt$ +1 | NumDef$ +1\n\
SVar:DBPutCounter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1\n\
SVar:X:Count$ManaColorsPaid",
    );
    assert!(
        paragon.abilities[0].contains("Amount::ColorsOfManaSpentToCast"),
        "{}",
        paragon.abilities[0]
    );
}

#[test]
fn continuous_check_svar_turn_and_linked_exile_unlocks() {
    let blast_runner = read(
        "Name:Goblin Blast-Runner\nManaCost:R\nTypes:Creature Goblin\nPT:1/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Menace | AddPower$ 2 | CheckSVar$ SaccThisTurn\n\
         SVar:SaccThisTurn:PlayerCountPropertyYou$SacrificedThisTurn Permanent",
    );
    assert!(
        blast_runner.abilities.iter().any(|a| a.contains("Modifier::ModifyPT(2, 0)")
            && a.contains("Condition::AmountAtLeast(Amount::PermanentsSacrificedThisTurn { who: PlayerRel::You, filter: &Filter::Any }, 1)")),
        "{:?}",
        blast_runner.abilities
    );
    assert!(
        blast_runner
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::AddKeyword(KeywordSet::MENACE)")),
        "{:?}",
        blast_runner.abilities
    );

    let survivor = read(
        "Name:Veteran Survivor\nManaCost:W\nTypes:Creature Human\nPT:2/1\n\
         T:Mode$ Phase | Phase$ Main | PhaseCount$ 2 | ValidPlayer$ You | PresentDefined$ Self | IsPresent$ Card.tapped | TriggerZones$ Battlefield | Execute$ Trig\n\
         SVar:Trig:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card | TargetMin$ 0 | TargetMax$ 1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 3 | AddToughness$ 3 | AddKeyword$ Hexproof | CheckSVar$ X | SVarCompare$ GE3\n\
         SVar:X:ExiledWith$Amount",
    );
    assert!(
        survivor.abilities.iter().any(|a| a.contains("Modifier::ModifyPT(3, 3)")
            && a.contains("Condition::AmountCompare { left: &Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::LinkedExile }, op: AmountCmp::AtLeast, right: &Amount::Fixed(3) }")),
        "{:?}",
        survivor.abilities
    );

    let life_lost_static = read(
        "Name:LifeLostStatic\nManaCost:1 W\nTypes:Creature\nPT:2/1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | CheckSVar$ X\n\
         SVar:X:PlayerCountPropertyYou$LifeLostThisTurn",
    );
    assert!(
        life_lost_static.abilities[0]
            .contains("Condition::AmountAtLeast(Amount::LifeLostThisTurn(PlayerRel::You), 1)"),
        "{:?}",
        life_lost_static.abilities
    );

    for bad in [
        "Name:BadSacSelf\nTypes:Creature\nPT:1/1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Flying | CheckSVar$ S\n\
         SVar:S:PlayerCountPropertyYou$SacrificedThisTurn Permanent.Self",
        "Name:BadOppLowestLifeEq\nTypes:Creature\nPT:2/1\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Haste | CheckSVar$ X | SVarCompare$ EQ10\n\
         SVar:X:PlayerCountOpponents$LowestLifeTotal",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn cant_block_by_defender_ctrl() {
    let hazy = read(
        "Name:Hazy Homunculus\nManaCost:1 U\nTypes:Creature Homunculus Illusion\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | IsPresent$ Land.DefenderCtrl+untapped | \
         Description$ CARDNAME can't be blocked as long as defending player controls an untapped land.\n\
         Oracle:Hazy Homunculus can't be blocked as long as defending player controls an untapped land.",
    );
    assert!(
        hazy.abilities[0]
            .contains("Condition::Not(&Condition::SomeDefendingPlayerControlsNone(&TARGET1))")
            && hazy.statics.contains("Filter::LAND")
            && hazy.statics.contains("Filter::Untapped"),
        "{}\n{}",
        hazy.abilities[0],
        hazy.statics
    );

    let beebles = read(
        "Name:Bubbling Beebles\nManaCost:4 U\nTypes:Creature Beeble\nPT:3/3\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | IsPresent$ Enchantment.DefenderCtrl",
    );
    assert!(
        beebles.abilities[0].contains(
            "Condition::Not(&Condition::SomeDefendingPlayerControlsNone(&Filter::ENCHANTMENT))"
        ),
        "{}",
        beebles.abilities[0]
    );

    let tangle = read(
        "Name:Tanglewalker\nManaCost:2 G\nTypes:Creature Dryad\nPT:2/2\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.YouCtrl | IsPresent$ Artifact.DefenderCtrl+Land",
    );
    assert!(
        tangle.abilities[0].contains("Filter::YOUR_CREATURE")
            && tangle.abilities[0].contains("Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)")
            && tangle.abilities[0].contains("SomeDefendingPlayerControlsNone("),
        "{}",
        tangle.abilities[0]
    );

    let arctic = read(
        "Name:Arctic Foxes\nManaCost:1 W\nTypes:Creature Fox\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | ValidBlocker$ Creature.powerGE2 | \
         IsPresent$ Land.Snow+DefenderCtrl",
    );
    assert!(
        arctic.abilities[0].contains("Modifier::CantBeBlockedBy(&BLOCKER2)")
            && arctic.abilities[0].contains("SomeDefendingPlayerControlsNone("),
        "{}",
        arctic.abilities[0]
    );

    for bad in [
        "Name:BadAyeshaCount\nManaCost:2 W U\nTypes:Legendary Creature Human\nPT:2/4\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | IsPresent$ Artifact.DefenderCtrl | PresentCompare$ GE3",
        "Name:BadPartialDefenderCtrl\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | IsPresent$ Artifact.DefenderCtrl,Land",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn nonartifact_mana_value_animation() {
    let mut rich_cats = cats();
    rich_cats.enchantment.push("Aura".into());
    rich_cats.normalize();
    let read_rich = |text: &str| {
        let parsed = parse(text);
        transcode(&parsed, &rich_cats, None).unwrap_or_else(|| {
            panic!(
                "should be read in full, refused: {:?}",
                refusal_reason(&parsed, &rich_cats, None)
            )
        })
    };
    let opalescence = read_rich(
        "Name:Opalescence\nManaCost:2 W W\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Enchantment.nonAura+Other | SetPower$ AffectedX | \
         SetToughness$ AffectedX | AddType$ Creature\n\
         SVar:AffectedX:Count$CardManaCost",
    );
    assert!(
        opalescence.abilities[0].contains("Modifier::CreatureWithManaValuePT")
            && !opalescence.abilities[0].contains("AnimateNoncreatureArtifact"),
        "{}",
        opalescence.abilities[0]
    );

    let starfield = read_rich(
        "Name:Starfield of Nyx\nManaCost:4 W\nTypes:Enchantment\n\
         S:Mode$ Continuous | IsPresent$ Enchantment.YouCtrl | PresentCompare$ GE5 | \
         Affected$ Enchantment.YouCtrl+nonAura+Other | SetPower$ AffectedX | SetToughness$ AffectedX | \
         AddType$ Creature\n\
         SVar:AffectedX:Count$CardManaCost",
    );
    assert!(
        starfield.abilities[0].contains("Modifier::CreatureWithManaValuePT")
            && starfield.abilities[0].contains("Condition::ControlCount("),
        "{}",
        starfield.abilities[0]
    );

    let karn = read(
        "Name:KarnAnimate\nManaCost:4\nTypes:Artifact\n\
         S:Mode$ Continuous | Affected$ Artifact.nonCreature+YouCtrl | SetPower$ AffectedX | \
         SetToughness$ AffectedX | AddType$ Creature\n\
         SVar:AffectedX:Count$CardManaCost",
    );
    assert!(
        karn.abilities[0].contains("Modifier::AnimateNoncreatureArtifact"),
        "{}",
        karn.abilities[0]
    );
}

#[test]
fn wave28_opponent_discard_and_library_top_moved_replacements() {
    // 1. Opponent-caused hand discard onto battlefield (with and without counters).
    let smiter = read(
        "Name:ObstinateForm\nManaCost:2 G G\nTypes:Creature Beast\nPT:4/4\n\
         R:Event$ Moved | ActiveZones$ Hand | ValidCard$ Card.Self | ValidCause$ SpellAbility.OppCtrl | \
         Discard$ True | EffectOnly$ True | ReplaceWith$ Surprise\n\
         SVar:Surprise:DB$ ChangeZone | DefinedPlayer$ ReplacedPlayer | Defined$ ReplacedCard | \
         Origin$ Hand | Destination$ Battlefield",
    );
    assert_eq!(
        smiter.abilities,
        [
            "AbilityDef::Replacement(ReplacementRule::PutOntoBattlefieldOnOpponentDiscard { \
          counter_kind: None, counter_count: 0 })"
        ]
    );

    let dodeca = read(
        "Name:CounterDiscardForm\nManaCost:4\nTypes:Artifact Creature Golem\nPT:3/3\n\
         R:Event$ Moved | ActiveZones$ Hand | ValidCard$ Card.Self | ValidCause$ SpellAbility.OppCtrl | \
         Discard$ True | EffectOnly$ True | ReplaceWith$ Surprise\n\
         SVar:Surprise:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Hand | Destination$ Battlefield | \
         WithCountersType$ P1P1 | WithCountersAmount$ 2",
    );
    assert_eq!(
        dodeca.abilities,
        [
            "AbilityDef::Replacement(ReplacementRule::PutOntoBattlefieldOnOpponentDiscard { \
          counter_kind: Some(CounterKind::P1P1), counter_count: 2 })"
        ]
    );

    // 2. Discard-to-library-top when NoShuffle$ is omitted.
    let leng = read(
        "Name:LengRelic\nManaCost:1\nTypes:Artifact\n\
         R:Event$ Moved | ActiveZones$ Battlefield | ValidCard$ Card.YouCtrl | Discard$ True | \
         EffectOnly$ True | ReplaceWith$ ToLib | Optional$ True\n\
         SVar:ToLib:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Library | Defined$ ReplacedCard",
    );
    assert_eq!(
        leng.abilities,
        ["AbilityDef::Replacement(ReplacementRule::MayDiscardToLibraryTop)"]
    );

    let academy = read(
        "Name:AcademyLand\nTypes:Land\n\
         R:Event$ Moved | ActiveZones$ Battlefield | ValidCard$ Card.YouCtrl | ValidCause$ SpellAbility.OppCtrl | \
         ReplaceWith$ Rev | Optional$ True | EffectOnly$ True | Discard$ True\n\
         SVar:Rev:DB$ Reveal | Defined$ You | RevealDefined$ ReplacedCard | SubAbility$ Top\n\
         SVar:Top:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Library | Defined$ ReplacedCard",
    );
    assert_eq!(
        academy.abilities,
        ["AbilityDef::Replacement(ReplacementRule::MayRevealOpponentDiscardToLibraryTop)"]
    );
}

#[test]
fn wave28_redirect_graveyard_and_additional_types_pt() {
    // 3. EnterAsAdditionalTypesAndPt (Clone Layer$ Copy ReplacementResult$ Updated).
    let mut dino_cats = cats();
    dino_cats.creature.push("Dinosaur".into());
    dino_cats.normalize();
    let dino = transcode(
        &parse(
            "Name:HistoricDinos\nManaCost:5 G G\nTypes:Creature Dinosaur\nPT:7/7\n\
             R:Event$ Moved | ValidCard$ Permanent.Historic+YouCtrl | ActiveZones$ Battlefield | \
             Destination$ Battlefield | ReplaceWith$ BecomeDino | Layer$ Copy | ReplacementResult$ Updated\n\
             SVar:BecomeDino:DB$ Clone | Defined$ ReplacedCard | CloneTarget$ ReplacedCard | \
             SetPower$ 7 | SetToughness$ 7 | AddTypes$ Creature & Dinosaur",
        ),
        &dino_cats,
        None,
    )
    .expect("additional types and PT");
    assert!(
        dino.abilities.iter().any(|a| {
            a.contains("ReplacementRule::EnterAsAdditionalTypesAndPt")
                && a.contains("add_types: TypeSet::CREATURE")
                && a.contains("subtypes::creature::DINOSAUR")
                && a.contains("power: 7, toughness: 7")
        }),
        "{:?}",
        dino.abilities
    );

    // 4. RedirectGraveyard: top, bottom, hand (enchanted), and enchanted-player bottom revealed.
    let top_z = read(
        "Name:TopZombie\nManaCost:3 B\nTypes:Creature Zombie\nPT:3/2\n\
         R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
         ValidCard$ Card.Self | ReplaceWith$ ToLib\n\
         SVar:ToLib:DB$ ChangeZone | Origin$ Battlefield | Destination$ Library | LibraryPosition$ 0 | Defined$ ReplacedCard",
    );
    assert_eq!(
        top_z.abilities,
        [
            "AbilityDef::Replacement(ReplacementRule::RedirectGraveyard { \
          filter: &Filter::This, origin: Some(ZoneRef::Battlefield), owner: None, \
          controller_lki: None, destination: GraveyardRedirectDest::TopOfLibrary, reveal: false })"
        ]
    );

    let bot_elf = read(
        "Name:BotElf\nManaCost:G G\nTypes:Creature Elf\nPT:2/3\n\
         R:Event$ Moved | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | ReplaceWith$ ToBot\n\
         SVar:ToBot:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Library | LibraryPosition$ -1 | Defined$ ReplacedCard",
    );
    assert_eq!(
        bot_elf.abilities,
        [
            "AbilityDef::Replacement(ReplacementRule::RedirectGraveyard { \
          filter: &Filter::This, origin: Some(ZoneRef::Battlefield), owner: None, \
          controller_lki: None, destination: GraveyardRedirectDest::BottomOfLibrary, reveal: false })"
        ]
    );

    let mut aura_cats = cats();
    aura_cats.enchantment.push("Aura".into());
    aura_cats.normalize();
    let magemark = transcode(
        &parse(
            "Name:BounceMagemark\nManaCost:2 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
             ValidLKI$ Creature.enchanted+YouCtrl | ReplaceWith$ ToHand\n\
             SVar:ToHand:DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Defined$ ReplacedCard",
        ),
        &aura_cats,
        None,
    )
    .expect("magemark graveyard bounce");
    assert!(
        magemark.abilities.iter().any(|a| {
            a.contains("ReplacementRule::RedirectGraveyard")
                && a.contains("controller_lki: Some(PlayerRel::You)")
                && a.contains("destination: GraveyardRedirectDest::Hand")
        }),
        "{:?}",
        magemark.abilities
    );

    let wheel = transcode(
        &parse(
            "Name:SunMoonWheel\nManaCost:2\nTypes:Enchantment Aura\nK:Enchant:Player\n\
             R:Event$ Moved | ActiveZones$ Battlefield | Destination$ Graveyard | \
             ValidCard$ Card.!token+OwnedBy Player.EnchantedBy | ReplaceWith$ Rev\n\
             SVar:Rev:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Library | \
             Defined$ ReplacedCard | LibraryPosition$ -1 | Reveal$ True | Shuffle$ False",
        ),
        &aura_cats,
        None,
    )
    .expect("enchanted player library bottom redirect");
    assert!(
        wheel.abilities.iter().any(|a| {
            a.contains("ReplacementRule::RedirectGraveyard")
                && a.contains("origin: None, owner: Some(PlayerRel::EnchantedPlayer)")
                && a.contains("destination: GraveyardRedirectDest::BottomOfLibrary, reveal: true")
        }),
        "{:?}",
        wheel.abilities
    );
}

#[test]
fn wave28_exile_with_rider_and_moved_refusals() {
    let mut aura_cats = cats();
    aura_cats.enchantment.push("Aura".into());
    aura_cats.normalize();
    // 5. LKI & ExileInsteadOfGraveyardWithRider cases.
    let kumano = transcode(
        &parse(
            "Name:FlameBlessing\nManaCost:2 R\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             R:Event$ Moved | ValidLKI$ Creature.DamagedBy Enchanted | Destination$ Graveyard | \
             ActiveZones$ Battlefield | ReplaceWith$ Ex\n\
             SVar:Ex:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Battlefield | Destination$ Exile",
        ),
        &aura_cats,
        None,
    )
    .expect("attached damaged-by exile");
    assert!(
        kumano.abilities.iter().any(|a| {
            a.contains("ReplacementRule::ExileInsteadOfGraveyard")
                && a.contains("damaged_by: DamagedByScope::AttachedCreatureThisTurn")
        }),
        "{:?}",
        kumano.abilities
    );

    let slime = read(
        "Name:SlimeDevour\nManaCost:2 G\nTypes:Creature Ooze\nPT:1/1\n\
         R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
         ValidLKI$ Creature.OppCtrl | ReplaceWith$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Battlefield | Destination$ Exile | SubAbility$ P\n\
         SVar:P:DB$ PutCounter | CounterType$ P1P1 | CounterNum$ X | Defined$ Self\n\
         SVar:X:ReplacedCardLKI$CardPower",
    );
    assert_eq!(
        slime.abilities,
        [
            "AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyardWithRider { \
          filter: &Filter::CREATURE, origin: Some(ZoneRef::Battlefield), owner: None, \
          controller_lki: Some(PlayerRel::EachOpponent), damaged_by: DamagedByScope::Any, \
          link_to_source: false, rider: GraveyardExileRider::PowerCountersOnSource(CounterKind::P1P1) })"
        ]
    );

    let hit_exile = read(
        "Name:HitTracker\nManaCost:3 B\nTypes:Creature Rogue\nPT:3/4\n\
         R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
         ValidLKI$ Creature.OppCtrl | ReplaceWith$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ Put\n\
         SVar:Put:DB$ PutCounter | Defined$ Remembered | CounterType$ HIT | SubAbility$ Clr\n\
         SVar:Clr:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        hit_exile.abilities.iter().any(|a| {
            a.contains("ReplacementRule::ExileInsteadOfGraveyardWithRider")
                && a.contains(
                    "GraveyardExileRider::CountersOnExiled { kind: counters::HIT, count: 1 }",
                )
        }),
        "{:?}",
        hit_exile.abilities
    );
}

#[test]
fn wave28_token_exile_riders_and_moved_refusals() {
    let mut tok_cats = cats();
    tok_cats.creature.push("Zombie".into());
    tok_cats.creature.push("Saproling".into());
    tok_cats.normalize();
    let tok_lookup = TokenLookup::held(&[
        (
            "b_2_2_zombie",
            "Name:Zombie\nTypes:Creature Zombie\nColors:black\nPT:2/2",
        ),
        (
            "g_1_1_saproling",
            "Name:Saproling\nTypes:Creature Saproling\nColors:green\nPT:1/1",
        ),
    ]);
    let kalitas = transcode(
        &parse(
            "Name:VampLord\nManaCost:2 B B\nTypes:Creature Vampire\nPT:3/4\n\
             R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
             ValidLKI$ Creature.!token+OppCtrl | ReplaceWith$ Ex\n\
             SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | SubAbility$ Tok | Defined$ ReplacedCard\n\
             SVar:Tok:DB$ Token | TokenScript$ b_2_2_zombie | TokenOwner$ You",
        ),
        &tok_cats,
        Some(&tok_lookup),
    )
    .expect("token exile rider");
    assert!(
        kalitas.abilities.iter().any(|a| {
            a.contains("ReplacementRule::ExileInsteadOfGraveyardWithRider")
                && a.contains("GraveyardExileRider::CreateToken { token: &generated_tokens::")
        }),
        "{:?}",
        kalitas.abilities
    );

    let immediate_tok = transcode(
        &parse(
            "Name:TreeWarden\nManaCost:2 B G\nTypes:Creature Treefolk\nPT:3/4\n\
             R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
             ValidLKI$ Card.Creature+OppCtrl | ReplaceWith$ Ex\n\
             SVar:Ex:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Exile | \
             Defined$ ReplacedCard | SubAbility$ Imm\n\
             SVar:Imm:DB$ ImmediateTrigger | Execute$ TrigTok | TriggerDescription$ Create a token.\n\
             SVar:TrigTok:DB$ Token | TokenScript$ g_1_1_saproling | TokenOwner$ You",
        ),
        &tok_cats,
        Some(&tok_lookup),
    )
    .expect("immediate token exile rider");
    assert!(
        immediate_tok.abilities.iter().any(|a| {
            a.contains("ReplacementRule::ExileInsteadOfGraveyardWithRider")
                && a.contains("GraveyardExileRider::CreateToken { token: &generated_tokens::")
        }),
        "{:?}",
        immediate_tok.abilities
    );

    // Paid ImmediateTrigger (`AB$ Token | Cost$ 2`) stays refused even with tokens loaded.
    assert!(
        transcode(
            &parse(
                "Name:PaidExileTok\nManaCost:B\nTypes:Creature Vampire\nPT:1/1\n\
                 R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
                 ValidLKI$ Card.Creature+!token+OppCtrl | ReplaceWith$ Ex\n\
                 SVar:Ex:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Exile | \
                 Defined$ ReplacedCard | SubAbility$ Imm\n\
                 SVar:Imm:DB$ ImmediateTrigger | Execute$ TrigTok\n\
                 SVar:TrigTok:AB$ Token | Cost$ 2 | TokenScript$ g_1_1_saproling | TokenOwner$ You",
            ),
            &tok_cats,
            Some(&tok_lookup),
        )
        .is_none()
    );

    // Honest refusals for unsupported Moved shapes.
    for bad in [
        // Opponent-played EnterTapped with ValidCause$ cannot become unconditional EnterTapped.
        "Name:BadPlayedTapped\nManaCost:2 R\nTypes:Enchantment\n\
         R:Event$ Moved | ValidCard$ Creature | ValidCause$ LandAbility.OppCtrl,Spell.wasCast+Permanent+CastSa Spell.OppCtrl | \
         Destination$ Battlefield | ReplaceWith$ T | ReplacementResult$ Updated | ActiveZones$ Battlefield\n\
         SVar:T:DB$ Tap | ETB$ True | Defined$ ReplacedCard",
        // Unregistered custom counter (`UNASSIGNED_XYZ`).
        "Name:BadUnknownCounter\nManaCost:4 B R G\nTypes:Creature Dragon\nPT:7/7\n\
         R:Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield | Destination$ Graveyard | \
         ValidCard$ Card.Self | ReplaceWith$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Defined$ ReplacedCard | \
         WithCountersType$ UNASSIGNED_XYZ | WithCountersAmount$ 3",
        // Library discard-to-top with Shuffle$ True must not lower as MayDiscardToLibraryTop.
        "Name:BadDiscardShuffle\nManaCost:1\nTypes:Artifact\n\
         R:Event$ Moved | ActiveZones$ Battlefield | ValidCard$ Card.YouCtrl | Discard$ True | \
         EffectOnly$ True | ReplaceWith$ ToLib | Optional$ True\n\
         SVar:ToLib:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Library | \
         Shuffle$ True | Defined$ ReplacedCard",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn survival_uses_the_last_tapped_state() {
    let body = read(
        "Name:Fixture\nManaCost:2 G\nTypes:Creature Bear\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Main | PhaseCount$ 2 | ValidPlayer$ You | PresentDefined$ Self | IsPresent$ Card.tapped | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 2\n\
         Oracle:Survival — At the beginning of your second main phase, if this creature is tapped, you gain 2 life.",
    );
    assert!(body.abilities[0].contains("Condition::SourceMatches(&Filter::Tapped)"));
}
