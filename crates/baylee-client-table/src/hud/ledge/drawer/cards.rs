//! Public card pictures, shared by combat, the target list and its foot.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;
use baylee_client_core::images::{ArtSize, ImageKey};

/// A slot still drawing a fallback while its printing loads.
#[derive(Component)]
pub(super) struct Thumbnail(ImageKey);

impl SelectedTarget {
    pub(super) fn of(
        view: &baylee_view::PlayerView,
        id: ObjectId,
        copies: usize,
        texts: &crate::cardtext::CardTexts,
        lang: Lang,
    ) -> Option<Self> {
        let object = view.object(id)?;
        let combat = if view.combat.attackers.iter().any(|a| a.creature == id) {
            Some(glyph::SEND)
        } else if view.combat.blockers.iter().any(|b| b.blocker == id) {
            Some(glyph::SHIELD)
        } else {
            None
        };
        Some(Self {
            object: id,
            name: crate::face::name_in(object, view, texts, lang),
            art: if object.status.is_face_down() {
                None
            } else {
                baylee_client_core::board::art_in(
                    object,
                    ArtSize::Small,
                    crate::cardart::registry(),
                    view,
                )
            },
            copies,
            colors: object.colors,
            pt: object.power.zip(object.toughness),
            tapped: object.status.is_tapped(),
            combat,
            endangered: false,
            outcome: None,
        })
    }
}

/// Called after spawning and on load events. Swap the slot in place, keeping
/// the button, hover, scroll position and any in-flight press intact.
pub(super) fn load(
    mut commands: Commands,
    slots: Query<(Entity, &Thumbnail)>,
    duel: Res<Duel>,
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
) {
    let Some(statics) = duel.display_statics() else {
        return;
    };
    for (slot, &Thumbnail(key)) in &slots {
        if textures.has_failed(key) {
            continue;
        }
        let image = textures.get(key, statics, &assets);
        if textures.has_arrived(key) {
            crate::hud::despawn_children_if_alive(&mut commands, slot);
            commands.entity(slot).remove::<Thumbnail>().insert((
                ImageNode::new(image),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ));
        }
    }
}

/// Keep the shelf and its confirmation button accessible even if a large
/// multiplayer list needs several groups of defenders or seat filters.
pub(super) fn bounded_body(
    commands: &mut Commands,
    panel: Entity,
    revision: &DrawerRevision,
    reset: bool,
) -> Entity {
    use baylee_client_kit::scroll::WheelScrolls;
    use bevy::ui::ScrollPosition;
    let room = revision.room;
    let width = revision.controls.panel_width();
    let roomy = revision.controls.roomy();
    commands
        .entity(panel)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = px(width);
            node.padding = UiRect::axes(px(PAD_X), px(if roomy { 6. } else { PAD_Y }));
            node.max_height = room.map_or(Val::Auto, px);
            node.overflow = if room.is_some() {
                Overflow::scroll_y()
            } else {
                Overflow::default()
            };
        });
    if room.is_none() {
        commands
            .entity(panel)
            .remove::<(WheelScrolls, ScrollPosition)>();
        return panel;
    }
    commands
        .entity(panel)
        .insert((WheelScrolls, Pickable::default()));
    if reset {
        commands.entity(panel).insert(ScrollPosition::default());
    } else {
        commands
            .entity(panel)
            .entry::<ScrollPosition>()
            .or_default();
    }
    let body = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(if roomy { 4. } else { ROW_GAP }),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    crate::hud::add_child_if_alive(commands, panel, body);
    body
}

/// A complete print at the left. Identity, count, marks and the destination
/// stay in their own column, never painted across the image.
pub(super) fn tile(
    commands: &mut Commands,
    fonts: &UiFonts,
    target: &SelectedTarget,
    detail: &str,
    (mark, ordinal): (char, Option<usize>),
    (fill, edge): (Color, Color),
    controls: Controls,
) -> Entity {
    let tile = commands
        .spawn((
            ChoicePreview {
                object: target.object,
            },
            Node {
                // Four still fit per full row. Three can use the full line
                // for their names, without stretching a lone card across it.
                width: px(if controls.roomy() { 198 } else { 138 }),
                flex_grow: 1.0,
                min_width: px(0),
                max_width: px(if controls.roomy() { 274 } else { 190 }),
                height: px(controls.size(68.)),
                align_items: AlignItems::Center,
                column_gap: px(6),
                padding: UiRect::all(px(4)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(if target.endangered {
                palette::DANGER
            } else {
                edge
            }),
            Pickable::default(),
        ))
        .id();
    let face = slot(commands, fonts, target, controls);
    let details = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Center,
                flex_grow: 1.0,
                min_width: px(0),
                row_gap: px(2),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let line = marks(commands, fonts, target, mark, ordinal, controls);
    let name = caption(
        commands,
        fonts,
        target.name.clone(),
        controls.size(11.5),
        palette::DOCK_INK,
    );
    commands.entity(details).add_children(&[line, name]);
    if !detail.is_empty() {
        let caption = caption(
            commands,
            fonts,
            detail.to_owned(),
            controls.size(11.),
            palette::DOCK_INK.with_alpha(0.82),
        );
        commands.entity(details).add_child(caption);
    }
    commands.entity(tile).add_children(&[face, details]);
    tile
}

fn marks(
    commands: &mut Commands,
    fonts: &UiFonts,
    target: &SelectedTarget,
    mark: char,
    ordinal: Option<usize>,
    controls: Controls,
) -> Entity {
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let icon = |glyph: char| {
        (
            Text::new(glyph.to_string()),
            icon_tf(fonts, controls.size(11.0)),
            TextColor(palette::CANDLE),
            Pickable::IGNORE,
        )
    };
    let first = commands.spawn(icon(mark)).id();
    commands.entity(line).add_child(first);
    if target.endangered {
        let death = commands
            .spawn((
                Text::new(glyph::SKULL.to_string()),
                icon_tf(fonts, controls.size(11.)),
                TextColor(palette::DANGER),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(death);
    }
    if target.copies > 1 || ordinal.is_some() {
        let number = ordinal.map_or_else(|| format!("×{}", target.copies), |n| format!("#{n}"));
        let badge = words(commands, fonts, number, controls.size(13.), palette::CANDLE);
        commands.entity(line).add_child(badge);
    }
    if let Some((p, t)) = target.pt {
        let pt = words(
            commands,
            fonts,
            format!("{p}/{t}"),
            controls.size(11.),
            palette::DOCK_INK,
        );
        commands.entity(line).add_child(pt);
    }
    if let Some((outcome, kills)) = &target.outcome {
        let ink = if *kills {
            palette::DANGER
        } else {
            palette::DOCK_INK
        };
        let said = words(commands, fonts, outcome.clone(), controls.size(11.), ink);
        commands.entity(line).add_child(said);
    }
    if let Some(state) = target.combat.filter(|&s| s != mark) {
        let status = commands.spawn(icon(state)).id();
        commands.entity(line).add_child(status);
    }
    if target.tapped {
        let tap = crate::manaui::spawn_rich(
            commands,
            fonts,
            "{T}",
            controls.size(11.),
            palette::DOCK_INK,
        );
        commands.entity(line).add_child(tap);
    }
    line
}

/// The parent is the clipped text column beside the picture. Keep the
/// original string for remeasurement if wrapping changes the tile width.
fn caption(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: String,
    size: f32,
    ink: Color,
) -> Entity {
    let full = baylee_client_kit::elide::ElideText::new(&label);
    let text = words(commands, fonts, label, size, ink);
    commands.entity(text).insert(full);
    text
}

fn words(commands: &mut Commands, fonts: &UiFonts, label: String, size: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(label),
            tf_bold(fonts, size),
            TextLayout::no_wrap(),
            TextColor(ink),
            Node {
                max_width: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn slot(
    commands: &mut Commands,
    fonts: &UiFonts,
    target: &SelectedTarget,
    controls: Controls,
) -> Entity {
    let slot = commands
        .spawn((
            Node {
                width: px(controls.size(40.)),
                height: px(controls.size(40.) * 88.0 / 63.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(3)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(crate::face::table_color(target.colors)),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(key) = target.art {
        commands.entity(slot).insert(Thumbnail(key));
    }
    // Keep an actual fallback for tokens without prints and network misses.
    let badge = if let Some((p, t)) = target.pt {
        words(
            commands,
            fonts,
            format!("{p}/{t}"),
            controls.size(12.),
            palette::DOCK_INK,
        )
    } else {
        commands
            .spawn((
                Text::new(glyph::DIAMOND.to_string()),
                icon_tf(fonts, controls.size(15.0)),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ))
            .id()
    };
    commands.entity(slot).add_child(badge);
    slot
}

/// Chosen objects stay visible even when their choice row is on another page.
pub(super) fn selected_targets(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    targets: &[SelectedTarget],
    controls: Controls,
) -> Entity {
    let root = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                padding: UiRect::top(px(5)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let count: usize = targets.iter().map(|t| t.copies).sum();
    let caption_text = Phrase::TargetingSelected.fill(lang, &[&count.to_string()]);
    let caption = sentence(
        commands,
        fonts,
        &caption_text,
        controls.size(HINT_PT),
        palette::DOCK_INK,
    );
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for target in targets {
        let card = tile(
            commands,
            fonts,
            target,
            "",
            (glyph::CHECK, None),
            (palette::CANDLE.with_alpha(PICKED_WASH), palette::CANDLE),
            controls,
        );
        commands.entity(row).add_child(card);
    }
    commands.entity(root).add_children(&[caption, row]);
    root
}
