//! Synthetic unit and soundness-refusal tests for Wave 29 zone, dig, mill,
//! exile, graveyard, and two-piles rules (`wave29_zones.rs`).

use super::*;

fn read_tok(text: &str) -> CardBody {
    let parsed = parse(text);
    let toks = tokens();
    transcode(&parsed, &cats(), Some(&toks)).unwrap_or_else(|| {
        panic!(
            "should be read in full, refused: {:?}",
            refusal_reason(&parsed, &cats(), Some(&toks))
        )
    })
}

#[test]
fn spell_self_shuffle_checks_origin() {
    let body = read(
        "Name:Synthetic Beacon\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 4 | SubAbility$ SShuffle\n\
         SVar:SShuffle:DB$ ChangeZone | Origin$ Stack | Destination$ Library | Shuffle$ True | Defined$ Parent",
    );
    assert_eq!(body.abilities.len(), 1);
    assert!(
        body.abilities[0].contains("Effect::PutSourceOnTopOfLibrary"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }"),
        "{}",
        body.abilities[0]
    );

    // A spell on the stack cannot move itself from the battlefield.
    assert!(refused(
        "Name:Synthetic SelfBounce\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Library | Shuffle$ True | Defined$ Self",
    ));
}

#[test]
fn linked_hand_exile_self_on_permanent_and_refusals() {
    let body = read(
        "Name:Synthetic HandVault\nManaCost:3 U U\nTypes:Creature\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ SExile\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ SRet\n\
         SVar:SExile:DB$ ChangeZoneAll | ChangeType$ Card.YouOwn | Origin$ Hand | Destination$ Exile | RememberChanged$ True\n\
         SVar:SRet:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Hand",
    );
    assert_eq!(body.abilities.len(), 2);
    assert!(
        body.abilities[0].contains("not_chosen_movement: ChooseMove::ExileLinked"),
        "{}",
        body.abilities[0]
    );

    // Without the matching LTB return trigger, untargeted RememberChanged hand exile is refused.
    assert!(refused(
        "Name:Synthetic UnpairedHandVault\nManaCost:3 U\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ SExile\n\
         SVar:SExile:DB$ ChangeZoneAll | ChangeType$ Card.YouOwn | Origin$ Hand | Destination$ Exile | RememberChanged$ True",
    ));

    // Duration$ UntilHostLeavesPlay from Hand -> Exile must stay refused
    // (`LinkUntil::HostLeaves` always returns to the battlefield, not hand).
    assert!(refused(
        "Name:Synthetic HandHostLeaves\nManaCost:1 B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ SEx\n\
         SVar:SEx:DB$ ChangeZone | ValidTgts$ Opponent | Origin$ Hand | Destination$ Exile | ChangeType$ Card.nonLand | Duration$ UntilHostLeavesPlay",
    ));
}

#[test]
fn top_of_your_graveyard_moves_and_reanimate_haste_exile() {
    // 1. Activated bottom-of-library from top of your graveyard.
    let digger = read(
        "Name:Synthetic Relic\nManaCost:2\nTypes:Artifact\n\
         A:AB$ ChangeZone | Cost$ 2 | Origin$ Graveyard | Destination$ Library | LibraryPosition$ -1 | ChangeType$ Card.TopGraveyard+YouOwn",
    );
    assert_eq!(digger.abilities.len(), 1);
    assert!(
        digger.abilities[0].contains("Effect::TopOfYourGraveyard { filter: &Filter::Any }"),
        "{}",
        digger.abilities[0]
    );
    assert!(
        digger.abilities[0].contains("Effect::PutOnBottomOfLibraryFromGraveyard"),
        "{}",
        digger.abilities[0]
    );

    // 2. Dies trigger: exile self, then return top creature card of your graveyard to battlefield.
    let griffin = read(
        "Name:Synthetic Bird\nManaCost:3 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ STrig\n\
         SVar:STrig:DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Exile | SubAbility$ SRet\n\
         SVar:SRet:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.TopGraveyardCreature+YouOwn",
    );
    assert_eq!(griffin.abilities.len(), 1);
    assert!(
        griffin.abilities[0].contains("Effect::ExileSource"),
        "{}",
        griffin.abilities[0]
    );
    assert!(
        griffin.abilities[0].contains("Effect::TopOfYourGraveyard { filter: &Filter::CREATURE }"),
        "{}",
        griffin.abilities[0]
    );
    assert!(
        griffin.abilities[0].contains("Effect::GraveyardToBattlefield"),
        "{}",
        griffin.abilities[0]
    );

    // 3. Spell: top creature card of your graveyard -> battlefield + haste + exile at next end step.
    let shallow = read(
        "Name:Synthetic Unearth\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.TopGraveyardCreature+YouOwn | RememberChanged$ True | SubAbility$ SHaste\n\
         SVar:SHaste:DB$ Pump | Defined$ Remembered | KW$ Haste | SubAbility$ SDelay\n\
         SVar:SDelay:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ SExile | RememberObjects$ Remembered | SubAbility$ SClean\n\
         SVar:SExile:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Battlefield | Destination$ Exile\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(shallow.abilities.len(), 1);
    assert!(
        shallow.abilities[0].contains("Effect::TopOfYourGraveyard { filter: &Filter::CREATURE }"),
        "{}",
        shallow.abilities[0]
    );
    assert!(
        shallow.abilities[0].contains("KeywordSet::HASTE"),
        "{}",
        shallow.abilities[0]
    );
    assert!(
        shallow.abilities[0].contains("Effect::exile(TargetSpec::EventObject)"),
        "{}",
        shallow.abilities[0]
    );
}

#[test]
fn standalone_graveyard_two_piles() {
    let body = read(
        "Name:Synthetic Split\nManaCost:4 W\nTypes:Sorcery\n\
         A:SP$ TwoPiles | Defined$ You | Separator$ You | Chooser$ Opponent | Zone$ Graveyard | ValidCards$ Creature | ChosenPile$ SExile | UnchosenPile$ SReturn\n\
         SVar:SExile:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ Exile\n\
         SVar:SReturn:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ Battlefield",
    );
    assert_eq!(body.abilities.len(), 1);
    assert!(
        body.abilities[0].contains("Effect::SeparateIntoTwoPiles"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[0].contains("zone: ZoneSel::GraveyardYou"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[0].contains("not_chosen_movement: ChooseMove::Exile"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[0]
            .contains("not_chosen_movement: ChooseMove::Battlefield { tapped: false }"),
        "{}",
        body.abilities[0]
    );
}

#[test]
fn search_opponent_splits_untargeted_only() {
    let body = read(
        "Name:Synthetic Atlas\nManaCost:2 G\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Library | ChangeType$ Land | ChangeNum$ 4 | DifferentNames$ True | Reveal$ True | RememberChanged$ True | Shuffle$ False | SubAbility$ SGy\n\
         SVar:SGy:DB$ ChangeZone | Origin$ Library | Destination$ Graveyard | ChangeType$ Card.IsRemembered | Chooser$ Opponent | Mandatory$ True | ChangeNum$ 2 | ForgetChanged$ True | Shuffle$ False | SubAbility$ SHand\n\
         SVar:SHand:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card.IsRemembered | Mandatory$ True | ChangeNum$ 2 | ForgetChanged$ True | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(body.abilities.len(), 1);
    assert!(
        body.abilities[0].contains("Effect::SearchOpponentSplits"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[0].contains("up_to: 4, chosen: 2"),
        "{}",
        body.abilities[0]
    );

    // Targeted opponent variant must remain refused because `SearchOpponentSplits` is untargeted.
    assert!(refused(
        "Name:Synthetic TargetedSplit\nManaCost:3 U\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Opponent | Origin$ Library | Destination$ Library | ChangeType$ Card | ChangeNum$ 4 | DifferentNames$ True | Reveal$ True | RememberChanged$ True | Shuffle$ False | SubAbility$ SGy\n\
         SVar:SGy:DB$ ChangeZone | Origin$ Library | Destination$ Graveyard | ChangeType$ Card.IsRemembered | Chooser$ Targeted | Mandatory$ True | ChangeNum$ 2 | ForgetChanged$ True | Shuffle$ False | SubAbility$ SHand\n\
         SVar:SHand:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card.IsRemembered | Mandatory$ True | ChangeNum$ 2 | ForgetChanged$ True | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    ));
}

#[test]
fn exile_targets_create_tokens_and_look_at_top_keep_bottom_play() {
    let curse = read_tok(
        "Name:Synthetic Polymorph\nManaCost:X U U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X | Origin$ Battlefield | Destination$ Exile | RememberLKI$ True | SubAbility$ SRep\n\
         SVar:SRep:DB$ RepeatEach | DefinedCards$ DirectRemembered | UseImprinted$ True | RepeatSubAbility$ STok | SubAbility$ SClean\n\
         SVar:STok:DB$ Token | TokenAmount$ 1 | TokenScript$ r_1_1_goblin | TokenOwner$ ImprintedController\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$xPaid",
    );
    assert_eq!(curse.abilities.len(), 1);
    assert!(
        curse.abilities[0].contains("Effect::ExileTargetsCreateTokens"),
        "{}",
        curse.abilities[0]
    );

    let iter_body = read(
        "Name:Synthetic Triad\nManaCost:U R\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | DestinationZone$ Hand | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ SBot\n\
         SVar:SBot:DB$ Dig | DigNum$ 2 | ChangeNum$ 1 | DestinationZone$ Library | LibraryPosition$ -1 | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ SEx\n\
         SVar:SEx:DB$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ SEff\n\
         SVar:SEff:DB$ Effect | RememberObjects$ Remembered | ForgetOnMoved$ Exile | StaticAbilities$ SPlay | SubAbility$ SClean\n\
         SVar:SPlay:Mode$ Continuous | AffectedZone$ Exile | Affected$ Card.IsRemembered | MayPlay$ True\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(iter_body.abilities.len(), 1);
    assert!(
        iter_body.abilities[0].contains("Effect::LookAtTopKeepBottomPlay { count: 3 }"),
        "{}",
        iter_body.abilities[0]
    );
}

#[test]
fn no_shuffle_conditional_search_and_ai_x_max() {
    let tutor = read(
        "Name:Synthetic Tutor\nManaCost:W\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Forest | NoShuffle$ True | SubAbility$ SExtra\n\
         SVar:SExtra:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Forest | Optional$ True | ConditionCheckSVar$ YouLands | ConditionSVarCompare$ GE3 | SubAbility$ SShuf\n\
         SVar:SShuf:DB$ Shuffle | Defined$ You\n\
         SVar:YouLands:Count$Valid Land.YouCtrl",
    );
    assert_eq!(tutor.abilities.len(), 1);
    assert!(
        tutor.abilities[0].contains("Effect::SearchLibraryBeforeShuffle"),
        "{}",
        tutor.abilities[0]
    );
    assert!(
        tutor.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::You }"),
        "{}",
        tutor.abilities[0]
    );

    let zenith = read(
        "Name:Synthetic Summon\nManaCost:X G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Creature.Green+cmcLEX | AIXMax$ X\n\
         SVar:X:Count$xPaid",
    );
    assert_eq!(zenith.abilities.len(), 1);
    assert!(
        zenith.abilities[0].contains("Effect::SearchLibrary"),
        "{}",
        zenith.abilities[0]
    );
}

#[test]
fn change_zone_at_eot_and_reanimate_haste_at_eot() {
    // 1. Single-target graveyard -> battlefield with AtEOT$ Sacrifice.
    let footsteps = read(
        "Name:Synthetic Footsteps\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.YouOwn | Origin$ Graveyard | Destination$ Battlefield | AtEOT$ Sacrifice",
    );
    assert_eq!(footsteps.abilities.len(), 1);
    assert!(
        footsteps.abilities[0].contains("Effect::CaptureAffected"),
        "{}",
        footsteps.abilities[0]
    );
    assert!(
        footsteps.abilities[0]
            .contains("Effect::SacrificeObject { target: TargetSpec::EventObject }"),
        "{}",
        footsteps.abilities[0]
    );

    // 2. Single-target reanimate + RememberChanged + AtEOT$ Hand + Animate Haste Permanent
    //    must emit a SINGLE CaptureAffected (not nested) with `whose: Some(PlayerRel::You)`.
    let grease = read(
        "Name:Synthetic Driver\nManaCost:1 W B\nTypes:Creature\nPT:4/3\n\
         Oracle:At the beginning of combat on your turn, return target Artifact card from your graveyard to the battlefield. It gains haste. Return it to its owner's hand at the beginning of your next end step.\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | Execute$ SRean\n\
         SVar:SRean:DB$ ChangeZone | ValidTgts$ Artifact.YouOwn | Origin$ Graveyard | Destination$ Battlefield | RememberChanged$ True | AtEOT$ Hand | SubAbility$ SHaste\n\
         SVar:SHaste:DB$ Animate | Defined$ Remembered | Keywords$ Haste | Duration$ Permanent | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(grease.abilities.len(), 1);
    assert_eq!(
        grease.abilities[0].matches("CaptureAffected").count(),
        1,
        "must not double-nest CaptureAffected: {}",
        grease.abilities[0]
    );
    assert!(
        grease.abilities[0].contains("whose: Some(PlayerRel::You)"),
        "{}",
        grease.abilities[0]
    );
    assert!(
        grease.abilities[0]
            .contains("Modifier::AddKeyword(KeywordSet::HASTE), duration: Duration::Indefinitely"),
        "{}",
        grease.abilities[0]
    );

    // 3. Negative refusal: Attacking$ True + AtEOT$ must stay refused.
    assert!(refused(
        "Name:Synthetic Charger\nManaCost:3 R R\nTypes:Creature\nPT:5/5\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ SPut\n\
         SVar:SPut:DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature | Optional$ True | Attacking$ True | AtEOT$ Hand",
    ));
}

#[test]
fn revealed_top_dig_skip_reorder_and_plot_rules() {
    // 1. Revealed top card Dig (DigNum$ 1 | Reveal$ True | DestinationZone$ Library | LibraryPosition$ 0) -> RevealTop + CaptureAffected.
    let riddle = read(
        "Name:Synthetic Riddle\nManaCost:3 R R\nTypes:Instant\n\
         A:SP$ Scry | ScryNum$ 3 | SubAbility$ SRev\n\
         SVar:SRev:DB$ Dig | DigNum$ 1 | Reveal$ True | DestinationZone$ Library | LibraryPosition$ 0 | SubAbility$ SDmg\n\
         SVar:SDmg:DB$ DealDamage | ValidTgts$ Any | NumDmg$ X\n\
         SVar:X:Count$TopOfLibraryCMC",
    );
    assert_eq!(riddle.abilities.len(), 1);
    assert!(
        riddle.abilities[0].contains("Effect::RevealTop"),
        "{}",
        riddle.abilities[0]
    );
    assert!(
        riddle.abilities[0].contains("Amount::RememberedManaValue"),
        "{}",
        riddle.abilities[0]
    );

    // 2. SkipReorder$ True followed by Shuffle -> PeekRestDest::StayInOrder + ShuffleLibrary.
    let gate = read(
        "Name:Synthetic Gate\nManaCost:5 G\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 10 | ChangeNum$ Any | ChangeValid$ Land | DestinationZone$ Battlefield | Tapped$ True | SkipReorder$ True | Optional$ True | SubAbility$ SShuf\n\
         SVar:SShuf:DB$ Shuffle | Defined$ You",
    );
    assert_eq!(gate.abilities.len(), 1);
    assert!(
        gate.abilities[0].contains("rest: PeekRestDest::StayInOrder"),
        "{}",
        gate.abilities[0]
    );
    assert!(
        gate.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::You }"),
        "{}",
        gate.abilities[0]
    );

    // 3. Hand -> Exile + AlterAttribute(Plotted) -> ChooseCardEx + Effect::Plot.
    let plot_hand = read(
        "Name:Synthetic Plotter\nManaCost:1 U\nTypes:Enchantment\n\
         A:AB$ ChangeZone | Cost$ 1 U | Origin$ Hand | Destination$ Exile | ChangeType$ Card.nonLand+cmcLE3 | Optional$ True | RememberChanged$ True | SubAbility$ SPlot\n\
         SVar:SPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(plot_hand.abilities.len(), 1);
    assert!(
        plot_hand.abilities[0].contains("Effect::Plot { target: TargetSpec::EventObject }"),
        "{}",
        plot_hand.abilities[0]
    );

    // 4. Dig -> Exile + DestinationZone2$ Hand + AlterAttribute(Plotted) is supported
    //    via `PeekRestDest::Hand`, while unsupported rest destinations stay refused.
    let plot_dig_hand = read(
        "Name:Synthetic PlotDigHand\nManaCost:2 U G\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | ChangeValid$ Card.nonLand | DestinationZone$ Exile | DestinationZone2$ Hand | Optional$ True | RememberChanged$ True | SubAbility$ SPlot\n\
         SVar:SPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        plot_dig_hand.abilities[0].contains("PeekRestDest::Hand")
            && plot_dig_hand.abilities[0]
                .contains("Effect::Plot { target: TargetSpec::EventObject }"),
        "{}",
        plot_dig_hand.abilities[0]
    );
    assert!(refused(
        "Name:Synthetic BadPlotDig\nManaCost:2 U G\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 3 | ChangeNum$ 1 | ChangeValid$ Card.nonLand | DestinationZone$ Exile | DestinationZone2$ Battlefield | Optional$ True | RememberChanged$ True | SubAbility$ SPlot\n\
         SVar:SPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    ));
}

#[test]
fn opponent_hand_exile_and_imprint_exile_play_chains() {
    // 1. Opponent hand exile + conditional draw on remembered card.
    let vamp = read(
        "Name:Synthetic Leech\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         Oracle:Look at target opponent's hand. You may exile a nonland card from it.\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ SEx\n\
         SVar:SEx:DB$ ChangeZone | ValidTgts$ Opponent | Origin$ Hand | Destination$ Exile | Chooser$ You | ChangeType$ Card.nonLand | Optional$ True | RememberChanged$ True | SubAbility$ SDraw\n\
         SVar:SDraw:DB$ Draw | Defined$ Targeted | NumCards$ 1 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(vamp.abilities.len(), 1);
    assert!(vamp.abilities[0].contains("Effect::LookAtChosenHand, Effect::ChooseCardEx"));
    assert!(!vamp.abilities[0].contains("Effect::RevealHand"));
    assert!(
        vamp.abilities[0].contains("Effect::ChooseCardEx"),
        "{}",
        vamp.abilities[0]
    );
    assert!(
        vamp.abilities[0]
            .contains("Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::Chosen }"),
        "{}",
        vamp.abilities[0]
    );

    // 2. Opponent hand reveal + exile with play permission + delayed EOT return to hand.
    let theft = read(
        "Name:Synthetic Heist\nManaCost:1 U\nTypes:Sorcery\n\
         Oracle:Target player reveals their hand. Choose an instant or sorcery card from it and exile that card. You may cast it for as long as it remains exiled. At the beginning of the next end step, if it hasn't been cast, return it to its owner's hand.\n\
         A:SP$ ChangeZone | ValidTgts$ Player | Origin$ Hand | Destination$ Exile | Chooser$ You | Mandatory$ True | ChangeType$ Instant,Sorcery | RememberChanged$ True | SubAbility$ SEff\n\
         SVar:SEff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ SPlay | SubAbility$ SDel\n\
         SVar:SPlay:Mode$ Continuous | AffectedZone$ Exile | Affected$ Card.IsRemembered | MayPlay$ True\n\
         SVar:SDel:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | RememberObjects$ Remembered | PresentZone$ Exile | IsPresent$ Card.IsTriggerRemembered | Execute$ SRet | SubAbility$ SClean\n\
         SVar:SRet:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Hand\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert_eq!(theft.abilities.len(), 1);
    assert!(
        theft.abilities[0].contains("Effect::RevealHand { who: PlayerRel::Chosen }"),
        "{}",
        theft.abilities[0]
    );
    assert!(
        theft.abilities[0].contains("Effect::ExileWithPermission"),
        "{}",
        theft.abilities[0]
    );
    assert!(
        theft.abilities[0].contains("Effect::ReturnToHand { target: TargetSpec::EventObject }"),
        "{}",
        theft.abilities[0]
    );

    // 3. Dig 1 All Exile Imprint -> Optional Energy or GrantRememberedExilePermission (verifies `ExileTop { who: .. }`).
    let synth = read(
        "Name:Synthetic Scanner\nManaCost:2 R\nTypes:Creature\nPT:3/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ SDig\n\
         SVar:SDig:DB$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True | SubAbility$ SEnergy\n\
         SVar:SEnergy:DB$ PutCounter | Defined$ You | CounterType$ ENERGY | CounterNum$ 2 | Optional$ True | RememberPut$ True | SubAbility$ SEff\n\
         SVar:SEff:DB$ Effect | ConditionDefined$ Remembered | ConditionPresent$ Player | ConditionCompare$ EQ0 | RememberObjects$ Imprinted | StaticAbilities$ SPlay | SubAbility$ SClean\n\
         SVar:SPlay:Mode$ Continuous | AffectedZone$ Exile | Affected$ Card.IsRemembered | MayPlay$ True\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
    );
    assert_eq!(synth.abilities.len(), 1);
    assert!(
        synth.abilities[0]
            .contains("Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(1) }"),
        "{}",
        synth.abilities[0]
    );
    assert!(
        synth.abilities[0].contains("Effect::ChooseOne"),
        "{}",
        synth.abilities[0]
    );
    assert!(
        synth.abilities[0].contains("Effect::GrantRememberedExilePermission"),
        "{}",
        synth.abilities[0]
    );

    // 4. Dig 1 All Exile Imprint -> Optional Sacrifice to grant play permission (`ExileTop { who: .. }`).
    let sac_exile = read(
        "Name:Synthetic Salvager\nManaCost:1 B R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ SDig\n\
         SVar:SDig:DB$ Dig | Defined$ TriggeredTarget | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | Imprint$ True | SubAbility$ SSac\n\
         SVar:SSac:DB$ Sacrifice | Defined$ You | SacValid$ Creature.Other | Amount$ 1 | Optional$ True | RememberSacrificed$ True | SubAbility$ SEff\n\
         SVar:SEff:DB$ Effect | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | RememberObjects$ Imprinted | StaticAbilities$ SPlay | SubAbility$ SClean\n\
         SVar:SPlay:Mode$ Continuous | AffectedZone$ Exile | Affected$ Card.IsRemembered | MayPlay$ True | MayPlayIgnoreType$ True\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
    );
    assert_eq!(sac_exile.abilities.len(), 1);
    assert!(
        sac_exile.abilities[0].contains(
            "Effect::ExileTop { who: PlayerRel::DamagedPlayer, count: Amount::Fixed(1) }"
        ),
        "{}",
        sac_exile.abilities[0]
    );
    assert!(
        sac_exile.abilities[0].contains("Effect::SacrificeOneThen"),
        "{}",
        sac_exile.abilities[0]
    );
}

#[test]
fn mill_and_exile_this_way_token_counts_and_graveyard_exile_trigger_refusal() {
    // 1. Mill X each player -> tapped tokens equal to creatures milled this way.
    let summons = read_tok(
        "Name:Synthetic Summons\nManaCost:X B B\nTypes:Sorcery\n\
         A:SP$ Mill | Defined$ Player | NumCards$ X | RememberMilled$ True | SubAbility$ STok\n\
         SVar:STok:DB$ Token | TokenAmount$ Y | TokenScript$ r_1_1_goblin | TokenOwner$ You | TokenTapped$ True | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$xPaid\n\
         SVar:Y:Remembered$Valid Creature",
    );
    assert_eq!(summons.abilities.len(), 1);
    assert!(
        summons.abilities[0].contains("ThisWay::Milled(&Filter::CREATURE)")
            || summons.abilities[0].contains("Filter::IsRemembered"),
        "{}",
        summons.abilities[0]
    );

    // 2. Dig X Exile -> draw per blue card exiled, tokens per red card exiled.
    let studies = read_tok(
        "Name:Synthetic Studies\nManaCost:X U R\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ X | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ SDraw\n\
         SVar:SDraw:DB$ Draw | Defined$ You | NumCards$ BCount | SubAbility$ STok\n\
         SVar:STok:DB$ Token | TokenAmount$ RCount | TokenScript$ r_1_1_goblin | TokenOwner$ You | SubAbility$ SClean\n\
         SVar:SClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$xPaid\n\
         SVar:BCount:Remembered$Valid Card.Blue\n\
         SVar:RCount:Remembered$Valid Card.Red",
    );
    assert_eq!(studies.abilities.len(), 1);
    assert!(
        studies.abilities[0].contains("Effect::ExileTop { who: PlayerRel::You, count: Amount::X }"),
        "{}",
        studies.abilities[0]
    );
    assert!(
        studies.abilities[0].contains("ThisWay::Exiled("),
        "{}",
        studies.abilities[0]
    );

    // 3. Battlefield -> Graveyard,Exile dual trigger lowers to `Trigger::DiesOrExiled`
    //    (CR 603.10a lookback), and other destinations to `Trigger::LeavesBattlefieldTo`.
    let dual_ltb = read(
        "Name:Synthetic DualLTB\nManaCost:2 W B\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | ValidCard$ Card.Self | Execute$ SGain\n\
         SVar:SGain:DB$ GainLife | Defined$ You | LifeAmount$ 2",
    );
    assert!(
        dual_ltb.abilities[0].contains("Trigger::DiesOrExiled(&Filter::This)"),
        "{}",
        dual_ltb.abilities[0]
    );
    let elsewhere = read(
        "Name:Synthetic OtherDualLTB\nManaCost:2 W B\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Hand,Exile | ValidCard$ Card.Self | Execute$ SGain\n\
         SVar:SGain:DB$ GainLife | Defined$ You | LifeAmount$ 2",
    );
    assert!(
        elsewhere.abilities[0].contains(
            "Trigger::LeavesBattlefieldTo { to: &[ZoneRef::Hand, ZoneRef::Exile], filter: &Filter::This }"
        ),
        "{}",
        elsewhere.abilities[0]
    );
}
