//! The moving card is only an intent. Flash the actual chair once the
//! refreshed listing confirms its side, including when a poll rebuilt it.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn accent(team: u8) -> Color {
    if team == 0 { tokens::INK } else { tint(team) }
}

pub(super) struct Preview {
    pub(super) entity: Entity,
    destination: Option<u8>,
    drawn: bool,
}

impl Preview {
    pub(super) fn new(commands: &mut Commands, fonts: &UiFonts) -> Self {
        let entity = commands
            .spawn((
                Text::default(),
                crate::hud::tf_bold(fonts, 15.),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.),
                    top: px_fixed(0.),
                    width: px_fixed(252.),
                    padding: UiRect::axes(px_fixed(8.), px_fixed(10.)),
                    border: UiRect::all(px_fixed(2.)),
                    border_radius: BorderRadius::all(px_fixed(16.)),
                    ..default()
                },
                BackgroundColor(tokens::PANEL),
                surfaces::popover_shadow(),
                GlobalZIndex(tokens::z::TOOLTIP + 1),
                Pickable::IGNORE,
            ))
            .id();
        Self {
            entity,
            destination: None,
            drawn: false,
        }
    }

    pub(super) fn position(&self, commands: &mut Commands, pos: Vec2, viewport: Vec2) {
        let x = (pos.x - 126.).clamp(0., (viewport.x - 252.).max(0.));
        let y = if pos.y > 112. {
            pos.y - 100.
        } else {
            pos.y + 28.
        };
        commands.entity(self.entity).try_insert(UiTransform {
            translation: Val2::new(px(x), px(y)),
            ..default()
        });
    }

    pub(super) fn label(
        &mut self,
        commands: &mut Commands,
        state: &LobbyState,
        source: &Source,
        team: Option<u8>,
    ) {
        let Some(game) = host_game(state) else { return };
        if self.drawn && self.destination == team {
            return;
        }
        self.drawn = true;
        self.destination = team;
        let lang = state.lobby.lang();
        let name = match team {
            None => Phrase::RoomTeamSelect.text(lang).into(),
            Some(0) => Phrase::RoomTeamFree.text(lang).into(),
            Some(t) if !source.sides.contains(&t) => Phrase::RoomTeamNew.text(lang).into(),
            Some(t) => teams::label(game, lang, t),
        };
        let color = team.map_or(tokens::MUTED, accent);
        let arrow = if team.is_some() { "→  " } else { "" };
        commands.entity(self.entity).try_insert((
            Text::new(format!(
                "{}\n{arrow}{}",
                source.label,
                seat::display_name(&name, 20)
            )),
            TextColor(color),
            BorderColor::all(color),
        ));
    }
}

pub(super) struct Receipt {
    game: String,
    session: u64,
    seat: u32,
    team: u8,
    elapsed: f32,
    waited_for_redraw: bool,
    outlined: Option<Entity>,
}

impl Receipt {
    pub(super) fn new(source: &Source, team: u8) -> Self {
        Self {
            game: source.game.clone(),
            session: source.session,
            seat: source.seat.seat,
            team,
            elapsed: 0.,
            waited_for_redraw: false,
            outlined: None,
        }
    }

    pub(super) fn show(
        &mut self,
        commands: &mut Commands,
        hits: &Hits,
        state: &LobbyState,
        interrupted: bool,
    ) -> bool {
        let old = self.outlined.take();
        let active = self.update(commands, hits, state, interrupted);
        if let Some(old) = old
            && self.outlined != Some(old)
        {
            commands.entity(old).try_remove::<Outline>();
        }
        active
    }

    fn update(
        &mut self,
        commands: &mut Commands,
        hits: &Hits,
        state: &LobbyState,
        interrupted: bool,
    ) -> bool {
        let Some(game) = host_game(state) else {
            return false;
        };
        if interrupted
            || state.room_away
            || game.id != self.game
            || state.lobby.session_serial() != self.session
        {
            return false;
        }
        if game
            .seats
            .get(self.seat as usize)
            .is_none_or(|s| s.team.unwrap_or(0) != self.team)
        {
            return self.elapsed == 0. && state.lobby.busy();
        }
        let Some((entity, _)) = hits.sources.iter().find(|(_, s)| {
            s.seat.seat == self.seat && s.game == self.game && s.seat.team.unwrap_or(0) == self.team
        }) else {
            // This system runs before the UI can rebuild from a fresh listing.
            if self.waited_for_redraw {
                return false;
            }
            self.waited_for_redraw = true;
            return true;
        };
        self.elapsed += hits.time.as_deref().map_or(1. / 60., Time::delta_secs);
        let strength = 1. - self.elapsed / 0.72;
        if strength <= 0. {
            return false;
        }
        commands.entity(entity).try_insert(Outline::new(
            px_fixed(2. + strength),
            px_fixed(1.),
            accent(self.team).with_alpha(strength),
        ));
        self.outlined = Some(entity);
        true
    }
}
