//! Tier-3 Engine Rank #1 Slice A scriptgen tests:
//! unified resolution-scoped `CaptureAffected` event producers, player memory
//! (`PlayerRel::{RememberedPlayer, RememberedOwner}`), `Filter::BlockedByRemembered`,
//! and remembered follow-ups (`Attach`, `Debuff`, `TapAll`, `ChangeZone+AtEOT`,
//! `RememberedCard`, `ReplaceDyingDefined$ Remembered.Creature`).

use super::*;

#[test]
fn come_back_wrong_burn_from_within_and_cloudform_lower_cleanly() {
    let cbw = read(
        "Name:Come Back Wrong\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Creature | RememberDestroyed$ True | SubAbility$ DBReturn\n\
         SVar:DBReturn:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | Defined$ Remembered | GainControl$ True | AtEOT$ YourSacrifice | ConditionDefined$ Remembered | ConditionPresent$ Card.Creature | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:Destroy target creature. If a creature card is put into a graveyard this way, return it to the battlefield under your control. Sacrifice it at the beginning of your next end step.",
    );
    assert!(
        cbw.abilities[0].contains("Effect::CaptureAffected")
            && cbw.abilities[0].contains("Effect::MoveAndModify")
            && cbw.abilities[0].contains("Effect::RegisterDelayedTrigger")
            && cbw.abilities[0]
                .contains("Effect::SacrificeObject { target: TargetSpec::EventObject }")
            && (cbw.abilities[0].contains("Filter::NONTOKEN_CREATURE")
                || cbw.statics.contains("Filter::NONTOKEN_CREATURE")),
        "Come Back Wrong: {:?}\nstatics: {}",
        cbw.abilities,
        cbw.statics
    );

    let burn = read(
        "Name:Burn from Within\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X | RememberDamaged$ True | ReplaceDyingDefined$ Remembered.Creature | SubAbility$ DBDebuff\n\
         SVar:DBDebuff:DB$ Debuff | Defined$ Remembered.Creature | Keywords$ Indestructible | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$xPaid\n\
         Oracle:Burn from Within deals X damage to any target. If a creature is dealt damage this way, it loses indestructible until end of turn. If that creature would die this turn, exile it instead.",
    );
    assert!(
        burn.abilities[0].contains("Effect::CaptureAffected")
            && burn.abilities[0].contains("Effect::ExileIfDiesThisTurn")
            && burn.abilities[0].contains("Modifier::RemoveKeyword(KeywordSet::INDESTRUCTIBLE)"),
        "Burn from Within: {:?}",
        burn.abilities
    );

    let mut cats_with_aura = cats();
    cats_with_aura.enchantment.push("Aura".into());
    cats_with_aura.normalize();
    let cloudform = transcode(
        &parse(
            "Name:Cloudform\nManaCost:1 U U\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigManifest\n\
         SVar:TrigManifest:DB$ Manifest | RememberManifested$ True | SubAbility$ DBAnimate\n\
         SVar:DBAnimate:DB$ Animate | Types$ Aura | Keywords$ Enchant:Creature | Duration$ Permanent | SubAbility$ DBAttach\n\
         SVar:DBAttach:DB$ Attach | Defined$ Remembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         S:Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Creature | AddKeyword$ Flying & Hexproof",
        ),
        &cats_with_aura,
        None,
    )
    .expect("Cloudform should read in full");
    assert!(
        cloudform.abilities[0].contains("Effect::CaptureAffected")
            && cloudform.abilities[0].contains("Effect::ManifestTop")
            && cloudform.abilities[0].contains("Modifier::GrantEnchant")
            && cloudform.abilities[0].contains("Effect::AttachSelf"),
        "Cloudform: {:?}",
        cloudform.abilities
    );
}

#[test]
fn manifest_dread_remembered_card_pathway_arrows_and_marauding_raptor() {
    let gym = read(
        "Name:DreadBoost\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ ManifestDread | Amount$ 1 | RememberManifested$ True | SubAbility$ DBPutCounter\n\
         SVar:DBPutCounter:DB$ PutCounter | Defined$ RememberedCard | CounterType$ P1P1 | CounterNum$ 3 | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        gym.abilities[0].contains("Effect::CaptureAffected")
            && gym.abilities[0].contains("Effect::ManifestDread")
            && gym.abilities[0].contains("Filter::IsRemembered"),
        "ManifestDread: {:?}",
        gym.abilities
    );

    let arrows = read(
        "Name:ColorlessPing\nManaCost:1\nTypes:Artifact\n\
         A:AB$ DealDamage | Cost$ 2 T | ValidTgts$ Creature | NumDmg$ 1 | RememberDamaged$ True | SubAbility$ DBTap\n\
         SVar:DBTap:DB$ TapAll | ValidCards$ Creature.IsRemembered+Colorless | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        arrows.abilities[0].contains("Effect::CaptureAffected")
            && arrows.abilities[0].contains("Effect::TapAll")
            && arrows.statics.contains("Filter::IsRemembered")
            && arrows.statics.contains("Filter::IsColorless"),
        "Pathway Arrows shape: {:?}\n{}",
        arrows.abilities,
        arrows.statics
    );

    let raptor = read(
        "Name:RaptorProxy\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.Other+YouCtrl | TriggerZones$ Battlefield | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DealDamage | Defined$ TriggeredCardLKICopy | NumDmg$ 2 | RememberDamaged$ True | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | Defined$ Self | NumAtt$ +2 | ConditionDefined$ Remembered | ConditionPresent$ Creature.Goblin | ConditionCompare$ EQ1 | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        raptor.abilities[0].contains("Effect::CaptureAffected")
            && raptor.abilities[0].contains("Effect::ForEachRemembered"),
        "Marauding Raptor shape: {:?}",
        raptor.abilities
    );
}

#[test]
fn player_memory_choose_player_discarding_players_owner_and_blocked_by_remembered() {
    let choose_p = read(
        "Name:ChoosePlayerTap\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ ChoosePlayer | Defined$ You | Choices$ Opponent | RememberChosen$ True | SubAbility$ DBTap\n\
         SVar:DBTap:DB$ TapAll | ValidCards$ Creature.RememberedPlayerCtrl | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        choose_p.abilities[0].contains("Effect::CaptureAffected")
            && choose_p.abilities[0].contains("Effect::ChoosePlayerFrom")
            && (choose_p.abilities[0]
                .contains("Filter::ControlledBy(PlayerRel::RememberedPlayer)")
                || choose_p
                    .statics
                    .contains("Filter::ControlledBy(PlayerRel::RememberedPlayer)")),
        "ChoosePlayer: {:?}\n{}",
        choose_p.abilities,
        choose_p.statics
    );

    let disc_p = read(
        "Name:DiscardPlayerDamage\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ Discard | Defined$ Player | NumCards$ 1 | Mode$ TgtChoose | RememberDiscardingPlayers$ True | SubAbility$ DBLose\n\
         SVar:DBLose:DB$ LoseLife | Defined$ RememberedPlayer | LifeAmount$ 2 | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        disc_p.abilities[0].contains("Effect::CaptureAffected")
            && disc_p.abilities[0].contains("PlayerRel::RememberedPlayer"),
        "Discard RememberDiscardingPlayers: {:?}",
        disc_p.abilities
    );

    let owner_draw = read(
        "Name:DestroyOwnerDraws\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Creature | RememberDestroyed$ True | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | Defined$ RememberedOwner | NumCards$ 1 | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        owner_draw.abilities[0].contains("Effect::CaptureAffected")
            && owner_draw.abilities[0].contains("PlayerRel::RememberedOwner"),
        "RememberedOwner: {:?}",
        owner_draw.abilities
    );

    let blocked = read(
        "Name:BlockedByDestroyed\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Destroy | ValidTgts$ Creature | RememberDestroyed$ True | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ PumpAll | ValidCards$ Creature.BlockedByRemembered | KW$ Trample | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        blocked.abilities[0].contains("Effect::CaptureAffected")
            && (blocked.abilities[0].contains("Filter::BlockedByRemembered")
                || blocked.statics.contains("Filter::BlockedByRemembered")),
        "BlockedByRemembered: {:?}\n{}",
        blocked.abilities,
        blocked.statics
    );

    let tap_all = read(
        "Name:TapAllPing\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ TapAll | ValidCards$ Creature.OppCtrl+untapped | RememberTapped$ True | SubAbility$ DBDmg\n\
         SVar:DBDmg:DB$ DealDamage | Defined$ Opponent | NumDmg$ X | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount",
    );
    assert!(
        tap_all.abilities[0].contains("Effect::CaptureAffected")
            && tap_all.abilities[0].contains("Amount::RememberedCount"),
        "TapAll.RememberTapped: {:?}",
        tap_all.abilities
    );
}
