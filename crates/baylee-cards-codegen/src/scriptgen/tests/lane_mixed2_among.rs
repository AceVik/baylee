//! Wordings of the lane "mixed2" that choose among moved cards or count them
//! ([`super::super::lane_mixed2_among`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True";

#[test]
fn a_creature_among_the_exiled_cards_enters_until_the_end_step() {
    let visit = |card: &str, back: &str| {
        sorcery(&format!(
            "A:SP$ Dig | DigNum$ 3 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Enter\n\
             SVar:Enter:DB$ ChangeZone | Origin$ Exile | Destination$ Battlefield | Imprint$ True | ChangeType$ {card} | Hidden$ True | Optional$ True | ChangeNum$ 1 | SubAbility$ Gain\n\
             SVar:Gain:DB$ Animate | Keywords$ Haste | Duration$ Permanent | Defined$ Imprinted | AtEOT$ {back} | SubAbility$ Forget\n{FORGETS}"
        ))
    };
    says(
        &visit("Creature.IsRemembered", "Hand"),
        &[
            "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(3) }]",
            "zone: ChooseZone::Remembered, filter: &Filter::CREATURE, min: 0, max: Amount::Fixed(1)",
            "movement: ChooseMove::Battlefield { tapped: false }",
            "Modifier::AddKeyword(KeywordSet::HASTE), duration: Duration::Indefinitely",
            "effects: &[Effect::ReturnToHand { target: TargetSpec::EventObject }]",
        ],
    );
    refused(&visit("Creature.IsRemembered", "Library"));
    // Any creature card in exile is another thing than one exiled this way.
    refused(&visit("Creature", "Hand"));
}

#[test]
fn a_destroyed_creature_comes_back_with_a_type_and_a_color() {
    let back = |also: &str| {
        sorcery(&format!(
            "A:SP$ DestroyAll | ValidCards$ Creature | RememberDestroyed$ True | SubAbility$ Back\n\
             SVar:Back:DB$ ChangeZone | ChangeType$ Creature.!token+IsRemembered | ChangeNum$ 1 | Hidden$ True | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | StaticEffect$ Also | SubAbility$ Forget\n\
             SVar:Also:Mode$ Continuous | Affected$ Card.IsRemembered | {also}\n{FORGETS}"
        ))
    };
    says(
        &back("AddType$ Goblin | AddColor$ Red"),
        &[
            "first: &[Effect::DestroyAll { filter: &Filter::CREATURE, no_regen: false }]",
            "filter: &Filter::CREATURE, min: 1, max: Amount::Fixed(1)",
            "expected_origin: Some(ZoneRef::Graveyard)",
            "owner_control: false",
            "Modifier::AddSubtype(subtypes::creature::GOBLIN), Modifier::AddColor(ColorSet::from_slice(&[Color::Red]))",
        ],
    );
    refused(&back("AddType$ Goblin | AddPower$ 1"));
}

#[test]
fn milled_and_revealed_cards_are_counted() {
    says(
        &sorcery(&format!(
            "A:SP$ Dig | DigNum$ 5 | DestinationZone2$ Graveyard | NoReveal$ True | RememberMovedToZone$ 2 | SubAbility$ Life\n\
             SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ Best | SubAbility$ Forget\n\
             SVar:Best:Count$ValidGraveyard Creature.IsRemembered$GreatestCardPower\n{FORGETS}"
        )),
        &[
            "Effect::GainLife { amount: Amount::GreatestThisWay { what: ThisWay::Milled(&Filter::CREATURE), of: CardNumber::Power, who: PlayerRel::You } }",
        ],
    );
    says(
        &sorcery(&format!(
            "A:SP$ Reveal | AnyNumber$ True | RememberRevealed$ True | SubAbility$ Life\n\
             SVar:Life:DB$ GainLife | LifeAmount$ Symbols | SubAbility$ Forget\n\
             SVar:Symbols:Remembered$ChromaSource.Red/Twice\n{FORGETS}"
        )),
        &[
            "zone: ChooseZone::Hand(PlayerRel::You), filter: &Filter::Any, min: 0, max: Amount::HandSize(PlayerRel::You), reveal_chosen: true",
            "Amount::Times { factor: 2, base: &Amount::ManaSymbolsIn { zone: ZoneSel::HandYou, filter: &Filter::IsRemembered, color: Color::Red } }",
        ],
    );
}

#[test]
fn every_exiled_card_gets_a_counter() {
    let marks = |counted: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Take\n\
             SVar:Take:DB$ Dig | DigNum$ 1 | ChangeNum$ All | Defined$ Player | DestinationZone$ Exile | ExileWithCounters$ FETCH | RememberChanged$ True | SubAbility$ Grow\n\
             SVar:Grow:DB$ PutCounter | CounterType$ P1P1 | CounterNum$ Those | SubAbility$ Forget\n\
             SVar:Those:Count$ValidExile Card.{counted}\n{FORGETS}"
        ))
    };
    says(
        &marks("IsRemembered+nonCreature"),
        &[
            "Effect::ExileTop { who: PlayerRel::EachPlayer, count: Amount::Fixed(1) }",
            "Effect::AddCountersTo { target: TargetSpec::EventObject, kind: counters::FETCH, amount: Amount::Fixed(1) }",
            "Effect::AddCounterSource { kind: CounterKind::P1P1, amount: Amount::ThisWay(ThisWay::Exiled(",
        ],
    );
    refused(&marks("nonCreature"));
}

#[test]
fn one_search_reads_as_one() {
    let search = |later: &str| {
        sorcery(&format!(
            "A:SP$ NameCard | Defined$ You | SubAbility$ Yard\n\
             SVar:Yard:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Player.Opponent | ChangeType$ Card.NamedCard | Chooser$ You | ChangeNum$ 3 | Hidden$ True | RememberChanged$ True | SubAbility$ Hand\n\
             SVar:Hand:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | DefinedPlayer$ Targeted | ChangeType$ Card.NamedCard | ChangeNum$ Left | Chooser$ You | RememberChanged$ True | Imprint$ True | SubAbility$ Library\n\
             SVar:Library:DB$ ChangeZone | Origin$ Library | Destination$ Exile | DefinedPlayer$ Targeted | ChangeType$ Card.NamedCard | ChangeNum$ Left | Chooser$ You | RememberChanged$ True | Shuffle$ True | SubAbility$ Draw\n\
             SVar:Draw:DB$ Draw | Defined$ Targeted | NumCards$ Hands | SubAbility$ Forget\n\
             SVar:Found:Remembered$Amount\n\
             SVar:Left:SVar$Found/NMinus.{later}\n\
             SVar:Hands:Imprinted$Amount\n{FORGETS}"
        ))
    };
    says(
        &search("3"),
        &[
            "Effect::LookAtChosenHand, Effect::SearchAllZonesAndExile { whose: PlayerRel::Chosen, filter: &Filter::NamedBySource, up_to: Some(3) }",
            "Effect::DrawCardsFor { amount: Amount::ThisWay(ThisWay::ExiledFromHand(&Filter::Any)), who: PlayerRel::Chosen }",
            "TargetSpec::AnyOpponent",
        ],
    );
    refused(&search("5"));
}

#[test]
fn a_prime_number_and_what_else_has_to_hold() {
    says(
        &creature(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Life | CheckSVar$ Prime\n\
             SVar:Life:DB$ GainLife | LifeAmount$ 1\n\
             SVar:Prime:Count$IsPrime Lands.New.0\n\
             SVar:Lands:Count$Valid Land.YouCtrl\n\
             SVar:New:Count$ThisTurnEntered_Battlefield_Land.YouCtrl",
        ),
        &["Condition::AmountIsPrime(Amount::CountOf { filter: &", "zone: ZoneSel::Battlefield }"],
    );
}

#[test]
fn mana_symbols_in_costs_give_sizes() {
    says(
        &creature(
            "S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddPower$ AffectedX | AddToughness$ AffectedX\n\
             SVar:AffectedX:Count$ChromaSource.White",
        ),
        &["Modifier::ModifyPTByCount(PtCount::ManaSymbolsOfAffected(Color::White))"],
    );
}

#[test]
fn several_players_mill_each_by_their_own_library() {
    let mill = |number: &str| {
        sorcery(&format!(
            "A:SP$ TargetOnly | ValidTgts$ Player | TargetMin$ 0 | TargetMax$ Max | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ Targeted | RepeatSubAbility$ Mill\n\
             SVar:Mill:DB$ Mill | Defined$ Remembered | NumCards$ Half\n\
             SVar:Half:Count$ValidLibrary {number}\n\
             SVar:Max:PlayerCountPlayers$Amount"
        ))
    };
    says(
        &mill("Card.RememberedPlayerOwn/HalfUp"),
        &[
            "Effect::Mill { amount: Amount::Half { base: &Amount::LibrarySize(PlayerRel::Recipient), round_up: true }, target: PlayerRel::Chosen }",
            "TargetReq::up_to(TargetSpec::AnyPlayer, u8::MAX)",
        ],
    );
    refused(&mill("Creature.RememberedPlayerOwn/HalfUp"));
}

#[test]
fn those_who_did_not_discard_are_counted() {
    let discard = |each: u8| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Discard\n\
             SVar:Discard:DB$ Discard | ValidTgts$ Opponent | NumCards$ {each} | RememberDiscarded$ True | Mode$ TgtChoose | TargetMin$ 0 | TargetMax$ Max | SubAbility$ Draw\n\
             SVar:Draw:DB$ Draw | NumCards$ Others | Defined$ You | SubAbility$ Forget\n\
             SVar:Others:TargetedPlayer$Amount/Minus.Remembered$Valid Land\n\
             SVar:Max:PlayerCountOpponents$Amount\n{FORGETS}"
        ))
    };
    says(
        &discard(1),
        &["left: &Amount::Players(PlayerRel::Chosen), right: &Amount::ThisWay(ThisWay::DiscardedMatching("],
    );
    // One player may have discarded two of them.
    refused(&discard(2));
}
