//! Stage a local reveal with printings this test seat already has.
//! The live log, game, settings and outbox are untouched.
use crate::Duel;
use baylee_client_core::reveals::{Action, Reveals};
use baylee_view::{LogEntry, LogEvent, LogObject, LogTail, LogZone};
use serde_json::{Value, json};

fn zone(value: &Value) -> Option<LogZone> {
    Some(match value.as_str()?.to_ascii_lowercase().as_str() {
        "library" => LogZone::Library,
        "hand" => LogZone::Hand,
        "graveyard" => LogZone::Graveyard,
        "battlefield" => LogZone::Battlefield,
        "exile" => LogZone::Exile,
        "stack" => LogZone::Stack,
        "command" => LogZone::Command,
        _ => return None,
    })
}

fn select<'a>(
    view: &'a baylee_view::PlayerView,
    visible: &[baylee_view::Seen<'a>],
    data: &Value,
) -> Result<Vec<baylee_view::Seen<'a>>, String> {
    let mut chosen = Vec::new();
    if let Some(names) = data["cards"].as_array() {
        for name in names.iter().take(100) {
            let Some(seen) = visible.iter().find(|s| Some(s.name) == name.as_str()) else {
                return Err(json!({"error":"card unavailable","card":name}).to_string());
            };
            chosen.push(*seen);
        }
    } else {
        let count = data["count"].as_u64().unwrap_or(1).clamp(1, 100);
        for id in view
            .hand
            .iter()
            .map(|h| h.id)
            .chain(visible.iter().filter_map(|s| s.object))
        {
            if let Some(card) = visible.iter().find(|s| s.object == Some(id))
                && !chosen.iter().any(|c| c.object == Some(id))
            {
                chosen.push(*card);
            }
            if chosen.len() == usize::try_from(count).unwrap_or(1) {
                break;
            }
        }
    }
    Ok(chosen)
}

pub(super) fn stage(body: &str, duel: &mut Duel) -> String {
    let Ok(data) = serde_json::from_str::<Value>(body) else {
        return json!({"error":"invalid scene"}).to_string();
    };
    let Some(view) = &duel.view else {
        return json!({"error":"no game"}).to_string();
    };
    let Some(player) = view.seats.iter().map(|s| s.player).find(|p| {
        let who = &data["player"];
        if who.is_null() {
            return *p != view.seat;
        }
        who.as_u64() == Some(u64::from(p.get()))
            || duel
                .told_statics()
                .is_some_and(|s| Some(s.seat_name(*p)) == who.as_str())
    }) else {
        return json!({"error":"unknown seat"}).to_string();
    };
    let visible: Vec<_> = view
        .identities()
        .filter(|s| !s.face_down && s.object.is_some())
        .collect();
    let chosen = match select(view, &visible, &data) {
        Ok(cards) => cards,
        Err(message) => return message,
    };
    let cause = visible
        .iter()
        .find(|s| Some(s.name) == data["cause"].as_str())
        .map(|s| s.card);
    if chosen.is_empty() || (!data["cause"].is_null() && cause.is_none()) {
        return json!({"error":"no visible card or cause"}).to_string();
    }
    let cards: Vec<_> = chosen
        .iter()
        .enumerate()
        .map(|(i, s)| LogObject::Known {
            id: baylee_core::ids::ObjectId::new(
                1_000_000 + u32::try_from(i).unwrap_or_default(),
                0,
            ),
            card: Some(s.card),
            name: s.name.to_owned(),
            token: None,
        })
        .collect();
    let line = |event| LogEntry {
        event,
        turn: view.turn,
        phase: Some(view.phase),
        step: Some(view.step),
        at: 0,
        repeat: 1,
    };
    let mut entries = vec![line(LogEvent::Revealed {
        player,
        cards: cards.clone(),
        reveal_context: baylee_view::LogReveal {
            origin: zone(&data["origin"]),
            cause,
        },
    })];
    if let (Some(from), Some(to)) = (zone(&data["origin"]), zone(&data["destination"])) {
        entries.extend(cards.iter().cloned().map(|object| {
            line(LogEvent::Moved {
                object,
                owner: player,
                from,
                to,
                place: None,
            })
        }));
    }
    let mut view = view.clone();
    if data["reset"] == true {
        duel.reveals = Reveals::default();
        duel.reveal_fold.open();
    }
    view.seq = u64::MAX;
    let tail = LogTail {
        from: u32::MAX,
        entries,
    };
    let r = &mut duel.reveals;
    r.heard(&tail, &view, &tail.entries);
    if data["notebook"] == true {
        r.act(Action::Book(player, false));
    }
    if data["pin"] == true {
        r.act(Action::Pin(player, chosen[0].card));
    }
    if data["fold"] == true {
        duel.reveal_fold.toggle(r.current().map(|s| s.number));
    }
    if data["dismiss"] == true {
        r.dismiss_all();
    }
    json!({"ok":true,"cards":cards.len(),"waiting":r.waiting()}).to_string()
}
