//! The draft shares the lobby controls, typography and card preview.
use super::super::{List, LobbyState, Scrollable, Scrolled, parts, press::Press, preview};
use super::{Action, Desk, Source};
use crate::hud::palette;
use crate::shellkit::{
    controls::{self, Kit, Live, Weight},
    px_fixed,
};
use baylee_cards::draft::{DraftPhase, DraftSource, DraftTable, DraftView, MIN_MAIN};
use baylee_client_core::{deckbuilder::PoolCard, i18n::Phrase};
use baylee_core::ids::CardIndex;
use bevy::prelude::*;

pub(in crate::lobby) fn entry(c: &mut Commands, parent: Entity, kit: Kit) {
    button(
        c,
        parent,
        kit,
        Phrase::DraftTitle.text(kit.lang()),
        Weight::Secondary,
        Action::Open,
    );
}

fn button(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    weight: Weight,
    action: Action,
) -> Entity {
    let child = controls::button(c, kit, text, weight, Live::Yes, None, Press::Draft(action));
    c.entity(parent).add_child(child);
    child
}

fn toggle(on: bool) -> Weight {
    if on {
        Weight::Primary
    } else {
        Weight::Secondary
    }
}

fn row(c: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let group = parts::row(c, kit, true);
    c.entity(group)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    c.entity(parent).add_child(group);
    group
}

fn line(c: &mut Commands, parent: Entity, kit: Kit, text: &str) {
    let label = parts::line(c, kit, text, kit.m.small, palette::INK);
    c.entity(parent).add_child(label);
}

fn title(c: &mut Commands, parent: Entity, kit: Kit, text: &str) {
    let caption = parts::caption(c, kit, text);
    c.entity(parent).add_child(caption);
}

pub(in crate::lobby) fn draw(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    scroll: &Scrolled,
    phone: bool,
) {
    let panel = c
        .spawn((
            Node {
                width: percent(100),
                min_height: px(0),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(kit.m.body)),
                row_gap: px_fixed(kit.m.gap),
                overflow: if phone {
                    Overflow::visible()
                } else {
                    Overflow::scroll_y()
                },
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Reading),
        ))
        .id();
    if !phone {
        c.entity(panel).insert((
            Scrollable(List::Draft),
            ScrollPosition(Vec2::new(0., scroll.get(List::Draft))),
        ));
    }
    c.entity(parent).add_child(panel);
    let desk = &state.draft;
    let lang = kit.lang();
    let top = row(c, panel, kit);
    button(
        c,
        top,
        kit,
        Phrase::DraftBack.text(lang),
        Weight::Ghost,
        Action::Close,
    );
    title(c, top, kit, Phrase::DraftTitle.text(lang));
    let spacer = parts::grow(c);
    c.entity(top).add_child(spacer);
    if desk.data.current.is_some() {
        let (label, action) = if desk.confirm_leave {
            (Phrase::DraftConfirm, Action::ConfirmLeave)
        } else {
            (Phrase::DraftLeave, Action::Leave)
        };
        button(c, top, kit, label.text(lang), Weight::Danger, action);
    } else {
        button(
            c,
            top,
            kit,
            Phrase::DraftRefresh.text(lang),
            Weight::Ghost,
            Action::Refresh,
        );
    }
    if !desk.error.is_empty() {
        line(c, panel, kit, &desk.error);
    }
    if let Some(table) = desk.data.current.as_ref() {
        pod(c, panel, kit, state, table);
    } else {
        setup(c, panel, kit, state);
    }
}

fn setup(c: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState) {
    let desk = &state.draft;
    let lang = kit.lang();
    let choices = row(c, parent, kit);
    title(c, choices, kit, Phrase::DraftSource.text(lang));
    for (source, phrase) in [
        (Source::Baylee, Phrase::DraftBaylee),
        (Source::Edition, Phrase::DraftEdition),
        (Source::Cube, Phrase::DraftCube),
    ] {
        button(
            c,
            choices,
            kit,
            phrase.text(lang),
            toggle(source == desk.source),
            Action::Source(source),
        );
    }
    let options = row(c, parent, kit);
    match desk.source {
        Source::Edition => {
            line(c, options, kit, "6 × 8");
            for (i, (_, name)) in DraftSource::EDITIONS.iter().enumerate() {
                button(
                    c,
                    options,
                    kit,
                    name,
                    toggle(i == desk.selected.unwrap_or(0)),
                    Action::Select(i),
                );
            }
        }
        Source::Baylee => {
            button(
                c,
                options,
                kit,
                Phrase::DraftAllSets.text(lang),
                toggle(desk.selected.is_none()),
                Action::Select(usize::MAX),
            );
            page(c, options, kit, desk, DraftSource::baylee_sets());
        }
        Source::Cube => {
            button(
                c,
                options,
                kit,
                Phrase::PasteFromClipboard.text(lang),
                toggle(!desk.cube.is_empty()),
                Action::Paste,
            );
            if let Some(first) = desk.cube.first() {
                line(
                    c,
                    options,
                    kit,
                    &format!(
                        "{} · {}",
                        desk.cube.len(),
                        first.chars().take(50).collect::<String>()
                    ),
                );
            }
            line(c, parent, kit, Phrase::DraftCubeHelp.text(lang));
            let decks = row(c, parent, kit);
            page(
                c,
                decks,
                kit,
                desk,
                state.lobby.decks().iter().map(|d| d.name.as_str()),
            );
        }
    }
    create(c, parent, kit, state);
    rooms(c, parent, kit, desk);
}

fn create(c: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState) {
    let desk = &state.draft;
    let lang = kit.lang();
    let seating = row(c, parent, kit);
    title(c, seating, kit, Phrase::DraftSeats.text(lang));
    for n in [2, 4, 6, 8] {
        button(
            c,
            seating,
            kit,
            &n.to_string(),
            toggle(desk.seats.unwrap_or(8) == n),
            Action::Seats(n),
        );
    }
    if let Some((source, name, _)) = desk.selected_source(state) {
        let summary = if matches!(source, DraftSource::Edition { .. }) {
            "6 × 8"
        } else {
            "3 × 15"
        };
        button(
            c,
            seating,
            kit,
            &format!("{} · {name} · {summary}", Phrase::DraftCreate.text(lang)),
            Weight::Primary,
            Action::Create,
        );
    }
}

fn rooms(c: &mut Commands, parent: Entity, kit: Kit, desk: &Desk) {
    let lang = kit.lang();
    title(
        c,
        parent,
        kit,
        &format!(
            "{} · {}",
            Phrase::DraftOpen.text(lang),
            desk.data.rooms.len()
        ),
    );
    for (index, room) in desk.data.rooms.iter().enumerate() {
        let r = row(c, parent, kit);
        button(
            c,
            r,
            kit,
            Phrase::DraftJoin.text(lang),
            Weight::Secondary,
            Action::Join(index, desk.version),
        );
        line(
            c,
            r,
            kit,
            &format!(
                "{} · {}/{} · {}",
                room.name,
                room.players.len(),
                room.seats,
                room.players.join(", ")
            ),
        );
    }
}

fn page<'a>(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    desk: &Desk,
    items: impl Iterator<Item = &'a str>,
) {
    const LENGTH: usize = 12;
    let mut visible = items.enumerate().skip(desk.page * LENGTH);
    if desk.page > 0 {
        button(
            c,
            parent,
            kit,
            "‹",
            Weight::Ghost,
            Action::Page(desk.page - 1),
        );
    }
    for (index, label) in visible.by_ref().take(LENGTH) {
        button(
            c,
            parent,
            kit,
            label,
            toggle(desk.selected == Some(index)),
            Action::Select(index),
        );
    }
    if visible.next().is_some() {
        button(
            c,
            parent,
            kit,
            "›",
            Weight::Ghost,
            Action::Page(desk.page + 1),
        );
    }
}

fn pod(c: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, table: &DraftTable) {
    let lang = kit.lang();
    let header = pod_header(c, parent, kit, table);
    let Some(view) = &table.view else {
        if table.host {
            button(
                c,
                header,
                kit,
                Phrase::DraftStart.text(lang),
                Weight::Primary,
                Action::Start,
            );
        } else {
            line(c, header, kit, Phrase::DraftWaiting.text(lang));
        }
        return;
    };
    stages(c, parent, kit, state, table, view);
}

fn pod_header(c: &mut Commands, parent: Entity, kit: Kit, table: &DraftTable) -> Entity {
    let header = row(c, parent, kit);
    title(c, header, kit, &table.room.name);
    if let Some(seconds) = table.seconds_left {
        let clock = controls::label(
            c,
            kit,
            &super::countdown(seconds),
            kit.m.body,
            palette::ACCENT,
        );
        c.entity(clock).insert(super::DraftClock);
        c.entity(header).add_child(clock);
    }
    for (i, name) in table.room.players.iter().enumerate() {
        let ready = table
            .view
            .as_ref()
            .and_then(|v| v.ready.get(i))
            .copied()
            .unwrap_or(false);
        let tag = parts::badge(
            c,
            kit,
            name,
            if ready {
                palette::ACCENT
            } else {
                palette::MUTED
            },
        );
        c.entity(header).add_child(tag);
    }
    header
}

fn stages(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    state: &LobbyState,
    table: &DraftTable,
    view: &DraftView,
) {
    let lang = kit.lang();
    match view.phase {
        DraftPhase::Picking => {
            title(
                c,
                parent,
                kit,
                &format!(
                    "{} {}/{}   {}   {} {}",
                    Phrase::DraftBooster.text(lang),
                    view.round,
                    view.rounds,
                    if view.round % 2 == 1 { "←" } else { "→" },
                    Phrase::DraftPick.text(lang),
                    view.pick
                ),
            );
            if view.pack.is_empty() {
                line(c, parent, kit, Phrase::DraftWaiting.text(lang));
            } else {
                let pack = row(c, parent, kit);
                for (i, card) in view.pack.iter().enumerate() {
                    offer(
                        c,
                        pack,
                        kit,
                        state,
                        *card,
                        Action::Pick(view.round, view.pick, i),
                    );
                }
            }
            title(
                c,
                parent,
                kit,
                &format!("{} · {}", Phrase::DraftPool.text(lang), view.pool.len()),
            );
            let pool = row(c, parent, kit);
            for &card in view.pool.iter().rev() {
                let label = parts::badge(c, kit, name(card), palette::INK);
                c.entity(label).insert(preview::hover_of_index(card.get()));
                c.entity(pool).add_child(label);
            }
        }
        DraftPhase::Building if state.draft.edit.editable() => build(c, parent, kit, state, view),
        DraftPhase::Building => line(c, parent, kit, Phrase::DraftWaiting.text(lang)),
        DraftPhase::Complete if table.done => title(c, parent, kit, Phrase::DraftDone.text(lang)),
        DraftPhase::Complete => {
            let r = row(c, parent, kit);
            title(
                c,
                r,
                kit,
                &format!(
                    "{} {}/{}",
                    Phrase::DraftRound.text(lang),
                    table.round,
                    table.rounds
                ),
            );
            if let Some(name) = table.opponent.and_then(|i| table.room.players.get(i)) {
                line(c, r, kit, name);
            }
            if table.waiting && table.game_id.is_none() {
                line(c, r, kit, Phrase::DraftWaiting.text(lang));
            } else {
                button(
                    c,
                    r,
                    kit,
                    Phrase::DraftPlay.text(lang),
                    Weight::Primary,
                    Action::Play(table.round),
                );
            }
        }
    }
}

fn name(card: CardIndex) -> &'static str {
    baylee_cards::by_index(card).map_or("?", baylee_cards::dsl::CardDef::name)
}

fn offer(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    state: &LobbyState,
    card: CardIndex,
    action: Action,
) {
    let Some(def) = baylee_cards::by_index(card) else {
        return;
    };
    let local;
    let data = if let Some(data) = state.lobby.builder().card_by_index(card.get()) {
        data
    } else {
        local = PoolCard::from_registry(&baylee_cards::pool::row_without_partners(def));
        &local
    };
    let cell = c
        .spawn((
            Node {
                width: kit.m.px(210.),
                max_width: percent(100),
                align_self: AlignSelf::Stretch,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(10.)),
                row_gap: kit.m.px(5.),
                border_radius: BorderRadius::all(kit.m.px(10.)),
                ..default()
            },
            parts::identity_gradient(&data.identity),
            preview::hover_of_card(data),
        ))
        .id();
    c.entity(parent).add_child(cell);
    line(c, cell, kit, &data.mana_cost);
    line(c, cell, kit, &data.type_line);
    if let Some(stats) = &data.stats {
        line(c, cell, kit, stats);
    }
    let space = parts::grow(c);
    c.entity(cell).add_child(space);
    button(c, cell, kit, &data.name, Weight::Secondary, action);
}

fn build(c: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, view: &DraftView) {
    let desk = &state.draft.edit;
    let lang = kit.lang();
    let actions = row(c, parent, kit);
    title(
        c,
        actions,
        kit,
        &format!(
            "{} · {}/{}",
            Phrase::DraftMain.text(lang),
            desk.main().len(),
            MIN_MAIN
        ),
    );
    if desk.submit().is_some() {
        button(
            c,
            actions,
            kit,
            Phrase::DraftReady.text(lang),
            Weight::Primary,
            Action::Submit,
        );
    } else {
        line(c, actions, kit, Phrase::DraftBuild.text(lang));
    }
    button(
        c,
        actions,
        kit,
        Phrase::DraftAuto.text(lang),
        Weight::Secondary,
        Action::Reset,
    );
    let mut cards = view.pool.clone();
    cards.sort_by_key(|card| name(*card));
    cards.dedup();
    cards.retain(|card| !view.basics.contains(card));
    let grid = row(c, parent, kit);
    for card in view.basics.into_iter().chain(cards) {
        let group = row(c, grid, kit);
        c.entity(group).insert(preview::hover_of_index(card.get()));
        let count = desk.count(card);
        if count > 0 {
            button(
                c,
                group,
                kit,
                "−",
                Weight::Ghost,
                Action::Adjust(card, false),
            );
        }
        line(c, group, kit, &format!("{count} × {}", name(card)));
        if desk.available(card) > 0 {
            button(
                c,
                group,
                kit,
                "+",
                Weight::Secondary,
                Action::Adjust(card, true),
            );
        }
    }
}
