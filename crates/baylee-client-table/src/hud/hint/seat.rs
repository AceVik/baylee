//! A single pointer-transparent detail card for table plates and roster chips.
//! The lobby supplies social information in the reserved profile slot.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::seatplate::SeatPlate;

/// The one seat under the pointer or keyboard focus, if any.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct Request(pub(super) Option<(Entity, PlayerId)>);

/// The social client can populate this part of a seat's card, if connected.
#[derive(Component)]
pub struct Profile(pub String);

#[derive(Component)]
pub(crate) struct Panel {
    source: Entity,
    plate: SeatPlate,
    words: String,
    turn: bool,
    waiting: bool,
    lang: Lang,
    progress: f32,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    request: Res<Request>,
    duel: Res<Duel>,
    wait: Option<Res<WaitPace>>,
    settings: Res<crate::settings::ClientSettings>,
    fonts: Res<UiFonts>,
    hints: Query<&Hint>,
    panels: Query<(Entity, &Panel)>,
) {
    let current = panels.single().ok();
    let Some(((source, player), view)) = request.0.zip(duel.view.as_ref()) else {
        if let Some((entity, _)) = current {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let Ok(hint) = hints.get(source) else {
        if let Some((entity, _)) = current {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let lang = Lang::of(&settings.lang);
    let turn = view.active == player;
    let waiting = rail::shows_awaited(view, wait.as_deref(), player);
    let mut progress = 0.;
    if let Some((entity, old)) = current {
        if old.plate.player == player {
            if old.source == source
                && old.words == hint.0
                && old.turn == turn
                && old.waiting == waiting
                && old.lang == lang
                && (!duel.is_changed() || SeatPlate::of(view, player).as_ref() == Some(&old.plate))
            {
                return;
            }
            progress = old.progress;
        }
        commands.entity(entity).try_despawn();
    }
    let Some(plate) = SeatPlate::of(view, player) else {
        return;
    };
    let panel = Panel {
        source,
        plate,
        words: hint.0.clone(),
        turn,
        waiting,
        lang,
        progress,
    };
    build(&mut commands, &fonts, &duel, panel);
}

fn row(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(6),
                row_gap: px(4),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

fn label(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    mark: char,
    text: String,
    ink: Color,
) {
    commands.spawn((
        Node {
            max_width: percent(100),
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(6), px(3)),
            ..default()
        },
        ChildOf(parent),
        Pickable::IGNORE,
        children![
            (
                Text::new(mark.to_string()),
                table_icon_tf(fonts, mark, 12.),
                TextColor(ink),
                Pickable::IGNORE
            ),
            (
                Text::new(text),
                tf(fonts, 11.5),
                TextColor(ink),
                Pickable::IGNORE
            ),
        ],
    ));
}

fn build(commands: &mut Commands, fonts: &UiFonts, duel: &Duel, panel: Panel) {
    let plate = &panel.plate;
    let player = plate.player;
    let lang = panel.lang;
    let root = commands
        .spawn((
            crate::table::DuelStage,
            Node {
                position_type: PositionType::Absolute,
                width: px(368),
                max_width: percent(95),
                padding: UiRect::all(px(13)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(16)),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                ..default()
            },
            GlobalZIndex(super::G_HINT),
            Pickable::IGNORE,
            Visibility::Hidden,
            BackgroundColor(Color::srgba(0.038, 0.067, 0.108, 0.985)),
            BorderColor::all(palette::LOG_GLASS_EDGE),
            palette::elevation_plate(),
        ))
        .id();
    header(commands, root, fonts, duel, plate, lang);
    let flags = [
        (panel.turn, glyph::PLAY, Phrase::PlateTurn, palette::CANDLE),
        (
            panel.waiting,
            glyph::HOURGLASS,
            Phrase::PlateWaiting,
            palette::ACCENT,
        ),
        (
            plate.monarch,
            glyph::CROWN,
            Phrase::PlateMonarch,
            palette::CANDLE,
        ),
        (
            plate.initiative,
            glyph::COMPASS,
            Phrase::PlateInitiative,
            palette::CANDLE,
        ),
        (plate.lost, glyph::SKULL, Phrase::PlateLost, palette::DANGER),
    ];
    if flags.iter().any(|f| f.0) {
        let group = row(commands, root);
        for (_, mark, phrase, ink) in flags.into_iter().filter(|f| f.0) {
            label(commands, group, fonts, mark, phrase.text(lang).into(), ink);
        }
    }
    for pair in plate.details.chunks(2) {
        let line = row(commands, root);
        for detail in pair {
            let cell = commands
                .spawn((
                    Node {
                        width: percent(48.5),
                        min_height: px(32),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(7)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.36, 0.53, 0.68, 0.16)),
                    Pickable::IGNORE,
                    ChildOf(line),
                ))
                .id();
            label(
                commands,
                cell,
                fonts,
                seatbar::attached::detail_glyph(*detail),
                detail.words(lang),
                if detail.dangerous() {
                    palette::DANGER
                } else {
                    palette::DIALOG_INK
                },
            );
        }
    }
    show_pool(commands, root, fonts, plate, lang);
    profile(commands, root, fonts, duel, player, lang);
    commands
        .entity(root)
        .insert(panel)
        .insert_recursive::<Children>(Pickable::IGNORE);
}

fn show_pool(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    plate: &SeatPlate,
    lang: Lang,
) {
    if !plate.pool.is_empty() {
        let pool = row(commands, root);
        commands.spawn((
            Text::new(Phrase::ManaPool.text(lang)),
            tf_bold(fonts, 11.),
            TextColor(palette::LEDGE_SOFT),
            Pickable::IGNORE,
            ChildOf(pool),
        ));
        for m in &plate.pool {
            let pip = crate::manaui::spawn_pip(commands, fonts, m.pip, 16.);
            commands.entity(pool).add_child(pip);
            commands.spawn((
                Text::new(format!(
                    "{}×{}",
                    if m.restricted { "*" } else { "" },
                    m.count
                )),
                tf_bold(fonts, 11.),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
                ChildOf(pool),
            ));
        }
    }
}

fn profile(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    duel: &Duel,
    player: PlayerId,
    lang: Lang,
) {
    if let Some(ai) = duel.ai_badge(player) {
        label(
            commands,
            root,
            fonts,
            crate::aibadge::glyph(ai.kind),
            baylee_client_core::aiplayers::spoken(ai, lang),
            palette::LEDGE_SOFT,
        );
    } else if let Some(handle) = ledge::players::portrait_of(duel.display_statics(), player) {
        commands.spawn((
            Profile(handle),
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(3),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
}

fn header(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    duel: &Duel,
    plate: &SeatPlate,
    lang: Lang,
) {
    let player = plate.player;
    let statics = duel.display_statics();
    let handle = ledge::players::portrait_of(statics, player);
    let called = seatbar::called(
        lang,
        duel.reader(),
        statics,
        player,
        seatbar::role_of(duel, player),
    );
    let (name, tag) = crate::rank_art::table::name_parts(&called);
    let disc = crate::rank_art::table::portrait_socket(
        commands,
        fonts,
        player,
        handle.as_deref(),
        58.,
        plate.lost,
        glyph::PERSON,
    );
    let line = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: if duel.view.as_ref().is_some_and(|v| v.seat == player) {
                    FlexDirection::Row
                } else {
                    FlexDirection::RowReverse
                },
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    let title = commands
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: px(0),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
            children![(
                Text::new(name),
                tf_bold(fonts, 16.),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE
            )],
        ))
        .id();
    if let Some(tag) = tag {
        commands.spawn((
            Text::new(tag),
            tf(fonts, 11.5),
            TextColor(palette::LEDGE_SOFT),
            Pickable::IGNORE,
            ChildOf(title),
        ));
    }
    let ink = if plate.life <= 5 {
        palette::DANGER
    } else {
        palette::CANDLE
    };
    let life = commands
        .spawn((
            Node {
                width: px(58),
                height: px(58),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.075, 0.84)),
            Pickable::IGNORE,
            children![
                (
                    Text::new(glyph::HEART.to_string()),
                    icon_tf(fonts, 9.),
                    bevy::text::LineHeight::Px(10.),
                    TextColor(ink),
                    Pickable::IGNORE
                ),
                (
                    Text::new(plate.life.to_string()),
                    tf_bold(fonts, seatbar::life_number_size(plate.life, 17., 36., 0.)),
                    bevy::text::LineHeight::Px(20.),
                    TextColor(ink),
                    Pickable::IGNORE
                )
            ],
        ))
        .id();
    crate::rank_art::table::portrait_frame(commands, life, player, 58.);
    commands.entity(line).add_children(&[disc, title, life]);
}

/// Wait for measured glyphs, then anchor once at the real transformed edge
/// of the owner. Never feed an animated size back into the anchor.
pub(crate) fn place(
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    sources: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut panels: Query<(
        &mut Panel,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
        &mut UiTransform,
    )>,
) {
    let Ok((mut panel, measured, mut node, mut visibility, mut transform)) = panels.single_mut()
    else {
        return;
    };
    let (Ok(window), Ok((owner, position))) = (windows.single(), sources.get(panel.source)) else {
        return;
    };
    let factor = measured.inverse_scale_factor() / ui.as_ref().map_or(1., |s| s.0.max(0.001));
    let canvas = scale::space(window, ui.as_deref());
    let size = measured.size() * factor;
    if size.min_element() <= 0. || owner.size().min_element() <= 0. {
        *visibility = Visibility::Hidden;
        return;
    }
    let axes = position.matrix2;
    let extent = (axes.x_axis.abs() * owner.size().x + axes.y_axis.abs() * owner.size().y) * factor;
    let rect = Rect::from_center_size(position.translation * factor, extent);
    let at = baylee_client_kit::tooltip::detail_anchor(rect, size, canvas);
    if node.left != px(at.x) || node.top != px(at.y) {
        node.left = px(at.x);
        node.top = px(at.y);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    if panel.progress < 1. {
        panel.progress = motion::step(
            panel.progress,
            motion::ZOOM_IN,
            time.delta_secs(),
            prefs.is_some_and(|p| p.all().reduce_motion),
        );
        transform.scale = Vec2::splat(motion::opening(panel.progress));
    }
}

#[cfg(test)]
#[test]
fn hovering_a_seat_shows_one_live_card_and_releases_it_on_leave() {
    use baylee_client_core::test_support::{ViewBuilder, statics};
    use bevy::picking::hover::PickingInteraction;

    let mut identities = statics(0);
    identities.seats[0].display_name = "Laurel#1234".into();
    let mut app = App::new();
    app.init_resource::<UiFonts>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<Request>()
        .insert_resource(Duel {
            statics: Some(identities),
            view: Some(ViewBuilder::new(2).build()),
            ..default()
        })
        .add_systems(Update, (super::show_hint, sync).chain());
    let source = app
        .world_mut()
        .spawn((
            Hint("Laurel".into()),
            HintSeat(PlayerId::new(0)),
            PickingInteraction::Hovered,
        ))
        .id();
    let mut cards = app.world_mut().query_filtered::<Entity, With<Panel>>();
    let mut words = app.world_mut().query::<&Text>();
    app.update();
    let first = cards.single(app.world()).unwrap();
    assert!(
        app.world_mut()
            .query::<&HintBubble>()
            .iter(app.world())
            .next()
            .is_none()
    );
    assert!(words.iter(app.world()).any(|t| t.0 == "#1234"));
    app.update();
    assert_eq!(cards.single(app.world()).unwrap(), first);
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seats[0]
        .life = 123;
    app.update();
    assert_eq!(cards.iter(app.world()).count(), 1);
    assert!(words.iter(app.world()).any(|t| t.0 == "123"));
    app.world_mut().despawn(source);
    app.update();
    assert_eq!(cards.iter(app.world()).count(), 0);
}
