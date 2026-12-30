//! One consistent pitch, even for long room names, a lock, AI seats and a clock.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::glyph;
use baylee_client_core::social::ChatPhrase;

/// What is said of a table, wherever it is listed.
pub(in crate::lobby) struct Summary {
    pub(in crate::lobby) name: String,
    /// Its game, life, clock, AI seats and host.
    pub(in crate::lobby) subtitle: String,
    /// Its chairs, or how long it has been playing.
    pub(in crate::lobby) occupancy: String,
    /// All of it, for the pointer that rests on the line.
    pub(in crate::lobby) hint: String,
    icon: char,
    accent: Color,
}

impl Summary {
    pub(in crate::lobby) fn new(game: &GameSummary, state: &LobbyState, compact: bool) -> Self {
        let lobby = &state.lobby;
        let lang = lobby.lang();
        let name = strips::table_name(game, lang);
        let (icon, accent, status) = if game.state == "playing" {
            (glyph::EYE, tokens::GOLD, Phrase::DiscoveryPlaying)
        } else if game.locked {
            (parts::LOCK, tokens::GOLD, Phrase::DiscoveryProtected)
        } else if game.joinable() {
            (glyph::CHAIR, tokens::READY, Phrase::DiscoveryOpen)
        } else {
            ('\u{f0c0}', tokens::MUTED, Phrase::DiscoveryFull)
        };
        let host = game.host.as_ref().map(|name| {
            if game.host_guest && !game.yours {
                ChatPhrase::GuestNamed.fill(lang, &[name])
            } else {
                name.clone()
            }
        });
        let occupied = game.seats.iter().filter(|s| !s.open()).count();
        let ai = game.seats.iter().filter(|s| s.kind == SeatKind::Ai).count();
        let seats = Phrase::PlaySeats.fill(
            lang,
            &[&occupied.to_string(), &game.seats.len().to_string()],
        );
        let occupancy = if game.state == "playing" {
            game.running_secs.map_or_else(
                || Phrase::PlayPlaying.text(lang).to_owned(),
                |seconds| {
                    format!(
                        "{} · {}",
                        Phrase::PlayPlaying.text(lang),
                        model::running_label(lang, seconds)
                    )
                },
            )
        } else {
            seats.clone()
        };
        let mut details = Vec::new();
        let kind = Kind::of_game(game);
        if kind != Kind::FreeForAll {
            details.push(kind.row().name.text(lang).to_owned());
            details.extend(model::own::own_words(lang, game, false));
        }
        details.extend(client_core::lobby::tablerules::table_words(lang, game));
        details.push(model::life_label(
            lang,
            game.setup.starting_life,
            game.setup.two_headed_giant,
        ));
        if let Some(clock) = game.clock {
            details.push(model::table_clock_label(lang, &lobby.clocks(), clock));
        }
        if ai != 0 {
            details.push(Phrase::PlayAiCount.fill(lang, &[&ai.to_string()]));
        }
        let mut rules = details.join(" · ");
        for row in client_core::lobby::play::MODES {
            if game.setup.modes.has(row.mode) {
                rules.push_str(" · ");
                rules.push_str(row.name.text(lang));
            }
        }
        let mut hint = format!("{name}\n{} · {seats}", status.text(lang));
        if let Some(host) = host {
            hint.push_str(" · ");
            hint.push_str(&host);
            if !compact && host != name {
                details.push(host);
            }
        }
        hint.push('\n');
        hint.push_str(&rules);
        hint.push_str(" · ");
        hint.push_str(&Phrase::RulesMulligans.fill_count(
            lang,
            usize::from(game.setup.free_mulligans),
            &[],
        ));
        if game.spectators > 0 {
            details.push(Phrase::SpectatorCount.fill(lang, &[&game.spectators.to_string()]));
        }
        Self {
            name,
            subtitle: details.join(" · "),
            occupancy,
            hint,
            icon,
            accent,
        }
    }
}

pub(super) fn table_row(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    game: &GameSummary,
    held_reason: Option<&str>,
    position: usize,
) -> Entity {
    let compact = matches!(kit.m.frame, ShellFrame::Compact | ShellFrame::Phone);
    let info = Summary::new(game, state, compact);
    let base = tokens::CONTROL.with_alpha(0.48);
    let row = commands
        .spawn((
            Role::Row,
            discovery::TableCard,
            Node {
                width: percent(100),
                height: kit.m.px(discovery::row_stride(&kit.m) - discovery::GAP),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(if compact { 6. } else { 12. }),
                padding: UiRect::horizontal(kit.m.px(if compact { 8. } else { 14. })),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(12.)),
                ..default()
            },
            BackgroundColor(base),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::percent(info.accent.with_alpha(0.10), 0.),
                ColorStop::percent(Color::NONE, 48.),
            ])),
            BorderColor::all(tokens::BORDER.with_alpha(0.45)),
            crate::ambience::Feel::tinting_to(base, tokens::SELECTED.with_alpha(0.76)),
            Pickable::default(),
        ))
        .id();
    commands
        .entity(row)
        .insert(crate::lobby::hint::HoverHint(info.hint));
    let marks = client_core::lobby::play::Marks::of(game);
    if kit.m.frame != ShellFrame::Compact {
        let mark = create::marks::kind(commands, kit, &marks, 40.);
        commands.entity(row).add_child(mark);
    }
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let heading = parts::row(commands, kit, false);
    let icon = commands
        .spawn((
            Text::new(info.icon.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(info.accent),
            Pickable::IGNORE,
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(info.name),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(heading).add_children(&[icon, title]);
    let modes = create::marks::modes(commands, kit, &marks, 20., false);
    commands.entity(heading).add_children(&modes);
    let detail = controls::label(commands, kit, &info.subtitle, kit.m.small, tokens::MUTED);
    commands.entity(words).add_children(&[heading, detail]);
    commands.entity(row).add_child(words);

    let seats = controls::label(commands, kit, &info.occupancy, kit.m.small, info.accent);
    if kit.m.on_a_phones_glass() {
        // A long name gives way to who sits there.
        commands.entity(title).insert(Node {
            min_width: px_fixed(0.),
            overflow: Overflow::clip_x(),
            ..default()
        });
        commands.entity(seats).insert(Node {
            flex_shrink: 0.,
            ..default()
        });
        commands.entity(heading).add_child(seats);
    } else {
        occupancy(commands, row, words, seats, kit, game, compact);
    }
    let action = action(commands, state, kit, index, game, held_reason);
    if let Some(control) = action {
        // Keep keyboard order stable when only the entering rows are mounted.
        orders::item(commands, control, &orders::PLAY, "tables", position);
    }
    action_slot(commands, row, kit, action, compact);
    row
}

fn occupancy(
    commands: &mut Commands,
    row: Entity,
    words: Entity,
    seats: Entity,
    kit: Kit,
    game: &GameSummary,
    compact: bool,
) {
    if compact {
        commands.entity(words).add_child(seats);
    } else {
        let counts = commands
            .spawn((
                Node {
                    width: kit.m.px(146.),
                    flex_shrink: 0.,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: kit.m.px(7.),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(counts).add_child(seats);
        discovery::seat_marks(commands, counts, kit, game);
        commands.entity(row).add_child(counts);
    }
}

fn action_slot(
    commands: &mut Commands,
    row: Entity,
    kit: Kit,
    action: Option<Entity>,
    compact: bool,
) {
    let end = action.unwrap_or_else(|| {
        controls::label(
            commands,
            kit,
            Phrase::DiscoveryFull.text(kit.lang()),
            kit.m.small,
            tokens::MUTED,
        )
    });
    if compact {
        commands.entity(row).add_child(end);
    } else {
        let slot = commands
            .spawn((
                Node {
                    width: kit.m.px(148.),
                    flex_shrink: 0.,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(slot).add_child(end);
        commands.entity(row).add_child(slot);
    }
}

/// What a press on this table does, and the word for it: the one answer for the
/// row of panels and for the line on the parchment.
///
/// Only a chair leads back: whoever arranges a table without one can watch it or
/// sit down at it like anybody else.
pub(in crate::lobby) fn way_in(game: &GameSummary, index: usize) -> Option<(Phrase, PlayPress)> {
    Some(if game.keeps_my_chair() {
        (Phrase::PlayAgain, PlayPress::PlayAgain(index))
    } else if game.seated() {
        let back = if game.state == "playing" {
            Phrase::ShellReturnToGame
        } else {
            Phrase::ShellReturnToTable
        };
        (back, PlayPress::Return)
    } else if game.watchable() {
        (Phrase::Watch, PlayPress::Watch(index))
    } else if game.joinable() {
        (Phrase::Join, PlayPress::Join(index))
    } else {
        return None;
    })
}

/// One room action, with a compact return to the player's own table.
fn action(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    game: &GameSummary,
    held_reason: Option<&str>,
) -> Option<Entity> {
    let lang = kit.lang();
    let (label, press) = way_in(game, index)?;
    let (icon, weight) = match press {
        PlayPress::Return => {
            let back = controls::button_compact(
                commands,
                kit,
                None,
                label.text(lang),
                Weight::Gold,
                Live::Yes,
                Press::Play(press),
            );
            let padding = kit.m.px(6.);
            commands.queue(move |world: &mut World| {
                if let Some(face) = world
                    .get::<Children>(back)
                    .and_then(|kids| kids.first().copied())
                    && let Some(mut node) = world.get_mut::<Node>(face)
                {
                    node.padding = UiRect::axes(padding, px_fixed(0.));
                }
            });
            return Some(back);
        }
        PlayPress::Watch(_) => (glyph::EYE, Weight::Secondary),
        _ => (glyph::PLAY, Weight::Primary),
    };
    let live = if matches!(press, PlayPress::Join(_))
        && let Some(reason) = held_reason
    {
        Live::No(reason)
    } else if state.lobby.busy() {
        Live::No(Phrase::VeilTalking.text(lang))
    } else {
        Live::Yes
    };
    let button = controls::button_with_icon(
        commands,
        kit,
        icon,
        label.text(lang),
        weight,
        live,
        None,
        Press::Play(press),
    );
    if !matches!(kit.m.frame, ShellFrame::Compact | ShellFrame::Phone) {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| node.width = percent(100));
    }
    Some(button)
}
