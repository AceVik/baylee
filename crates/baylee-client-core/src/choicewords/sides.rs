//! The sides of a choice a card names itself: a Siege's "Khans" and
//! "Dragons" (CR 614.12), "fame" and "fortune" that each opponent chooses
//! between.
//!
//! The definition carries those names in English, for the engine's own log.
//! A name is told in the player's language; where the definition wrote a
//! sentence instead of a name, the row says what the side does.

use baylee_cards_dsl::effect::MultiPlayerChoice;
use baylee_cards_dsl::{Amount, Effect, Filter, PlayerRel, ZoneRef};

use super::words;
use crate::i18n::{Lang, Phrase};

/// The name of the side a card calls `label`; `None` where that is a
/// sentence, or a name this table has not learnt.
pub(super) fn named(lang: Lang, label: &str) -> Option<String> {
    let phrase = match label {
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
        _ => return None,
    };
    Some(phrase.text(lang).to_owned())
}

/// What choosing side `at` of `choice` is called, or else does to the player
/// who chooses it.
pub(super) fn chosen(lang: Lang, choice: &'static MultiPlayerChoice, at: usize) -> Option<String> {
    named(lang, choice.labels.get(at)?).or_else(|| does(lang, choice.branches.get(at)?))
}

/// The words of a side's instructions, every one of them about the player
/// who chose it: the event's player while a branch runs.
fn does(lang: Lang, branch: &'static [Effect]) -> Option<String> {
    let one = |phrase: Phrase| phrase.text(lang).to_owned();
    if branch.is_empty() {
        return words::together(lang, vec![one(Phrase::OptionNothing)]);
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
            _ => return None,
        });
    }
    words::together(lang, said)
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
