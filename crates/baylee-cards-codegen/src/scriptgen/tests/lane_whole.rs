//! Instructions that several lines of a script say together
//! (`scriptgen/lane_whole.rs`).

use super::{read, refused};

/// Each script reads to what its words say, and none of them once a line says
/// something else.
fn reads(script: &str, says: &[&str], changed: &[(&str, &str)]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in says {
        assert!(text.contains(part), "{part} in {text}");
    }
    for (said, instead) in changed {
        assert!(script.contains(said), "{said}");
        assert!(refused(&script.replace(said, instead)), "{instead}");
    }
}

#[test]
fn the_active_opponent_casts_a_spell_and_it_is_copied() {
    reads(
        "Name:Test Prompter\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
         A:AB$ Play | Cost$ T | ValidTgts$ Player.Opponent+Active | Controller$ Targeted \
         | Valid$ Card.TargetedPlayerCtrl | ValidZone$ Hand | ValidSA$ Spell \
         | WithoutManaCost$ True | Optional$ True | Amount$ 1 | RememberPlayed$ True \
         | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopySpellAbility | Defined$ ValidStack Spell.IsRemembered \
         | ConditionDefined$ Remembered | ConditionPresent$ Card | MayChooseTarget$ True \
         | SubAbility$ Else\n\
         SVar:Else:DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Card \
         | ConditionCompare$ EQ0 | SubAbility$ Done\n\
         SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:{T}: Target opponent whose turn it is may cast a spell from their hand without \
         paying its mana cost. If they do, you copy that spell. You may choose new targets for \
         the copy. If they don't, you draw a card.",
        &[
            "target = Some(TargetSpec::ActiveOpponent)",
            "source: PlaySource::Zone { zone: ZoneRef::Hand, owner: PlayerRel::Chosen }",
            "controller: PlayerRel::Chosen, count: PlayCount::One",
            "Effect::CopySpellOrAbility { target: TargetSpec::EventObject, \
             controller: PlayerRel::You",
        ],
        &[
            ("| ConditionCompare$ EQ0 ", ""),
            ("Amount$ 1 ", "Amount$ All "),
            ("MayChooseTarget$ True ", "Controller$ Targeted "),
        ],
    );
}

#[test]
fn a_card_of_the_hand_or_the_chosen_creature_is_one_choice() {
    reads(
        "Name:Test Pair\nManaCost:1 W B\nTypes:Creature Human\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ Reveal | TriggerDescription$ When this enters, do it.\n\
         SVar:Reveal:DB$ RevealHand | ValidTgts$ Opponent | SubAbility$ Second\n\
         SVar:Second:DB$ TargetOnly | ValidTgts$ Creature.ControlledBy ParentTarget \
         | TargetMin$ 0 | TargetMax$ 1 | SubAbility$ Take\n\
         SVar:Take:DB$ ChangeZone | Origin$ Hand,Battlefield | Destination$ Exile \
         | DefinedPlayer$ Targeted | Chooser$ You | ChangeNum$ 1 \
         | ChangeType$ Card.targetedBy,Card.nonLand+inZoneHand | Hidden$ True \
         | Duration$ UntilHostLeavesPlay\n\
         Oracle:When this enters, choose target opponent and up to one target creature they \
         control. They reveal their hand. You may exile a nonland card from their hand or the \
         chosen creature until this leaves the battlefield.",
        &[
            "targets = Some(TargetReq::one(TargetSpec::AnyOpponent))",
            "second_targets = Some(TargetReq::up_to_one(\
             TargetSpec::ObjectOfFirstTargetsPlayer(&Filter::CREATURE)))",
            "zone: ChooseZone::HandOrTargets(PlayerRel::Chosen), filter: &Filter::NONLAND, \
             min: 0",
            "then: &[Effect::HoldRememberedWhereFound]",
            "Condition::SourceInZone(ZoneRef::Battlefield)",
        ],
        &[
            (" | Duration$ UntilHostLeavesPlay", ""),
            ("ChangeNum$ 1", "ChangeNum$ 2"),
            ("Chooser$ You", "Chooser$ Targeted"),
        ],
    );
}

#[test]
fn one_card_of_each_card_type_is_copied_and_cast_within_a_total() {
    const TYPES: [&str; 8] = [
        "Artifact",
        "Battle",
        "Creature",
        "Enchantment",
        "Instant",
        "Kindred",
        "Planeswalker",
        "Sorcery",
    ];
    let steps: Vec<String> = TYPES
        .iter()
        .enumerate()
        .map(|(at, kind)| {
            let unique = if at == 0 { "" } else { " | TargetUnique$ True" };
            let next = TYPES.get(at + 1).unwrap_or(&"Exile");
            format!(
                "SVar:{kind}:DB$ TargetOnly | ValidTgts$ {kind}.nonLand+YouOwn \
                 | TargetMin$ 0 | TargetMax$ 1 | TgtZone$ Graveyard{unique} \
                 | SubAbility$ {next}\n"
            )
        })
        .collect();
    let steps = steps.concat();
    let script = format!(
        "Name:Test Archive\nManaCost:3 U B\nTypes:Creature Sphinx\nPT:5/5\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Card.Self+wasCastByYou | Execute$ Artifact \
         | TriggerDescription$ When this enters, if you cast it, do it.\n\
         {steps}\
         SVar:Exile:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile \
         | Defined$ Targeted | RememberChanged$ True | SubAbility$ Cast\n\
         SVar:Cast:DB$ Play | Valid$ Card.nonLand+IsRemembered | ValidZone$ Exile \
         | Amount$ All | WithoutManaCost$ True | ValidSA$ Spell | Optional$ True \
         | CopyCard$ True | WithTotalCMC$ 5 | SubAbility$ Done\n\
         SVar:Done:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:When this enters, if you cast it, exile up to one target nonland card of each \
         card type from your graveyard. Copy those cards. You may cast any number of spells with \
         total mana value 5 or less from among the copies without paying their mana costs."
    );
    reads(
        &script,
        &[
            "TargetReq::up_to(TargetSpec::CardInGraveyard(&Filter::NONLAND, PlayerRel::You), 8)\
             .with_constraint(TargetConstraint::Related(TargetRelation::OneOfEachCardType))",
            "cost: PlayCostMode::WithoutPayingWithinTotal(5), cast_only: true, copy: true",
        ],
        &[
            ("WithTotalCMC$ 5", "WithTotalCMC$ 6"),
            ("ValidTgts$ Kindred", "ValidTgts$ Sorcery"),
            (" | CopyCard$ True", ""),
        ],
    );
}

/// "[-X]: Untap X target artifacts": the X of the targets is the X paid, and
/// a loyalty ability that pays none has none.
#[test]
fn a_loyalty_ability_targets_as_many_as_it_removes_counters() {
    reads(
        "Name:Test Tinker\nManaCost:3 U\nTypes:Planeswalker Jace\nLoyalty:4\n\
         A:AB$ Untap | Cost$ SubCounter<X/LOYALTY> | Planeswalker$ True | ValidTgts$ Artifact \
         | TargetMin$ X | TargetMax$ X\nSVar:X:Count$xPaid\n\
         Oracle:[-X]: Untap X target artifacts.",
        &["TargetReq::x_targets(TargetSpec::Object(&Filter::ARTIFACT))"],
        &[("SubCounter<X/LOYALTY>", "SubCounter<1/LOYALTY>")],
    );
}

/// "Whenever a player loses life, that player mills that many cards. … draw a
/// card for each graveyard with seven or more cards in it."
#[test]
fn full_graveyards_are_counted_as_their_players() {
    reads(
        "Name:Test Mayor\nManaCost:2 B\nTypes:Creature Wizard\nPT:3/2\n\
         T:Mode$ LifeLost | ValidPlayer$ Player | TriggerZones$ Battlefield | Execute$ Mills \
         | TriggerDescription$ Whenever a player loses life, that player mills that many cards.\n\
         SVar:Mills:DB$ Mill | Defined$ TriggeredPlayer | NumCards$ X\n\
         SVar:X:TriggerCount$LifeAmount\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard \
         | ValidCard$ Card.Self | Execute$ Draws | TriggerDescription$ When CARDNAME dies, draw \
         a card for each graveyard with seven or more cards in it.\n\
         SVar:Draws:DB$ Draw | NumCards$ Y\n\
         SVar:Y:PlayerCountPlayers$HasPropertyHasCardsInGraveyard_Card_GE7\n\
         Oracle:Whenever a player loses life, that player mills that many cards.\\n\
         When Test Mayor dies, draw a card for each graveyard with seven or more cards in it.",
        &[
            "triggered!(Trigger::LosesLife(PlayerRel::EachPlayer), &[Effect::Mill { amount: \
             Amount::EventAmount, target: PlayerRel::EventPlayer }])",
            "Effect::DrawCards { amount: Amount::PlayersWho(PlayerRel::EachPlayer, \
             DefenderIs::PlayerWithGraveyardOf(7)) }",
        ],
        &[
            ("Graveyard_Card_GE7", "Graveyard_Instant,Sorcery_GE7"),
            ("Graveyard_Card_GE7", "Graveyard_Card_LE7"),
        ],
    );
}
