//! The sheet on which a host says what the table holds a deck to: which
//! formats it admits, whose bans hold, and whether they must be kept or only
//! warn. The Create-table sheet and the room's rail open the same one.
//!
//! Over the Create-table sheet it writes into that sheet's draft; over a room
//! it has a draft of its own until **Apply**. What a press means is
//! `client_core::lobby::tablerules`'s.

#[allow(clippy::wildcard_imports)] // the room's own vocabulary
use super::*;
use crate::lobby::form;
use crate::lobby::parts;
use crate::shellkit::surfaces::SheetWidth;
use baylee_cards::formats::same_format;
use baylee_cardtext::{BansFrom, MAX_ADMITTED_FORMATS};
use baylee_client_core::lobby::play::TableDraft;
use baylee_client_core::lobby::shelf::format_label;
use baylee_client_core::lobby::tablerules::{BansChoice, RulesPress, lists_for};
use baylee_core::preset::TableFormat;

/// A press on the sheet, by the places it draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RulesTap {
    /// The host's deck decides.
    ByHost,
    /// Each deck is read by its own format.
    AnyFormat,
    /// The format at this place in [`offered`].
    Format(usize),
    /// Whose bans hold, for the admitted format at this place or for all.
    Bans(Option<usize>, BansChoice),
    /// Whether they must be kept.
    Strict(bool),
}

/// The draft the sheet writes to: the room's, else the Create-table sheet's.
/// A room's is gone with the room.
pub(in crate::lobby) fn draft(state: &LobbyState) -> Option<&TableDraft> {
    match &state.play.sheet {
        Some((draft, _)) => Some(draft),
        None => state
            .rules_draft
            .as_ref()
            .filter(|_| state.lobby.room_draft().is_some()),
    }
}

/// Opens the sheet over what is on the screen.
pub(super) fn open(state: &mut LobbyState, mailbox: &Mailbox) {
    state.rules_draft = if state.play.sheet.is_some() {
        None
    } else {
        state.lobby.room_as_draft()
    };
    state.lists_sheet = true;
    if state.can_use_banlists() {
        dispatch(state, mailbox, Some(LobbyRequest::ListBanlists));
    }
}

/// Puts it away. What a room's sheet had not applied is gone.
pub(in crate::lobby) fn close(state: &mut LobbyState) {
    state.lists_sheet = false;
    state.rules_draft = None;
}

/// Sends what the room's sheet says.
pub(super) fn apply(state: &mut LobbyState, mailbox: &Mailbox) {
    let request = state
        .rules_draft
        .take()
        .and_then(|draft| state.lobby.apply_rules(&draft));
    close(state);
    dispatch(state, mailbox, request);
}

/// The formats the sheet offers: paper's, and one the table admits beside
/// them, so that it can be taken out.
fn offered(state: &LobbyState, draft: &TableDraft) -> Vec<String> {
    let mut formats = state.lobby.admittable_formats();
    for one in &draft.rules.formats {
        if !formats.iter().any(|key| same_format(key, &one.format)) {
            formats.push(one.format.clone());
        }
    }
    formats
}

/// Takes a press on it.
pub(super) fn press(state: &mut LobbyState, tap: RulesTap) {
    let Some(now) = draft(state) else {
        return;
    };
    let press = match tap {
        RulesTap::ByHost => RulesPress::ByHost,
        RulesTap::AnyFormat => RulesPress::AnyFormat,
        RulesTap::Format(at) => match offered(state, now).into_iter().nth(at) {
            Some(format) => RulesPress::Format(format),
            None => return,
        },
        RulesTap::Bans(None, choice) => RulesPress::Bans(None, choice),
        RulesTap::Bans(Some(at), choice) => match now.rules.formats.get(at) {
            Some(one) => RulesPress::Bans(Some(one.format.clone()), choice),
            None => return,
        },
        RulesTap::Strict(strict) => RulesPress::Strict(strict),
    };
    let lists = state.lobby.builder().lists().to_vec();
    let draft = match &mut state.play.sheet {
        Some((draft, _)) => Some(draft),
        None => state.rules_draft.as_mut(),
    };
    if let Some(draft) = draft {
        draft.press_decks(&press, &lists);
        crate::lobby::play::values::write(state, Field::TableLife);
    }
}

fn chip(commands: &mut Commands, kit: Kit, text: &str, on: bool, tap: RulesTap) -> Entity {
    controls::chip(
        commands,
        kit,
        text,
        on,
        None,
        false,
        Press::Room(RoomPress::Rules(tap)),
    )
}

/// Chips beside each other, and under each other where they run out of room.
fn chips(commands: &mut Commands, kit: Kit, chips: &[Entity]) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.),
                row_gap: kit.m.px(8.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(chips)
        .id()
}

/// Whose bans hold, for one admitted format or for every one.
fn bans(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    draft: &TableDraft,
    at: Option<usize>,
) -> Entity {
    let lang = state.lobby.lang();
    let rules = &draft.rules;
    let one = at.map(|at| &rules.formats[at]);
    let (now, list) = one.map_or((Some(rules.bans), &rules.list_id), |one| {
        (one.bans, &one.list_id)
    });
    let mut drawn = Vec::new();
    if at.is_some() {
        drawn.push((Phrase::RulesAsForAll, now.is_none(), BansChoice::AsTable));
    }
    drawn.push((
        Phrase::RulesOfficial,
        now == Some(BansFrom::Format),
        BansChoice::Format,
    ));
    drawn.push((
        Phrase::ListNone,
        now == Some(BansFrom::None),
        BansChoice::None,
    ));
    let mut row: Vec<Entity> = drawn
        .into_iter()
        .map(|(phrase, on, choice)| {
            let tap = RulesTap::Bans(at, choice);
            chip(commands, kit, phrase.text(lang), on, tap)
        })
        .collect();
    let rows = state.lobby.builder().lists();
    let mut known = now != Some(BansFrom::List);
    // The one for all may be any list; a format's own is for that format.
    let format = one.map(|one| one.format.as_str());
    for (place, list_row) in lists_for(rows, format) {
        let on = now == Some(BansFrom::List) && list.as_deref() == Some(list_row.id.as_str());
        known |= on;
        let tap = RulesTap::Bans(at, BansChoice::List(place));
        row.push(chip(commands, kit, &list_row.name, on, tap));
    }
    if !known {
        // A list only the table still has, from a host before this one.
        row.push(controls::chip(
            commands,
            kit,
            Phrase::RulesHostsList.text(lang),
            true,
            None,
            false,
            Press::Shared(SharedPress::PickerNothing),
        ));
    }
    chips(commands, kit, &row)
}

/// The formats the table admits: none by name in either of two ways, or as
/// many as it takes.
fn formats_part(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    draft: &TableDraft,
) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let formats = &draft.rules.formats;
    let named = !formats.is_empty();
    let any = draft.setup().format == TableFormat::Mixed;
    let mut row: Vec<Entity> = [
        (Phrase::RulesByHost, !any, RulesTap::ByHost),
        (Phrase::RulesAnyFormat, any, RulesTap::AnyFormat),
    ]
    .into_iter()
    .map(|(phrase, on, tap)| chip(commands, kit, phrase.text(lang), !named && on, tap))
    .collect();
    for (at, format) in offered(state, draft).iter().enumerate() {
        let on = formats.iter().any(|one| same_format(&one.format, format));
        let label = format_label(lang, format);
        row.push(chip(commands, kit, &label, on, RulesTap::Format(at)));
    }
    let title = Phrase::RulesFormatsTitle.text(lang);
    let mut part = vec![
        form::caption(commands, kit, title),
        chips(commands, kit, &row),
    ];
    if formats.len() >= MAX_ADMITTED_FORMATS {
        let full = Phrase::RulesTooManyFormats.text(lang);
        part.push(form::status(commands, kit, form::Tone::Warn, full));
    } else if named {
        let most = MAX_ADMITTED_FORMATS.to_string();
        let help = Phrase::RulesFormatsHelp.fill(lang, &[&most]);
        part.push(form::status(commands, kit, form::Tone::Plain, &help));
    }
    part
}

/// The way out: over the Create-table sheet everything is said already, a
/// room is asked with **Apply**.
fn footer(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let mut button = |phrase: Phrase, weight: Weight, live: Live<'_>, press: RoomPress| {
        let text = phrase.text(lang);
        controls::button(commands, kit, text, weight, live, None, Press::Room(press))
    };
    let close = RoomPress::CloseLists;
    if state.play.sheet.is_some() {
        return vec![button(
            Phrase::ShellClose,
            Weight::Primary,
            Live::Yes,
            close,
        )];
    }
    let live = if state.lobby.busy() {
        Live::No(Phrase::VeilTalking.text(lang))
    } else {
        Live::Yes
    };
    let apply = RoomPress::ApplyRules;
    vec![
        button(Phrase::SheetCancel, Weight::Secondary, Live::Yes, close),
        button(Phrase::SheetApply, Weight::Primary, live, apply),
    ]
}

/// The sheet, over everything else on the page.
pub(in crate::lobby) fn sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    let Some(draft) = draft(state).filter(|_| state.lists_sheet) else {
        return;
    };
    let lang = state.lobby.lang();
    let formats = &draft.rules.formats;
    let mut body = Vec::new();
    // Two-Headed Giant says itself what its decks are.
    if !draft.setup().two_headed_giant {
        body.extend(formats_part(commands, state, kit, draft));
    }
    let title = Phrase::RulesBansTitle.text(lang);
    body.push(form::caption(commands, kit, title));
    let several = formats.len() > 1;
    let small = |commands: &mut Commands, text: &str| {
        parts::line(commands, kit, text, kit.m.small, tokens::MUTED)
    };
    if several {
        body.push(small(commands, Phrase::RulesForAll.text(lang)));
    }
    body.push(bans(commands, state, kit, draft, None));
    if several {
        for (at, one) in formats.iter().enumerate() {
            body.push(small(commands, &format_label(lang, &one.format)));
            body.push(bans(commands, state, kit, draft, Some(at)));
        }
    }
    let strict = draft.rules.strict;
    body.push(controls::segmented(
        commands,
        kit,
        &[
            Phrase::RulesLenient.text(lang),
            Phrase::RulesStrict.text(lang),
        ],
        usize::from(strict),
        |at| Press::Room(RoomPress::Rules(RulesTap::Strict(at == 1))),
    ));
    let help = if strict {
        Phrase::RulesStrictHelp
    } else {
        Phrase::RulesLenientHelp
    };
    let help = form::status(commands, kit, form::Tone::Plain, help.text(lang));
    body.push(help);

    let mut footer = footer(commands, state, kit);
    if state.can_use_banlists() {
        // What stands on the lists, and what changed.
        footer.insert(0, crate::lobby::bans::link(commands, kit, ()));
    }
    // Thirty-odd chips stand taller than a phone.
    let surface = surfaces::sheet_box_listed(
        commands,
        kit,
        SheetWidth::Medium,
        Phrase::RoomListTitle.text(lang),
        &body,
        &footer,
        (
            super::super::Scrollable(List::Check),
            ScrollPosition(Vec2::new(0., scrolled.get(List::Check))),
        ),
    );
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Room(RoomPress::CloseLists));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}

#[cfg(test)]
mod tests;
