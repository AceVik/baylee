//! Details of an owned reward.
use super::{
    Action, Book, Frame, Kit, Phrase, action_row, advent_badge, api, back_to_calendar,
    collection, kind_phrase, label, preview_node, px_fixed, row_line_height, surfaces,
    tile_action, tokens,
};
use bevy::{prelude::*, text::LineHeight};

fn item_title(commands: &mut Commands, parent: Entity, kit: Kit, title: &str, kind: api::Kind) {
    let head_nom = surfaces::whole_pixels(kit.m.head);
    let header = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(title),
            crate::hud::tf_bold(kit.fonts, head_nom),
            LineHeight::Px(row_line_height(head_nom)),
            TextColor(tokens::INK),
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            Pickable::IGNORE,
        ))
        .id();
    let tag = advent_badge(
        commands,
        kit,
        kind_phrase(kind).text(kit.lang()),
        tokens::GOLD,
    );
    commands.entity(header).add_children(&[name, tag]);
    commands.entity(parent).add_child(header);
}

fn item_art_box(
    commands: &mut Commands,
    kit: Kit,
    reward: &api::collection::Item,
    image: Option<&Handle<Image>>,
    side_by_side: bool,
    ratio: f32,
) -> Entity {
    let art_box_aspect = if side_by_side {
        220.0 / 260.0
    } else if ratio >= 1.4 {
        2.5
    } else {
        1.2
    };
    let art = commands
        .spawn((
            Node {
                width: if side_by_side {
                    kit.m.px(220.)
                } else {
                    percent(100)
                },
                height: kit.m.px(if side_by_side {
                    260.
                } else if ratio >= 1.4 {
                    230.
                } else {
                    220.
                }),
                flex_shrink: 0.0,
                padding: UiRect::all(kit.m.px(12.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(10.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.021, 0.060, 0.083)),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(Color::srgb(0.066, 0.19, 0.16), percent(0)),
                ColorStop::new(Color::srgb(0.021, 0.060, 0.083), percent(100)),
            ])),
            crate::hud::palette::elevation_sheet(),
            BorderColor::all(tokens::GOLD.with_alpha(0.58)),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(image) = image {
        let e = commands
            .spawn((
                preview_node(reward.asset, art_box_aspect),
                crate::event_cosmetics::CosmeticPreview::new(
                    image.clone(),
                    reward.kind,
                    reward.asset.tier,
                ),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(art).add_child(e);
    } else {
        label(
            commands,
            art,
            kit,
            Phrase::AdventImageLoading.text(kit.lang()),
            tokens::MUTED,
        );
    }
    art
}

fn item_actions(
    commands: &mut Commands,
    container: Entity,
    kit: Kit,
    book: &Book,
    reward: &api::collection::Item,
    id: api::Id,
    image_loaded: bool,
) {
    let lang = kit.lang();
    let actions = action_row(commands, container, kit);
    tile_action(
        commands,
        actions,
        kit,
        Phrase::AdventApplyDeck.text(lang),
        Action::Deck,
        "deck",
        0,
    );
    if let api::collection::Source::Advent { door, .. } = reward.source
        && (1..=24).contains(&door)
    {
        tile_action(
            commands,
            actions,
            kit,
            Phrase::AdventPlayAgain.text(lang),
            Action::PlayDoor { door, replay: true },
            "play",
            door,
        );
    }
    if book.released() {
        let back = back_to_calendar(commands, kit);
        commands.entity(actions).add_child(back);
    }
    if !image_loaded && book.image_error(id).is_some() {
        tile_action(
            commands,
            actions,
            kit,
            Phrase::AdventRetry.text(lang),
            Action::Retry,
            "retry",
            0,
        );
    }
}

pub(super) fn item_view(commands: &mut Commands, parent: Entity, kit: Kit, book: &Book, id: api::Id) {
    let lang = kit.lang();
    let Some(reward) = book.inventory.iter().find(|r| r.id == id) else {
        label(
            commands,
            parent,
            kit,
            Phrase::AdventLoading.text(lang),
            tokens::MUTED,
        );
        return;
    };
    let ratio = f32::from(reward.asset.width.max(1)) / f32::from(reward.asset.height.max(1));
    let side_by_side = ratio < 1.4 && kit.m.frame != Frame::Phone;
    let image = book.image(id);
    let art = item_art_box(commands, kit, reward, image, side_by_side, ratio);

    let add_details = |commands: &mut Commands, container: Entity| {
        item_title(
            commands,
            container,
            kit,
            collection::title(reward, lang),
            reward.kind,
        );
        if let Some(source) = collection::source_label(reward.source, lang) {
            label(commands, container, kit, &source, tokens::MUTED);
        }
    };
    let add_actions = |commands: &mut Commands, container: Entity| {
        item_actions(commands, container, kit, book, reward, id, image.is_some());
    };

    if side_by_side {
        let split = commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(20.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let info = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    align_items: AlignItems::FlexStart,
                    row_gap: kit.m.px(10.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        add_details(commands, info);
        add_actions(commands, info);
        commands.entity(split).add_children(&[art, info]);
        commands.entity(parent).add_child(split);
    } else {
        add_details(commands, parent);
        commands.entity(parent).add_child(art);
        add_actions(commands, parent);
    }
}
