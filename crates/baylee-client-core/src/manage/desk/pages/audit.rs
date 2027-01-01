//! What was ordered at the gateway: who, what, to what, and how it ended.

use super::super::moments::seconds;
use super::super::orders::update_mode;
use super::super::own;
use super::super::wanted::Wanted;
use super::super::{Answered, Question};
use super::{Act, Block, Cell, Column, Control, Cx, Detail, Page, Phrase, Row, State, Table, Tone};
use crate::i18n::Lang;
use crate::manage::ordered::Ordered;
use crate::manage::say;
use crate::manage::server::UpdateMode;

/// What an order did, in words; the gateway's own for one this client does not
/// know.
fn deed(lang: Lang, action: &str) -> String {
    let phrase = match action {
        "account.ban" => Phrase::ManageOrderedBan,
        "account.sign_out" => Phrase::ManageSignedOutHere,
        "account.tell" => Phrase::ManageToldPlayer,
        "account.unban" => Phrase::ManageOrderedUnban,
        "account.delete" => Phrase::ManageOrderedDelete,
        "card.block" => Phrase::ManageOrderedBlock,
        "card.unblock" => Phrase::ManageOrderedUnblock,
        "announcement.make" => Phrase::ManageOrderedAnnounce,
        "announcement.end" => Phrase::ManageOrderedEndNotice,
        "table.say" => Phrase::ManageOrderedSay,
        "table.remove" => Phrase::ManageOrderedRemove,
        "game.close" => Phrase::ManageOrderedClose,
        "maintenance.begin" | "maintenance.plan" => Phrase::ManageOrderedMaintenance,
        "maintenance.end" | "maintenance.drop" => Phrase::ManageOrderedMaintenanceEnd,
        "limit.set" => Phrase::ManageOrderedLimit,
        "switch.set" => Phrase::ManageOrderedSwitch,
        "threshold.set" => Phrase::ManageOrderedThreshold,
        "log.level" => Phrase::ManageOrderedLog,
        "db.upkeep" => Phrase::ManageOrderedUpkeep,
        "ai.enable" | "llm.profile.enable" => Phrase::ManageOrderedModelOn,
        "ai.disable" | "llm.profile.disable" => Phrase::ManageOrderedModelOff,
        "update.look" => Phrase::ManageOrderedUpdateLook,
        "update.install" => Phrase::ManageOrderedUpdateInstall,
        "update.agree" => Phrase::ManageOrderedUpdateAgree,
        "update.hold" => Phrase::ManageOrderedUpdateHold,
        "update.back" => Phrase::ManageOrderedUpdateBack,
        "part.restart" => Phrase::ManageOrderedRestart,
        "backup.start" => Phrase::ManageOrderedBackup,
        "auth_mode.set" => Phrase::ManageOrderedDoor,
        "terms.publish" => Phrase::ManageOrderedTerms,
        "central.link" => Phrase::ManageOrderedLink,
        "central.unlink" => Phrase::ManageOrderedUnlink,
        other if other.starts_with("llm.") => Phrase::ManageOrderedModel,
        other => return other.to_owned(),
    };
    phrase.text(lang).to_owned()
}

/// What it is about.
fn about(lang: Lang, order: &Ordered) -> Cell {
    if let Some(player) = &order.player {
        return Cell::text(player.handle.clone());
    }
    if let Some(card) = &order.card {
        return Cell::text(card.clone());
    }
    let Some(object) = order.object.as_deref() else {
        return Cell::unknown(lang);
    };
    match &*order.action {
        "limit.set" => Cell::text(own::limit(lang, object)),
        "switch.set" => Cell::text(own::switch(lang, object)),
        "db.upkeep" => Cell::text(own::task(lang, object)),
        "log.level" => Cell::text(own::log(lang, object)),
        // The beginning of an id tells two apart; a copy has all of it.
        _ if uuid::Uuid::parse_str(object).is_ok() => Cell {
            copied: Some(object.to_owned()),
            hint: Some(object.to_owned()),
            ..Cell::text(object.rsplit('-').next().unwrap_or(object))
        }
        .meant(Tone::Quiet),
        _ => Cell::text(object),
    }
}

/// The part of `value` called `name`, as the gateway writes several:
/// `starts_in=10 minutes=60 end_games=false`.
fn part<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    value.split(' ').find_map(|part| {
        let (key, value) = part.split_once('=')?;
        (key == name).then_some(value)
    })
}

/// How long a maintenance lasts. What became of the games stands beside it once
/// one points at it, and in a copy: it is too long for the table.
fn maintenance(lang: Lang, lasts: String, ends_games: bool) -> Cell {
    let games = if ends_games {
        Phrase::ManageGamesEnd
    } else {
        Phrase::ManageGamesKept
    };
    let games = format!(
        "{}: {}",
        Phrase::ManageGamesThen.text(lang),
        games.text(lang)
    );
    Cell {
        copied: Some(format!("{lasts} · {games}")),
        hint: Some(games),
        ..Cell::text(lasts)
    }
}

/// The value it gave, in words.
fn value(lang: Lang, order: &Ordered) -> Cell {
    let Some(value) = order.value.as_deref() else {
        return Cell::unknown(lang);
    };
    let object = order.object.as_deref().unwrap_or_default();
    let minutes = || {
        let minutes: u64 = part(value, "minutes")?.parse().ok()?;
        Some(say::duration(lang, minutes.checked_mul(60)?))
    };
    let said = match &*order.action {
        "limit.set" => value
            .parse()
            .ok()
            .map(|to| own::limited(lang, object, Some(to))),
        "switch.set" => match (object, value) {
            ("updates", "install") => Some(update_mode(UpdateMode::Install)),
            ("updates", "tell") => Some(update_mode(UpdateMode::Tell)),
            ("updates", "off") => Some(update_mode(UpdateMode::Off)),
            (_, "on") => Some(Phrase::ManageIsOn),
            (_, "off") => Some(Phrase::ManageIsOff),
            _ => None,
        }
        .map(|phrase| phrase.text(lang).to_owned()),
        "log.level" => minutes(),
        "auth_mode.set" => crate::manage::ordered::mode(value)
            .map(|index| crate::manage::ordered::MODES[index].1.text(lang).to_owned()),
        "maintenance.begin" | "maintenance.plan" => {
            return minutes().map_or_else(
                || Cell::text(value),
                |lasts| maintenance(lang, lasts, part(value, "end_games") == Some("true")),
            );
        }
        _ => None,
    };
    Cell::text(said.unwrap_or_else(|| value.to_owned()))
}

pub(super) fn orders(cx: &Cx<'_>, controls: &mut Vec<Control>) -> Page {
    let lang = cx.lang;
    let mut found: Vec<&Ordered> = Vec::new();
    let mut before = None;
    let mut kept = 0;
    for page in 0..=cx.further("orders") {
        let asked = Question::Orders {
            before: before.take(),
        };
        let answer = if page == 0 {
            cx.at_gateway(asked)?
        } else if let Some(answer) = cx.know(&Wanted::Gateway(asked)) {
            answer
        } else {
            break;
        };
        let Answered::Orders(answer) = answer else {
            return Err(State::Loading);
        };
        found.extend(&answer.orders);
        kept = answer.kept_days;
        before.clone_from(&answer.next);
        if before.is_none() {
            break;
        }
    }
    let rows = found.iter().map(|order| row(cx, order)).collect();
    controls.push(cx.find(Phrase::ManageFindHere));
    Ok(vec![
        Block::Table(Table {
            id: "orders",
            about: 2,
            columns: vec![
                Column::text(cx.text(Phrase::ManageWhen), 8.0).growing(0.4),
                Column::text(cx.text(Phrase::ManageBy), 8.0).growing(0.6),
                Column::text(cx.text(Phrase::ManageDidWhat), 16.0).growing(1.4),
                Column::text(cx.text(Phrase::ManageAbout), 14.0).growing(1.2),
                Column::text(cx.text(Phrase::ManageValue), 8.0)
                    .growing(1.0)
                    .spare(1),
                Column::text(cx.text(Phrase::ManageResult), 12.0)
                    .growing(0.4)
                    .spare(2),
                Column::text(cx.text(Phrase::ManageDoor), 8.0)
                    .growing(0.4)
                    .spare(3),
            ],
            rows,
            per_page: 15,
            more: before.is_some(),
            empty: Some(cx.text(Phrase::ManageNothingYet)),
            ..Table::default()
        }),
        Block::Note(
            Phrase::ManageOrdersKept.fill(lang, &[&kept.to_string()]),
            Tone::Quiet,
        ),
    ])
}

fn row(cx: &Cx<'_>, order: &Ordered) -> Row {
    let lang = cx.lang;
    let (how, tone) = match order.done {
        Some(true) => (Phrase::ManageRunDone, Tone::Plain),
        Some(false) => (Phrase::ManageNotCarriedOut, Tone::Warn),
        None => (Phrase::ManageEndNotSaid, Tone::Quiet),
    };
    let door = match &*order.door {
        "client" => cx.text(Phrase::ManageDoorClient),
        "console" => cx.text(Phrase::ManageDoorConsole),
        other => other.to_owned(),
    };
    #[expect(clippy::cast_precision_loss, reason = "a moment, to be sorted by")]
    let at = seconds(&order.at).unwrap_or(0) as f64;
    let mut row = Row::new(
        order.id.clone(),
        vec![
            Cell::ordered(cx.clock.said(lang, &order.at), at),
            order
                .by
                .as_ref()
                .map_or_else(|| Cell::unknown(lang), Cell::text),
            Cell::text(deed(lang, &order.action)),
            about(lang, order),
            value(lang, order),
            Cell::text(cx.text(how)).meant(tone),
            Cell::text(door),
        ],
    );
    if matches!(&cx.desk.detail, Some(Detail::Line { table: "orders", key, .. }) if *key == order.id)
    {
        use super::super::code::Language;
        for (snapshot, caption) in [
            (&order.before, Phrase::ManageCodeBefore),
            (&order.after, Phrase::ManageCodeAfter),
        ] {
            if let Some(value) = snapshot {
                row.detail.push(Block::Code {
                    lang: Language::Json,
                    title: cx.text(caption),
                    text: serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string()),
                });
            }
        }
        if row.detail.is_empty()
            && let Some(value) = &order.value
        {
            // Keep a translated duration or setting alongside the raw value.
            if row.cells[4].text == *value {
                row.replaces = Some(4);
            }
            row.detail.push(Block::Code {
                lang: Language::Toml,
                title: cx.text(Phrase::ManageValue),
                text: value.clone(),
            });
        }
    }
    row.leads.extend(order.player.as_ref().map(|player| {
        Control::press(
            player.handle.clone(),
            Act::Open(Detail::Player(player.id.clone())),
        )
    }));
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(action: &str, object: &str, value: &str) -> Ordered {
        let of = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        Ordered {
            action: action.into(),
            object: of(object),
            value: of(value),
            ..Ordered::default()
        }
    }

    #[test]
    fn an_order_is_said_in_words_and_what_nobody_here_knows_as_it_came() {
        let said = |order: &Ordered| {
            let lang = Lang::En;
            (
                deed(lang, &order.action),
                about(lang, order).text,
                value(lang, order).text,
            )
        };
        for (of, words) in [
            (
                order("limit.set", "tables", "1200"),
                ("limit changed", "Tables at once", "1,200"),
            ),
            (
                order("switch.set", "chat", "off"),
                ("switch changed", "Friends and chat", "Off"),
            ),
            (
                order(
                    "maintenance.begin",
                    "",
                    "starts_in=10 minutes=60 end_games=true",
                ),
                ("maintenance planned", "–", "1 h 0 min"),
            ),
            (
                order("of.tomorrow", "it", "so"),
                ("of.tomorrow", "it", "so"),
            ),
        ] {
            let (deed, about, value) = said(&of);
            assert_eq!((&*deed, &*about, &*value), words);
        }
    }

    /// The table has no room for it, so it stands beside the value.
    #[test]
    fn a_maintenance_says_what_became_of_the_games() {
        for (end_games, games) in [(true, "Are ended"), (false, "Go on")] {
            let words = format!("starts_in=10 minutes=60 end_games={end_games}");
            let cell = value(Lang::En, &order("maintenance.begin", "", &words));
            let games = format!("Running games: {games}");
            assert_eq!(cell.hint.as_ref(), Some(&games));
            assert_eq!(cell.copied, Some(format!("1 h 0 min · {games}")));
        }
    }
}
