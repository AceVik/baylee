//! Wordings of the lane "mixed2" about lasting effects that keep a number or
//! a name ([`super::super::lane_mixed2_known`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

#[test]
fn a_number_is_counted_once_and_kept() {
    let until = |line: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Count\n\
             SVar:Count:DB$ Effect | StaticAbilities$ Held | SetChosenNumber$ N\n\
             SVar:Held:{line}\n\
             SVar:Bound:Count$ChosenNumber\n\
             SVar:N:Count$Valid Goblin.YouCtrl"
        ))
    };
    says(
        &until("Mode$ CantBlock | ValidCard$ Creature.OppCtrl+powerLEBound"),
        &[
            "Effect::Knowing { known: Knowing::Number(Amount::CountOf",
            "Filter::PowerAtMostAmount(&Amount::EventManaValue)",
            "Modifier::CantBlock(&Filter::Any), Duration::UntilEndOfTurn)",
        ],
    );
    // Bounded by something else than the number that was counted.
    refused(&until(
        "Mode$ CantBlock | ValidCard$ Creature.OppCtrl+powerLEN",
    ));
    refused(&until(
        "Mode$ CantBlock | ValidCard$ Creature.OppCtrl+powerLEBound | ValidAttacker$ Goblin",
    ));
}

#[test]
fn x_is_kept_as_a_price_and_as_a_mana_value() {
    let ability = |line: &str| {
        creature(&format!(
            "A:AB$ Effect | Cost$ X R | StaticAbilities$ Held | SetChosenNumber$ X\n\
             SVar:Held:{line}\n\
             SVar:Price:Count$ChosenNumber\n\
             SVar:X:Count$xPaid"
        ))
    };
    says(
        &ability("Mode$ CantBlockUnless | Cost$ Price"),
        &[
            "Effect::Knowing { known: Knowing::Number(Amount::X), effects: &[Effect::continuous(&Filter::CREATURE, Modifier::BlockManaTax { amount: Amount::EventManaValue }, Duration::UntilEndOfTurn)] }",
        ],
    );
    says(
        &ability("Mode$ CantAttackUnless | ValidCard$ Creature | Cost$ Price"),
        &["Modifier::AttackManaTax { target: AttackTaxTarget::AnyDefender, amount: Amount::EventManaValue }"],
    );
    says(
        &ability(
            "Mode$ Continuous | Affected$ Creature.cmcEQChosen | AddHiddenKeyword$ CARDNAME can't attack or block.",
        ),
        &[
            "Filter::CREATURE, Filter::CmcEqualsAmount(&Amount::EventManaValue)",
            "Modifier::CantAttack, Duration::UntilEndOfTurn), Effect::continuous(",
            "Modifier::CantBlock(&Filter::Any), Duration::UntilEndOfTurn)] }",
        ],
    );
    // The price is another number than the one that is kept.
    refused(&ability("Mode$ CantBlockUnless | Cost$ X"));
}

#[test]
fn the_name_of_a_returned_creature_is_kept() {
    let back = |valid: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Back\n\
             SVar:Back:DB$ ChangeZone | ValidTgts$ Creature.OppCtrl | Origin$ Battlefield | Destination$ Hand | SubAbility$ Lock\n\
             SVar:Lock:DB$ Effect | RememberObjects$ Targeted & TargetedOwner | StaticAbilities$ No | Duration$ UntilYourNextTurn\n\
             SVar:No:Mode$ CantBeCast | ValidCard$ {valid} | Caster$ Player.IsRemembered"
        ))
    };
    says(
        &back("Card.nonLand+sharesNameWith RememberedLKI"),
        &[
            "&[Effect::NameOf { card: TargetSpec::Object(",
            "Effect::Knowing { known: Knowing::Name, effects: &[Effect::continuous(&Filter::Any, Modifier::PlayersCantCast { who: PlayerRel::OwnerOfTarget, filter: &",
            "Filter::NONLAND, Filter::NamedBySource",
            "Duration::UntilYourNextTurn)] }",
        ],
    );
    refused(&back("Card.nonLand"));
}

#[test]
fn a_chosen_name_is_kept() {
    let ban = |locks: &str| {
        sorcery(&format!(
            "A:SP$ NameCard | Defined$ You | SubAbility$ Lock\n\
             SVar:Lock:DB$ Effect | StaticAbilities$ {locks} | SubAbility$ Card | Duration$ UntilYourNextTurn\n\
             SVar:No:Mode$ CantBeCast | ValidCard$ Card.NamedCard\n\
             SVar:Theirs:Mode$ CantBeCast | ValidCard$ Card.nonLand+NamedCard | Caster$ Opponent\n\
             SVar:Nor:Mode$ CantPlayLand | ValidCard$ Card.NamedCard\n\
             SVar:Card:DB$ Draw"
        ))
    };
    says(
        &ban("No,Nor"),
        &[
            "Effect::ChooseCardName { player: PlayerRel::You",
            "Modifier::PlayersCantPlay(&Filter::NamedBySource), Duration::UntilYourNextTurn)] }, Effect::DrawCards",
        ],
    );
    says(
        &ban("Theirs"),
        &[
            "Effect::Knowing { known: Knowing::Name, effects: &[Effect::continuous(&Filter::Any, Modifier::OpponentsCantCast(&",
        ],
    );
    refused(&ban("Nor"));
}
