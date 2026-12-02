use super::*;

#[test]
fn w1w2_death_match_chaos_panoptic_reborn_garruk() {
    let death = read(
        "Name:TriggerPumpProxy\nManaCost:3 B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature | \
         TriggerZones$ Battlefield | Execute$ TrigPump | OptionalDecider$ TriggeredCardController\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Creature | NumAtt$ -3 | NumDef$ -3 | IsCurse$ True | \
         TargetingPlayer$ TriggeredCardController",
    );
    assert!(
        death.abilities[0].contains("Effect::PumpTarget {")
            && !death.abilities[0].contains("PumpTargetSlot"),
        "{}",
        death.abilities[0]
    );

    let no_block = read(
        "Name:NoBlockRuleProxy\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Effect | StaticAbilities$ KWPump\n\
         SVar:KWPump:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ Creature | \
         AddHiddenKeyword$ CARDNAME can't block.\n\
         Oracle:Creatures can't block this turn.",
    );
    assert!(
        no_block.abilities[0].contains("Modifier::CantBlock(&Filter::Any)")
            && !no_block.abilities[0].contains("KeywordSet::CANT_BLOCK"),
        "{}",
        no_block.abilities[0]
    );

    let mirror = read(
        "Name:MayImprintProxy\nManaCost:5\nTypes:Artifact\n\
         A:AB$ ChangeZone | Cost$ X T | Imprint$ True | Origin$ Hand | Destination$ Exile | \
         ChangeType$ Instant.cmcEQX,Sorcery.cmcEQX | ChangeNum$ 1\n\
         SVar:X:Count$xPaid\n\
         Oracle:{X}, {T}: You may exile an instant or sorcery card with mana value X from your hand.",
    );
    assert!(
        mirror.abilities[0].contains("Effect::MayDo {"),
        "{}",
        mirror.abilities[0]
    );

    let reborn = read(
        "Name:RebornProxy\nManaCost:2 W\nTypes:Creature Human\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddTrigger$ TrigReturn | Condition$ Threshold\n\
         SVar:TrigReturn:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Battlefield | \
         Destination$ Graveyard | Execute$ DBRet | Secondary$ True\n\
         SVar:DBRet:AB$ ChangeZone | Cost$ W W | Defined$ TriggeredNewCardLKICopy | \
         Origin$ Graveyard | Destination$ Battlefield\n\
         Oracle:When RebornProxy dies, you may pay {W}{W}. If you do, return RebornProxy to the battlefield under your control.",
    );
    assert!(
        reborn
            .statics
            .contains("Effect::reanimate(TargetSpec::EventObject)")
            || reborn.statics.contains("owner_control: false"),
        "{}",
        reborn.statics
    );

    let sac_search = read(
        "Name:MandatorySacSearchProxy\nManaCost:no cost\nTypes:Legendary Planeswalker Test\nLoyalty:0\n\
         A:AB$ ChangeZone | Cost$ SubCounter<1/LOYALTY> | UnlessCost$ Sac<1/Creature> | \
         UnlessSwitched$ True | UnlessPayer$ You | Origin$ Library | Destination$ Hand | \
         ChangeType$ Creature | ChangeNum$ 1 | Planeswalker$ True\n\
         Oracle:[-1]: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle.",
    );
    assert!(
        sac_search.abilities[0].contains(
            "Effect::SacrificeAndIf { filter: &Filter::YOUR_CREATURE, check: &Filter::Any"
        ),
        "{}",
        sac_search.abilities[0]
    );

    let may_sac_search = read(
        "Name:OptionalSacSearchProxy\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Draw | UnlessCost$ Sac<1/Creature> | UnlessSwitched$ True | UnlessPayer$ You | NumCards$ 2\n\
         Oracle:You may sacrifice a creature. If you do, draw two cards.",
    );
    assert!(
        may_sac_search.abilities[0].contains("Effect::PlayerMayPayCostThen {"),
        "{}",
        may_sac_search.abilities[0]
    );
}

#[test]
fn w1w2_processor_advocate_ichorid_piper_cleansing_mogg() {
    let processor = read_with_tokens(
        "Name:PayLifeTokenProxy\nManaCost:4\nTypes:Artifact\n\
         R:Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | \
         ReplaceWith$ PayLife | ReplacementResult$ Updated\n\
         SVar:PayLife:AB$ StoreSVar | Cost$ Mandatory PayLife<X> | SVar$ LifePaidOnETB | \
         Type$ Calculate | Expression$ X\n\
         A:AB$ Token | Cost$ 4 T | TokenScript$ r_1_1_goblin | TokenOwner$ You | \
         TokenPower$ LifePaidOnETB | TokenToughness$ LifePaidOnETB\n\
         SVar:X:Count$xPaid\n\
         SVar:LifePaidOnETB:Number$0",
    );
    assert!(
        processor.abilities[0].contains("power: Amount::EntrySacrifices")
            && processor.abilities[0].contains("toughness: Amount::EntrySacrifices"),
        "{}",
        processor.abilities[0]
    );

    let advocate = read(
        "Name:AdvocateProxy\nManaCost:2 G\nTypes:Creature Druid\nPT:2/3\n\
         A:AB$ ChangeZone | Cost$ T | ValidTgts$ Card.OppOwn | TargetMin$ 2 | TargetMax$ 2 | \
         Origin$ Graveyard | Destination$ Hand | SubAbility$ DBDestroy\n\
         SVar:DBDestroy:DB$ Destroy | ValidTgts$ Artifact,Enchantment\n\
         Oracle:{T}: Return two target cards from an opponent's graveyard to their hand. Destroy target artifact or enchantment.",
    );
    assert!(
        advocate.abilities[0].contains(".with_constraint(TargetConstraint::SameController)"),
        "{}",
        advocate.abilities[0]
    );

    let ichorid = read(
        "Name:GraveUpkeepProxy\nManaCost:3 B\nTypes:Creature Horror\nPT:3/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | OptionalDecider$ You | \
         TriggerZones$ Graveyard | Execute$ TrigRet\n\
         SVar:TrigRet:AB$ ChangeZone | Cost$ ExileFromGrave<1/Creature.Black+Other> | \
         Origin$ Graveyard | Destination$ Battlefield\n\
         Oracle:At the beginning of your upkeep, if GraveUpkeepProxy is in your graveyard, you may exile a black creature card other than GraveUpkeepProxy from your graveyard. If you do, return GraveUpkeepProxy to the battlefield.",
    );
    assert!(
        ichorid.abilities[0]
            .contains("condition = Some(Condition::SourceInZone(ZoneRef::Graveyard))"),
        "{}",
        ichorid.abilities[0]
    );

    let piper = read(
        "Name:ShuffleYourGyProxy\nManaCost:G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Library | TargetMin$ 0 | TargetMax$ X | \
         Shuffle$ True | ValidTgts$ Creature.YouCtrl\n\
         SVar:X:Count$ValidGraveyard Creature.YouOwn\n\
         Oracle:Shuffle any number of target creature cards from your graveyard into your library.",
    );
    assert!(
        piper.abilities[0].contains("Effect::ShuffleTargetsIntoYourLibrary"),
        "{}",
        piper.abilities[0]
    );

    let cleansing = read(
        "Name:CleansingProxy\nManaCost:1 W W\nTypes:Sorcery\n\
         A:SP$ Branch | BranchConditionSVar$ X | BranchConditionSVarCompare$ GE7 | \
         TrueSubAbility$ Thresh | FalseSubAbility$ Plain\n\
         SVar:Plain:DB$ DestroyAll | ValidCards$ Enchantment\n\
         SVar:Thresh:DB$ DestroyAll | ValidCards$ Enchantment | SubAbility$ ThreshRet | RememberDestroyed$ True\n\
         SVar:ThreshRet:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered+YouCtrl | Origin$ Graveyard | Destination$ Battlefield | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$ValidGraveyard Card.YouCtrl\n\
         Oracle:Destroy all enchantments. Threshold — If there are seven or more cards in your graveyard, instead destroy all enchantments, then return all cards in your graveyard destroyed this way to the battlefield.",
    );
    assert!(
        cleansing.abilities[0].contains("Filter::OwnedByYou")
            && !cleansing.abilities[0].contains("Filter::ControlledByYou")
            && !cleansing.statics.contains("Filter::ControlledByYou"),
        "abilities: {:?}\nstatics: {}",
        cleansing.abilities,
        cleansing.statics
    );

    let mogg = read_with_tokens(
        "Name:DiedThisWayProxy\nManaCost:3 R R\nTypes:Sorcery\n\
         A:SP$ DestroyAll | ValidTgts$ Player | ValidCards$ Creature | RememberDestroyed$ True | \
         SubAbility$ DBTok\n\
         SVar:DBTok:DB$ Token | TokenAmount$ X | TokenScript$ r_1_1_goblin | TokenOwner$ Targeted\n\
         SVar:X:Remembered$Amount/Twice\n\
         Oracle:Destroy all creatures target player controls. For each creature that died this way, that player creates two 1/1 red Goblin creature tokens.",
    );
    assert!(
        mogg.abilities[0].contains("ThisWay::Died(&Filter::CREATURE)"),
        "{}",
        mogg.abilities[0]
    );
}

#[test]
fn w1w2_igg_merieke_eye() {
    let igg = read(
        "Name:SymReturnProxy\nManaCost:2 B B\nTypes:Sorcery\n\
         A:SP$ Discard | Mode$ Hand | Defined$ Player | SubAbility$ DBExile\n\
         SVar:DBExile:DB$ ChangeZone | Origin$ Stack | Destination$ Exile | SubAbility$ DBGy\n\
         SVar:DBGy:DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | ChangeNum$ 3 | \
         ChangeType$ Card | DefinedPlayer$ Player | Hidden$ True\n\
         Oracle:Exile SymReturnProxy. Each player discards their hand, then returns up to three cards from their graveyard to their hand.",
    );
    let spell = &igg.abilities[0];
    let exile_idx = spell.find("Effect::ExileSource").expect("ExileSource");
    let discard_idx = spell.find("Effect::DiscardHand").expect("DiscardHand");
    assert!(exile_idx < discard_idx, "{spell}");
    assert!(
        spell.contains("Effect::RepeatEach { domain: RepeatDomain::EachPlayer, effects: &[Effect::ChooseCard { chooser: PlayerRel::EventPlayer, zone: ChooseZone::Graveyard(PlayerRel::EventPlayer)"),
        "{spell}"
    );

    let merieke = read(
        "Name:ControlLtbUntapProxy\nManaCost:W U B\nTypes:Legendary Creature Human\nPT:1/1\n\
         A:AB$ GainControl | Cost$ T | ValidTgts$ Creature | LoseControl$ LeavesPlay,LoseControl | \
         SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | RememberObjects$ ParentTarget | ExileOnMoved$ Battlefield | \
         Triggers$ LeavesPlay,Untap | Duration$ Permanent | ConditionPresent$ Card.StrictlySelf\n\
         SVar:LeavesPlay:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | \
         ValidCard$ Card.EffectSource | OneOff$ True | Execute$ DBDestroy\n\
         SVar:Untap:Mode$ Untaps | ValidCard$ Card.EffectSource | Execute$ DBDestroy | \
         Secondary$ True | OneOff$ True\n\
         SVar:DBDestroy:DB$ Destroy | Defined$ RememberedLKI | NoRegen$ True",
    );
    assert!(
        merieke.abilities[0].contains("DelayedObservation::LeavesBattlefieldOrUntaps")
            && merieke.abilities[0].contains("remember: TriggerRemember::FirstTarget"),
        "{}",
        merieke.abilities[0]
    );

    let eye = read(
        "Name:DigRevealProxy\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Dig | Cost$ 3 T Sac<1/Creature> | DigNum$ X | ChangeNum$ 1 | DestinationZone2$ Exile\n\
         SVar:X:Sacrificed$CardPower\n\
         Oracle:{3}, {T}, Sacrifice a creature: Reveal a number of cards from the top of your library equal to the sacrificed creature's power. Put one into your hand and exile the rest.",
    );
    assert!(
        eye.abilities[0].contains("reveal_all: true"),
        "{}",
        eye.abilities[0]
    );
}

#[test]
fn w1w2_common_trade_balance_monkey() {
    let common = read(
        "Name:CommonColorProxy\nManaCost:2 W\nTypes:Enchantment\n\
         S:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ Creature.nonArtifact | \
         AddPower$ 2 | AddToughness$ 2 | CheckSVar$ X | SVarCompare$ EQY\n\
         SVar:X:Count$Valid Creature.nonArtifact+SharesColorWith MostProminentColor\n\
         SVar:Y:Count$Valid Creature.nonArtifact",
    );
    assert!(
        common.abilities[0].contains("Condition::AllMatchShareColor(&"),
        "{}",
        common.abilities[0]
    );

    let trade = read(
        "Name:TradeProxy\nManaCost:1 U U\nTypes:Sorcery\n\
         A:SP$ Draw | ValidTgts$ Opponent | NumCards$ 2 | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | NumCards$ 4 | Upto$ True | Defined$ You | SubAbility$ DBChoose\n\
         SVar:DBChoose:DB$ ChooseNumber | Defined$ Targeted | SubAbility$ DBRepeat\n\
         SVar:DBRepeat:DB$ Repeat | MaxRepeat$ X | RepeatSubAbility$ DBRepeatDraw\n\
         SVar:DBRepeatDraw:DB$ Draw | Defined$ Targeted | NumCards$ 2 | SubAbility$ DBSubDraw\n\
         SVar:DBSubDraw:DB$ Draw | Defined$ You | NumCards$ 4 | Upto$ True\n\
         SVar:X:Count$ChosenNumber",
    );
    assert!(
        trade.abilities[0].contains("Effect::RepeatProcessFor { decider: PlayerRel::Chosen,")
            && trade.abilities[0].contains("optional_before_first: false"),
        "{}",
        trade.abilities[0]
    );

    let mut land_cats = cats();
    land_cats.land.push("Plains".into());
    land_cats.land.push("Swamp".into());
    land_cats.normalize();
    let balance = transcode(
        &parse(
            "Name:SearchEachLandProxy\nManaCost:3 G\nTypes:Sorcery\n\
             A:SP$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Plains | \
             SubAbility$ DBIsland | Shuffle$ False\n\
             SVar:DBIsland:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | \
             ChangeType$ Island | SubAbility$ DBMountain | Shuffle$ False\n\
             SVar:DBMountain:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | \
             ChangeType$ Mountain | SubAbility$ DBSwamp | Shuffle$ False\n\
             SVar:DBSwamp:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | \
             ChangeType$ Swamp | SubAbility$ DBForest | Shuffle$ False\n\
             SVar:DBForest:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | \
             ChangeType$ Forest | SubAbility$ DBShuffle | Shuffle$ False\n\
             SVar:DBShuffle:DB$ Shuffle",
        ),
        &land_cats,
        None,
    )
    .expect("SearchEachLandProxy must read");
    assert!(
        balance.abilities[0].contains("Effect::SearchLibraryEach {"),
        "{}",
        balance.abilities[0]
    );

    let cage = read_with_tokens(
        "Name:UncondSacTriggerProxy\nManaCost:5\nTypes:Artifact\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature | \
         TriggerZones$ Battlefield | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | SubAbility$ DBToken | RememberSacrificed$ True\n\
         SVar:DBToken:DB$ Token | ConditionDefined$ Remembered | ConditionPresent$ Card.Self | \
         TokenAmount$ X | TokenScript$ r_1_1_goblin | TokenOwner$ You\n\
         SVar:X:TriggeredCard$CardManaCost\n\
         Oracle:When a creature enters, sacrifice this artifact and create X 1/1 red Goblin creature tokens, where X is that creature's mana value.",
    );
    assert!(
        cage.abilities[0].contains("Effect::SacrificeSelf,")
            && !cage.abilities[0].contains("Effect::SacrificeSelfThen"),
        "{}",
        cage.abilities[0]
    );
}
