//! What each state of a LAN party says. The sentences are
//! `docs/play/lan-party.md`'s.

use baylee_client_core::i18n::{Lang, Phrase};
use baylee_party_client::host::Heard;
use baylee_party_client::room::{Refusal, SentDeck, TableState};
use baylee_party_client::{
    Answered, Door, Firewall, InTheWay, NoAnswer, NotIn, NotOpen, Over, Page, Question, Standing,
    Way,
};

/// Why the last question changed nothing.
pub(super) fn refusal(why: Refusal, deck: Option<&SentDeck>, lang: Lang) -> String {
    let phrase = match why {
        // The row is counted by the host, so it is looked up and never trusted.
        Refusal::DeckCard(row) => {
            let card = deck.and_then(|deck| deck.row(row));
            return card.map_or_else(
                || Phrase::LanRefusedShape.text(lang).to_owned(),
                |card| Phrase::LanRefusedCard.fill(lang, &[card]),
            );
        }
        Refusal::NoTable
        | Refusal::NoChair
        | Refusal::Taken
        | Refusal::NotSeated
        | Refusal::NotNow
        | Refusal::Changed
        | Refusal::Checking => Phrase::LanRefusedChanged,
        Refusal::NoDeck => Phrase::LanRefusedNoDeck,
        Refusal::DeckSize => Phrase::LanRefusedSize,
        Refusal::DeckShape => Phrase::LanRefusedShape,
        Refusal::NotReady => Phrase::LanRefusedNotReady,
        Refusal::Setup => Phrase::LanRefusedSetup,
        Refusal::GameType => {
            return baylee_client_core::i18n::ServerPhrase::UnsupportedGameType
                .text(lang)
                .to_owned();
        }
        Refusal::Name => Phrase::LanBadName,
        Refusal::Full => Phrase::LanFull,
        Refusal::Engine => Phrase::LanRefusedEngine,
    };
    phrase.text(lang).to_owned()
}

/// A page that is one sentence. `None` is a page with more on it.
pub(super) fn page(page: &Page, lang: Lang) -> Option<String> {
    let phrase = match page {
        Page::Inside(_) | Page::Firewall(_) => return None,
        Page::Answered(answered) => return answer(answered, lang),
        Page::Knocking => Phrase::LanKnocking,
        Page::NoAnswer(NoAnswer::Address) => Phrase::LanNoAddress,
        Page::NoAnswer(NoAnswer::Nobody) => Phrase::LanNobody,
        Page::NoAnswer(NoAnswer::NoParty) => Phrase::LanNoParty,
        Page::NotOpen(NotOpen::System) => Phrase::LanNotHere,
        Page::Opening => Phrase::LanOpening,
        Page::NotOpen(NotOpen::Name) => Phrase::LanBadName,
        Page::NotOpen(NotOpen::Port) => Phrase::LanPort,
        Page::NotOpen(NotOpen::NoNetwork) => Phrase::LanNoNetwork,
        Page::NotOpen(NotOpen::Program) | Page::Over(Over::Program) => Phrase::LanProgram,
        Page::Over(Over::Ended) => Phrase::LanEnded,
        Page::Over(Over::Removed) => Phrase::LanRemoved,
        Page::Over(Over::Lost) => Phrase::LanLost,
    };
    Some(phrase.text(lang).to_owned())
}

/// Why somebody who answered lets nobody in now, or what came of the last try.
/// `None` is an open door nobody has tried.
fn answer(answered: &Answered, lang: Lang) -> Option<String> {
    let phrase = match answered.standing {
        Standing::Locked => Phrase::LanLocked,
        Standing::Full => Phrase::LanFull,
        Standing::Version => Phrase::LanVersion,
        Standing::Wait(seconds) => {
            return Some(Phrase::LanWait.fill(lang, &[&seconds.to_string()]));
        }
        Standing::Open if answered.checking => Phrase::LanChecking,
        Standing::Open => match answered.refused? {
            NotIn::Digits => Phrase::LanDigits,
            NotIn::Code => Phrase::LanWrongCode,
            NotIn::Name => Phrase::LanBadName,
            NotIn::Lost => Phrase::LanLost,
        },
    };
    Some(phrase.text(lang).to_owned())
}

/// What keeps guests out, where the player can only change it in the system.
const fn wall_says(wall: InTheWay) -> Phrase {
    match wall {
        InTheWay::Barred => Phrase::LanBarred,
        InTheWay::Shut => Phrase::LanShut,
        InTheWay::NotPrivate => Phrase::LanNotPrivate,
        // The first two are asked about, before a party opens.
        InTheWay::Missing | InTheWay::Blocked | InTheWay::Unknown => Phrase::LanUnsaid,
    }
}

/// What the host reads before the party opens, where the system lets nobody in yet:
/// what to know first, and under it what it means.
pub(super) fn firewall(step: Firewall) -> (Vec<Phrase>, Option<Phrase>) {
    let first = match step.rule {
        InTheWay::Missing => [Phrase::LanLetThrough, Phrase::LanAsksOnce],
        InTheWay::Blocked => [Phrase::LanShutOut, Phrase::LanAsksMore],
        wall => return (vec![wall_says(wall)], None),
    };
    match step.question {
        Question::NotYet => (first.to_vec(), Some(Phrase::LanOpensPort)),
        Question::Asking => (vec![Phrase::LanAsking], None),
        Question::No => (vec![Phrase::LanSaidNo], Some(Phrase::LanOpensPort)),
    }
}

/// What the host reads about the door, the most urgent first.
pub(super) fn door(door: &Door, alone: bool, lang: Lang) -> Vec<String> {
    let mut said = Vec::new();
    match door.wall {
        None => {}
        // Windows is asked before a party opens, not while it goes on.
        Some(InTheWay::Missing | InTheWay::Blocked) => {
            said.extend([Phrase::LanLockedHere, Phrase::LanWall]);
        }
        Some(wall) => said.extend([Phrase::LanLockedHere, wall_says(wall)]),
    }
    match door.heard {
        Heard::Network => {}
        Heard::Choose if door.only_vpns() => said.push(Phrase::LanOnlyVpns),
        Heard::Choose => said.push(Phrase::LanChoose),
        Heard::Waiting => said.push(Phrase::LanNetworkGone),
        Heard::Nowhere => said.push(Phrase::LanNoNetwork),
    }
    match door.way {
        Way::Open(_) | Way::NewCode => {}
        // What keeps guests out has said it already.
        Way::Locked if door.wall.is_some() => {}
        Way::Locked => said.push(Phrase::LanLockedHere),
        Way::Guessed => said.push(Phrase::LanGuessed),
    }
    if door.crowded {
        said.push(Phrase::LanCrowded);
    }
    if alone && door.wall.is_none() && door.heard == Heard::Network {
        said.push(Phrase::LanNobodyComes);
    }
    let said = said.into_iter();
    said.map(|phrase| phrase.text(lang).to_owned()).collect()
}

/// How far a table is, where there is no chair to take.
pub(super) fn table(state: TableState, lang: Lang) -> &'static str {
    match state {
        TableState::Gathering | TableState::Starting => Phrase::LanGathering.text(lang),
        TableState::Playing => Phrase::LanPlaying.text(lang),
        TableState::Over => Phrase::LanGameOver.text(lang),
        TableState::Broken => Phrase::LanGameBroke.text(lang),
    }
}
