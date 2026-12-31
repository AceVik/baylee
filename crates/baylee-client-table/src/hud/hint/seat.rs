//! The player card on a plate or roster chip. Touch pins the same card.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::seatplate::SeatPlate;

pub mod face;
mod foot;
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
    fn called(duel: &Duel, lang: Lang, player: PlayerId) -> String {
        seatbar::called(
            lang,
            None,
            duel.display_statics(),
            player,
            seatbar::role_of(duel, player),
        )
    }

    fn type_scale(&self) -> f32 {
        if self.shade.is_some() { 2. } else { 1. }
    }

    fn close(&mut self, commands: &mut Commands, entity: Entity, transform: &UiTransform) {
        if self.progress == 0. {
            self.remove(commands, entity);
        } else if self.closing.is_none() {
            self.closing = Some((0., transform.scale.x));
        }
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
    outer: Option<Res<crate::outside::OuterKeys>>,
    mut panels: Query<(Entity, &mut Panel, &UiTransform)>,
    mut feet: Query<(Entity, &mut foot::Foot)>,
    mut labels: Query<&mut Text>,
) {
    let current = panels.single_mut().ok();
    if outer.is_some_and(|o| o.profile) {
        clock.dismiss();
        if let Some((entity, panel, _)) = current {
            panel.remove(&mut commands, entity);
        }
        return;
    }
    let pinned = clock.selected(&hints, &duel);
    // A seat survives a chip rebuild, a change of focus and a zoom.
    // The particular widget that was pressed need not survive with it.
    let subject = if let Some(player) = pinned {
        hints.iter().find(|(_, _, seat)| seat.0 == player)
    } else {
        request.0.and_then(|(source, _)| hints.get(source).ok())
    }
    .map(|(source, _, seat)| (source, seat.0));
    let Some(((source, player), view)) = subject.zip(duel.view.as_ref()) else {
        if let Some((entity, mut panel, transform)) = current {
            panel.close(&mut commands, entity, transform);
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
            if old.lang == lang
                && (!duel.is_changed() || old.words == Panel::called(&duel, lang, player))
            {
                let Some(plate) = SeatPlate::of(view, player) else {
                    return;
                };
                if old.source == source
                    && old.plate == plate
                    && old.turn == turn
                    && old.waiting == waiting
                    && !duel.is_changed()
                    && !teams.as_ref().is_some_and(Res::is_changed)
                {
                    return;
                }
                old.turn = turn;
                old.waiting = waiting;
                if old.plate.ring == plate.ring
                    && old.plate.dungeons_completed == plate.dungeons_completed
                {
                    if let Ok((root, mut foot)) = feet.single_mut() {
                        let lines =
                            foot::Lines::read(&duel, &plate, teams.as_deref(), lang, turn, waiting);
                        foot.write(
                            &mut commands,
                            root,
                            &fonts,
                            lines,
                            old.type_scale(),
                            &mut labels,
                        );
                    }
                    old.source = source;
                    old.plate = plate;
                    return;
                }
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
        words: Panel::called(&duel, lang, player),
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

fn build(
    commands: &mut Commands,
    fonts: &UiFonts,
    duel: &Duel,
    teams: Option<&TableTeams>,
    bearer: Option<String>,
    panel: Panel,
) {
    let player = panel.plate.player;
    let lang = panel.lang;
    let scale = panel.type_scale();
    let root = commands
        .spawn((
            crate::table::DuelStage,
            face::paper(scale, panel.shade.is_some()),
            GlobalZIndex(super::G_HINT),
            Visibility::Hidden,
        ))
        .id();
    let slot = face::layer(commands, root, scale);
    commands
        .entity(slot)
        .insert((Ranks(player), ReadingScale(scale)));
    let statics = duel.display_statics();
    let identity = statics.and_then(|s| s.seats.iter().find(|s| s.player == player));
    let handle = identity
        .filter(|s| !s.guest && crate::shellkit::avatar::valid_handle(&s.display_name))
        .map(|s| s.display_name.clone());
    let ai = duel.ai_mark(player);
    let disc = crate::rank_art::table::portrait_socket(
        commands,
        fonts,
        player,
        handle.as_deref().filter(|_| ai.is_none()),
        72. * scale,
        panel.plate.lost,
        ai.map_or(glyph::PERSON, crate::aibadge::glyph),
    );
    let called = &panel.words;
    let detail = duel
        .ai_badge(player)
        .map(|ai| baylee_client_core::aiplayers::spoken(ai, lang))
        .or_else(|| {
            duel.is_ai_account(player)
                .then(|| Phrase::AiKindOther.text(lang).to_owned())
        });
    let mut row = face::identity(commands, root, fonts, disc, called, detail, scale);
    if let Some(handle) = handle {
        row = row.with_button(face::book(commands, root, fonts, handle, lang, scale, true));
    }
    commands.entity(slot).insert(row);
    let lines = foot::Lines::read(duel, &panel.plate, teams, lang, panel.turn, panel.waiting);
    foot::Foot::spawn(commands, root, fonts, lines, scale);
    ring::show(commands, root, fonts, &panel.plate, bearer, lang, scale);
    if let Some(shade) = panel.shade {
        commands.entity(root).insert((
            Name::new("SeatDetails"),
            ChildOf(shade),
            GlobalZIndex(super::G_HINT + 1),
        ));
        touch::navigation(commands, root, fonts, lang, duel, player);
    }
    commands.entity(root).insert(panel);
}

/// The same live foot and navigation on a staged dev-control card.
#[cfg(feature = "dev-control")]
pub fn example(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    duel: &Duel,
    lang: Lang,
    scale: f32,
    pinned: bool,
) {
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    let player = view.seat;
    if let Some(plate) = SeatPlate::of(view, player) {
        foot::Foot::spawn(
            commands,
            parent,
            fonts,
            foot::Lines::read(duel, &plate, None, lang, true, false),
            scale,
        );
    }
    if pinned {
        touch::navigation(commands, parent, fonts, lang, duel, player);
    }
}

mod placement;
pub(crate) use placement::place;
pub(in crate::hud::hint) use placement::{area, move_tree};
pub use placement::{beside, sheet};

#[cfg(test)]
mod checks;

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
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(core::time::Duration::from_millis(450));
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
    let title = app.world().get::<ChildOf>(name).unwrap().parent();
    let lines = app.world().get::<Children>(title).unwrap();
    assert_eq!(lines[0], name);
    let tag = lines[1];
    assert_eq!(app.world().get::<Text>(tag).unwrap().0.trim(), "#1234");
    assert_eq!(
        app.world().get::<Node>(title).unwrap().flex_direction,
        FlexDirection::Column
    );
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
    assert_eq!(cards.single(app.world()).unwrap(), first);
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
