//! The assistant's lines in the player's language.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::assistant::TableLoops;
use baylee_client_core::assistant::steps::{Cannot, GameKind};
use baylee_client_core::lobby::shelf::format_label;
use baylee_client_core::roomplan::{
    Kind, Listed, Press as Step, Reason, Stay, What, game_of, life_of,
};
use baylee_core::preset::LoopPolicy;
use std::fmt::Write as _;

/// How long a name may be inside a line.
const NAME: usize = 24;

fn change(lang: Lang, what: &str, from: &str, to: &str) -> String {
    let words = Phrase::RoomStepsChange.fill(lang, &[what, from, to]);
    if from.is_empty() {
        // Nothing is known of what was before.
        return words.replacen(" → ", "", 1);
    }
    words
}

fn seat(lang: Lang, at: u8) -> String {
    Phrase::RoomStepsSeat.fill(lang, &[&(at + 1).to_string()])
}

/// Who `who` is: a person by name, an AI and a free chair by their seat.
pub(super) fn person(lang: Lang, table: &Table, who: u8) -> String {
    let at = table.seat_of(who).unwrap_or(who);
    match table.chair(at) {
        Some(chair) if chair.kind == Kind::Person && !chair.name.is_empty() => handle(&chair.name),
        Some(chair) if matches!(chair.kind, Kind::House | Kind::Model) => {
            Phrase::RoomStepsAiAt.fill(lang, &[&(at + 1).to_string()])
        }
        _ => seat(lang, at),
    }
}

/// A person's name without what tells two of the same name apart, cut to
/// what a line can hold.
fn handle(name: &str) -> String {
    let short = name.rsplit_once('#').map_or(name, |(name, _)| name);
    super::super::seat::display_name(short, NAME)
}

/// Who becomes the host, by their whole name: two people of one name differ
/// in what follows it, and this cannot be taken back.
pub(super) fn full_name(lang: Lang, table: &Table, who: u8) -> String {
    let at = table.seat_of(who).unwrap_or(who);
    match table.chair(at) {
        Some(chair) if chair.kind == Kind::Person && !chair.name.is_empty() => chair.name.clone(),
        _ => seat(lang, at),
    }
}

/// What stands on a chair.
pub(super) fn occupant(lang: Lang, table: &Table, at: u8) -> String {
    let Some(chair) = table.chair(at) else {
        return Phrase::PlaceAvailable.text(lang).to_owned();
    };
    match chair.kind {
        Kind::Person if !chair.name.is_empty() => handle(&chair.name),
        Kind::Person => seat(lang, at),
        Kind::House => level(lang, chair.level.as_deref()),
        Kind::Model => Phrase::RoomStepsModel.text(lang).to_owned(),
        Kind::Nobody => Phrase::PlaceAvailable.text(lang).to_owned(),
    }
}

fn level(lang: Lang, key: Option<&str>) -> String {
    crate::lobby::ai_name(lang, key.unwrap_or("steady")).to_owned()
}

pub(super) fn team(lang: Lang, table: &Table, team: u8) -> String {
    if team == 0 {
        return Phrase::RoomSolo.text(lang).to_owned();
    }
    table
        .labels
        .get(team)
        .map_or_else(|| numbered(lang, team), str::to_owned)
}

fn numbered(lang: Lang, team: u8) -> String {
    Phrase::SeatSide.fill(lang, &[&team.to_string()])
}

fn game(lang: Lang, kind: GameKind) -> String {
    match kind {
        GameKind::Commander => format_label(lang, "commander"),
        GameKind::Duel => format_label(lang, "duel"),
        GameKind::Mixed => format_label(lang, "mixed"),
        GameKind::TwoHeadedGiant => {
            let words = Phrase::CreateTemplateGiant.text(lang);
            words.split('·').next().unwrap_or(words).trim().to_owned()
        }
    }
}

fn loops(policy: LoopPolicy) -> Phrase {
    match policy {
        LoopPolicy::Off => Phrase::TableLoopsOff,
        LoopPolicy::RunOnceThenBreak => Phrase::TableLoopsBreak,
        LoopPolicy::CompRulesDraw => Phrase::TableLoopsDraw,
    }
}

/// Permanents by name, how many of each behind it.
fn cards(names: &[String]) -> Vec<String> {
    let mut found: Vec<(&str, usize)> = Vec::new();
    for name in names {
        match found.iter_mut().find(|(known, _)| known == name) {
            Some((_, n)) => *n += 1,
            None => found.push((name, 1)),
        }
    }
    let text = |(name, n): (&str, usize)| match n {
        1 => name.to_owned(),
        n => format!("{name} ×{n}"),
    };
    found.into_iter().map(text).collect()
}

fn decks(lang: Lang, player: &str, names: &[&str]) -> String {
    match names {
        [] => Phrase::RoomStepsDeckOwn.fill(lang, &[player]),
        [one] => Phrase::RoomStepsDeck.fill(lang, &[player, one]),
        all => {
            let mut list = String::new();
            for (at, name) in all.iter().enumerate() {
                let _ = write!(list, "{}{name}", if at == 0 { "" } else { ", " });
            }
            Phrase::RoomStepsDecks.fill_count(
                lang,
                all.len(),
                &[&all.len().to_string(), player, &list],
            )
        }
    }
}

/// A room's rule: what it is called, what holds and what would.
fn rule(lang: Lang, table: &Table, what: &What) -> Option<String> {
    let number = |phrase: Phrase, from: &str, to: &str| change(lang, phrase.text(lang), from, to);
    let setup = &table.setup;
    Some(match what {
        What::Chairs(n) => number(
            Phrase::RoomPlayers,
            &table.chairs.len().to_string(),
            &n.to_string(),
        ),
        What::Game(kind) => {
            let mut to = game(lang, *kind);
            // The game brings its own life, which nobody asked for by name.
            let life = life_of(table, *kind);
            if life != setup.starting_life {
                let life = Phrase::RoomSeatLife.fill(lang, &[&life.to_string()]);
                let _ = write!(to, ", {life}");
            }
            number(Phrase::CheckFormat, &game(lang, game_of(table)), &to)
        }
        What::Life(n) => number(
            Phrase::CreateLife,
            &setup.starting_life.to_string(),
            &n.to_string(),
        ),
        What::Mulligans(n) => number(
            Phrase::CreateMulligans,
            &setup.free_mulligans.to_string(),
            &n.to_string(),
        ),
        What::Loops(rule) => {
            let to = match rule {
                TableLoops::Off => Phrase::TableLoopsOff,
                TableLoops::Break => Phrase::TableLoopsBreak,
                TableLoops::Draw => Phrase::TableLoopsDraw,
            };
            let from = setup.loop_policy;
            let from = from.map_or("", |policy| loops(policy).text(lang));
            number(Phrase::CreateLoops, from, to.text(lang))
        }
        What::Name(name) => number(Phrase::RoomName, &table.name, name),
        What::BanList(list) => ban_list(lang, table, list.as_ref().map(|list| list.name.as_str())),
        _ => return None,
    })
}

/// What somebody would start with beside the rules.
fn start(lang: Lang, table: &Table, what: &What) -> Option<String> {
    let who = |who: u8| person(lang, table, who);
    Some(match what {
        What::Start {
            who: player,
            life,
            cards: names,
            unknown,
        } => {
            let mut parts: Vec<String> = life
                .iter()
                .map(|n| Phrase::RoomSeatLife.fill(lang, &[&n.to_string()]))
                .collect();
            parts.extend(cards(names));
            // What the answer called it is not shown: it is no card's name.
            parts.extend(unknown.then(|| Phrase::RoomStepsCardUnknown.text(lang).to_owned()));
            let at = table.seat_of(*player).unwrap_or(*player);
            let has = table.setup.seats.get(usize::from(at));
            let more = !names.is_empty() && has.is_some_and(|has| !has.permanents.is_empty());
            if more {
                Phrase::RoomStepsStartMore
            } else {
                Phrase::RoomStepsStart
            }
            .fill(lang, &[&who(*player), &parts.join(", ")])
        }
        What::ClearStart { who: player } => {
            Phrase::RoomStepsStartPlain.fill(lang, &[&who(*player)])
        }
        What::CopyStart { who: player, from } => {
            Phrase::RoomStepsStartLike.fill(lang, &[&who(*player), &who(*from)])
        }
        _ => return None,
    })
}

/// What a line would change. `table` is the room before it.
pub(super) fn line(lang: Lang, table: &Table, what: &What) -> String {
    if let Some(words) = rule(lang, table, what).or_else(|| start(lang, table, what)) {
        return words;
    }
    let who = |who: u8| person(lang, table, who);
    let on_seat = |who: u8, to: &str| {
        let at = table.seat_of(who).unwrap_or(who);
        change(lang, &seat(lang, at), &occupant(lang, table, at), to)
    };
    match what {
        What::Seats(_) => Phrase::RoomStepsSeating.text(lang).to_owned(),
        What::Spread => Phrase::RoomStepsSpread.text(lang).to_owned(),
        What::Team {
            who: player,
            team: to,
        } => {
            let at = table.seat_of(*player).unwrap_or(*player);
            let now = table.chair(at).map_or(0, |chair| chair.team);
            change(
                lang,
                &who(*player),
                &team(lang, table, now),
                &team(lang, table, *to),
            )
        }
        What::Fix { who: player, fixed } => if *fixed {
            Phrase::RoomStepsFix
        } else {
            Phrase::RoomStepsUnfix
        }
        .fill(lang, &[&who(*player)]),
        What::Chairs(n) => number(
            Phrase::RoomPlayers,
            table.chairs.len().to_string(),
            n.to_string(),
        ),
        What::Game(kind) => number(
            Phrase::CheckFormat,
            game(lang, game_of(table)),
            game(lang, *kind),
        ),
        What::Life(n) => number(
            Phrase::CreateLife,
            setup.starting_life.to_string(),
            n.to_string(),
        ),
        What::Mulligans(n) => number(
            Phrase::CreateMulligans,
            setup.free_mulligans.to_string(),
            n.to_string(),
        ),
        What::Loops(rule) => {
            let to = match rule {
                TableLoops::Off => Phrase::TableLoopsOff,
                TableLoops::Break => Phrase::TableLoopsBreak,
                TableLoops::Draw => Phrase::TableLoopsDraw,
            };
            number(
                Phrase::CreateLoops,
                setup
                    .loop_policy
                    .map(|policy| loops(policy).text(lang).to_owned())
                    .unwrap_or_default(),
                to.text(lang).to_owned(),
            )
        }
        What::Start {
            who: player,
            life,
            cards: names,
            unknown,
        } => {
            let mut parts: Vec<String> = life
                .iter()
                .map(|n| Phrase::RoomSeatLife.fill(lang, &[&n.to_string()]))
                .collect();
            parts.extend(cards(names));
            parts.extend(unknown.clone());
            Phrase::RoomStepsStart.fill(lang, &[&who(*player), &parts.join(", ")])
        }
        What::ClearStart { who: player } => {
            Phrase::RoomStepsStartPlain.fill(lang, &[&who(*player)])
        }
        What::CopyStart { who: player, from } => {
            Phrase::RoomStepsStartLike.fill(lang, &[&who(*player), &who(*from)])
        }
        What::Name(name) => number(Phrase::RoomName, table.name.clone(), name.clone()),
        What::TeamName { team: at, name } => change(
            lang,
            &numbered(lang, *at),
            &team(lang, table, *at),
            name.as_deref().unwrap_or(&numbered(lang, *at)),
        ),
        What::BanList(list) => ban_list(lang, table, list.as_ref().map(|(_, name)| name.as_str())),
        What::House { who, level: key } => on_seat(*who, &level(lang, *key)),
        What::Model { who, model } => on_seat(
            *who,
            model
                .as_ref()
                .map_or(Phrase::RoomStepsModel.text(lang), |(_, name)| name),
        ),
        What::Open { who } => on_seat(*who, Phrase::PlaceAvailable.text(lang)),
        What::Decks {
            who: player,
            decks: given,
        } => {
            let names: Vec<&str> = given.iter().map(|(_, name)| name.as_str()).collect();
            decks(lang, &who(*player), &names)
        }
        What::Host { who: player } => {
            Phrase::RoomStepsHost.fill(lang, &[&full_name(lang, table, *player)])
        }
        What::Invite => Phrase::RoomCopyInvite.text(lang).to_owned(),
        What::Ready(true) => Phrase::RoomStepsReady.text(lang).to_owned(),
        What::Ready(false) => Phrase::RoomStepsNotReady.text(lang).to_owned(),
        What::Begin => Phrase::RoomStepsBegin.text(lang).to_owned(),
        What::Cannot(what) => cannot(lang, *what),
        // Said above.
        What::Chairs(_)
        | What::Game(_)
        | What::Life(_)
        | What::Mulligans(_)
        | What::Loops(_)
        | What::Name(_)
        | What::BanList(_)
        | What::Start { .. }
        | What::ClearStart { .. }
        | What::CopyStart { .. } => String::new(),
    }
}

fn ban_list(lang: Lang, table: &Table, to: Option<&str>) -> String {
    let none = Phrase::ListNone.text(lang);
    let from = match &table.list {
        None => none.to_owned(),
        // A shared list may come without a name.
        Some(list) if list.name.is_empty() => "…".to_owned(),
        Some(list) => list_name(lang, list),
    };
    let both = format!("{from} → {}", to.unwrap_or(none));
    Phrase::RoomRulesList.fill(lang, &[&both])
}

/// An official list goes by its format in a listing, and nobody's own does.
fn list_name(lang: Lang, list: &Listed) -> String {
    baylee_client_core::deckcheck::format_phrase(&list.name)
        .filter(|_| list.builtin)
        .map_or_else(|| list.name.clone(), |phrase| phrase.text(lang).to_owned())
}

fn cannot(lang: Lang, what: Cannot) -> String {
    match what {
        Cannot::RemovePlayer => Phrase::RoomStepsNoRemove,
        Cannot::PlayerDeck => Phrase::RoomStepsNoPlayerDeck,
        Cannot::PlayerName => Phrase::RoomStepsNoPlayerName,
        Cannot::PlayerReady => Phrase::RoomStepsNoPlayerReady,
        Cannot::Password => {
            return Phrase::RoomStepsNoPassword.fill(lang, &[Phrase::SheetEditRules.text(lang)]);
        }
        Cannot::Clock => Phrase::RoomStepsNoClock,
        Cannot::Spectators => Phrase::RoomStepsNoSpectators,
        Cannot::CardDetails => Phrase::RoomStepsNoCardDetails,
        Cannot::OwnModel => Phrase::RoomStepsNoOwnModel,
        Cannot::Leave => Phrase::RoomStepsNoLeave,
        Cannot::Unclear => Phrase::RoomStepsNoUnclear,
        Cannot::Start => Phrase::RoomStepsNoStart,
        Cannot::Other => Phrase::RoomStepsNoOther,
    }
    .text(lang)
    .to_owned()
}

/// Why a line cannot be done.
pub(super) fn reason(lang: Lang, why: &Reason) -> String {
    match why {
        Reason::Asked(what) => return cannot(lang, *what),
        Reason::DeckRefused(name) => return Phrase::RoomStepsNoDeckFits.fill(lang, &[name]),
        Reason::UnknownCard => Phrase::RoomStepsNoCard,
        Reason::NoSeat => Phrase::RoomStepsNoSeat,
        Reason::Gone => Phrase::RoomStepsNoGone,
        Reason::Taken => Phrase::RoomStepsNoTaken,
        Reason::NobodyThere => Phrase::RoomStepsNoNobody,
        Reason::ModelStays => Phrase::RoomStepsNoModelMove,
        Reason::NoMoves => Phrase::RoomStepsNoMoves,
        Reason::NoTeams => Phrase::RoomStepsNoTeams,
        Reason::PersonStays => Phrase::RoomStepsNoPersonStays,
        Reason::GiantSeats => Phrase::RoomStepsNoGiantSeats,
        Reason::GiantLife => Phrase::RoomStepsNoGiantLife,
        Reason::TooManyCards => Phrase::RoomStepsNoManyCards,
        Reason::NoDeck => Phrase::RoomStepsNoDeck,
        Reason::OneDeck => Phrase::RoomStepsNoOneDeck,
        Reason::TooManyDecks => Phrase::RoomStepsNoManyDecks,
        Reason::OldServer => Phrase::RoomStepsNoOldServer,
        Reason::WhichModel => Phrase::RoomStepsNoWhichModel,
        Reason::NoModel => Phrase::RoomStepsNoModel,
        Reason::BadName => Phrase::RoomStepsNoName,
        Reason::NoTeam => Phrase::RoomStepsNoTeam,
        Reason::NotAPerson => Phrase::RoomStepsNoPerson,
        Reason::Local => Phrase::RoomStepsNoLocal,
        Reason::NotReady => Phrase::RoomStepsNoReady,
        Reason::HostStarts => Phrase::RoomStepsNoHostReady,
        Reason::FreeSeats => Phrase::RoomStepsNoFreeSeats,
        Reason::OneSide => Phrase::RoomStepsNoOneSide,
        Reason::NoWay => Phrase::RoomStepsNoWay,
    }
    .text(lang)
    .to_owned()
}

/// A press under way, or the one it stopped at. `table` is the room before
/// it.
pub(super) fn press(lang: Lang, table: &Table, step: &Step, names: &Facts) -> String {
    let who = |at: u8| person(lang, table, table.chair(at).map_or(at, |chair| chair.who));
    let on_seat = |at: u8, to: &str| change(lang, &seat(lang, at), &occupant(lang, table, at), to);
    match step {
        Step::Cancel { from, to } | Step::Place { from, to } | Step::Follow { from, to } => {
            change(lang, &who(*from), &seat(lang, *from), &seat(lang, *to))
        }
        Step::Fix { seat, fixed: true } => Phrase::RoomStepsFix.fill(lang, &[&who(*seat)]),
        Step::Fix { seat, fixed: false } => Phrase::RoomStepsUnfix.fill(lang, &[&who(*seat)]),
        Step::Team { seat, team: to } => change(
            lang,
            &who(*seat),
            &team(
                lang,
                table,
                table.chair(*seat).map_or(0, |chair| chair.team),
            ),
            &team(lang, table, *to),
        ),
        Step::Open { seat } => on_seat(*seat, Phrase::PlaceAvailable.text(lang)),
        Step::House { seat, level: key } => on_seat(*seat, &level(lang, Some(key))),
        Step::Model { seat, profile } => on_seat(
            *seat,
            names
                .models
                .iter()
                .find(|(id, _)| id == profile)
                .map_or(Phrase::RoomStepsModel.text(lang), |(_, name)| name),
        ),
        Step::Configure { .. } => Phrase::RoomStepsGroupRules.text(lang).to_owned(),
        Step::Decks {
            seat, decks: given, ..
        } => {
            let named: Vec<&str> = given
                .iter()
                .filter_map(|id| names.decks.iter().find(|deck| deck.id == *id))
                .map(|deck| deck.name.as_str())
                .collect();
            decks(lang, &who(*seat), &named)
        }
        Step::BanList { list } => {
            ban_list(lang, table, list.as_ref().map(|list| list.name.as_str()))
        }
        Step::TeamName { team: at, name } => {
            let plain = numbered(lang, *at);
            let to = if name.is_empty() { &plain } else { name };
            change(lang, &plain, &team(lang, table, *at), to)
        }
        Step::Invite => Phrase::RoomCopyInvite.text(lang).to_owned(),
        Step::Host { seat } => {
            let who = table.chair(*seat).map_or(*seat, |chair| chair.who);
            Phrase::RoomStepsHost.fill(lang, &[&full_name(lang, table, who)])
        }
        Step::Begin => Phrase::RoomStepsBegin.text(lang).to_owned(),
    }
}

/// What an undo left as it was.
pub(super) const fn stay(what: Stay) -> Phrase {
    match what {
        Stay::Model => Phrase::RoomStepsStayModel,
        Stay::Decks => Phrase::RoomStepsStayDecks,
        Stay::OwnDeck => Phrase::RoomStepsStayOwnDeck,
        Stay::BanList => Phrase::RoomStepsStayList,
        Stay::Ready => Phrase::RoomStepsStayReady,
    }
}
