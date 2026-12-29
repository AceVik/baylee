//! Keep the result tied to the socket that actually played this game.
//! The lobby worker can retain a receipt across unrelated games and replays.
use super::{Lang, Phrase, QueueState, Track, api, badge, delta_ink, movement, rank_name, tokens};
use crate::{
    Duel, DuelPhase,
    hud::{FinishRatings, Hint, UiFonts, Veil, tf, tf_bold},
    lobby::ranked::{native::RankedSocket, queue::deck_no_gain},
};
use bevy::prelude::*;
use std::time::Duration;
use web_time::Instant;

/// How long the sheet waits for a rating before it says that none is in.
/// Central is asked every three seconds, so this is several answers long.
const PATIENCE: Duration = Duration::from_secs(20);

#[derive(Component)]
struct Awaiting {
    id: api::Id,
    seat: u8,
    format: api::Format,
    /// The line standing where the ratings will, and what it says.
    line: Entity,
    said: Option<Phrase>,
    since: Option<Instant>,
}

pub(in crate::lobby::ranked) fn bind(
    mut commands: Commands,
    socket: Option<Res<RankedSocket>>,
    duel: Option<Res<Duel>>,
    slot: Query<Entity, With<FinishRatings>>,
    fonts: Option<Res<UiFonts>>,
    lobby: Res<super::LobbyState>,
) {
    let (Some(socket), Some(statics), Ok(slot), Some(fonts)) = (
        socket,
        duel.as_deref().and_then(|d| d.statics.as_ref()),
        slot.single(),
        fonts,
    ) else {
        return;
    };
    if !uuid::Uuid::parse_str(&statics.game_id).is_ok_and(|id| id.as_bytes() == &socket.game_id)
        || statics.your_seat != baylee_core::ids::PlayerId::new(socket.seat)
    {
        return;
    }
    reserve(
        &mut commands,
        slot,
        &fonts,
        lobby.lobby.lang(),
        socket.match_id,
        socket.seat,
        socket.format,
    );
}

pub(in crate::lobby::ranked) fn reserve(
    commands: &mut Commands,
    slot: Entity,
    fonts: &UiFonts,
    lang: Lang,
    id: api::Id,
    seat: u8,
    format: api::Format,
) {
    let line = commands
        .spawn((
            Text::new(Phrase::RankedElo.fill(lang, &["…"])),
            tf(fonts, 16.0),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(slot)
        .insert((
            Awaiting {
                id,
                seat,
                format,
                line,
                said: None,
                since: None,
            },
            Visibility::Hidden,
            Node {
                width: percent(100),
                height: px(62),
                flex_shrink: 0.0,
                column_gap: px(6),
                margin: UiRect::top(px(12)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .add_child(line);
}

#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::lobby::ranked) struct Sheet<'w, 's> {
    commands: Commands<'w, 's>,
    phase: Option<Res<'w, State<DuelPhase>>>,
    veil: Option<Res<'w, Veil>>,
    fonts: Option<Res<'w, UiFonts>>,
    slots: Query<'w, 's, (Entity, &'static mut Awaiting, &'static mut Visibility)>,
    lines: Query<'w, 's, &'static mut Text>,
}

impl Sheet<'_, '_> {
    pub(super) fn finished(&self) -> bool {
        self.phase
            .as_deref()
            .is_some_and(|p| *p.get() == DuelPhase::Finished)
    }

    pub(super) fn ready(&mut self) -> bool {
        if self.veil.as_deref().is_some_and(|v| v.lit < 1.0) {
            return false;
        }
        let Ok((_, _, mut visible)) = self.slots.single_mut() else {
            return false;
        };
        visible.set_if_neq(Visibility::Inherited);
        true
    }

    /// Ends the open "…" where no rating came: at once when Central has
    /// released the match, else after [`PATIENCE`]. The slot stays bound, so
    /// a receipt that arrives later still replaces the words.
    pub(super) fn without_receipt(&mut self, released: Option<api::Id>, now: Instant, lang: Lang) {
        let Ok((_, mut waiting, _)) = self.slots.single_mut() else {
            return;
        };
        let waiting = waiting.bypass_change_detection();
        let since = *waiting.since.get_or_insert(now);
        let word = if released == Some(waiting.id) {
            Phrase::RankedResultVoid
        } else if now.saturating_duration_since(since) >= PATIENCE {
            Phrase::RankedResultLate
        } else {
            return;
        };
        if waiting.said != Some(word)
            && let Ok(mut line) = self.lines.get_mut(waiting.line)
        {
            waiting.said = Some(word);
            word.text(lang).clone_into(&mut line.0);
        }
    }

    pub(super) fn show(&mut self, receipt: &QueueState, lang: Lang) -> bool {
        let QueueState::Finished {
            match_id,
            seat,
            format,
            after,
            elo,
            delta,
            deck,
            outcome,
            ..
        } = receipt
        else {
            return false;
        };
        let (Ok((slot, waiting, _)), Some(fonts)) = (self.slots.single(), self.fonts.as_deref())
        else {
            return false;
        };
        if (*match_id, *seat, *format) != (waiting.id, waiting.seat, waiting.format) {
            return false;
        }
        self.commands
            .entity(slot)
            .remove::<Awaiting>()
            .despawn_children();
        for (track, title, rank, elo, delta) in [
            (Track::Player, Phrase::ProfilePlayer, *after, *elo, *delta),
            (
                Track::Deck,
                Phrase::BuildPaneDeck,
                deck.after,
                deck.elo,
                deck.delta,
            ),
        ] {
            let ink = delta_ink(delta);
            let mut cell = self.commands.spawn((
                ChildOf(slot),
                Node {
                    height: percent(100),
                    flex_basis: px(0),
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    border_radius: BorderRadius::all(px(9)),
                    border: UiRect::all(px(1)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(ink.with_alpha(0.35)),
                BackgroundColor(tokens::CONTROL),
                Hint(
                    if track == Track::Deck && deck_no_gain(*outcome, *seat, delta) {
                        Phrase::RankedDeckNoGain.text(lang).to_owned()
                    } else {
                        format!("{} · {}", title.text(lang), rank_name(rank, lang))
                    },
                ),
            ));
            cell.with_children(|body| {
                body.spawn((
                    Node {
                        column_gap: px(5),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    if let Some(art) = badge(rank, track) {
                        row.spawn((
                            art,
                            Node {
                                width: px(23),
                                height: px(23),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                    row.spawn((
                        Text::new(title.text(lang)),
                        tf(fonts, 14.0),
                        TextColor(tokens::INK),
                        Pickable::IGNORE,
                    ));
                });
                body.spawn((
                    Text::new(movement(elo, delta, lang)),
                    tf_bold(fonts, 17.0),
                    TextColor(ink),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{LobbyState, ranked::receipt::promotion};
    use bevy::ecs::system::RunSystemOnce;

    /// A result sheet whose game was `id`, with the words in its slot.
    fn sheet(id: api::Id) -> App {
        let mut state = LobbyState::new();
        state.ranked_net.played = Some(id);
        let lang = state.lobby.lang();
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(State::new(DuelPhase::Finished))
            .insert_resource(Veil { lit: 1.0 })
            .init_resource::<UiFonts>()
            .add_message::<crate::rank_art::Promotion>()
            .add_message::<crate::lobby::ranked_profile::RefreshOwn>()
            .add_message::<crate::lobby::advent::RefreshInventory>()
            .add_systems(Update, promotion);
        let slot = app.world_mut().spawn_empty().id();
        reserve(
            &mut app.world_mut().commands(),
            slot,
            &UiFonts::default(),
            lang,
            id,
            0,
            api::Format::Standard,
        );
        app.world_mut().flush();
        app
    }

    fn words(app: &mut App) -> Vec<String> {
        app.update();
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect()
    }

    fn wait(app: &mut App, time: Duration) {
        app.world_mut()
            .run_system_once(move |mut slots: Query<&mut Awaiting>| {
                let mut waiting = slots.single_mut().unwrap();
                waiting.since = waiting.since.map(|since| since.checked_sub(time).unwrap());
            })
            .unwrap();
    }

    fn assigned(app: &mut App, id: api::Id) {
        let assignment = api::Assignment {
            match_id: id,
            host_id: [1; 16],
            origin: "https://host.invalid".into(),
            format: api::Format::Standard,
            account: [2; 16],
            seat: 0,
            deck: [3; 32],
            game: Some([4; 16]),
            opponent_ai: None,
        };
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .queue = QueueState::Assigned {
            key: [5; 16],
            assignment,
        };
    }

    #[test]
    fn a_settlement_that_does_not_come_ends_the_wait_and_can_still_follow() {
        let id = uuid::Uuid::now_v7().into_bytes();
        let mut app = sheet(id);
        assigned(&mut app, id);
        let lang = app.world().resource::<LobbyState>().lobby.lang();
        let open = [Phrase::RankedElo.fill(lang, &["…"])];
        assert_eq!(words(&mut app), open);
        wait(&mut app, PATIENCE / 2);
        assert_eq!(words(&mut app), open);
        wait(&mut app, PATIENCE / 2);
        assert_eq!(words(&mut app), [Phrase::RankedResultLate.text(lang)]);
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .queue = super::super::against_ai_tests::finished(id, api::Outcome::FirstWins);
        let shown = words(&mut app);
        assert!(shown.contains(&movement(1810, 12, lang)), "{shown:?}");
        assert!(!shown.contains(&Phrase::RankedResultLate.text(lang).to_owned()));
    }

    #[test]
    fn a_released_match_says_so_and_another_match_never_does() {
        let id = uuid::Uuid::now_v7().into_bytes();
        let mut app = sheet(id);
        let lang = app.world().resource::<LobbyState>().lobby.lang();
        assert_eq!(words(&mut app), [Phrase::RankedResultVoid.text(lang)]);
        let mut app = sheet(id);
        app.world_mut()
            .resource_mut::<LobbyState>()
            .ranked_net
            .played = Some([9; 16]);
        assert_eq!(words(&mut app), [Phrase::RankedElo.fill(lang, &["…"])]);
    }
}
