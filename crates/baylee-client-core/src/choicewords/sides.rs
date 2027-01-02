//! The sides of a choice a card names itself: a Siege's "Khans" and
//! "Dragons" (CR 614.12), "fame" and "fortune" that each opponent chooses
//! between.
//!
//! The definition carries those names in English, for the engine's own log.
//! A name is told in the player's language; where the definition wrote a
//! sentence instead of a name, the row says what the side does.

use baylee_cards_dsl::effect::{
    MultiPlayerChoice, PlayCostMode, PlayCount, PlaySource, RevealUntilFound, RevealUntilRest,
};
use baylee_cards_dsl::{Amount, Effect, Filter, PlayerRel, TargetSpec, TokenDef, ZoneRef};

use super::words;
use crate::i18n::{Lang, Phrase};

/// The name of the side a card calls `label`; `None` where that is a
/// sentence, or a name this table has not learnt.
pub(super) fn named(lang: Lang, label: &str) -> Option<String> {
    // A definition may write a side as its sentence stands, with the full stop.
    let phrase = match label.trim_end_matches('.') {
        "Khans" => Phrase::SideKhans,
        "Dragons" => Phrase::SideDragons,
        "Abzan" => Phrase::SideAbzan,
        "Jeskai" => Phrase::SideJeskai,
        "Mardu" => Phrase::SideMardu,
        "Sultai" => Phrase::SideSultai,
        "Temur" => Phrase::SideTemur,
        "War" => Phrase::SideWar,
        "Peace" => Phrase::SidePeace,
        "Money" => Phrase::SideMoney,
        "Friends" => Phrase::SideFriends,
        "Secrets" => Phrase::SideSecrets,
        "Fame" => Phrase::SideFame,
        "Fortune" => Phrase::SideFortune,
        "Silence" => Phrase::SideSilence,
        "Snitch" => Phrase::SideSnitch,
        "Believe" => Phrase::SideBelieve,
        "Doubt" => Phrase::SideDoubt,
        "NCR" => Phrase::SideNcr,
        "Legion" => Phrase::SideLegion,
        "Odd" => Phrase::FilterOdd,
        "Even" => Phrase::FilterEven,
        "Brotherhood" => Phrase::SideBrotherhood,
        "Enclave" => Phrase::SideEnclave,
        "Mirran" => Phrase::SideMirran,
        "Phyrexian" => Phrase::SidePhyrexian,
        "Artifact" => Phrase::KindArtifact,
        "Creature" => Phrase::KindCreature,
        "Land" => Phrase::KindLand,
        "Non-Aura enchantment" => Phrase::SideNonAuraEnchantment,
        _ => return words::of_label(lang, label),
    };
    Some(phrase.text(lang).to_owned())
}

/// What choosing side `at` of `choice` is called, or else does to the player
/// who chooses it.
pub(super) fn chosen(lang: Lang, choice: &'static MultiPlayerChoice, at: usize) -> Option<String> {
    named(lang, choice.labels.get(at)?).or_else(|| does(lang, choice, choice.branches.get(at)?))
}

/// The words of a side's instructions, said to the player who chose it: the
/// event's player while a branch runs, and the target where a target chooses.
/// "You" in them is the player whose card it is.
fn does(
    lang: Lang,
    choice: &'static MultiPlayerChoice,
    branch: &'static [Effect],
) -> Option<String> {
    let one = |phrase: Phrase| phrase.text(lang).to_owned();
    let counted = |phrase: Phrase, n: u32| Some(phrase.text_count(lang, usize::try_from(n).ok()?));
    let chooser = |who: PlayerRel| {
        who == PlayerRel::EventPlayer || (who == PlayerRel::Chosen && who == choice.players)
    };
    if branch.is_empty() {
        return Some(words::nothing(lang));
    }
    let mut said = Vec::new();
    for effect in branch {
        said.push(match effect {
            Effect::ExileHand {
                who: PlayerRel::EventPlayer,
            } => one(Phrase::OptionExileHand),
            Effect::DiscardHand {
                who: PlayerRel::EventPlayer,
            } => one(Phrase::OptionDiscardHand),
            Effect::ShuffleIntoLibrary {
                who: PlayerRel::EventPlayer,
                hand: true,
                graveyard: true,
                ..
            } => one(Phrase::OptionShuffleHandGraveyard),
            Effect::DrawCardsFor {
                who: PlayerRel::EventPlayer,
                amount,
            } => drawn(lang, *amount)?,
            Effect::DiscardForPlayers { who, count } if chooser(*who) => {
                Phrase::OptionDiscard.text_count(lang, usize::from(*count))
            }
            Effect::LoseLife {
                amount: Amount::Fixed(n),
                target,
            } if chooser(*target) => counted(Phrase::OptionLoseLife, *n)?,
            Effect::SacrificeFilter { who, filter } if chooser(*who) => {
                words::sacrificed_own(lang, filter)?
            }
            Effect::AddCounterFilter {
                filter: Filter::This,
                kind,
                amount: Amount::Fixed(n),
            } => words::counted_counters(lang, Phrase::OptionPutCountersHere, *kind, *n)?,
            Effect::DrawCards {
                amount: Amount::Fixed(n),
            } => counted(Phrase::FacedControllerDraws, *n)?,
            Effect::Surveil {
                amount: Amount::Fixed(n),
            } => counted(Phrase::FacedControllerSurveils, *n)?,
            Effect::CreateToken { token } => tokens(lang, token, 1)?,
            Effect::CreateTokenN {
                token,
                amount: Amount::Fixed(n),
            } => tokens(lang, token, *n)?,
            Effect::CaptureAffected {
                first: [first],
                then: [then],
            } => by_mana_value(lang, first, then, chooser)?,
            _ => played(lang, effect, chooser)?,
        });
    }
    words::together(lang, said)
}

/// What the player whose card it is casts, or puts onto the battlefield.
fn played(
    lang: Lang,
    effect: &'static Effect,
    chooser: impl Fn(PlayerRel) -> bool,
) -> Option<String> {
    Some(match effect {
        Effect::RevealUntilThen {
            library,
            filter,
            count: Amount::Fixed(1),
            max_revealed: None,
            exile_while_revealing: true,
            found: RevealUntilFound::Exile,
            rest: RevealUntilRest::Exile,
            then:
                [
                    Effect::Play {
                        source: PlaySource::Subject(TargetSpec::EventObject),
                        controller: PlayerRel::You,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        optional: true,
                        ..
                    },
                ],
        } if chooser(*library) && **filter == Filter::NONLAND => {
            Phrase::FacedExileFreeCast.text(lang).to_owned()
        }
        Effect::Play {
            source:
                PlaySource::Zone {
                    zone: ZoneRef::Hand,
                    owner: PlayerRel::You,
                },
            filter: Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            optional: true,
            ..
        } => Phrase::FacedControllerCastsFree.text(lang).to_owned(),
        Effect::PutFromHandOntoBattlefield {
            tapped: false,
            filter: Filter::Or(kinds),
            mana_value: None,
            optional: true,
        } => {
            let kinds = kinds
                .iter()
                .map(|kind| match kind {
                    Filter::HasSubtype(subtype) => words::subtype_name(lang, *subtype),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            Phrase::FacedControllerPutsFromHand.fill(lang, &[&kinds.join(" / ")])
        }
        _ => return None,
    })
}

/// Tokens the player whose card it is creates.
fn tokens(lang: Lang, token: &TokenDef, n: u32) -> Option<String> {
    let name = crate::type_names::name(token.name, lang);
    Some(match n {
        1 => Phrase::FacedControllerToken.fill(lang, &[name]),
        _ => Phrase::FacedControllerTokens.fill_count(lang, usize::try_from(n).ok()?, &[name]),
    })
}

/// "Cards are milled or exiled, and their total mana value is what it costs
/// you": two instructions that only make sense read together.
fn by_mana_value(
    lang: Lang,
    first: &'static Effect,
    then: &'static Effect,
    chooser: impl Fn(PlayerRel) -> bool,
) -> Option<String> {
    let damage = matches!(then, Effect::DealDamage {
        amount: Amount::RememberedManaValue,
        target: TargetSpec::Player(hit),
    } if chooser(*hit));
    let life = matches!(then, Effect::LoseLife {
        amount: Amount::RememberedManaValue,
        target,
    } if chooser(*target));
    let counted = |phrase: Phrase, n: u32| Some(phrase.text_count(lang, usize::try_from(n).ok()?));
    match first {
        Effect::Mill {
            amount: Amount::Fixed(n),
            target: PlayerRel::You,
        } if damage => counted(Phrase::FacedMillDamage, *n),
        Effect::Mill {
            amount: Amount::CountersOnSource(kind),
            target: PlayerRel::You,
        } if life => {
            let counter = crate::interaction::counter_label_counted(*kind, lang, 1);
            Some(Phrase::FacedMillLoseLife.fill(lang, &[&counter]))
        }
        Effect::ExileTop {
            who,
            count: Amount::Fixed(n),
        } if damage && chooser(*who) => counted(Phrase::FacedExileDamage, *n),
        _ => None,
    }
}

fn drawn(lang: Lang, amount: Amount) -> Option<String> {
    Some(match amount {
        Amount::Fixed(n) => Phrase::OptionDraw.text_count(lang, usize::try_from(n).ok()?),
        // The number is the energy paid for the spell (Wheel of Potential).
        // The question does not carry it, so the row says where it is from.
        Amount::ResolutionChosenNumber => Phrase::OptionDrawPerEnergy.text(lang).to_owned(),
        Amount::GreatestManaValueAmong(Filter::And(
            [
                Filter::IsCommander,
                Filter::OwnedBy(PlayerRel::EventPlayer),
                Filter::InZone(ZoneRef::BattlefieldOrCommand),
            ],
        )) => Phrase::OptionDrawCommander.text(lang).to_owned(),
        _ => return None,
    })
}
