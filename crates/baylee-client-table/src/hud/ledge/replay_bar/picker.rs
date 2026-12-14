#[allow(clippy::wildcard_imports)] // the replay bar's shared vocabulary
use super::*;

/// Both review sheets follow the hand and stay below the card preview.
pub(super) fn panel(commands: &mut Commands, look: &BarLook, width: f32) -> Entity {
    let panel = commands
        .spawn((
            ReplaySheet,
            crate::hud::hand_drawer::RidesTheHand,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(HAND_ZONE_H - LEDGE_H + BAR_H + 6.0),
                right: px(look.right + 10.0),
                min_width: px(width),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(6.0)),
                row_gap: px(2.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(10.0)),
                ..default()
            },
            UiTransform::default(),
            Pickable::default(),
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_sheet(),
        ))
        .id();
    if let Some(hud) = look.on_hud {
        commands.entity(panel).insert(ZIndex(Z_MENU));
        commands.entity(hud).add_child(panel);
    } else {
        commands
            .entity(panel)
            .insert((DetachedHud, GlobalZIndex(G_REPLAY_SHEET)));
    }
    panel
}

/// Every perspective, with a lock beside seats whose hands stay hidden.
pub(super) fn spawn_picker(commands: &mut Commands, fonts: &UiFonts, look: &BarLook) {
    let lang = look.lang;
    let panel = panel(commands, look, 220.0);
    let head = commands
        .spawn((
            Text::new(ReplayPhrase::WatchFrom.text(lang)),
            tf(fonts, 11.0),
            TextColor(palette::DIALOG_SOFT),
            Node {
                margin: UiRect::new(px(8.0), px(8.0), px(2.0), px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(panel).add_child(head);
    for (perspective, words, hidden) in &look.choices {
        let on = *perspective == look.perspective;
        let ground = if on { palette::DIALOG_LIT } else { Color::NONE };
        let row = commands
            .spawn((
                UiButton,
                Node {
                    height: px(30.0),
                    padding: UiRect::horizontal(px(10.0)),
                    column_gap: px(8.0),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(6.0)),
                    ..default()
                },
                BackgroundColor(ground),
                Feel::tinting_to(ground, palette::DIALOG_LIT),
            ))
            .observe(asks_on_click(BarAsk::Host(ReplayAsk::Perspective(
                *perspective,
            ))))
            .id();
        let icon = match perspective {
            Perspective::Public => '\u{f0c0}',
            Perspective::AllHands(_) => '\u{f06e}',
            Perspective::Seat(_) => '\u{f007}',
        };
        let mark = commands
            .spawn((
                Text::new(icon.to_string()),
                icon_tf(fonts, 11.0),
                TextColor(if on { BRASS } else { palette::DIALOG_SOFT }),
                Node {
                    width: px(14.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let text = commands
            .spawn((
                Text::new(words.clone()),
                tf(fonts, 13.0),
                TextColor(palette::DIALOG_INK),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_children(&[mark, text]);
        if *hidden && *perspective != Perspective::Public {
            let lock = commands
                .spawn((
                    Text::new('\u{f023}'.to_string()),
                    icon_tf(fonts, 10.0),
                    TextColor(palette::DIALOG_SOFT),
                    crate::hud::Hint(ReplayPhrase::NotSharedHint.text(lang).to_string()),
                ))
                .id();
            commands.entity(row).add_child(lock);
        }
        commands.entity(panel).add_child(row);
    }
}
