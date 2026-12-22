//! Triggers about a number of attackers and about what a player casts or
//! activates, and what is done to what set one of them off
//! ([`super::super::lane_triggers`]).

use super::read;

fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// One creature with one trigger, and what it does.
fn does(event: &str, step: &str) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Do\n\
         SVar:Do:{step}"
    )
}

fn when(event: &str) -> String {
    does(event, "DB$ GainLife | Defined$ You | LifeAmount$ 5")
}

#[test]
fn a_number_of_attackers_names_whose_they_are_and_whom_they_attack() {
    says(
        &when(
            "AttackersDeclared | ValidAttackers$ Creature.attackingYou | ValidAttackersAmount$ GE2 | \
             AttackingPlayer$ Opponent | AttackedTarget$ You",
        ),
        &[
            "Trigger::AttackersNumber { attackers: &",
            "min: 2, max: None }",
        ],
    );
    says(
        &when(
            "AttackersDeclared | ValidAttackers$ Creature | ValidAttackersAmount$ EQ3 | \
             AttackingPlayer$ Player",
        ),
        &["min: 3, max: Some(3) }"],
    );
    says(
        &does(
            "AttackersDeclared | ValidAttackers$ Creature | ValidAttackersAmount$ GE2 | \
             AttackingPlayer$ Player.Other",
            "DB$ Draw | Defined$ TriggeredAttackingPlayer",
        ),
        &["Trigger::AttackersNumber {", "PlayerRel::EventPlayer"],
    );
    refused(&when(
        "AttackersDeclared | ValidAttackers$ Creature | ValidAttackersAmount$ GE2 | \
         AttackingPlayer$ Opponent | AttackedTarget$ Planeswalker.YouCtrl",
    ));
    refused(&when(
        "AttackersDeclared | ValidAttackers$ Creature | ValidAttackersAmount$ NE2 | \
         AttackingPlayer$ Opponent",
    ));
}

#[test]
fn a_loyalty_ability_is_heard_by_whose_it_is_and_by_what_was_paid() {
    says(
        &does(
            "AbilityCast | ValidSA$ Activated.Loyalty+OppCtrl",
            "DB$ DealDamage | Defined$ TriggeredActivator | NumDmg$ 1",
        ),
        &[
            "Trigger::LoyaltyAbilityActivated { filter: &Filter::Any, who: PlayerRel::EachOpponent }",
            "PlayerRel::EventPlayer",
        ],
    );
    says(
        &when(
            "AbilityCast | ValidActivatingPlayer$ You | \
             ValidSA$ Activated.Loyalty+CountersRemovedToPayGE2",
        ),
        &[
            "Trigger::LoyaltyCountersPaid { who: PlayerRel::You, filter: &Filter::Any, at_least: 2 }",
        ],
    );
    refused(&when(
        "AbilityCast | ValidActivatingPlayer$ You | ValidSA$ Activated.Loyalty+Ultimate",
    ));
}

#[test]
fn a_spell_cast_at_an_opponent_or_their_creature_names_both() {
    says(
        &when("SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Opponent,Creature.OppCtrl"),
        &[
            "Trigger::SpellCastAt { who: PlayerRel::You, spell: &Filter::Any, \
             player: Some(PlayerRel::EachOpponent), permanent: Some(&",
            "only: false }",
        ],
    );
    // What says it all without a new word keeps the old one.
    says(
        &when("SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Creature.YouCtrl"),
        &["Trigger::SpellCastTargeting {"],
    );
    refused(&when(
        "SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Opponent,Player.withMostLife",
    ));
    refused(&when(
        "SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Opponent,Card.inZoneGraveyard",
    ));
}

#[test]
fn those_permanents_are_what_the_spell_was_cast_at() {
    let cast = "SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | IsSingleTarget$ True | \
                TargetsValid$ Creature.inZoneBattlefield";
    says(
        &format!(
            "{}\nSVar:Up:DB$ Untap | Defined$ TriggeredSpellAbilityTargets | \
             ConditionPlayerTurn$ True | SubAbility$ Fast\n\
             SVar:Fast:DB$ Pump | Defined$ TriggeredSpellAbilityTargets | KW$ Haste",
            does(
                cast,
                "DB$ GainControl | Defined$ TriggeredSpellAbilityTargets | LoseControl$ EOT | \
                 SubAbility$ Up"
            )
        ),
        &[
            "Trigger::SpellCastAt {",
            "only: true }",
            "Effect::RepeatEachObject { zone: ZoneSel::Battlefield, filter: &Filter::Any, \
             only_found: true, then: &[Effect::GainControlEx { target: TargetSpec::EventObject, \
             to: PlayerRel::You, duration: Duration::UntilEndOfTurn",
            "Effect::IfCondition { condition: Condition::YourTurn, then: \
             &[Effect::WithEventObject(&[Effect::UntapTarget])], otherwise: &[] }",
            "keywords: KeywordSet::HASTE",
        ],
    );
    says(
        &does(
            cast,
            "DB$ CopyPermanent | Defined$ TriggeredSpellAbilityTargets | Choices$ Card | \
             NonLegendary$ True",
        ),
        &[
            "Effect::CreateTokenCopy { target: TargetSpec::EventObject",
            "CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)",
        ],
    );
    // One of them is somebody's choice.
    refused(&does(
        cast,
        "DB$ CopyPermanent | Defined$ TriggeredSpellAbilityTargets | Choices$ Permanent.YouCtrl",
    ));
    refused(&does(
        cast,
        "DB$ Pump | Defined$ TriggeredSpellAbilityTargets | NumAtt$ +X",
    ));
}

#[test]
fn the_triggering_spell_gets_new_targets() {
    says(
        &does(
            "SpellCast | TargetsValid$ Card.Self",
            "DB$ ChangeTargets | Defined$ TriggeredSpellAbility | Optional$ True",
        ),
        &["Effect::MayDo { effects: &[Effect::WithEventObject(&[Effect::ChooseNewTargets])] }"],
    );
    refused(&does(
        "SpellCast | TargetsValid$ Card.Self",
        "DB$ ChangeTargets | Defined$ TriggeredSpellAbility | RandomTarget$ True",
    ));
    refused(&does(
        "SpellCast | TargetsValid$ Card.Self",
        "DB$ ChangeTargets | Defined$ TriggeredSpellAbility",
    ));
}

#[test]
fn a_spell_or_an_ability_is_one_trigger() {
    says(
        &does(
            "SpellAbilityCast | ValidCard$ Card.Red | ValidSA$ Spell,Activated | \
             ValidActivatingPlayer$ Opponent",
            "DB$ LoseLife | Defined$ TriggeredActivator | LifeAmount$ 3",
        ),
        &[
            "Trigger::SpellOrAbility { who: PlayerRel::EachOpponent, spell: Some(&",
            "ability: Some(ActivatedUse { source: &",
            "loyalty: None, mana: None, with_x: false }) }",
            "PlayerRel::EventPlayer",
        ],
    );
    says(
        &when("SpellAbilityCast | ValidSA$ Spell.Instant,Activated.!ManaAbility"),
        &["mana: Some(false)"],
    );
    for more in [
        "ValidSA$ SpellAbility.!ManaAbility",
        "ValidSA$ Spell,Activated | IsSingleTarget$ True",
        "ValidSA$ Spell,Activated | HasXManaCost$ True",
        "ValidSA$ Spell.Instant,Activated | ValidCard$ Card.Red",
    ] {
        refused(&when(&format!("SpellAbilityCast | {more}")));
    }
}

#[test]
fn noncombat_damage_last_turn_is_asked_with_at_least_one_opponent() {
    let asked = |compare: &str| {
        format!(
            "{}\nSVar:Burnt:PlayerCountOpponents$HasPropertywasDealtNonCombatDamageLastTurn",
            when(&format!(
                "Phase | Phase$ Upkeep | CheckSVar$ Burnt{compare}"
            ))
        )
    };
    says(
        &asked(""),
        &["Some(Condition::NoncombatDamageLastTurn(PlayerRel::EachOpponent))"],
    );
    refused(&asked(" | SVarCompare$ GE2"));
}

#[test]
fn a_card_that_casts_itself_from_the_graveyard_may_bring_a_finality_counter() {
    let script = |zone: &str, counter: &str| {
        format!(
            "Name:Ledger Keeper\nManaCost:B\nTypes:Creature Goblin\nPT:2/1\n\
             S:Mode$ Continuous | Affected$ Card.Self | AffectedZone$ Graveyard | \
             EffectZone$ Graveyard | MayPlay$ True\n\
             T:Mode$ SpellCast | ValidCard$ Card | ValidSA$ Spell.MayPlaySource | Static$ True | \
             Execute$ Mark | TriggerZones$ {zone} | Secondary$ True\n\
             SVar:Mark:DB$ Effect | ReplacementEffects$ Enter | RememberObjects$ TriggeredCard\n\
             SVar:Enter:Event$ Moved | Origin$ Stack | Destination$ Battlefield | \
             ValidCard$ Card.IsRemembered | ReplaceWith$ Counter | ReplacementResult$ Updated\n\
             SVar:Counter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | \
             CounterType$ {counter} | CounterNum$ 1"
        )
    };
    says(
        &script("Stack", "FINALITY"),
        &["ZonePlayCastRider::EntryFinality"],
    );
    refused(&script("Stack", "P1P1"));
    refused(&script("Exile", "FINALITY"));
}
