//! What stands over the builder: the `⋯` menus (the header's, a pool
//! row's, a deck row's), and the sheets — the card, "Discard changes?", the
//! phone's Stats and Filters.
//!
//! A menu is spawned hidden and placed under its opener on the next frame
//! (`focus::place_menus`), flipped up at the window's foot; a press outside
//! it closes it. A sheet stands over a scrim and is modal: Tab cycles inside
//! it, Esc closes it (`docs/client/shell.md`).

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::shellkit::surfaces::{self, MenuItem, SheetWidth};

/// A menu waiting to be placed under the opener that names it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct PlacedMenu(pub(crate) BuildMenu);

/// The open menu, if any.
#[allow(clippy::too_many_lines)] // three menus, item by item
pub(super) fn menu(commands: &mut Commands, holder: Entity, env: &Env) {
    let Some(open) = env.ui().menu else {
        return;
    };
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    let sell_label: String;
    let mut items: Vec<MenuItem<'_, (Press, Stop)>> = Vec::new();
    let item = |text: &'static str, press: BuildPress| MenuItem {
        glyph: None,
        text,
        keys: None,
        destructive: false,
        action: (Press::Build(press), sheet_stop("item")),
    };
    match open {
        BuildMenu::Header => {
            // On a phone the menu is also the way to what a wider header
            // has room for.
            if kit.m.frame == Frame::Phone {
                items.push(item(Phrase::ImportDeck.text(lang), BuildPress::OpenImport));
                items.push(item(Phrase::ExportDeck.text(lang), BuildPress::OpenExport));
                if env.state.lobby.token().is_some()
                    && deck.editing().is_some()
                    && env.state.can_use_deck_history()
                {
                    items.push(MenuItem {
                        glyph: None,
                        text: Phrase::DeckHistory.text(lang),
                        keys: None,
                        destructive: false,
                        action: (
                            Press::Library(crate::lobby::LibraryPress::BrowseHistory),
                            sheet_stop("item"),
                        ),
                    });
                }
            }
            if !deck.entries(Zone::Main).is_empty() || !deck.entries(Zone::Side).is_empty() {
                items.push(MenuItem {
                    glyph: None,
                    destructive: true,
                    ..item(Phrase::BuildEmptyDeck.text(lang), BuildPress::ClearDeck)
                });
            }
            if deck.editing().is_some() || env.state.deck_save_out() {
                items.push(MenuItem {
                    glyph: None,
                    destructive: true,
                    ..item(Phrase::Delete.text(lang), BuildPress::DeleteBuildDeck)
                });
            }
        }
        BuildMenu::Grouping => {
            for g in Grouping::ALL {
                let active = env.ui().grouping == g;
                items.push(MenuItem {
                    glyph: None,
                    text: g.label().text(lang),
                    keys: active.then_some("\u{2713}"),
                    destructive: false,
                    action: (Press::Build(BuildPress::SetGrouping(g)), sheet_stop("item")),
                });
            }
        }
        BuildMenu::Sort => {
            for s in Sort::ALL {
                let active = deck.sort() == s;
                items.push(MenuItem {
                    glyph: None,
                    text: s.label().text(lang),
                    keys: active.then_some("\u{2713}"),
                    destructive: false,
                    action: (Press::Build(BuildPress::SelectSort(s)), sheet_stop("item")),
                });
            }
        }
        BuildMenu::Pool(slot) => {
            if !deck.adventure() {
                let other = match super::deck::shown_zone(env) {
                    Zone::Main => Phrase::BuildAddToSide,
                    Zone::Side => Phrase::BuildAddToMain,
                };
                items.push(item(other.text(lang), BuildPress::AddFromPool(slot, true)));
            }
            if deck.limited().is_none() {
                items.push(item(
                    Phrase::BuildChoosePrinting.text(lang),
                    BuildPress::PickPrint(slot),
                ));
            }
            items.push(item(
                Phrase::BuildOpenCard.text(lang),
                BuildPress::Inspect(slot),
            ));
            if !deck.adventure()
                && let Some(card) = deck.card(slot)
            {
                let deck_key = deck.editing().unwrap_or("new");
                let is_deck_fav = env.prefs.deck_card_favourite(deck_key, &card.english_name);
                let is_global_fav = env.prefs.card_favourite(&card.english_name);
                let deck_fav_label = Phrase::BuildCardFavDeckItem.text(lang);
                let global_fav_label = Phrase::BuildCardFavGlobalItem.text(lang);
                if deck.limited().is_none() {
                    items.push(MenuItem {
                        glyph: None,
                        text: deck_fav_label,
                        keys: is_deck_fav.then_some("\u{2713}"),
                        destructive: false,
                        action: (
                            Press::Build(BuildPress::ToggleCardFavDeck(slot)),
                            sheet_stop("item"),
                        ),
                    });
                }
                items.push(MenuItem {
                    glyph: None,
                    text: global_fav_label,
                    keys: is_global_fav.then_some("\u{2713}"),
                    destructive: false,
                    action: (
                        Press::Build(BuildPress::ToggleCardFavGlobal(slot)),
                        sheet_stop("item"),
                    ),
                });
                if let TowerSellStatus::Sellable { gold, busy: false } =
                    super::tower_sell_status(env.state, slot)
                {
                    sell_label = Phrase::EchoesSellCardBtn.fill(lang, &[&gold.to_string()]);
                    items.push(MenuItem {
                        glyph: None,
                        text: &sell_label,
                        keys: None,
                        destructive: true,
                        action: (
                            Press::Build(BuildPress::AskSellTowerCard(slot)),
                            sheet_stop("item"),
                        ),
                    });
                }
            }
        }
        BuildMenu::Deck(at) => {
            let zone = super::deck::shown_zone(env);
            let leader = env
                .ui()
                .board
                .selection
                .cursor
                .filter(|c| env.ui().board.active && c.leader && c.row == at && c.zone == zone);
            let to = match zone {
                Zone::Main => Phrase::BuildMoveToSide,
                Zone::Side => Phrase::BuildMoveToMain,
            };
            if let Some(c) = leader {
                items.push(item(
                    Phrase::BuildMoveToMain.text(lang),
                    BuildPress::RemoveCommander(c.slot),
                ));
                if deck.commanders().len() == 1 {
                    items.push(item(
                        Phrase::BuildPartner.text(lang),
                        BuildPress::ChooseCommander(true),
                    ));
                }
                items.push(item(
                    to.text(lang),
                    BuildPress::Board(super::board::Action::Batch(
                        baylee_client_core::deckbuilder::board::Batch::Move(Zone::Side),
                    )),
                ));
            } else if !deck.adventure() {
                items.push(item(to.text(lang), BuildPress::MoveRow(at)));
            }
            if deck.limited().is_none() {
                if let Some(slot) = deck
                    .entries(zone)
                    .get(at)
                    .map(|entry| entry.slot)
                    .filter(|slot| deck.card(*slot).is_some_and(|card| !card.plays()))
                {
                    items.push(item(
                        Phrase::CardReplace.text(lang),
                        BuildPress::Replace(slot),
                    ));
                }
                items.push(item(
                    Phrase::BuildChoosePrinting.text(lang),
                    BuildPress::PickRowPrint(at),
                ));
            }
            if !deck.adventure()
                && let Some(entry) = deck.entries(zone).get(at)
            {
                if env.ui().board.active && deck.can_partner(entry.slot) {
                    items.push(item(
                        Phrase::BuildPartner.text(lang),
                        BuildPress::AddPartner(entry.slot),
                    ));
                }
                if deck.card(entry.slot).is_some_and(|c| c.commander)
                    && !deck.is_commander(entry.slot)
                {
                    items.push(item(
                        Phrase::SetCommander.text(lang),
                        BuildPress::SetCommander(entry.slot),
                    ));
                }
                if let Some(card) = deck.card(entry.slot) {
                    let deck_key = deck.editing().unwrap_or("new");
                    let is_deck_fav = env.prefs.deck_card_favourite(deck_key, &card.english_name);
                    let is_global_fav = env.prefs.card_favourite(&card.english_name);
                    let deck_fav_label = Phrase::BuildCardFavDeckItem.text(lang);
                    let global_fav_label = Phrase::BuildCardFavGlobalItem.text(lang);
                    if deck.limited().is_none() {
                        items.push(MenuItem {
                            glyph: None,
                            text: deck_fav_label,
                            keys: is_deck_fav.then_some("\u{2713}"),
                            destructive: false,
                            action: (
                                Press::Build(BuildPress::ToggleCardFavDeck(entry.slot)),
                                sheet_stop("item"),
                            ),
                        });
                    }
                    items.push(MenuItem {
                        glyph: None,
                        text: global_fav_label,
                        keys: is_global_fav.then_some("\u{2713}"),
                        destructive: false,
                        action: (
                            Press::Build(BuildPress::ToggleCardFavGlobal(entry.slot)),
                            sheet_stop("item"),
                        ),
                    });
                }
            }
            items.push(MenuItem {
                glyph: None,
                destructive: true,
                ..item(
                    Phrase::BuildRemoveAll.text(lang),
                    leader.map_or(BuildPress::RemoveAll(at), |c| {
                        BuildPress::Board(super::board::Action::Less(c))
                    }),
                )
            });
        }
    }
    if items.is_empty() {
        return;
    }
    // A press anywhere else closes the menu: a catcher under it, over the
    // whole window.
    let catcher = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(tokens::z::POPOVER - 1),
            Press::Build(BuildPress::CloseMenu),
        ))
        .id();
    let surface = surfaces::menu(commands, kit, items);
    commands.entity(surface).insert((
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            min_width: kit.m.px(220.0),
            padding: UiRect::axes(px_fixed(0.0), kit.m.px(4.0)),
            border: UiRect::all(px_fixed(1.0)),
            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            ..default()
        },
        Visibility::Hidden,
        PlacedMenu(open),
    ));
    commands.entity(holder).add_children(&[catcher, surface]);
}

/// The open sheet, if any: leaving with unsaved changes first, then the
/// phone's Filters and Stats. The card window has its own slot
/// (`cardwindow`).
pub(super) fn sheet(commands: &mut Commands, holder: Entity, env: &Env) {
    let ui = env.ui();
    if let Some(slot) = ui.confirm_sell
        && let Some(surface) = sell_confirm(commands, env, slot)
    {
        commands
            .entity(surface)
            .insert(Press::Build(BuildPress::TransferNothing));
        let scrim = surfaces::sheet(commands, surface);
        commands.entity(scrim).insert((
            GlobalZIndex(tokens::z::SHEET + 3),
            Press::Build(BuildPress::CancelSellTowerCard),
        ));
        commands.entity(holder).add_child(scrim);
        return;
    }
    let surface = if env.state.confirm_leave {
        Some(leave(commands, env))
    } else if ui.rail
        && (ui.board.active || matches!(env.layout, Layout::Rail | Layout::PhoneSingle))
    {
        Some(filters(commands, env))
    } else if let Some(list) = env.deck().list_editor() {
        Some(super::lists::sheet(commands, env, list))
    } else if ui.check_sheet {
        Some(super::legality::sheet(commands, env))
    } else if ui.stats_sheet {
        Some(stats(commands, env))
    } else {
        None
    };
    if let Some(surface) = surface {
        let scrim = surfaces::sheet(commands, surface);
        commands.entity(holder).add_child(scrim);
    }
}

/// Explicit confirmation dialog before selling an unused owned card in a Tower Run.
fn sell_confirm(commands: &mut Commands, env: &Env, slot: usize) -> Option<Entity> {
    let TowerSellStatus::Sellable { gold, busy } = super::tower_sell_status(env.state, slot) else {
        return None;
    };
    let kit = env.kit;
    let lang = env.lang();
    let card = env.deck().card(slot)?;
    let gold_str = gold.to_string();
    let question = Phrase::EchoesConfirmSell.fill(lang, &[&card.name, &gold_str]);
    let body = surfaces::prose(commands, kit, &question, false);
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (
            Press::Build(BuildPress::CancelSellTowerCard),
            sheet_stop("keep"),
        ),
    );
    let confirm = controls::button(
        commands,
        kit,
        &Phrase::EchoesSellCardBtn.fill(lang, &[&gold_str]),
        Weight::Gold,
        if busy {
            Live::No(Phrase::BuildSaving.text(lang))
        } else {
            Live::Yes
        },
        None,
        (
            Press::Build(BuildPress::ConfirmSellTowerCard),
            sheet_stop("discard"),
        ),
    );
    for btn in [cancel, confirm] {
        commands.entity(btn).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.0;
            n.flex_basis = px_fixed(0.0);
        });
    }
    let title = Phrase::EchoesSellPrice.fill(lang, &[&gold_str]);
    Some(surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        surfaces::SheetHeader::new(&title)
            .icon_colored('\u{f51e}', tokens::GOLD)
            .close(Press::Build(BuildPress::CancelSellTowerCard)),
        &[body],
        &[cancel, confirm],
        (),
    ))
}

/// "Discard changes?": Keep editing (focused) and Discard, the builder's
/// one confirm (KEYBOARD §2.5).
fn leave(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let lang = env.lang();
    let body = surfaces::prose(commands, kit, Phrase::BuildDiscardBody.text(lang), false);
    let discard = controls::button(
        commands,
        kit,
        Phrase::BuildDiscard.text(lang),
        Weight::Danger,
        Live::Yes,
        None,
        (
            Press::Build(BuildPress::DiscardAndLeave),
            sheet_stop("discard"),
        ),
    );
    let keep = controls::button(
        commands,
        kit,
        Phrase::BuildKeepEditing.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        (Press::Build(BuildPress::KeepEditing), sheet_stop("keep")),
    );
    surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        surfaces::SheetHeader::new(Phrase::BuildDiscardQuestion.text(lang))
            .icon_colored(mark::WARN, tokens::GOLD),
        &[body],
        &[discard, keep],
        (),
    )
}

/// The phone's Filters, as a sheet.
fn filters(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let body = super::pool::filters_body(commands, env);
    let close = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(env.lang()),
        Weight::Primary,
        Live::Yes,
        None,
        (Press::Build(BuildPress::ToggleRail), sheet_stop("close")),
    );
    surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Small,
        surfaces::SheetHeader::new(Phrase::BuildFilters.text(env.lang())).icon('\u{f0b0}'),
        &body,
        &[close],
        (),
    )
}

/// The phone's Stats, as a sheet.
fn stats(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let numbers = super::stats::draw(commands, env);
    let close = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(env.lang()),
        Weight::Primary,
        Live::Yes,
        None,
        (
            Press::Build(BuildPress::CloseStatsSheet),
            sheet_stop("close"),
        ),
    );
    surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Large,
        surfaces::SheetHeader::new(Phrase::BuildTabStats.text(env.lang())).icon('\u{f201}'),
        &[numbers],
        &[close],
        (),
    )
}
