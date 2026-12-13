#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::social::ChatPhrase;

/// One table: name, host · format · life; seats, lock, AI count; Join (the
/// password inline when locked), Return at the player's own, nothing at
/// somebody else's running table (C-3). On narrower frames the counts go
/// to a second meta line.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // the row's inputs; one row, left to right
pub(super) fn table_row(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    game: &GameSummary,
    mine_format: &str,
    held_reason: Option<&str>,
    walked: &mut usize,
) -> Entity {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let wide = matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
    // A phone's row is two lines, 60 high (M4-6): the name, then the counts
    // with the format warning as a badge; host, life and clock wait for the
    // room. Three rows stand over the fold at 844 x 390.
    let phone = kit.m.frame == ShellFrame::Phone;
    let row = commands
        .spawn((
            Role::Row,
            discovery::TableCard,
            Node {
                width: percent(100),
                min_height: kit.m.px(discovery::row_stride(kit.m.frame) - 8.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: kit.m.px(4.0),
                padding: UiRect::axes(kit.m.px(14.0), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(12.0)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.6)),
            BorderColor::all(tokens::BORDER.with_alpha(0.45)),
            surfaces::elevation_control(),
            UiTransform::default(),
            crate::ambience::Feel::tinting_to(
                tokens::CONTROL.with_alpha(0.6),
                tokens::SELECTED.with_alpha(0.85),
            ),
            crate::ambience::FeelShadow,
            Pickable::default(),
        ))
        .id();
    let top = parts::row(commands, kit, false);
    commands
        .entity(top)
        .entry::<Node>()
        .and_modify(|mut n| n.width = percent(100));
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(strips::table_name(game)),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let mut meta = Vec::new();
    if let Some(host) = &game.host {
        meta.push(if game.host_guest && !game.yours {
            ChatPhrase::GuestNamed.fill(lang, &[host])
        } else {
            host.clone()
        });
    }
    if let Some(format) = model::table_format(game) {
        meta.push(shelf::format_label(lang, format));
    }
    meta.push(Phrase::RulesLife.fill(lang, &[&game.setup.starting_life.to_string()]));
    if let Some(clock) = game.clock {
        meta.push(model::table_clock_label(lang, &lobby.clocks(), clock));
    }
    commands.entity(words).add_child(title);
    if !phone {
        let meta = parts::line(commands, kit, &meta.join(" · "), kit.m.small, tokens::MUTED);
        commands.entity(words).add_child(meta);
    }
    commands.entity(top).add_child(words);
    // The counts: seats, the lock, the AI (wrapping on a phone, where they
    // share the name's column with Join beside it).
    let counts = parts::row(commands, kit, phone);
    if wide {
        commands
            .entity(counts)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.width = kit.m.px(160.0);
                n.flex_shrink = 0.0;
                n.flex_direction = FlexDirection::Column;
                n.align_items = AlignItems::Start;
                n.row_gap = kit.m.px(6.0);
            });
    }
    let taken = game
        .seats
        .iter()
        .filter(|s| s.taken || s.kind == SeatKind::Ai)
        .count();
    let state_word = if game.state == "playing" {
        // How long it has run, on every frame (a phone has no meta line).
        match game.running_secs {
            Some(secs) => format!(
                "{} \u{b7} {}",
                Phrase::PlayPlaying.text(lang),
                model::running_label(lang, secs)
            ),
            None => Phrase::PlayPlaying.text(lang).to_string(),
        }
    } else {
        Phrase::PlaySeats.fill(lang, &[&taken.to_string(), &game.seats.len().to_string()])
    };
    let seats = parts::badge(commands, kit, &state_word, tokens::INK);
    commands.entity(counts).add_child(seats);
    if game.locked {
        let lock = commands
            .spawn((
                Text::new(parts::LOCK.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small),
                TextColor(tokens::GOLD),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(counts).add_child(lock);
    }
    let ais = game.seats.iter().filter(|s| s.kind == SeatKind::Ai).count();
    if ais > 0 {
        let ai = parts::badge(
            commands,
            kit,
            &Phrase::PlayAiCount.fill(lang, &[&ais.to_string()]),
            tokens::MUTED,
        );
        commands.entity(counts).add_child(ai);
    }
    discovery::seat_marks(commands, counts, kit, game);
    // The one action that applies. "Return to game" is the compact exception
    // to the wide rows' ordinary 132-pixel action width.
    let mine = game.seated() || game.yours;
    let mut compact_action = None;
    if phone
        && !mine
        && model::format_warning(lang, mine_format, game).is_some()
        && let Some(theirs) = model::table_format(game)
    {
        let warn = parts::badge_with(
            commands,
            kit,
            parts::WARNING,
            &Phrase::RoomOtherFormat.fill(lang, &[&shelf::format_label(lang, theirs)]),
            tokens::GOLD,
        );
        commands.entity(counts).add_child(warn);
    }
    if wide {
        commands.entity(top).add_child(counts);
    } else if phone {
        commands.entity(words).add_child(counts);
    }
    if game.seated() && game.rematch && !game.i_am_ready() {
        // A rematch room keeps this player's chair reserved: it is
        // claimed by playing again, never by Ready.
        let again = controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::PLAY,
            Phrase::PlayAgain.text(lang),
            Weight::Primary,
            if lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            Press::Play(PlayPress::PlayAgain(index)),
        );
        orders::item(commands, again, &orders::PLAY, "tables", *walked);
        *walked += 1;
        commands.entity(top).add_child(again);
    } else if mine {
        let back = controls::button_compact(
            commands,
            kit,
            None,
            if game.state == "playing" {
                Phrase::ShellReturnToGame
            } else {
                Phrase::ShellReturnToTable
            }
            .text(lang),
            Weight::Gold,
            Live::Yes,
            Press::Play(PlayPress::Return),
        );
        compact_action = Some(back);
        orders::item(commands, back, &orders::PLAY, "tables", *walked);
        *walked += 1;
        commands.entity(top).add_child(back);
    } else if game.watchable() {
        let words = if game.spectators > 0 {
            format!(
                "{} \u{b7} {}",
                Phrase::Watch.text(lang),
                Phrase::SpectatorCount.fill(lang, &[&game.spectators.to_string()])
            )
        } else {
            Phrase::Watch.text(lang).to_string()
        };
        let watch = controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::EYE,
            &words,
            Weight::Secondary,
            if lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            Press::Play(PlayPress::Watch(index)),
        );
        orders::item(commands, watch, &orders::PLAY, "tables", *walked);
        *walked += 1;
        commands.entity(top).add_child(watch);
    } else if game.joinable() {
        let join = controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::PLAY,
            Phrase::Join.text(lang),
            Weight::Primary,
            if let Some(reason) = held_reason {
                Live::No(reason)
            } else if lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            Press::Play(PlayPress::Join(index)),
        );
        orders::item(commands, join, &orders::PLAY, "tables", *walked);
        *walked += 1;
        commands.entity(top).add_child(join);
    }
    if wide {
        let action_width = kit.m.px(148.0);
        let compact_padding = kit.m.px(6.0);
        commands.queue(move |world: &mut World| {
            if let Some(back) = compact_action {
                let face = world
                    .get::<Children>(back)
                    .and_then(|children| children.iter().next());
                if let Some(face) = face
                    && let Some(mut node) = world.get_mut::<Node>(face)
                {
                    node.padding = UiRect::axes(compact_padding, px_fixed(0.0));
                }
            }
            let actions: Vec<_> = world.get::<Children>(top).map_or_default(|children| {
                children
                    .iter()
                    .filter(|id| world.get::<Press>(*id).is_some())
                    .collect()
            });
            for action in actions {
                if Some(action) == compact_action {
                    continue;
                }
                if let Some(mut node) = world.get_mut::<Node>(action) {
                    node.width = action_width;
                    node.flex_shrink = 0.0;
                }
            }
        });
    }
    commands.entity(row).add_child(top);
    if !wide && !phone {
        // The second meta line (Narrow).
        commands.entity(row).add_child(counts);
    }
    if let Some(warning) =
        model::format_warning(lang, mine_format, game).filter(|_| !mine && !phone)
    {
        let line = parts::glyph_line(commands, kit, parts::WARNING, &warning, tokens::GOLD);
        commands.entity(row).add_child(line);
    }
    row
}
