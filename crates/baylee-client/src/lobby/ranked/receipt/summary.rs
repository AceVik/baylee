//! Keep the result tied to the socket that actually played this game.
//! The lobby worker can retain a receipt across unrelated games and replays.
use super::{Lang, Phrase, QueueState, Track, api, badge, delta_ink, movement, rank_name, tokens};
use crate::{
    Duel, DuelPhase,
    hud::{FinishRatings, Hint, UiFonts, Veil, tf, tf_bold},
    lobby::ranked::{native::RankedSocket, queue::deck_no_gain},
};
use bevy::prelude::*;

#[derive(Component)]
struct Awaiting {
    id: api::Id,
    seat: u8,
    format: api::Format,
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
    commands
        .entity(slot)
        .insert((
            Awaiting { id, seat, format },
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
        .with_child((
            Text::new(Phrase::RankedElo.fill(lang, &["…"])),
            tf(fonts, 16.0),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ));
}

#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::lobby::ranked) struct Sheet<'w, 's> {
    commands: Commands<'w, 's>,
    phase: Option<Res<'w, State<DuelPhase>>>,
    veil: Option<Res<'w, Veil>>,
    fonts: Option<Res<'w, UiFonts>>,
    slots: Query<'w, 's, (Entity, &'static Awaiting, &'static mut Visibility)>,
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
