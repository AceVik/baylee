//! Ban lists over the builder: the chips that hold a deck to one, and the
//! sheet that reads or edits one.
//!
//! `banlist::ListEditor` decides; this draws. The search in the sheet is the
//! builder's box over the builder's pool, so it reads what every card search
//! reads, the client's language and English.

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::lobby::{FieldLook, List, Scrollable};
use crate::shellkit::surfaces::{self, SheetWidth};
use baylee_cardtext::ListStatus;
use baylee_client_core::banlist::ListEditor;
use baylee_client_core::deckbuilder::BuildField;
use baylee_client_core::deckcheck::format_name;

/// What a status is called.
const fn status_phrase(status: ListStatus) -> Phrase {
    match status {
        ListStatus::Banned => Phrase::ListStatusBanned,
        ListStatus::Restricted => Phrase::ListStatusRestricted,
        ListStatus::BannedAsCommander => Phrase::ListStatusBannedAsCommander,
    }
}

/// The check sheet's part: none or a list, and what can be done with it.
pub(super) fn picker(commands: &mut Commands, env: &Env, body: &mut Vec<Entity>) {
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    if env.state.lobby.token().is_none() {
        return;
    }
    body.push(caption(commands, kit, Phrase::CheckList.text(lang)));
    let held = deck.list().map(|list| list.id.as_str());
    let mut chips = vec![controls::chip(
        commands,
        kit,
        Phrase::CheckNoList.text(lang),
        held.is_none(),
        None,
        false,
        (
            Press::Build(BuildPress::ListChoose(None)),
            sheet_stop("list"),
        ),
    )];
    for (at, row) in deck.lists().iter().enumerate() {
        chips.push(controls::chip(
            commands,
            kit,
            &deck.list_name(row, lang),
            held == Some(row.id.as_str()),
            None,
            false,
            (
                Press::Build(BuildPress::ListChoose(Some(at))),
                sheet_stop("list"),
            ),
        ));
    }
    body.push(super::legality::wrapped(commands, kit, &chips));
    let mut actions = vec![link(
        commands,
        kit,
        Phrase::ListNew.text(lang),
        (Press::Build(BuildPress::ListNew), sheet_stop("list-new")),
    )];
    let chosen = held.and_then(|id| deck.lists().iter().position(|row| row.id == id));
    if let Some(at) = chosen {
        let word = if deck.lists()[at].mine {
            Phrase::ListEdit
        } else {
            Phrase::ListRead
        };
        actions.push(link(
            commands,
            kit,
            word.text(lang),
            (
                Press::Build(BuildPress::ListOpen(at)),
                sheet_stop("list-open"),
            ),
        ));
        actions.push(link(
            commands,
            kit,
            Phrase::ListCopy.text(lang),
            (
                Press::Build(BuildPress::ListCopyOf(at)),
                sheet_stop("list-copy"),
            ),
        ));
    }
    actions.push(crate::lobby::bans::link(
        commands,
        kit,
        sheet_stop("ban-lists"),
    ));
    body.push(line(commands, kit, &actions));
}

/// The list open in the editor, read or written.
#[allow(clippy::too_many_lines)] // one sheet, read top to bottom
pub(super) fn sheet(commands: &mut Commands, env: &Env, list: &ListEditor) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    let mut body = Vec::new();
    if list.read_only() {
        let said = format!(
            "{} · {}",
            Phrase::ListOfficial.text(lang),
            format_name(list.format(), lang)
        );
        body.push(cell(commands, kit, &said, kit.m.text, tokens::MUTED, false));
    } else {
        body.push(crate::lobby::text_field(
            commands,
            kit.fonts,
            env.lobby_metrics(),
            Phrase::ListNameLabel.text(lang),
            &FieldLook {
                buffer: deck.buffer(BuildField::ListName),
                focused: deck.focus() == BuildField::ListName,
                mask: None,
                press: Press::Build(BuildPress::FocusBuild(BuildField::ListName)),
                lead: None,
                hint: None,
                tail: None,
            },
        ));
        body.push(caption(commands, kit, Phrase::CheckFormat.text(lang)));
        let chips: Vec<Entity> = deck
            .format_choices()
            .iter()
            .enumerate()
            .map(|(at, key)| {
                controls::chip(
                    commands,
                    kit,
                    format_name(key, lang),
                    key == list.format(),
                    None,
                    false,
                    (
                        Press::Build(BuildPress::ListFormat(at)),
                        sheet_stop("format"),
                    ),
                )
            })
            .collect();
        body.push(super::legality::wrapped(commands, kit, &chips));
        let search = crate::lobby::text_field(
            commands,
            kit.fonts,
            env.lobby_metrics(),
            Phrase::ListSearchLabel.text(lang),
            &FieldLook {
                buffer: deck.buffer(BuildField::ListSearch),
                focused: deck.focus() == BuildField::ListSearch && deck.panel().is_none(),
                mask: None,
                press: Press::Build(BuildPress::FocusBuild(BuildField::ListSearch)),
                lead: Some(crate::hud::glyph::MAGNIFIER),
                hint: Some(Phrase::SearchCards.text(lang)),
                tail: None,
            },
        );
        commands.entity(search).insert(Node {
            flex_grow: 1.0,
            flex_basis: px_fixed(0.0),
            min_width: px_fixed(0.0),
            flex_direction: FlexDirection::Column,
            ..default()
        });
        // The deck builder's gear and its panel, over the same box and the
        // same list of keys: nothing here knows what a condition is.
        let gear = icon_button(
            commands,
            kit,
            crate::hud::glyph::GEAR,
            deck.panel().is_some(),
            (
                Press::Build(BuildPress::ToggleFilterPanel),
                sheet_stop("gear"),
            ),
        );
        super::pool::elevate_icon_button(commands, gear);
        let gear_n = deck.panel().map_or_else(
            || crate::filterui::query_active_count(deck.buffer(BuildField::ListSearch).text()),
            crate::filterui::active_count,
        );
        if let Some(badge) = crate::filterui::gear_badge(
            commands,
            kit.fonts,
            gear_n,
            crate::filterui::Register::LOBBY,
        ) {
            commands.entity(gear).add_child(badge);
        }
        let search_row = line(commands, kit, &[search, gear]);
        let search_anchor = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(search_anchor).add_child(search_row);
        if let Some(built) = deck.panel() {
            let catcher = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px_fixed(-2400.0),
                        right: px_fixed(-2400.0),
                        top: px_fixed(-2400.0),
                        bottom: px_fixed(-2400.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    GlobalZIndex(tokens::z::SHEET + 1),
                    Press::Build(BuildPress::CloseFilterPanel),
                ))
                .id();
            let pop = crate::filterui::floating_popover(
                commands,
                kit.fonts,
                built,
                deck.surface(),
                None,
                lang,
                crate::filterui::Register::LOBBY,
                kit.m.control + kit.m.scaled(6.0),
            );
            commands.entity(pop).insert((
                GlobalZIndex(tokens::z::SHEET + 2),
                Press::Build(BuildPress::TransferNothing),
            ));
            commands.entity(search_anchor).add_children(&[catcher, pop]);
        }
        body.push(search_anchor);
        for &slot in list.results() {
            if let Some(card) = deck.card(slot) {
                body.push(result_row(commands, env, slot, &card.name));
            }
        }
    }
    body.push(caption(commands, kit, Phrase::ListTitle.text(lang)));
    if list.entries().is_empty() {
        body.push(cell(
            commands,
            kit,
            Phrase::ListEmpty.text(lang),
            kit.m.small,
            tokens::MUTED,
            false,
        ));
    }
    for (at, entry) in list.entries().iter().enumerate() {
        body.push(entry_row(commands, env, list, at, entry));
    }
    let mut footer = Vec::new();
    if !list.read_only() {
        if list.id().is_some() {
            footer.push(controls::button(
                commands,
                kit,
                Phrase::ListDelete.text(lang),
                Weight::Danger,
                Live::Yes,
                None,
                (
                    Press::Build(BuildPress::ListDelete),
                    sheet_stop("list-delete"),
                ),
            ));
        }
        footer.push(controls::button(
            commands,
            kit,
            Phrase::ListSave.text(lang),
            Weight::Primary,
            if list.saveable() {
                Live::Yes
            } else if !list.dirty() {
                Live::No(Phrase::SeatSavedNote.text(lang))
            } else {
                Live::No(Phrase::SeatFixFirst.text(lang))
            },
            None,
            (Press::Build(BuildPress::ListSave), sheet_stop("list-save")),
        ));
    }
    footer.push(controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (Press::Build(BuildPress::ListClose), sheet_stop("close")),
    ));
    let title = if list.read_only() {
        Phrase::ListTitleOfficial.text(lang).to_string()
    } else {
        Phrase::ListTitle.text(lang).to_string()
    };
    surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Medium,
        surfaces::SheetHeader::new(&title).icon('\u{f05e}'),
        &body,
        &footer,
        Scrollable(List::Check),
    )
}

/// A row of the search: the card, and the three words a press puts on it.
fn result_row(commands: &mut Commands, env: &Env, slot: usize, name: &str) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let mut kids = vec![cell(commands, kit, name, kit.m.text, tokens::INK, false)];
    kids.push(spring(commands));
    for status in [
        ListStatus::Banned,
        ListStatus::Restricted,
        ListStatus::BannedAsCommander,
    ] {
        kids.push(link(
            commands,
            kit,
            status_phrase(status).text(lang),
            (
                Press::Build(BuildPress::ListPut(slot, status)),
                sheet_stop("list-put"),
            ),
        ));
    }
    line(commands, kit, &kids)
}

/// A card on the list: its name, its word (a press moves it on) and a cross.
fn entry_row(
    commands: &mut Commands,
    env: &Env,
    list: &ListEditor,
    at: usize,
    entry: &baylee_cardtext::ListEntry,
) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let name = if entry.name.is_empty() {
        entry.oracle_id.as_str()
    } else {
        entry.name.as_str()
    };
    let mut kids = vec![cell(commands, kit, name, kit.m.text, tokens::INK, false)];
    kids.push(spring(commands));
    let word = status_phrase(entry.status).text(lang);
    if list.read_only() {
        kids.push(cell(commands, kit, word, kit.m.small, tokens::MUTED, false));
    } else {
        kids.push(link(
            commands,
            kit,
            word,
            (
                Press::Build(BuildPress::ListCycle(at)),
                sheet_stop("list-word"),
            ),
        ));
        let remove = icon_button(
            commands,
            kit,
            mark::CLOSE,
            false,
            (
                Press::Build(BuildPress::ListRemove(at)),
                sheet_stop("list-remove"),
            ),
        );
        super::pool::elevate_icon_button(commands, remove);
        kids.push(remove);
    }
    line(commands, kit, &kids)
}
