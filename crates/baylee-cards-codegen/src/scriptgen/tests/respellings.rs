//! Upstream respelled scripts the pool had read (Card-Forge, November 2026),
//! and the reader reads the new spelling as it read the old one. Each test
//! reads both spellings and holds them to the same output, or names what the
//! new one adds.

use super::*;

/// Both spellings of one card, read in full; their abilities must agree.
fn reads_alike(label: &str, old: &str, new: &str) -> CardBody {
    let parse_both = |text: &str| {
        let parsed = parse(text);
        transcode(&parsed, &cats(), Some(&tokens())).unwrap_or_else(|| {
            panic!(
                "{label} refused: {:?}",
                refusal_reason(&parsed, &cats(), Some(&tokens()))
            )
        })
    };
    let (before, after) = (parse_both(old), parse_both(new));
    assert_eq!(before.abilities, after.abilities, "{label}");
    assert_eq!(before.statics, after.statics, "{label}");
    after
}

/// `AIPermanentSacPreference$` says which permanent the reference's own AI
/// gives up first (Braids, Arisen Nightmare). The player chooses; it is no
/// rule.
#[test]
fn an_ai_sacrifice_preference_changes_nothing() {
    let head = "Name:Sac Proxy\nManaCost:1 B\nTypes:Creature Goblin\nPT:2/2\n\
                T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigSac\n";
    reads_alike(
        "sacrifice",
        &format!(
            "{head}SVar:TrigSac:DB$ Sacrifice | Optional$ True | SacValid$ Artifact,Creature | Amount$ 1"
        ),
        &format!(
            "{head}SVar:TrigSac:DB$ Sacrifice | Optional$ True | SacValid$ Artifact,Creature | Amount$ 1 | \
             AILogic$ ExceptSelf | AIPermanentSacPreference$ MatchingSacrificePayoff"
        ),
    );
}

/// "Target player returns a creature card from their graveyard to their
/// hand" (Obscura Confluence): `Chooser$ ThisTargetedPlayer` and
/// `OwnedBy ThisTargetedPlayer` are the targeted player, as `Targeted` and
/// `TargetedPlayerOwn` were.
#[test]
fn this_targeted_player_chooses_from_their_own_graveyard() {
    let line = |owner: &str, chooser: &str| {
        format!(
            "Name:Return Proxy\nManaCost:1 B\nTypes:Sorcery\n\
             A:SP$ ChangeZone | ValidTgts$ Player | Hidden$ True | Mandatory$ True | ChangeType$ Creature.{owner} | \
             ChangeTypeDesc$ creature | Chooser$ {chooser} | ChangeNum$ 1 | Origin$ Graveyard | Destination$ Hand\n\
             Oracle:Target player returns a creature card from their graveyard to their hand."
        )
    };
    let body = reads_alike(
        "graveyard return",
        &line("TargetedPlayerOwn", "Targeted"),
        &line("OwnedBy ThisTargetedPlayer", "ThisTargetedPlayer"),
    );
    assert!(
        body.abilities[0].contains("PlayerRel::Chosen"),
        "{}",
        body.abilities[0]
    );
}

/// "When this creature attacks, sacrifice it at the beginning of the next
/// end step" (Brackwater Elemental): `DB$ EndOfTurn | Defined$ Self |
/// AtEOT$ Sacrifice` is the `Pump` that only scheduled the sacrifice.
#[test]
fn an_end_of_turn_line_on_its_own_source_is_the_pump_it_replaced() {
    let card = |api: &str| {
        format!(
            "Name:Delay Proxy\nManaCost:2 U\nTypes:Creature Goblin\nPT:4/4\n\
             T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigDelay\n\
             SVar:TrigDelay:DB$ {api} | Defined$ Self | AtEOT$ Sacrifice"
        )
    };
    let body = reads_alike("end of turn", &card("Pump"), &card("EndOfTurn"));
    assert!(
        body.abilities[0].contains("Effect::AtNextEndStep { effects: &[Effect::SacrificeObject { target: TargetSpec::EventObject }] }"),
        "{}",
        body.abilities[0]
    );
}

/// "At the beginning of combat on each player's turn, you may tap two
/// untapped creatures you control. When you do, target creature that player
/// controls gets +2/+2" (Kitt Kanto, Mayhem Diva): the reflexive trigger
/// remembers `TriggeredPlayer`, and `ControlledBy DelayTriggerRemembered` is
/// that player, the active player, as `ActivePlayerCtrl` was.
#[test]
fn a_reflexive_trigger_remembering_the_phase_player_targets_the_active_players_creature() {
    let card = |remember: &str, valid: &str| {
        format!(
            "Name:Diva Proxy\nManaCost:1 R G W\nTypes:Creature Goblin\nPT:3/3\n\
             T:Mode$ Phase | Phase$ BeginCombat | Execute$ TrigImmediateTrig | TriggerZones$ Battlefield\n\
             SVar:TrigImmediateTrig:AB$ ImmediateTrigger | Cost$ tapXType<2/Creature> | {remember}Execute$ TrigPump\n\
             SVar:TrigPump:DB$ Pump | ValidTgts$ Creature.{valid} | NumAtt$ +2 | NumDef$ +2 | KW$ Trample"
        )
    };
    let body = reads_alike(
        "reflexive",
        &card("", "ActivePlayerCtrl"),
        &card(
            "RememberObjects$ TriggeredPlayer | ",
            "ControlledBy DelayTriggerRemembered",
        ),
    );
    assert!(
        body.statics.contains("Filter::ControlledByActivePlayer"),
        "{}",
        body.statics
    );
}

/// "Whenever a player attacks, if they aren't attacking you" (Mirkwood
/// Trapper): the creatures attacking you that count are the attacking
/// player's, and the player who declared attackers is the active player (CR
/// 508.1). The old spelling counted every creature attacking you.
#[test]
fn the_attacking_player_of_an_attack_trigger_is_the_active_player() {
    let body = read(
        "Name:Trapper Proxy\nManaCost:1 G U\nTypes:Creature Goblin\nPT:1/4\n\
         T:Mode$ AttackersDeclared | Execute$ TrigDraw | IsPresent$ Creature.attackingYou+ControlledBy TriggeredAttackingPlayer | PresentCompare$ EQ0 | TriggerZones$ Battlefield\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        body.statics
            .contains("Filter::AttackingYou, Filter::ControlledByActivePlayer])"),
        "{}",
        body.statics
    );
}

/// The respellings stay where they were read: an `EndOfTurn` line that
/// grants a keyword is no bare pump, a reflexive trigger of another trigger
/// mode does not know whose turn "that player" names, and a phase
/// trigger's remembered player read as a player, not as a controller, is
/// refused as before.
#[test]
fn the_respellings_read_nothing_beyond_their_old_spelling() {
    assert!(refused(
        "Name:Delay Proxy\nManaCost:2 U\nTypes:Creature Goblin\nPT:4/4\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigDelay\n\
         SVar:TrigDelay:DB$ EndOfTurn | Defined$ Self | AtEOT$ Sacrifice | KW$ Haste"
    ));
    assert!(refused(
        "Name:Diva Proxy\nManaCost:1 R G W\nTypes:Creature Goblin\nPT:3/3\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigImmediateTrig\n\
         SVar:TrigImmediateTrig:AB$ ImmediateTrigger | Cost$ tapXType<2/Creature> | RememberObjects$ TriggeredPlayer | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Creature.ControlledBy DelayTriggerRemembered | NumAtt$ +2 | NumDef$ +2"
    ));
    assert!(refused(
        "Name:Diva Proxy\nManaCost:1 R G W\nTypes:Creature Goblin\nPT:3/3\n\
         T:Mode$ Phase | Phase$ BeginCombat | Execute$ TrigImmediateTrig | TriggerZones$ Battlefield\n\
         SVar:TrigImmediateTrig:AB$ ImmediateTrigger | Cost$ tapXType<2/Creature> | RememberObjects$ TriggeredPlayer | Execute$ TrigLose\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ DelayTriggerRemembered | LifeAmount$ 2"
    ));
    // A body that also reads the remembered player as a player keeps the
    // memory, and the trigger is refused as before.
    assert!(refused(
        "Name:Diva Proxy\nManaCost:1 R G W\nTypes:Creature Goblin\nPT:3/3\n\
         T:Mode$ Phase | Phase$ BeginCombat | Execute$ TrigImmediateTrig | TriggerZones$ Battlefield\n\
         SVar:TrigImmediateTrig:AB$ ImmediateTrigger | Cost$ tapXType<2/Creature> | RememberObjects$ TriggeredPlayer | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Creature.ControlledBy DelayTriggerRemembered | NumAtt$ +2 | NumDef$ +2 | SubAbility$ TrigLose\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ DelayTriggerRemembered | LifeAmount$ 2"
    ));
}

/// `ControlledBy ThisTargetedPlayer` reads as `TargetedPlayerCtrl` did.
#[test]
fn this_targeted_player_as_controller_reads_as_before() {
    let line = |owner: &str| {
        format!(
            "Name:Return Proxy\nManaCost:1 B\nTypes:Sorcery\n\
             A:SP$ ChangeZone | ValidTgts$ Player | Hidden$ True | Mandatory$ True | ChangeType$ Creature.{owner} | \
             ChangeTypeDesc$ creature | Chooser$ ThisTargetedPlayer | ChangeNum$ 1 | Origin$ Graveyard | Destination$ Hand\n\
             Oracle:Target player returns a creature card from their graveyard to their hand."
        )
    };
    reads_alike(
        "controller",
        &line("TargetedPlayerCtrl"),
        &line("ControlledBy ThisTargetedPlayer"),
    );
}

/// "Change the target of target spell" takes another legal target if there
/// is one (CR 115.7a): `Different$ True` says so since December 2026, and
/// `Effect::ChangeTarget` has always played it. On a line that only offers
/// new targets the word would mean something else, and is refused.
#[test]
fn a_changed_target_is_another_target() {
    let spell = |words: &str| {
        format!(
            "Name:Turn Proxy\nManaCost:3 R\nTypes:Instant\n\
             A:SP$ ChangeTargets | {words}TargetType$ Spell.singleTarget | ValidTgts$ Card"
        )
    };
    let body = reads_alike("any spell", &spell(""), &spell("Different$ True | "));
    assert!(body.abilities[0].contains("Effect::ChangeTarget { to: &Filter::Any }"));
    assert!(refused(&spell("Different$ True | Optional$ True | ")));
    assert!(refused(&spell("Different$ Sometimes | ")));

    let creature = |words: &str| {
        format!(
            "Name:Shift Proxy\nManaCost:1 U\nTypes:Instant\n\
             A:SP$ ChangeTargets | {words}TargetType$ Spell | ValidTgts$ Spell | \
             ConditionTargetValidTargeting$ Creature.inZoneBattlefield | \
             ConditionTargetsSingleTarget$ True | TargetRestriction$ Creature.Other"
        )
    };
    let body = reads_alike(
        "to a creature",
        &creature(""),
        &creature("Different$ True | "),
    );
    assert!(body.abilities[0].contains("Effect::ChangeOneTarget {"));
}

/// The creature tapped as the cost is called `TappedCards` now.
#[test]
fn the_power_of_the_creature_tapped_for_the_cost() {
    let card = |tapped: &str| {
        format!(
            "Name:Haul Proxy\nManaCost:4\nTypes:Artifact Creature Golem\nPT:0/3\n\
             A:AB$ Pump | Cost$ tapXType<1/Creature> | NumAtt$ +X\nSVar:X:{tapped}$CardPower"
        )
    };
    let body = reads_alike("tapped", &card("Tapped"), &card("TappedCards"));
    assert!(body.abilities[0].contains("Amount::TappedPower"));
}

/// Damage to a creature and to its controller, where the second line names
/// the target of the first as its parent's.
#[test]
fn damage_to_the_controller_of_the_parents_target() {
    let card = |who: &str| {
        format!(
            "Name:Splash Proxy\nManaCost:1 R\nTypes:Instant\n\
             A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 1 | DamageMap$ True | SubAbility$ Both\n\
             SVar:Both:DB$ DealDamage | NumDmg$ 2 | Defined$ {who} | SubAbility$ Deal\n\
             SVar:Deal:DB$ DamageResolve\n\
             Oracle:Splash Proxy deals 1 damage to target creature and 2 damage to that creature's controller."
        )
    };
    let body = reads_alike(
        "controller",
        &card("TargetedController"),
        &card("ParentTargetedController"),
    );
    assert!(body.abilities[0].contains("Effect::DamagePermanentAndController {"));
}

/// "If you search your library this way, shuffle" after a search that may be
/// repeated: the script remembers who searched, not what was found, so a
/// search that found nothing shuffles too. The shuffle read before had no
/// condition either, as both stand behind "you may".
#[test]
fn a_repeated_search_shuffles_for_who_searched() {
    let card = |remembers: &str, shuffle: &str| {
        format!(
            "Name:Scout Proxy\nManaCost:2 W\nTypes:Creature Goblin\nPT:3/3\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | \
             CheckSVar$ X | SVarCompare$ GTY | OptionalDecider$ You | Execute$ First\n\
             SVar:First:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Forest | \
             ChangeNum$ 1 | {remembers}$ True | Tapped$ True | NoShuffle$ True | SubAbility$ Again\n\
             SVar:Again:DB$ ChangeZone | Optional$ True | Origin$ Library | Destination$ Battlefield | \
             ConditionCheckSVar$ X | ConditionSVarCompare$ GTY | ChangeType$ Land.Forest | ChangeNum$ 1 | \
             {remembers}$ True | Tapped$ True | NoShuffle$ True | SubAbility$ Mix\n\
             SVar:Mix:DB$ Shuffle | {shuffle} | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True\n\
             SVar:X:PlayerCountOpponents$HighestValid Land.YouCtrl\nSVar:Y:Count$Valid Land.YouCtrl"
        )
    };
    let found = "Defined$ You | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1";
    let body = reads_alike(
        "repeated search",
        &card("RememberChanged", found),
        &card("RememberSearcher", "Defined$ Player.IsRemembered"),
    );
    assert!(body.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::You }"));
    assert!(refused(&card("RememberSearcher", "Defined$ You")));
}
