//! Scriptgen tests for `Trigger::DiesOrExiled` (`Destination$ Graveyard,Exile`)
//! and `PeekRestDest::Hand` (`Dig | DestinationZone2$ Hand`, including
//! `RememberChanged$ True` -> `AlterAttribute(Plotted)`).

use super::*;

#[test]
fn changes_zone_graveyard_or_exile_emits_dies_or_exiled() {
    let self_or_art = read(
        "Name:ExileWatcher\nManaCost:1 B\nTypes:Artifact Creature Construct\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | ValidCard$ Card.Self,Artifact.YouCtrl+Other+!token | Execute$ TrigDrain\n\
         SVar:TrigDrain:DB$ LoseLife | ValidTgts$ Opponent | LifeAmount$ 1 | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | Defined$ You | LifeAmount$ 1",
    );
    assert_eq!(self_or_art.abilities.len(), 1);
    assert!(
        self_or_art.abilities[0].contains("Trigger::DiesOrExiled("),
        "{}",
        self_or_art.abilities[0]
    );

    let reversed_dest = read(
        "Name:ReversedWatcher\nManaCost:4 B\nTypes:Creature Horror\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Exile,Graveyard | ValidCard$ Artifact | Execute$ TrigGrow\n\
         SVar:TrigGrow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 2",
    );
    assert_eq!(reversed_dest.abilities.len(), 1);
    assert!(
        reversed_dest.abilities[0].contains("Trigger::DiesOrExiled("),
        "{}",
        reversed_dest.abilities[0]
    );

    let power_gate = read(
        "Name:PowerGateKnight\nManaCost:W B\nTypes:Creature Knight\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | ValidCard$ Card.Self+powerGE4 | TriggerZones$ Battlefield | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | TargetMin$ 0 | TargetMax$ 1 | ValidTgts$ Permanent.nonLand",
    );
    assert_eq!(power_gate.abilities.len(), 1);
    assert!(
        power_gate.abilities[0].contains("Trigger::DiesOrExiled("),
        "{}",
        power_gate.abilities[0]
    );
    assert!(
        power_gate.statics.contains("PowerAtLeast(4)"),
        "{:?}",
        power_gate.statics
    );

    let attached_aura = read(
        "Name:GhostAura\nManaCost:B\nTypes:Enchantment Aura\n\
         K:Enchant:Creature.YouCtrl\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | ValidCard$ Card.AttachedBy | Execute$ TrigReturn\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Destination$ Battlefield | GainControl$ True",
    );
    assert_eq!(attached_aura.abilities.len(), 2);
    assert!(
        attached_aura
            .abilities
            .iter()
            .any(|a| a.contains("Trigger::DiesOrExiled(") && a.contains("MoveAndModify")),
        "{:?}",
        attached_aura.abilities
    );
}

#[test]
fn dig_exile_plot_rest_hand_emits_peek_and_reveal_with_plot_followup() {
    let plot_dig = read(
        "Name:LuckyPlot\nManaCost:3 G U\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Card.nonLand | ChangeValidDesc$ nonland | DestinationZone$ Exile | DestinationZone2$ Hand | RememberChanged$ True | SubAbility$ DBPlot\n\
         SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(plot_dig.abilities.len(), 1);
    let ab = &plot_dig.abilities[0];
    assert!(ab.contains("Effect::PeekAndReveal"), "{ab}");
    assert!(ab.contains("picked: PeekPickDest::Exile"), "{ab}");
    assert!(ab.contains("rest: PeekRestDest::Hand"), "{ab}");
    assert!(
        ab.contains("if_picked: &[Effect::Plot { target: TargetSpec::EventObject }]"),
        "{ab}"
    );
}

#[test]
fn dig_battlefield_rest_hand_emits_peek_rest_dest_hand() {
    let any_perm = read(
        "Name:UltimatumDig\nManaCost:G G U U U R R\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 5 | ChangeNum$ Any | ChangeValid$ Permanent | DestinationZone$ Battlefield | DestinationZone2$ Hand | SubAbility$ DBExile\n\
         SVar:DBExile:DB$ ChangeZone | Origin$ Stack | Destination$ Exile",
    );
    assert_eq!(any_perm.abilities.len(), 1);
    let ab = &any_perm.abilities[0];
    assert!(ab.contains("Effect::PeekAndReveal"), "{ab}");
    assert!(
        ab.contains("picked: PeekPickDest::Battlefield { tapped: false }"),
        "{ab}"
    );
    assert!(ab.contains("rest: PeekRestDest::Hand"), "{ab}");

    let all_lands = read(
        "Name:LandDigWalker\nManaCost:4 G G\nTypes:Legendary Planeswalker Test\nLoyalty:5\n\
         A:AB$ Dig | Cost$ SubCounter<4/LOYALTY> | Planeswalker$ True | DigNum$ 2 | Reveal$ True | ChangeNum$ All | ChangeValid$ Land | DestinationZone$ Battlefield | DestinationZone2$ Hand",
    );
    assert_eq!(all_lands.abilities.len(), 1);
    let ab = &all_lands.abilities[0];
    assert!(ab.contains("Effect::PeekAndReveal"), "{ab}");
    assert!(ab.contains("reveal_all: true"), "{ab}");
    assert!(ab.contains("min_pick: u8::MAX, max_pick: u8::MAX"), "{ab}");
    assert!(ab.contains("rest: PeekRestDest::Hand"), "{ab}");
}

#[test]
fn dig_rest_hand_refuses_unsound_shapes() {
    assert!(
        refused(
            "Name:BadRandomHand\nManaCost:2 U\nTypes:Sorcery\n\
             A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Card.nonLand | DestinationZone$ Exile | DestinationZone2$ Hand | RestRandomOrder$ True | RememberChanged$ True | SubAbility$ DBPlot\n\
             SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted"
        ),
        "RestRandomOrder$ True with DestinationZone2$ Hand must be refused"
    );
    assert!(
        refused(
            "Name:BadNonPlotAttr\nManaCost:2 U\nTypes:Sorcery\n\
             A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Card.nonLand | DestinationZone$ Exile | DestinationZone2$ Hand | RememberChanged$ True | SubAbility$ DBAttr\n\
             SVar:DBAttr:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Monstrous"
        ),
        "unsupported AlterAttribute attribute must be refused"
    );
}
