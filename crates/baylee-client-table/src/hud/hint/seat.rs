//! A single detail card for table plates and roster chips. Hover is
//! pointer-transparent. A touch pins the card above a dismissal shield.
//! The lobby supplies social information in the reserved profile slot.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::seatplate::SeatPlate;

mod ring;
mod touch;
pub use ring::RingAbility;
pub(crate) use touch::{TouchCard, TouchInput, release};

/// The one seat under the pointer or keyboard focus, if any.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct Request(pub(super) Option<(Entity, PlayerId)>);

/// The social client can populate this part of a seat's card, if connected.
#[derive(Component)]
pub struct Profile(pub String);

/// Mount for the authenticated client's published ranks and highest award.
#[derive(Component)]
pub struct Ranks(pub PlayerId);

/// Glyph scale for externally populated rank and profile rows. Mobile
/// text is laid out at reading size before rasterisation.
#[derive(Component, Clone, Copy)]
pub struct ReadingScale(pub f32);

/// Display-only team names carried across the loading cover. These are
/// private to this room and never become part of the rules or replay.
#[derive(Resource)]
pub struct TableTeams {
    /// Only a live roster with this id may use the labels.
    pub game_id: String,
    /// The published labels or the legacy host's local fallback.
    pub names: Option<baylee_protocol::seating::TeamNames>,
    /// Team 1 through 8 in the waiting room's colours.
    pub colours: [Color; 8],
}

impl TableTeams {
    fn label(&self, game: &str, team: u8, numbered: &str) -> Option<(String, Color)> {
        if self.game_id != game {
            return None;
        }
        let tint = self.colours.get(usize::from(team.checked_sub(1)?))?;
        let name = self.names.as_ref().and_then(|names| names.get(team));
        Some((
            name.map_or_else(
                || numbered.to_owned(),
                |label| format!("{numbered} · {label}"),
            ),
            *tint,
        ))
    }
}

#[derive(Component)]
pub(crate) struct Panel {
    source: Entity,
    /// Only a pinned card owns a full-window input shield.
    shade: Option<Entity>,
    plate: SeatPlate,
    words: String,
    turn: bool,
    waiting: bool,
    lang: Lang,
    progress: f32,
    closing: Option<(f32, f32)>,
}

impl Panel {
    fn type_scale(&self) -> f32 {
        if self.shade.is_some() { 1.8 } else { 1. }
    }

    fn remove(&self, commands: &mut Commands, panel: Entity) {
        commands.entity(self.shade.unwrap_or(panel)).try_despawn();
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    request: Res<Request>,
    duel: Res<Duel>,
    wait: Option<Res<WaitPace>>,
    settings: Res<crate::settings::ClientSettings>,
    fonts: Res<UiFonts>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    teams: Option<Res<TableTeams>>,
    hints: touch::Sources,
    mut clock: touch::TouchClock,
    mut panels: Query<(Entity, &mut Panel, &UiTransform)>,
) {
    let current = panels.single_mut().ok();
    let pinned = clock.selected(&hints, &duel);
    // A seat survives a chip rebuild, a change of focus and a zoom.
    // The particular widget that was pressed need not survive with it.
    let subject = if let Some(player) = pinned {
        hints.iter().find(|(_, _, seat)| seat.0 == player)
    } else {
        request.0.and_then(|(source, _)| hints.get(source).ok())
    }
    .map(|(source, hint, seat)| (source, seat.0, hint));
    let Some(((source, player, hint), view)) = subject.zip(duel.view.as_ref()) else {
        if let Some((entity, mut panel, transform)) = current {
            if panel.progress == 0. {
                panel.remove(&mut commands, entity);
            } else if panel.closing.is_none() {
                panel.closing = Some((0., transform.scale.x));
            }
        }
        return;
    };
    let lang = Lang::of(&settings.lang);
    let turn = view.is_active(player);
    let waiting = rail::shows_awaited(view, wait.as_deref(), player);
    let mut progress = 0.;
    if let Some((entity, mut old, _)) = current {
        if old.plate.player == player && old.shade.is_some() == pinned.is_some() {
            if old.closing.is_some() {
                old.closing = None;
                old.progress = 0.25;
            }
            if old.source == source
                && old.words == hint.0
                && old.turn == turn
                && old.waiting == waiting
                && old.lang == lang
                && !teams.as_ref().is_some_and(Res::is_changed)
                && (!duel.is_changed() || SeatPlate::of(view, player).as_ref() == Some(&old.plate))
            {
                return;
            }
            progress = old.progress;
        }
        // Moving through the strip is one inspection. Never pulse the
        // entire sheet in and out as the reader moves to the next seat.
        if old.shade.is_some() && pinned.is_some() {
            progress = old.progress;
        }
        old.remove(&mut commands, entity);
    }
    let Some(plate) = SeatPlate::of(view, player) else {
        return;
    };
    let panel = Panel {
        source,
        shade: pinned.map(|_| touch::backdrop(&mut commands)),
        plate,
        words: hint.0.clone(),
        turn,
        waiting,
        lang,
        progress,
        closing: None,
    };
    let bearer = plate_bearer(&panel.plate, view, texts.as_deref());
    build(
        &mut commands,
        &fonts,
        &duel,
        teams.as_deref(),
        bearer,
        panel,
    );
}

/// What the creature that bears `plate`'s Ring is called.
fn plate_bearer(
    plate: &SeatPlate,
    view: &baylee_view::PlayerView,
    texts: Option<&crate::cardtext::CardTexts>,
) -> Option<String> {
    let creature = view.object(plate.ring?.bearer?)?;
    Some(texts.map_or_else(
        || creature.name.to_string(),
        |texts| crate::face::name_of(creature, view, texts),
    ))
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
    scale: f32,
) {
    commands.spawn((
        Node {
            max_width: percent(100),
            align_items: AlignItems::Center,
            column_gap: px(6. * scale),
            padding: UiRect::axes(px(6), px(3)),
            ..default()
        },
        ChildOf(parent),
        Pickable::IGNORE,
        children![
            (
                Text::new(mark.to_string()),
                table_icon_tf(fonts, mark, 12. * scale),
                TextColor(ink),
                Pickable::IGNORE
            ),
            (
                Text::new(text),
                tf(fonts, 11.5 * scale),
                TextColor(ink),
                Pickable::IGNORE
            ),
        ],
    ));
}

/// What the plate counts, two to a line. The Ring has a block of its own at
/// the sheet's foot.
fn counts(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    plate: &SeatPlate,
    lang: Lang,
    scale: f32,
) {
    let counted: Vec<_> = plate
        .details
        .iter()
        .filter(|detail| seatbar::attached::detail_glyph(**detail).is_some())
        .collect();
    for pair in counted.chunks(2) {
        let line = row(commands, root);
        for detail in pair {
            detail_cell(commands, line, fonts, lang, **detail, scale);
        }
    }
}

fn build(
    commands: &mut Commands,
    fonts: &UiFonts,
    duel: &Duel,
    teams: Option<&TableTeams>,
    bearer: Option<String>,
    panel: Panel,
) {
    let plate = &panel.plate;
    let player = plate.player;
    let lang = panel.lang;
    let scale = panel.type_scale();
    let root = commands
        .spawn((
            crate::table::DuelStage,
            Node {
                position_type: PositionType::Absolute,
                width: px(if panel.shade.is_some() { 792 } else { 400 }),
                max_width: percent(95),
                padding: UiRect::axes(px(18. * scale), px(16. * scale)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(16)),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(5. * scale),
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
    crate::rank_art::table::detail_frame(commands, root, player);
    header(commands, root, fonts, duel, plate, lang, scale);
    if let Some(game) = duel.display_statics()
        && let Some(number) = game
            .seats
            .iter()
            .find(|s| s.player == player)
            .and_then(|s| s.team)
    {
        let numbered = Phrase::SeatSide.fill(lang, &[&number.to_string()]);
        let (text, tint) = teams
            .filter(|_| duel.replay.is_none())
            .and_then(|labels| labels.label(&game.game_id, number, &numbered))
            .unwrap_or((numbered, palette::LEDGE_SOFT));
        let text = if duel
            .view
            .as_ref()
            .is_some_and(baylee_view::PlayerView::two_headed_giant)
        {
            let shared = Phrase::TeamLife.fill(lang, &[&plate.life.to_string()]);
            let mut line = format!("{} · {text} · {shared}", Phrase::TemplateGiant.text(lang));
            if game
                .seats
                .iter()
                .find(|s| s.team == Some(number))
                .is_some_and(|s| s.player == player)
            {
                line.push('\n');
                line.push_str(Phrase::GiantCaptain.text(lang));
            }
            line
        } else {
            text
        };
        label(commands, root, fonts, glyph::SHIELD, text, tint, scale);
    }
    commands.spawn((
        Ranks(player),
        ReadingScale(scale),
        Node {
            width: percent(100),
            display: Display::None,
            column_gap: px(5),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(root),
    ));
    statuses(commands, root, fonts, &panel);
    counts(commands, root, fonts, plate, lang, scale);
    show_pool(commands, root, fonts, plate, lang, scale);
    profile(commands, root, fonts, duel, player, lang, scale);
    ring::show(commands, root, fonts, plate, bearer, lang, scale);
    commands
        .entity(root)
        .insert_recursive::<Children>(Pickable::IGNORE);
    if let Some(shade) = panel.shade {
        commands.entity(root).insert((
            Name::new("SeatDetails"),
            ChildOf(shade),
            GlobalZIndex(super::G_HINT + 1),
            Pickable::default(),
        ));
        touch::navigation(commands, root, fonts, lang, duel, player);
    }
    commands.entity(root).insert(panel);
}

fn statuses(commands: &mut Commands, root: Entity, fonts: &UiFonts, panel: &Panel) {
    let plate = &panel.plate;
    let lang = panel.lang;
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
            label(
                commands,
                group,
                fonts,
                mark,
                phrase.text(lang).into(),
                ink,
                panel.type_scale(),
            );
        }
    }
}

fn detail_cell(
    commands: &mut Commands,
    line: Entity,
    fonts: &UiFonts,
    lang: Lang,
    detail: baylee_client_core::seatplate::Detail,
    scale: f32,
) {
    let cell = commands
        .spawn((
            Node {
                width: percent(48.5),
                min_height: px(26. * scale),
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
    let Some(mark) = seatbar::attached::detail_glyph(detail) else {
        return;
    };
    label(
        commands,
        cell,
        fonts,
        mark,
        detail.words(lang),
        if detail.dangerous() {
            palette::DANGER
        } else {
            palette::DIALOG_INK
        },
        scale,
    );
}

fn show_pool(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    plate: &SeatPlate,
    lang: Lang,
    scale: f32,
) {
    if !plate.pool.is_empty() {
        let pool = row(commands, root);
        commands.spawn((
            Text::new(Phrase::ManaPool.text(lang)),
            tf_bold(fonts, 11. * scale),
            TextColor(palette::LEDGE_SOFT),
            Pickable::IGNORE,
            ChildOf(pool),
        ));
        for m in &plate.pool {
            let pip = crate::manaui::spawn_pip(commands, fonts, m.pip, 16. * scale);
            commands.entity(pool).add_child(pip);
            commands.spawn((
                Text::new(format!(
                    "{}×{}",
                    if m.restricted { "*" } else { "" },
                    m.count
                )),
                tf_bold(fonts, 11. * scale),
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
    scale: f32,
) {
    if let Some(ai) = duel.ai_badge(player) {
        label(
            commands,
            root,
            fonts,
            crate::aibadge::glyph(ai.kind),
            baylee_client_core::aiplayers::spoken(ai, lang),
            palette::LEDGE_SOFT,
            scale,
        );
    } else if duel.is_ai_account(player) {
        let kind = Phrase::AiKindOther.text(lang).to_owned();
        let mark = glyph::AI_MODEL;
        label(
            commands,
            root,
            fonts,
            mark,
            kind,
            palette::LEDGE_SOFT,
            scale,
        );
    } else if let Some(handle) = ledge::players::portrait_of(duel.display_statics(), player) {
        commands.spawn((
            Profile(handle),
            ReadingScale(scale),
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
    scale: f32,
) {
    let player = plate.player;
    let statics = duel.display_statics();
    let ai = duel.ai_mark(player);
    let handle = ledge::players::portrait_of(statics, player).filter(|_| ai.is_none());
    let called = seatbar::called(lang, None, statics, player, seatbar::role_of(duel, player));
    let (name, tag) = crate::rank_art::table::name_parts(&called);
    let disc = crate::rank_art::table::portrait_socket(
        commands,
        fonts,
        player,
        handle.as_deref(),
        58. * scale,
        plate.lost,
        ai.map_or(glyph::PERSON, crate::aibadge::glyph),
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
            Text::new(name),
            tf_bold(fonts, 15.5 * scale),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            TextColor(palette::DIALOG_INK),
            Node {
                flex_grow: 1.,
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(tag) = tag {
        commands.spawn((
            TextSpan::new(tag),
            tf(fonts, 13. * scale),
            TextColor(Color::srgb(0.52, 0.76, 0.89)),
            Pickable::IGNORE,
            ChildOf(title),
        ));
    }
    let life = life_disc(commands, fonts, plate, scale);
    commands.entity(line).add_children(&[disc, title, life]);
}

fn life_disc(commands: &mut Commands, fonts: &UiFonts, plate: &SeatPlate, scale: f32) -> Entity {
    let ink = if plate.life <= 5 {
        palette::DANGER
    } else {
        palette::CANDLE
    };
    let life = commands
        .spawn((
            Node {
                width: px(58. * scale),
                height: px(58. * scale),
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
                    icon_tf(fonts, 9. * scale),
                    bevy::text::LineHeight::Px(10. * scale),
                    TextColor(ink),
                    Pickable::IGNORE
                ),
                (
                    Text::new(plate.life.to_string()),
                    tf_bold(
                        fonts,
                        seatbar::life_number_size(plate.life, 17., 36., 0.) * scale
                    ),
                    bevy::text::LineHeight::Px(20. * scale),
                    TextColor(ink),
                    Pickable::IGNORE
                )
            ],
        ))
        .id();
    crate::rank_art::table::portrait_frame(commands, life, plate.player, 58. * scale);
    life
}

mod placement;
pub(crate) use placement::place;
pub(in crate::hud::hint) use placement::{area, move_tree};

#[test]
fn custom_team_labels_stay_on_their_own_table() {
    use baylee_protocol::seating::{TeamNameCommand, TeamNames};
    let mut names = TeamNames::default();
    names
        .rename(
            &TeamNameCommand {
                revision: 0,
                team: 8,
                name: "Baylee".into(),
            },
            [8].into_iter(),
        )
        .unwrap();
    let teams = TableTeams {
        game_id: "one".into(),
        names: Some(names),
        colours: [palette::CANDLE; 8],
    };
    assert_eq!(
        teams.label("one", 8, "Team 8").unwrap().0,
        "Team 8 · Baylee"
    );
    assert_eq!(teams.label("one", 4, "Team 4").unwrap().0, "Team 4");
    assert!(teams.label("one", 0, "—").is_none());
    assert!(teams.label("two", 8, "Team 8").is_none());
}

#[cfg(test)]
fn hovered_team_seat() -> (App, Entity) {
    use baylee_client_core::test_support::{ViewBuilder, statics};
    use baylee_protocol::seating::{TeamNameCommand, TeamNames};
    use bevy::picking::hover::PickingInteraction;

    let mut identities = statics(0);
    identities.seats[0].display_name = "Laurel#1234".into();
    identities.game_id = "local".into();
    identities.seats[0].team = Some(1);
    let mut names = TeamNames::default();
    names
        .rename(
            &TeamNameCommand {
                revision: 0,
                team: 1,
                name: "Sonnenkatzen".into(),
            },
            [1].into_iter(),
        )
        .unwrap();
    let mut app = App::new();
    app.init_resource::<UiFonts>()
        .init_resource::<Time>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<Request>()
        .insert_resource(TableTeams {
            game_id: "local".into(),
            names: Some(names),
            colours: [palette::CANDLE; 8],
        })
        .insert_resource(Duel {
            statics: Some(identities),
            view: Some(ViewBuilder::new(2).build()),
            ..default()
        })
        .add_systems(Update, (super::show_hint, sync).chain())
        .add_systems(PostUpdate, place);
    let source = app
        .world_mut()
        .spawn((
            Hint("Laurel".into()),
            HintSeat(PlayerId::new(0)),
            PickingInteraction::Hovered,
        ))
        .id();
    (app, source)
}

#[cfg(test)]
#[test]
fn hovering_a_seat_shows_one_live_card_and_releases_it_on_leave() {
    use baylee_client_core::test_support::ViewBuilder;
    let (mut app, source) = hovered_team_seat();
    let mut cards = app.world_mut().query_filtered::<Entity, With<Panel>>();
    let mut words = app.world_mut().query::<&Text>();
    app.update();
    let first = cards.single(app.world()).unwrap();
    assert!(
        words
            .iter(app.world())
            .any(|t| t.0.contains("Sonnenkatzen"))
    );
    assert!(
        app.world_mut()
            .query::<&HintBubble>()
            .iter(app.world())
            .next()
            .is_none()
    );
    let name = app
        .world_mut()
        .query::<(Entity, &Text)>()
        .iter(app.world())
        .find(|(_, t)| t.0 == "Laurel")
        .unwrap()
        .0;
    let tag = app.world().get::<Children>(name).unwrap()[0];
    assert_eq!(app.world().get::<TextSpan>(tag).unwrap().0, "#1234");
    assert_ne!(
        app.world().get::<TextColor>(name),
        app.world().get::<TextColor>(tag)
    );
    app.update();
    assert_eq!(cards.single(app.world()).unwrap(), first);
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        let mut view = ViewBuilder::new(4).build();
        view.active_partner = Some(PlayerId::new(1));
        view.seats[0].life = 123;
        view.seats[1].life = 123;
        duel.view = Some(view);
    }
    app.update();
    assert_eq!(cards.iter(app.world()).count(), 1);
    assert!(words.iter(app.world()).any(|t| t.0 == "123"));
    let lang = Lang::of(
        &app.world()
            .resource::<crate::settings::ClientSettings>()
            .lang,
    );
    let shared = Phrase::TeamLife.fill(lang, &["123"]);
    assert!(
        words
            .iter(app.world())
            .any(|t| t.0.contains(&shared) && t.0.contains(Phrase::GiantCaptain.text(lang)))
    );
    let active = cards.single(app.world()).unwrap();
    app.world_mut().get_mut::<Panel>(active).unwrap().progress = 1.;
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(core::time::Duration::from_millis(55));
    app.world_mut().despawn(source);
    app.update();
    assert!(app.world().get::<UiTransform>(active).unwrap().scale.x < 1.);
    app.update();
    assert_eq!(cards.iter(app.world()).count(), 0);
}
