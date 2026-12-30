//! Fixed seat order, transient pointer feedback, authoritative team membership.
#[allow(clippy::wildcard_imports)]
use super::*;
mod gesture;

#[derive(Clone, Component)]
struct Source {
    session: u64,
    game: String,
    seat: client_core::lobby::GameSeat,
    sides: Vec<u8>,
    team_revision: Option<u64>,
    label: String,
}
#[derive(Component)]
struct Target(u8);

pub(in crate::lobby) fn install(app: &mut App) {
    gesture::install(app);
}

pub(in crate::lobby::room) fn source(
    c: &mut Commands,
    e: Entity,
    state: &LobbyState,
    game: &GameSummary,
    s: &client_core::lobby::GameSeat,
    name: &str,
) {
    if game.setup.game_type.is_none()
        && game.yours
        && state.team_batch.is_none()
        && (!state.lobby.busy() || state.lobby.refreshing())
    {
        c.entity(e).insert((
            Pickable::default(),
            Source {
                session: state.lobby.session_serial(),
                game: game.id.clone(),
                seat: s.clone(),
                sides: current(game),
                team_revision: game.team_name_book().map(|names| names.revision),
                label: format!("P{}    {}", s.seat + 1, seat::display_name(name, 16)),
            },
        ));
        if let Some(team) = s.team.filter(|team| *team > 0) {
            c.entity(e).insert(Target(team));
        }
    }
}

pub(in crate::lobby::room) fn targets(sides: &[u8]) -> Vec<(u8, bool)> {
    let n = u8::try_from(sides.len()).unwrap_or(8).min(8);
    // A table that shrank can still have an occupied team 8 with two chairs.
    let mut list = (1..=8)
        .filter(|t| sides.contains(t))
        .map(|t| (t, false))
        .collect::<Vec<_>>();
    let can_create = list.len() < usize::from(n);
    if !list.is_empty() {
        list.push((0, false));
    }
    if can_create && let Some(t) = (1..=n).find(|t| !sides.contains(t)) {
        list.push((t, true));
    }
    list
}

fn label(game: &GameSummary, lang: Lang, team: u8, new: bool, dense: bool) -> (char, String) {
    if new {
        (
            '\u{f067}',
            if dense {
                Phrase::RoomTeamNew
            } else {
                Phrase::RoomTeamCreate
            }
            .text(lang)
            .to_owned(),
        )
    } else if team == 0 {
        ('\u{f007}', Phrase::RoomTeamFree.text(lang).to_owned())
    } else {
        let members = game
            .seats
            .iter()
            .filter(|s| s.team == Some(team))
            .map(|s| format!("P{}", s.seat + 1))
            .collect::<Vec<_>>()
            .join(" · ");
        let name = match game.team_name(team) {
            Some(name) => seat::display_name(name, if dense { 9 } else { 18 }),
            None if dense => team.to_string(),
            None => super::label(game, lang, team),
        };
        let icon = if game.yours && !game.rematch {
            '\u{f304}'
        } else {
            '\u{f0c0}'
        };
        (icon, format!("{name}   {members}"))
    }
}

pub(in crate::lobby::room) fn shown(game: &GameSummary) -> bool {
    game.setup.game_type.is_none()
        && (game.yours || game.seats.iter().any(|s| matches!(s.team, Some(1..=8))))
}

fn target_hint(game: &GameSummary, lang: Lang, team: u8, new: bool) -> String {
    if new {
        Phrase::RoomTeamDrop.text(lang).to_owned()
    } else if team == 0 || game.rematch {
        Phrase::RoomTeamDrag.text(lang).to_owned()
    } else {
        format!(
            "{}\n{}  ·  {}",
            super::label(game, lang, team),
            Phrase::RoomTeamName.text(lang),
            Phrase::RoomTeamAssign.text(lang)
        )
    }
}

pub(in crate::lobby::room) fn bar(
    c: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    game: &GameSummary,
) {
    if !shown(game) {
        return;
    }
    let lang = kit.lang();
    let row = parts::row(c, kit, true);
    let low = seat::low_cards(kit, game);
    let kit = if low { seat::sized(kit, 28.) } else { kit };
    let vertical = if low || seat::two_touch_rows(kit, game) {
        2.
    } else {
        6.
    };
    let padding = UiRect::axes(kit.m.px(10.), px_fixed(vertical));
    c.entity(row)
        .insert((
            BackgroundColor(tokens::PANEL.with_alpha(0.94)),
            BorderColor::all(tokens::BORDER),
            surfaces::elevation_card(),
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.justify_content = JustifyContent::Center;
            n.justify_self = JustifySelf::Center;
            n.grid_column = GridPlacement::start_end(1, -1);
            n.align_self = AlignSelf::Center;
            n.max_width = percent(100);
            n.flex_shrink = 0.;
            n.padding = padding;
            n.border_radius = BorderRadius::all(px(28));
            n.border = UiRect::all(px_fixed(1.));
            n.column_gap = px(8);
        });
    let destinations = targets(&current(game));
    let dense = destinations.len() > 5
        || kit.m.touch() && !matches!(kit.m.frame, ShellFrame::Wide | ShellFrame::Vast);
    for (team, new) in destinations {
        if !game.yours && (new || team == 0) {
            continue;
        }
        let (icon, label) = label(game, lang, team, new, dense || new && kit.m.touch());
        let accent = match (new, kit.m.touch()) {
            (true, true) => tokens::ACCENT,
            (true, false) => tokens::MUTED,
            (false, _) => tint(team),
        };
        let base = accent.with_alpha(if new && !kit.m.touch() { 0.06 } else { 0.14 });
        let finger = if kit.m.touch() {
            px_fixed(kit.m.hit)
        } else {
            Val::Auto
        };
        let face = c
            .spawn((
                Node {
                    min_height: finger,
                    min_width: finger,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(kit.m.px(18.)),
                    border: UiRect::all(px_fixed(1.)),
                    padding: UiRect::axes(
                        kit.m.px(if dense { 8. } else { 13. }),
                        kit.m.px(if low { 3. } else { 8. }),
                    ),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(base),
                BorderColor::all(accent.with_alpha(0.52)),
                baylee_client_kit::feel::Feel::tinting_to(base, accent.with_alpha(0.38)),
                baylee_client_kit::sheen::Sheen,
            ))
            .id();
        let text = parts::glyph_line(c, kit, icon, &label, accent);
        c.entity(face).add_child(text);
        if !game.yours {
            c.entity(face).insert(Pickable::IGNORE);
            c.entity(row).add_child(face);
            continue;
        }
        let hit = controls::hit(
            c,
            kit,
            face,
            (Press::Room(RoomPress::TeamTarget(team)), Target(team)),
        );
        orders::item(c, hit, &orders::ROOM, "team-targets", usize::from(team));
        if state.team_batch.is_some() || state.lobby.busy() && !state.lobby.refreshing() {
            c.entity(hit).insert(controls::Disabled);
        }
        controls::attach_tooltip(c, hit, kit, &target_hint(game, lang, team, new));
        c.entity(row).add_child(hit);
    }
    c.entity(parent).add_child(row);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vacant_team_number_is_recycled_once() {
        assert_eq!(targets(&[0, 0]), [(1, true)]);
        assert_eq!(targets(&[2, 0, 2]), [(2, false), (0, false), (1, true)]);
        assert_eq!(targets(&[1, 2]), [(1, false), (2, false), (0, false)]);
        assert_eq!(targets(&[8, 2]), [(2, false), (8, false), (0, false)]);
        assert_eq!(targets(&[8, 0]), [(8, false), (0, false), (1, true)]);
        let all = targets(&[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(all.len(), 9);
        assert!(all.contains(&(8, false)));
        assert!(all.iter().all(|(_, new)| !*new));
    }
}
