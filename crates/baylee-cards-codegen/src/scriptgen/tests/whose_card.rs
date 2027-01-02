//! Whose card it is, and whether a sentence asks about the card or about the
//! spell it would be.

use super::*;

fn read(text: &str) -> Option<CardBody> {
    transcode(&parse(text), &cats(), Some(&tokens()))
}

const HEAD: &str = "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n";

/// "From anywhere other than your hand" includes another player's hand.
#[test]
fn a_spell_out_of_another_hand_is_not_out_of_yours() {
    let card = read(&format!(
        "{HEAD}T:Mode$ SpellCast | ValidCard$ Card.!wasCastFromYourHand | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ Gain | TriggerDescription$ Whenever you cast a spell from anywhere other than your hand, you gain 1 life.\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 1"
    ))
    .expect("read");
    let text = card.statics.clone() + &card.abilities.join("\n");
    assert!(
        text.contains("Filter::Not(&Filter::And(&[Filter::CastFromHand, Filter::OwnedByYou]))"),
        "{text}"
    );
}

/// What each player may do with their own card is not yours to do, and "until
/// your next end step" is no turn of theirs.
#[test]
fn a_card_its_owner_may_play_is_not_read_as_yours() {
    let dig = |whose: &str, lasts: &str| {
        read(&format!(
            "{HEAD}A:AB$ Dig | Cost$ T | Defined$ Player | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ Play | RememberObjects$ Remembered{lasts} | SubAbility$ Forget | ForgetOnMoved$ Exile\n\
             SVar:Play:Mode$ Continuous | MayPlay$ True{whose} | Affected$ Card.IsRemembered | AffectedZone$ Exile | Description$ You may play those cards this turn.\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    let (yours, owners) = ("", " | MayPlayPlayer$ CardOwner");
    let step = " | Duration$ UntilYourNextEndStep";
    let mine = dig(yours, step).expect("read").abilities.join("\n");
    assert!(mine.contains("Effect::ExileTopToPlay"), "{mine}");
    let theirs = dig(owners, "").expect("read").abilities.join("\n");
    assert!(
        theirs.contains(".for_player(PlayerRel::OwnerOfTarget)"),
        "{theirs}"
    );
    let late = dig(owners, step).map(|card| card.abilities);
    assert!(late.is_none(), "{late:?}");
}

/// "You may cast an instant or sorcery spell from among them" looks at every
/// spell a card could be cast as (CR 601.3e).
#[test]
fn a_spell_among_the_milled_cards_is_asked_of_the_spell() {
    let card = read(&format!(
        "{HEAD}A:AB$ Mill | Cost$ T | NumCards$ 4 | RememberMilled$ True | SubAbility$ Cast\n\
         SVar:Cast:DB$ Play | ValidZone$ Graveyard | Valid$ Card.IsRemembered | Controller$ You | WithoutManaCost$ True | ValidSA$ Spell.Instant,Spell.Sorcery | Optional$ True | Amount$ 1 | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
    ))
    .expect("read");
    let text = card.abilities.join("\n");
    assert!(text.contains("source: PlaySource::Remembered"), "{text}");
    assert!(!text.contains("Effect::ChooseCardEx"), "{text}");
}
