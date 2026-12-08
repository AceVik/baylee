//! The access row of the chair's sheet: what the chosen adapter needs to
//! answer. A server on this machine as it answers, an API with the key box
//! of its address.

#[allow(clippy::wildcard_imports)] // the sheet's vocabulary
use super::*;

/// The access row of the draft's adapter, two lines high whatever it is: a
/// server on this machine as it answers, an API with the key box of its
/// address.
pub(super) fn access(
    commands: &mut Commands,
    state: &LobbyState,
    m: Metrics,
    kit: Kit,
    index: usize,
) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let llm = &state.llm;
    if llm.draft_profile().is_none() {
        return vec![
            form::said(commands, kit, Tone::Plain, "\u{2013}"),
            form::status(commands, kit, Tone::Plain, ""),
        ];
    }
    if let Some((url, listing)) = llm.draft_server() {
        let (tone, words) = match listing {
            Listing::Asking => (Tone::Plain, Phrase::ChairServerAsking.fill(lang, &[&url])),
            Listing::Listed(0) => (Tone::Warn, Phrase::ChairServerSilent.fill(lang, &[&url])),
            Listing::Listed(count) => (
                Tone::Plain,
                Phrase::ChairServerListed.fill_count(lang, count, &[&url]),
            ),
        };
        return vec![
            form::said(
                commands,
                kit,
                if matches!(listing, Listing::Listed(0)) {
                    Tone::Plain
                } else {
                    Tone::Good
                },
                Phrase::ChairLocalReady.text(lang),
            ),
            form::status(commands, kit, tone, &words),
        ];
    }
    let Some(entry) = llm.draft_key_entry() else {
        return vec![
            form::said(
                commands,
                kit,
                Tone::Plain,
                Phrase::SeatKeyNoEntry.text(lang),
            ),
            form::status(commands, kit, Tone::Plain, ""),
        ];
    };
    // A key in the environment wins over a kept one, and needs no box.
    if crate::seatpanel::is_set(entry.key_env()) {
        return vec![
            form::said(
                commands,
                kit,
                Tone::Good,
                &Phrase::SeatKeySet.fill(lang, &[entry.key_env()]),
            ),
            form::status(
                commands,
                kit,
                Tone::Plain,
                &Phrase::ChairApiAt.fill(lang, &[entry.host()]),
            ),
        ];
    }
    key_box(commands, state, m, kit, index, &entry)
}

/// The key box of `entry` in the sheet: masked, with no eye, handed to the
/// bridge's `key set` on its stdin and never read back
/// (`docs/llm-seat.md` §"Where a key is kept"), as the settings panel's.
fn key_box(
    commands: &mut Commands,
    state: &LobbyState,
    m: Metrics,
    kit: Kit,
    index: usize,
    entry: &KeyEntry,
) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let keys = state.seat.key_desk();
    let press = |press: ChairPress| Press::Room(RoomPress::Chair(index, press));
    let kept = keys.state(entry).cloned();
    let busy = keys.busy(entry);
    let said = keys.said(entry);
    let typing = keys.typing().filter(|(typed, _)| *typed == entry);
    let blank = baylee_client_core::textbuf::TextBuffer::default();
    let field = text_field(
        commands,
        kit.fonts,
        m,
        "",
        &FieldLook {
            buffer: typing.map_or(&blank, |(_, buffer)| buffer),
            focused: typing.is_some(),
            mask: Some(Masked::sealed()),
            press: press(ChairPress::KeyFocus),
            tail: None,
            lead: Some(KEY),
            hint: Some(if matches!(kept, Some(KeyState::Set)) {
                Phrase::SeatKeyReplaceHint.text(lang)
            } else {
                Phrase::SeatKeyHint.text(lang)
            }),
        },
    );
    orders::field(commands, field, &orders::CHAIR, "key");
    commands
        .entity(field)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = Val::Auto;
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
            node.min_width = px(0);
        });
    let unavailable = match &kept {
        Some(KeyState::Unavailable(why)) => {
            Some(Phrase::SeatKeyStoreUnavailable.fill(lang, &[why.as_str()]))
        }
        _ => None,
    };
    let asking = Phrase::SeatKeyAsking.text(lang);
    let keep = controls::button(
        commands,
        kit,
        Phrase::SeatKeyKeep.text(lang),
        Weight::Secondary,
        if let Some(why) = &unavailable {
            Live::No(why.as_str())
        } else if busy {
            Live::No(asking)
        } else if typing.is_none_or(|(_, buffer)| buffer.is_empty()) {
            Live::No(Phrase::SeatKeyHint.text(lang))
        } else {
            Live::Yes
        },
        None,
        press(ChairPress::KeyKeep),
    );
    orders::stop(commands, keep, &orders::CHAIR, "key-keep");
    let none_kept = Phrase::ChairKeyMissing.fill(lang, &[entry.host()]);
    let forget = controls::button(
        commands,
        kit,
        Phrase::SeatKeyForget.text(lang),
        Weight::Ghost,
        if busy {
            Live::No(asking)
        } else if matches!(kept, Some(KeyState::Set)) {
            Live::Yes
        } else {
            Live::No(&none_kept)
        },
        None,
        press(ChairPress::KeyForget),
    );
    orders::stop(commands, forget, &orders::CHAIR, "key-forget");
    let line = form::beside(commands, kit, &[field, keep, forget]);
    let (tone, words) = if let Some(why) = said {
        (Tone::Bad, why.to_string())
    } else if let Some(why) = unavailable.clone() {
        (Tone::Warn, why)
    } else if busy || kept.is_none() {
        (Tone::Plain, asking.to_string())
    } else if matches!(kept, Some(KeyState::Set)) {
        (Tone::Good, Phrase::ChairKeyKept.fill(lang, &[entry.host()]))
    } else {
        (Tone::Warn, none_kept.clone())
    };
    vec![line, form::status(commands, kit, tone, &words)]
}
