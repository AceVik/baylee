use super::*;

#[test]
fn wave30_top_recruit_and_spell_targeted_cmc() {
    assert!(is_supported_api("Recruit"));

    let etb = read(
        "Name:RecruitScout\nManaCost:1 W\nTypes:Creature\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigRec\n\
         SVar:TrigRec:DB$ Recruit",
    );
    assert!(
        etb.abilities[0]
            .contains("Effect::Recruit { token: &generated_tokens::HUMAN_SOLDIER_1_1_WHITE }"),
        "{}",
        etb.abilities[0]
    );

    let counter_recruit = read(
        "Name:CounterRecruit\nManaCost:1 U U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | SubAbility$ DBRec\n\
         SVar:DBRec:DB$ Recruit | ConditionCheckSVar$ X | ConditionSVarCompare$ LE2\n\
         SVar:X:SpellTargeted$CardManaCostLKI",
    );
    assert!(
        counter_recruit.abilities[0].contains("Effect::CounterTargetSpell")
            && counter_recruit.abilities[0].contains("Amount::TargetCmc")
            && counter_recruit.abilities[0].contains("AmountCmp::AtMost")
            && counter_recruit.abilities[0].contains("Effect::Recruit"),
        "{}",
        counter_recruit.abilities[0]
    );

    // Refusal guards: Recruit targeting or non-You Defined$, SpellTargeted outside spell target.
    for bad in [
        "Name:BadRecruitTgt\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ Recruit | ValidTgts$ Player",
        "Name:BadRecruitOpp\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ Recruit | Defined$ Opponent",
        "Name:BadSpellTargetCmc\nManaCost:U\nTypes:Sorcery\n\
         A:SP$ GainLife | Defined$ You | LifeAmount$ X\n\
         SVar:X:SpellTargeted$CardManaCostLKI",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave30_top_balance_and_exchange_life_and_nothing() {
    for api in ["Balance", "ExchangeLife", "Nothing"] {
        assert!(is_supported_api(api), "{api}");
    }

    let bal = read(
        "Name:EqualizerSpell\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ Balance | Valid$ Land | SubAbility$ BalHand\n\
         SVar:BalHand:DB$ Balance | Zone$ Hand | SubAbility$ BalCreatures\n\
         SVar:BalCreatures:DB$ Balance | Valid$ Creature",
    );
    assert!(
        bal.abilities[0].contains("Effect::EqualizePermanents { filter: &Filter::LAND }")
            && bal.abilities[0].contains("Effect::EqualizeHands")
            && bal.abilities[0]
                .contains("Effect::EqualizePermanents { filter: &Filter::CREATURE }"),
        "{}",
        bal.abilities[0]
    );

    let bal_perm = read(
        "Name:PermEqualizer\nManaCost:2 W W\nTypes:Sorcery\n\
         A:SP$ Balance | Valid$ Permanent | SubAbility$ BalHand\n\
         SVar:BalHand:DB$ Balance | Zone$ Hand",
    );
    assert!(
        bal_perm.abilities[0].contains("Effect::EqualizePermanents { filter: &Filter::Any }")
            && bal_perm.abilities[0].contains("Effect::EqualizeHands"),
        "{}",
        bal_perm.abilities[0]
    );

    let exch = read(
        "Name:LifeMirror\nManaCost:6\nTypes:Artifact\n\
         A:AB$ ExchangeLife | Cost$ T Sac<1/CARDNAME> | ValidTgts$ Opponent | ActivationPhases$ Upkeep | PlayerTurn$ True",
    );
    assert!(
        exch.abilities[0].contains("Effect::ExchangeLifeTotals { with: PlayerRel::Chosen }")
            && exch.abilities[0].contains("TargetSpec::AnyOpponent"),
        "{}",
        exch.abilities[0]
    );

    let noop_spell = read(
        "Name:CascadeEmpty\nManaCost:3 R\nTypes:Sorcery\n\
         K:Cascade\n\
         A:SP$ Nothing",
    );
    assert!(
        noop_spell
            .abilities
            .iter()
            .any(|a| a.contains("Effect::Sequence(&[])")),
        "{:?}",
        noop_spell.abilities
    );

    let noop_sub = read(
        "Name:DigWithProseSub\nManaCost:3 U\nTypes:Creature\nPT:2/2\n\
         A:AB$ Draw | Cost$ T | NumCards$ 1 | SubAbility$ DBDesc\n\
         SVar:DBDesc:DB$ Nothing",
    );
    assert!(
        noop_sub.abilities[0].contains("Effect::draw(1)"),
        "{}",
        noop_sub.abilities[0]
    );

    for bad in [
        "Name:BadBalZone\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ Balance | Zone$ Graveyard",
        "Name:BadBalTgt\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ Balance | Valid$ Land | ValidTgts$ Player",
        "Name:BadTwoPlayerExchange\nManaCost:6\nTypes:Artifact\n\
         A:AB$ ExchangeLife | Cost$ T | ValidTgts$ Player | TargetMin$ 2 | TargetMax$ 2",
        "Name:BadExchangeRemember\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ ExchangeLife | ValidTgts$ Opponent | RememberOwnLoss$ True",
        "Name:BadNothingDefined\nManaCost:1\nTypes:Sorcery\n\
         A:SP$ Nothing | Defined$ You",
        "Name:BadGenericChoiceNothing\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ GenericChoice | Defined$ You | Choices$ A,B\n\
         SVar:A:DB$ Draw | NumCards$ 1\n\
         SVar:B:DB$ Nothing",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave30_top_change_text_and_generic_choice() {
    assert!(is_supported_api("ChangeText"));

    let color_perm = read(
        "Name:ShiftColor\nManaCost:U\nTypes:Instant\n\
         A:SP$ ChangeText | ValidTgts$ Card | TgtZone$ Stack,Battlefield | Duration$ Permanent | ChangeColorWord$ Choose Choose",
    );
    assert!(
        color_perm.abilities[0].contains("Effect::ChangeTextWord { kind: TextWordKind::Color }")
            && color_perm.abilities[0].contains("TargetSpec::StackOrBattlefield(&Filter::Any)"),
        "{}",
        color_perm.abilities[0]
    );

    let land_perm = read(
        "Name:ShiftLand\nManaCost:U\nTypes:Instant\n\
         A:SP$ ChangeText | ValidTgts$ Card | TgtZone$ Stack,Battlefield | Duration$ Permanent | ChangeTypeWord$ ChooseBasicLandType ChooseBasicLandType",
    );
    assert!(
        land_perm.abilities[0]
            .contains("Effect::ChangeTextWord { kind: TextWordKind::BasicLandType }"),
        "{}",
        land_perm.abilities[0]
    );

    let choice_draw = read(
        "Name:ShiftEitherAndDraw\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ GenericChoice | ValidTgts$ Card | TgtZone$ Stack,Battlefield | Choices$ C1,C2 | Defined$ You\n\
         SVar:C1:DB$ ChangeText | Defined$ ParentTarget | ChangeColorWord$ Choose Choose | SubAbility$ DBDraw\n\
         SVar:C2:DB$ ChangeText | Defined$ ParentTarget | ChangeTypeWord$ ChooseBasicLandType ChooseBasicLandType | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw",
    );
    assert!(
        choice_draw.abilities[0].contains("Effect::ChooseOne { choices: &[")
            && choice_draw.abilities[0]
                .contains("Effect::ChangeTextWordThisTurn { kind: TextWordKind::Color }")
            && choice_draw.abilities[0]
                .contains("Effect::ChangeTextWordThisTurn { kind: TextWordKind::BasicLandType }")
            && choice_draw.abilities[0].contains("Effect::draw(1)"),
        "{}",
        choice_draw.abilities[0]
    );

    for bad in [
        "Name:BadCreatureTypeShift\nManaCost:U\nTypes:Instant\n\
         A:SP$ ChangeText | ValidTgts$ Card | TgtZone$ Stack,Battlefield | Duration$ Permanent | ChangeTypeWord$ ChooseCreatureType ChooseCreatureType | ForbiddenNewTypes$ Wall",
        "Name:BadFixedTypeShift\nManaCost:U\nTypes:Sorcery\n\
         A:SP$ ChangeText | ValidTgts$ Permanent | Duration$ Permanent | ChangeTypeWord$ ChooseCreatureType Goblin",
        "Name:BadMismatchedChoiceSubs\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ GenericChoice | ValidTgts$ Permanent | Choices$ C1,C2 | Defined$ You\n\
         SVar:C1:DB$ ChangeText | Defined$ ParentTarget | ChangeColorWord$ Choose Choose | SubAbility$ DBDraw\n\
         SVar:C2:DB$ ChangeText | Defined$ ParentTarget | ChangeTypeWord$ ChooseBasicLandType ChooseBasicLandType\n\
         SVar:DBDraw:DB$ Draw",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave30_top_targeted_player_damage_all_and_protection() {
    let sweep_opp = read(
        "Name:WindBolt\nManaCost:R G\nTypes:Instant\n\
         A:SP$ DamageAll | NumDmg$ 1 | ValidTgts$ Opponent | ValidCards$ Creature",
    );
    assert!(
        sweep_opp.abilities[0].contains("Effect::DealDamageEach { amount: Amount::Fixed(1)")
            && sweep_opp.abilities[0].contains("TargetSpec::AnyOpponent")
            && sweep_opp
                .statics
                .contains("Filter::ControlledBy(PlayerRel::Chosen)"),
        "{} / {}",
        sweep_opp.abilities[0],
        sweep_opp.statics
    );

    let sweep_combat = read(
        "Name:ArcherVolley\nManaCost:2 W W\nTypes:Creature\nPT:2/3\n\
         A:AB$ DamageAll | Cost$ T | ValidTgts$ Player | NumDmg$ 2 | ValidCards$ Creature.attacking,Creature.blocking",
    );
    assert!(
        sweep_combat.abilities[0].contains("Effect::DealDamageEach { amount: Amount::Fixed(2)")
            && sweep_combat
                .statics
                .contains("Filter::ControlledBy(PlayerRel::Chosen)"),
        "{} / {}",
        sweep_combat.abilities[0],
        sweep_combat.statics
    );

    let prot_art = read(
        "Name:ArtShield\nManaCost:G\nTypes:Instant\n\
         A:SP$ Protection | ValidTgts$ Creature | Gains$ Artifact",
    );
    assert!(
        prot_art.abilities[0].contains(
            "Effect::continuous(&Filter::This, Modifier::ProtectionFrom(&Filter::ARTIFACT), Duration::UntilEndOfTurn)"
        ),
        "{}",
        prot_art.abilities[0]
    );

    let prot_choice = read(
        "Name:ColorOrColorless\nManaCost:W\nTypes:Creature\nPT:1/2\n\
         A:AB$ Protection | Cost$ T | ValidTgts$ Creature.Other+YouCtrl | Gains$ Choice | Choices$ AnyColor,colorless",
    );
    assert!(
        prot_choice.abilities[0].contains("Effect::ChooseOne")
            && prot_choice.abilities[0].contains(
                "Effect::ProtectionFromChosenColor { duration: Duration::UntilEndOfTurn }"
            )
            && prot_choice.abilities[0].contains("Modifier::ProtectionFrom(&Filter::IsColorless)"),
        "{}",
        prot_choice.abilities[0]
    );

    for bad in [
        // Targeted DamageAll with ValidPlayers$ must stay refused (no simultaneous player+creature fusion on targeted resolution).
        "Name:BadTargetedPlayerAndCreatures\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ DamageAll | ValidTgts$ Player | ValidPlayers$ Targeted | ValidCards$ Creature.TargetedPlayerCtrl | NumDmg$ 2",
        // Non-creature permanent filter must stay refused for DealDamageEach.
        "Name:BadArtifactSweep\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ DamageAll | ValidTgts$ Opponent | ValidCards$ Artifact | NumDmg$ 2",
        // Protection Choices$ with unsupported quality must stay refused.
        "Name:BadProtChoice\nManaCost:W\nTypes:Instant\n\
         A:SP$ Protection | ValidTgts$ Creature | Gains$ Choice | Choices$ AnyColor,ChosenColor",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave30_top_two_piles_must_block_and_sacrifice_all() {
    let sac_piles = read(
        "Name:VeilWalker\nManaCost:1 B B\nTypes:Planeswalker\nLoyalty:3\n\
         A:AB$ TwoPiles | Cost$ SubCounter<6/LOYALTY> | Planeswalker$ True | ValidTgts$ Player | Separator$ You | ChosenPile$ DBSac | ValidCards$ Permanent | Zone$ Battlefield\n\
         SVar:DBSac:DB$ SacrificeAll | ValidCards$ Permanent.IsRemembered",
    );
    assert!(
        sac_piles.abilities[0].contains("Effect::SeparateIntoTwoPiles")
            && sac_piles.abilities[0].contains("Effect::SacrificeEvent")
            && sac_piles.abilities[0].contains("ZoneSel::Battlefield"),
        "{}",
        sac_piles.abilities[0]
    );

    let gy_piles = read(
        "Name:GraveSplit\nManaCost:4 W\nTypes:Sorcery\n\
         A:SP$ TwoPiles | Defined$ You | Separator$ You | Chooser$ Opponent | ChosenPile$ DBEx | UnchosenPile$ DBRet | ValidCards$ Creature | Zone$ Graveyard\n\
         SVar:DBEx:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ Exile\n\
         SVar:DBRet:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ Battlefield",
    );
    assert!(
        gy_piles.abilities[0].contains("Effect::SeparateIntoTwoPiles")
            && gy_piles.abilities[0].contains("zone: ZoneSel::GraveyardYou")
            && gy_piles.abilities[0].contains("not_chosen_movement: ChooseMove::Exile")
            && gy_piles.abilities[0]
                .contains("not_chosen_movement: ChooseMove::Battlefield { tapped: false }"),
        "{}",
        gy_piles.abilities[0]
    );

    let must_block = read(
        "Name:ForceBlock\nManaCost:G\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature | SubAbility$ DBBlock\n\
         SVar:DBBlock:DB$ MustBlock | DefinedAttacker$ ParentTarget | ValidTgts$ Creature",
    );
    assert!(
        must_block.abilities[0].contains("Effect::MustBlockIfAble")
            && must_block.abilities[0].contains("second_targets = Some("),
        "{}",
        must_block.abilities[0]
    );

    let sac_ench = read(
        "Name:UpkeepCurse\nManaCost:3 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ SacrificeAll | Defined$ Enchanted",
    );
    assert!(
        sac_ench.abilities[1]
            .contains("Effect::SacrificeAll { filter: &Filter::AttachedToBySource }"),
        "{}",
        sac_ench.abilities[1]
    );

    let sac_tgt = read(
        "Name:TargetedSacSpell\nManaCost:2 G\nTypes:Instant\n\
         A:SP$ SacrificeAll | Defined$ Targeted | ValidTgts$ Creature.Artifact",
    );
    assert!(
        sac_tgt.abilities[0].contains(
            "Effect::RememberTargetsThen { then: &[Effect::SacrificeAll { filter: &Filter::IsRemembered }] }"
        ),
        "{}",
        sac_tgt.abilities[0]
    );

    for bad in [
        // Asymmetric TargetOnly -> MustBlock must stay refused.
        "Name:BadAsymMustBlock\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ DBBlock\n\
         SVar:DBBlock:DB$ MustBlock | DefinedAttacker$ ParentTarget | ValidTgts$ Creature.OppCtrl",
        // SacrificeAll Defined$ Enchanted on LTB trigger must stay refused (host LKI not bound to AttachedToBySource).
        "Name:BadLtbSacEnch\nManaCost:2 U\nTypes:Enchantment Aura\nK:Enchant:Permanent\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ SacrificeAll | Defined$ Enchanted",
        // SacrificeAll Defined$ Targeted with non-single target count must stay refused.
        "Name:BadMultiSacTgt\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ SacrificeAll | Defined$ Targeted | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave30_top_domain_mill_unless_destroy_unless_token_ltb_copy_and_change_targets() {
    let domain_upkeep = read(
        "Name:DomainBorders\nManaCost:3 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | Defined$ TriggeredPlayer | LifeAmount$ Dom\n\
         SVar:Dom:TriggeredPlayer$DomainPlayer",
    );
    assert!(
        domain_upkeep.abilities[0].contains("Amount::Domain(PlayerRel::EventPlayer)"),
        "{}",
        domain_upkeep.abilities[0]
    );

    let mill_upkeep = read(
        "Name:MillUpkeepBeast\nManaCost:5 U\nTypes:Creature\nPT:6/6\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigUp\n\
         SVar:TrigUp:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ Mill<2>",
    );
    assert!(
        mill_upkeep.abilities[0].contains(
            "Effect::PlayerMayMillOr { player: PlayerRel::You, count: 2, effect: &Effect::SacrificeSelf }"
        ),
        "{}",
        mill_upkeep.abilities[0]
    );

    let destroy_unless = read(
        "Name:UpkeepHorror\nManaCost:3 B B B\nTypes:Creature\nPT:7/7\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDest\n\
         SVar:TrigDest:DB$ Destroy | Defined$ Self | RememberDestroyed$ True | UnlessCost$ 3 B B B | UnlessPayer$ You | SubAbility$ DBDmg\n\
         SVar:DBDmg:DB$ DealDamage | Defined$ You | NumDmg$ 7 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        destroy_unless.abilities[0].contains("Effect::PlayerMayPayManaOr")
            && destroy_unless.abilities[0].contains("Effect::destroy(TargetSpec::ThisObject)")
            && destroy_unless.abilities[0].contains("ThisWay::Destroyed(&Filter::Any)")
            && destroy_unless.abilities[0].contains("Amount::Fixed(7)"),
        "{}",
        destroy_unless.abilities[0]
    );

    let token_ltb = read_with_tokens(
        "Name:IllusionMaster\nManaCost:3 U\nTypes:Creature Wizard\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigTok\n\
         SVar:TrigTok:DB$ Token | TokenAmount$ 2 | TokenScript$ u_1_1_wizard_flying | TokenOwner$ You | RememberTokens$ True | SubAbility$ DBFx\n\
         SVar:DBFx:DB$ Effect | RememberObjects$ RememberedLKI | Triggers$ TrigEx | Duration$ Permanent | ForgetOnMoved$ Battlefield | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:TrigEx:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.EffectSource | Execute$ ExTok\n\
         SVar:ExTok:DB$ ChangeZone | Defined$ Remembered | Origin$ Battlefield | Destination$ Exile",
    );
    assert!(
        token_ltb.abilities[0].contains(
            "Effect::WhenSourceLeavesBattlefieldForCreatedTokens { effects: &[Effect::exile(TargetSpec::EventObject)] }"
        ),
        "{}",
        token_ltb.abilities[0]
    );

    let ability_copy = read(
        "Name:BrightRing\nManaCost:3\nTypes:Artifact\n\
         T:Mode$ AbilityCast | ValidActivatingPlayer$ You | ValidSA$ SpellAbility.!ManaAbility | TriggerZones$ Battlefield | Execute$ TrigCopy | OptionalDecider$ You\n\
         SVar:TrigCopy:AB$ CopySpellAbility | Cost$ 2 | Defined$ TriggeredSpellAbility | MayChooseTarget$ True\n\
         Oracle:Whenever you activate a nonmana ability, you may pay {2}. If you do, copy it.",
    );
    assert!(
        ability_copy.abilities[0].contains("Effect::PlayerMayPayThen")
            && ability_copy.abilities[0].contains("Effect::CopyEventSpellOrAbility"),
        "{}",
        ability_copy.abilities[0]
    );

    let bare_retarget = read(
        "Name:RetargetGoblin\nManaCost:U R R\nTypes:Creature Goblin Wizard\nPT:2/2\n\
         A:AB$ ChangeTargets | Cost$ Sac<1/CARDNAME> | TargetType$ Spell | ValidTgts$ Instant,Sorcery",
    );
    assert!(
        bare_retarget.abilities[0]
            .contains("Effect::MayDo { effects: &[Effect::ChooseNewTargets] }")
            && bare_retarget.abilities[0]
                .contains("TargetSpec::Spell(&Filter::INSTANT_OR_SORCERY)"),
        "{}",
        bare_retarget.abilities[0]
    );

    for bad in [
        // Mandatory AbilityCast copy with extraneous OptionalDecider$ You must stay refused.
        "Name:BadOptionalMandatoryBracers\nManaCost:2\nTypes:Artifact Equipment\nK:Equip:3\n\
         T:Mode$ AbilityCast | ValidCard$ Creature.EquippedBy+inRealZoneBattlefield | ValidSA$ SpellAbility.!ManaAbility | TriggerZones$ Battlefield | Execute$ TrigCopy | OptionalDecider$ You\n\
         SVar:TrigCopy:DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True\n\
         Oracle:Whenever an attached creature activates a nonmana ability, copy it. You may pick new targets.",
        // Mill<N> unless-cost with opponent payer or switched must stay refused.
        "Name:BadOppMillUnless\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 2 | UnlessPayer$ Opponent | UnlessCost$ Mill<2>",
        "Name:BadSwitchedMillUnless\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 2 | UnlessPayer$ You | UnlessCost$ Mill<2> | UnlessSwitched$ True",
        // TriggeredPlayer$DomainPlayer outside Phase trigger must stay refused.
        "Name:BadDomainSpell\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ GainLife | Defined$ You | LifeAmount$ Dom\n\
         SVar:Dom:TriggeredPlayer$DomainPlayer",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}
