//! Stack entry layout.

#[allow(clippy::wildcard_imports)] // the stack panel shares one drawing vocabulary
use super::*;
use crate::ui_button::UiButton;

/// A row's height: a queued row's is fixed, which is what the virtual window
/// counts in; the full row's is its content, at least
/// [`STACK_FULL_HEIGHT`]. It was a fixed 164 px clip as well, and a two-line
/// name over four lines of sentence filled it before the targets were
/// reached (the owner, 08.10.2026). The sentence is a bounded box now, so
/// the content has a ceiling, and [`StackBody::full_height`] measures the
/// row for the window.
fn stack_entry_height(full: bool) -> Val {
    if full {
        Val::Auto
    } else {
        px(STACK_ROW_HEIGHT)
    }
}

/// Resolves the Tower Run [`Goods`](baylee_client_core::echoes::domain::v2::shop::Goods)
/// behind a stack entry when its art or ability source is run equipment.
pub(in crate::hud) fn stack_item_goods(
    item: &baylee_client_core::board::StackItem,
    view: &PlayerView,
) -> Option<baylee_client_core::echoes::domain::v2::shop::Goods> {
    crate::itemart::identity::run_art(item.copy_original.or(item.art))
        .or_else(|| {
            let baylee_client_core::board::StackKind::Ability { source, .. } = item.kind else {
                return None;
            };
            view.object(source)
                .and_then(crate::itemart::identity::run_source)
        })
        .or_else(|| {
            let obj = view.object(item.id)?;
            if let Some(goods) = crate::itemart::identity::run_source(obj) {
                return Some(goods);
            }
            if let Some(goods) = obj.ability_sources.iter().find_map(|src| {
                src.token
                    .as_ref()
                    .and_then(|tok| crate::itemart::identity::run_token(tok.token))
            }) {
                return Some(goods);
            }
            let Some(baylee_view::StackItem::Ability { source, .. }) = &obj.stack_item else {
                return None;
            };
            view.object(*source)
                .and_then(crate::itemart::identity::run_source)
        })
}

/// What a row of the stack is called.
pub(super) fn title_of(
    item: &baylee_client_core::board::StackItem,
    lang: Lang,
    view: &PlayerView,
    faces: &FaceCtx<'_>,
) -> String {
    let title = if let Some(goods) = stack_item_goods(item, view) {
        crate::towerui::words::name(goods, lang)
    } else {
        view.object(item.id).map_or_else(
            || item.name.clone(),
            |o| {
                if (item.copy_original.is_some() || item.face_down)
                    && let Some(card) = o.card
                {
                    faces
                        .texts
                        .get(card.index, card.face)
                        .map(|t| t.name)
                        .or_else(|| {
                            baylee_cards::by_index(card.index)
                                .and_then(|d| d.faces.get(usize::from(card.face)))
                                .map(|f| f.name.to_string())
                        })
                        .unwrap_or_else(|| crate::face::name_of(o, view, faces.texts))
                } else {
                    crate::face::name_of(o, view, faces.texts)
                }
            },
        )
    };
    if title.is_empty() || title == "Face-down" {
        Phrase::CardFaceDown.text(lang).to_owned()
    } else {
        title
    }
}

/// One row of the stack panel: the object, what it is, and what it points at.
///
/// `full` is the top of the stack — the sentence the panel is about. Every
/// other row is the queue behind it and is drawn at two thirds, with its
/// controller/source subtitle and any targets or cast/entering choices always
/// visible under its heading.
#[allow(clippy::too_many_arguments)] // the same slot arguments, one level down
#[allow(clippy::too_many_lines)] // two shapes of one row, built flat
pub(in crate::hud) fn spawn_stack_entry(
    commands: &mut Commands,
    lang: Lang,
    item: &baylee_client_core::board::StackItem,
    full: bool,
    marked: bool,
    group_info: Option<(ObjectId, usize)>,
    view: &PlayerView,
    statics: &GameStatic,
    reader: Option<PlayerId>,
    picks: &Picks<'_>,
    textures: &mut CardTextures,
    assets: &AssetServer,
    fonts: &UiFonts,
    faces: &FaceCtx<'_>,
    mut cards: Option<&mut UiCards<'_>>,
    (text_lines, panel): (f32, PanelRoom),
) -> Entity {
    let phone = panel.phone;
    let key = StackKey::Entry(item.id, full);
    // The top row on a phone (`panel_room`): a queued row's card, the name
    // and its targets on one line, the sentence's box under them.
    let compact = full && phone;
    let effect = if full || matches!(item.kind, baylee_client_core::board::StackKind::Spell) {
        stack_sentence(item, faces).or_else(|| source_context(item, faces))
    } else {
        None
    };
    let wide_title = full && !compact && effect.is_some();
    // The next thing to resolve is lit and railed; the one behind it carries
    // a hint of the same fill so "this resolves second" is visible, and
    // everything under *that* is flat. Depth is the only ordering a player
    // has to trust here, and past the second row it is carried by position.
    //
    // Under the pointer each of the three is one step lighter than what it
    // already had, which is how a hover can mean the same thing on rows that
    // are not peers. It is built into the tree rather than animated by a
    // [`Feel`], and that is particular to this panel: `ease_the_stack_in`
    // writes this very `BackgroundColor` for as long as a row is arriving,
    // and a second writer with its own opinion about the alpha would fight it
    // for a quarter of a second every time a spell is cast. The overlay is
    // rebuilt whenever the hover changes anyway — `HudRevision` counts it —
    // so the row can simply be *built* lit, which is what the hand zone has
    // always done with its halo.
    let hovered = picks.hovered == Some(item.id);
    let fill = if marked {
        palette::CANDLE_WASH_LIT
    } else if full {
        if hovered {
            palette::PANEL_HOT
        } else {
            palette::PANEL_LIT.with_alpha(0.73)
        }
    } else if item.depth == 1 {
        palette::PANEL_LIT.with_alpha(if hovered { 0.72 } else { 0.46 })
    } else if hovered {
        palette::PANEL_HOT.with_alpha(0.52)
    } else {
        Color::NONE
    };
    let rail = if full || marked {
        palette::CANDLE
    } else {
        Color::NONE
    };
    let item_goods = stack_item_goods(item, view);
    let row = commands
        .spawn((
            Node {
                flex_direction: if wide_title {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                row_gap: px(4),
                height: stack_entry_height(full),
                min_height: px(if compact {
                    STACK_PHONE_FULL_HEIGHT
                } else if full {
                    STACK_FULL_HEIGHT
                } else {
                    STACK_ROW_HEIGHT
                }),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                column_gap: px(8),
                padding: UiRect::all(px(if full { STACK_PHONE_ROW_PAD } else { 4.0 })),
                border: UiRect::left(px(3)),
                align_items: if wide_title {
                    AlignItems::Stretch
                } else {
                    AlignItems::FlexStart
                },
                border_radius: BorderRadius::all(px(9)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(rail),
            crate::hud::StackRowCard,
            StackEntryAnchor(item.id),
            Arriving::fill(key, fill.alpha()),
            ArrivingRow {
                lift: ARRIVE_LIFT,
                from: ARRIVE_SCALE,
                rail,
            },
        ))
        .id();
    if let Some(goods) = item_goods {
        crate::hud::tower::attach_item_tooltip(commands, row, goods, fonts, lang);
        commands.entity(row).insert(Pickable::default());
        if picks.selectable.contains(&item.id) {
            commands
                .entity(row)
                .insert(HandCardVisual { object: item.id });
        }
    } else {
        commands
            .entity(row)
            .insert(HandCardVisual { object: item.id });
    }

    let (width, height) = if full && !compact {
        (STACK_CARD_W, STACK_CARD_H)
    } else {
        (STACK_QUEUED_W, STACK_QUEUED_H)
    };
    let resolved_art = item.copy_original.or(item.art).or_else(|| {
        let goods = item_goods?;
        match goods {
            baylee_client_core::echoes::domain::v2::shop::Goods::Relic(def) => {
                let token = baylee_cards::tokens::tower::run::definition(def.id())?;
                Some(baylee_client_core::images::ImageKey::token(
                    baylee_cards::tokens::token_id(token),
                    baylee_client_core::images::ArtSize::Normal,
                ))
            }
            baylee_client_core::echoes::domain::v2::shop::Goods::Potion(
                baylee_client_core::echoes::domain::v2::catalog::Potion::Healing,
            ) => Some(baylee_client_core::images::ImageKey::token(
                baylee_cards::tokens::token_id(&baylee_cards::tokens::TOWER_HEALING_POTION),
                baylee_client_core::images::ArtSize::Normal,
            )),
            baylee_client_core::echoes::domain::v2::shop::Goods::Potion(
                baylee_client_core::echoes::domain::v2::catalog::Potion::Mana,
            ) => Some(baylee_client_core::images::ImageKey::token(
                baylee_cards::tokens::token_id(&baylee_cards::tokens::TOWER_MANA_POTION),
                baylee_client_core::images::ArtSize::Normal,
            )),
            baylee_client_core::echoes::domain::v2::shop::Goods::Mythic
            | baylee_client_core::echoes::domain::v2::shop::Goods::Card(_) => None,
        }
    });
    let art = spawn_stack_card(
        commands,
        lang,
        key,
        // The row speaks for the entry; see `spawn_stack_card`.
        None,
        resolved_art,
        stack_face(item, view, faces, textures),
        width,
        height,
        statics,
        textures,
        assets,
        fonts,
        cards.as_deref_mut(),
        &faces.widths,
    );
    if item.face_down
        && resolved_art.is_none()
        && let Some(seat) = view
            .object(item.id)
            .and_then(crate::event_cosmetics::concealed)
    {
        commands
            .entity(art)
            .insert(crate::event_cosmetics::HiddenPreview(seat));
    }
    if let Some(light) = picks.light(item.id) {
        commands.entity(art).insert(light);
    }
    // Effects get the full width for the name. Its left edge and the
    // card's left edge share the same padding, even with a group badge.
    let content = if wide_title {
        let line = commands
            .spawn((
                Node {
                    column_gap: px(8),
                    min_width: px(0),
                    align_items: AlignItems::FlexStart,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(line);
        line
    } else {
        row
    };
    commands.entity(content).add_child(art);

    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(if full { 3.0 } else { 2.0 }),
                flex_grow: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(content).add_child(body);

    let ink = if full { palette::CANDLE } else { palette::INK };
    let size = if full {
        STACK_NAME_PT
    } else {
        STACK_QUEUED_NAME_PT
    };
    let room = panel.width
        - if phone {
            2.0 * STACK_PHONE_PAD
        } else {
            20.0
        }
        - if full { 12.0 } else { 8.0 }
        - 3.0
        - width
        - 8.0
        - if group_info.is_some() { 54.0 } else { 0.0 }
        // On a phone's top row the targets share the name's line.
        - if compact {
            phone_targets_width(item.targets.len())
        } else {
            0.0
        };
    let title = title_of(item, lang, view, faces);
    // Keep an effect visible even when the name alone would use the
    // whole queue line. The subtitle retains the spell name and seat,
    // just as it does for an ability and the source it came from.
    let mut title = heading(item, full, title, faces);
    let ordinal = resolution_number(item.depth, group_info.map_or(1, |(_, count)| count));
    if compact {
        title = format!("{ordinal} · {title}");
    }
    let spell_name = if !full && let Some(words) = effect.as_deref().and_then(ability_line) {
        Some(std::mem::replace(&mut title, words))
    } else {
        None
    };
    let mut name = commands.spawn((
        super::tf_serif(fonts, size, 400),
        TextColor(ink),
        Arriving::ink(key, ink.alpha()),
        Pickable::IGNORE,
    ));
    if full && !compact {
        name.insert((
            Text::new(title.clone()),
            bevy::text::LineHeight::Px(STACK_NAME_LINE),
            Node {
                max_height: px(STACK_NAME_LINES * STACK_NAME_LINE),
                overflow: Overflow::clip(),
                flex_grow: 1.0,
                min_width: px(0),
                ..default()
            },
        ));
    } else {
        name.insert((
            Text::default(),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
        ));
    }
    let name = name.id();
    if !full || compact {
        for piece in queued_heading_spans(&title, room.max(40.0), size) {
            let mark = piece.mark.then(|| piece.text.clone());
            let font = if piece.mark {
                crate::manaui::mana_tf(fonts, size * STACK_MARK)
            } else {
                super::tf_serif(fonts, size, 400)
            };
            let span = commands
                .spawn((
                    TextSpan::new(piece.text),
                    font,
                    TextColor(ink),
                    Arriving::ink(key, ink.alpha()),
                    Pickable::IGNORE,
                ))
                .id();
            if let Some(mark) = mark {
                crate::manaui::ink_span(commands, span, &mark, size * STACK_MARK);
            }
            commands.entity(name).add_child(span);
        }
    }
    let has_targets = super::cards::has_targets_or_choices(item, lang, full);
    if compact {
        let line = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(name).insert(Node {
            flex_shrink: 1.0,
            min_width: px(0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        commands.entity(line).add_child(name);
        if has_targets {
            let targets = spawn_stack_targets(
                commands,
                lang,
                item,
                key,
                (false, true),
                view,
                statics,
                textures,
                assets,
                fonts,
                faces,
                cards.as_deref_mut(),
            );
            commands.entity(targets).insert(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(4),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            });
            commands.entity(line).add_child(targets);
        }
        if let Some((group_id, count)) = group_info {
            let badge = spawn_group_badge(commands, fonts, key, group_id, count);
            commands.entity(line).add_child(badge);
        }
        commands.entity(body).add_child(line);
    } else if let Some((group_id, count)) = group_info {
        let head_row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(6),
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let badge = spawn_group_badge(commands, fonts, key, group_id, count);
        commands.entity(head_row).add_children(&[name, badge]);
        if wide_title {
            commands.entity(row).insert_children(0, &[head_row]);
        } else {
            commands.entity(body).add_child(head_row);
        }
    } else if wide_title {
        commands.entity(row).insert_children(0, &[name]);
    } else {
        commands.entity(body).add_child(name);
    }

    // What kind of thing this is, and whose — shown on every row (both top
    // and queued entries). An ability names its source even when the source
    // has left: the picture above may be missing, the sentence must not be.
    if !compact {
        let sub_size = if full { STACK_SENTENCE_PT } else { 11.0 };
        let kind = match item.kind {
            baylee_client_core::board::StackKind::Spell => spell_name,
            baylee_client_core::board::StackKind::Ability { source, .. } => {
                Some(view.object(source).filter(|_| !wide_title).map_or_else(
                    || Phrase::StackAbilityBare.text(lang).to_string(),
                    |o| {
                        let source_name = crate::itemart::identity::run_source(o).map_or_else(
                            || crate::face::name_of(o, view, faces.texts),
                            |goods| crate::towerui::words::name(goods, lang),
                        );
                        Phrase::StackAbility.fill(lang, &[&source_name])
                    },
                ))
            }
        };
        let subtitle = commands
            .spawn((
                Text::default(),
                super::tf_serif(fonts, sub_size, 400),
                TextColor(palette::MUTED),
                Arriving::ink(key, palette::MUTED.alpha()),
                Pickable::IGNORE,
            ))
            .id();
        let order = if full {
            format!("{} · ", Phrase::TriggerOrderResolvesFirst.text(lang))
        } else {
            format!("{ordinal} · ")
        };
        let rank = commands
            .spawn((
                TextSpan::new(order),
                tf_bold(fonts, sub_size - 1.0),
                TextColor(palette::CANDLE),
                Arriving::ink(key, palette::CANDLE.alpha()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(subtitle).add_child(rank);
        if let Some(kind) = kind {
            let span = commands
                .spawn((
                    TextSpan::new(format!("{kind} — ")),
                    super::tf_serif(fonts, sub_size, 400),
                    TextColor(palette::MUTED),
                    Arriving::ink(key, palette::MUTED.alpha()),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(subtitle).add_child(span);
        }
        let seat = commands
            .spawn((
                TextSpan::new(if Some(item.controller) == reader {
                    Phrase::You.text(lang).to_string()
                } else {
                    statics.seat_name(item.controller).to_string()
                }),
                super::tf_serif_italic(fonts, sub_size, 400),
                TextColor(palette::MUTED),
                Arriving::ink(key, palette::MUTED.alpha()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(subtitle).add_child(seat);
        commands.entity(body).add_child(subtitle);
    }

    // What it points at or chose on cast/entry, right under what it is: on
    // both the top row and every queued row.
    if has_targets && !compact {
        let targets = spawn_stack_targets(
            commands,
            lang,
            item,
            key,
            (full, false),
            view,
            statics,
            textures,
            assets,
            fonts,
            faces,
            cards,
        );
        commands.entity(body).add_child(targets);
    }

    if full && let Some(blocks) = effect {
        let (line, text_box) =
            spawn_stack_sentence(commands, fonts, key, item.id, blocks, text_lines);
        commands.entity(body).add_child(line);
        commands.entity(row).insert(StackTextRow { text_box });
    }

    row
}

/// Count real objects, including grouped copies, in resolution order.
pub(super) fn resolution_number(depth: usize, count: usize) -> String {
    let first = depth.saturating_add(1);
    if count > 1 {
        format!("{first}–{}", depth.saturating_add(count))
    } else {
        first.to_string()
    }
}

fn spawn_group_badge(
    commands: &mut Commands,
    fonts: &UiFonts,
    key: StackKey,
    group_id: ObjectId,
    count: usize,
) -> Entity {
    commands
        .spawn((
            UiButton,
            StackButton("ToggleStackGroup"),
            StackGroupToggle,
            Node {
                padding: UiRect::axes(px(6.0), px(2.0)),
                column_gap: px(3.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(palette::CANDLE_WASH_LIT),
            BorderColor::all(palette::CANDLE),
            Feel::tinting_to(palette::CANDLE_WASH_LIT, palette::PANEL_HOT),
            Arriving::fill(key, palette::CANDLE_WASH_LIT.alpha()),
            children![
                (
                    Text::new(format!("×{count}")),
                    tf(fonts, 11.0),
                    TextColor(palette::CANDLE),
                    Arriving::ink(key, palette::CANDLE.alpha()),
                    Pickable::IGNORE,
                ),
                (
                    StackGroupToggleText { group_id },
                    Text::new(glyph::CHEVRON_DOWN.to_string()),
                    icon_tf(fonts, 9.0),
                    TextColor(palette::CANDLE),
                    Arriving::ink(key, palette::CANDLE.alpha()),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .observe(
            move |mut click: On<PointerClick>,
                  mut fold: ResMut<StackFold>,
                  mut duel: Option<ResMut<Duel>>| {
                click.propagate(false);
                fold.toggle_group(group_id);
                if let Some(duel) = duel.as_deref_mut() {
                    duel.hovered = None;
                    duel.hovered_at = None;
                }
            },
        )
        .id()
}

/// How much of a phone's top row `count` targets take on the name's line:
/// the arrow and a queued row's thumbnails, with their gaps.
pub(in crate::hud) fn phone_targets_width(count: usize) -> f32 {
    if count == 0 {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss)] // a handful of targets
    let count = count as f32;
    6.0 + 14.0 + 6.0 + count * STACK_QUEUED_TARGET_W + (count - 1.0) * 4.0
}

/// A scrollbar's track and thumb on this panel: the list's and an entry's
/// sentence's are one look.
pub(in crate::hud) fn bar_colours() -> (Color, Color) {
    (
        palette::DOCK_EDGE.with_alpha(0.35),
        palette::CANDLE.with_alpha(0.8),
    )
}

/// How a scrollbar's colours go on here: as plain fills.
pub(in crate::hud) fn fill_bar(node: &mut EntityCommands, paint: super::ledge::log::Paint) {
    if let super::ledge::log::Paint::Fill(color) = paint {
        node.insert(BackgroundColor(color));
    }
}
