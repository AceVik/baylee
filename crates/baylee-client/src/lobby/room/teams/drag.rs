//! Fixed seat order, transient pointer feedback, authoritative team membership.
#[allow(clippy::wildcard_imports)]
use super::*;
mod gesture;

#[derive(Clone, Component)]
struct Source {
    session: u64,
    game: String,
    seat: client_core::lobby::GameSeat,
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
    if game.yours && state.team_batch.is_none() && !state.lobby.busy() {
        c.entity(e).insert((
            Pickable::default(),
            Source {
                session: state.lobby.session_serial(),
                game: game.id.clone(),
                seat: s.clone(),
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
    let mut list = (1..=n)
        .filter(|t| sides.contains(t))
        .map(|t| (t, false))
        .collect::<Vec<_>>();
    if !list.is_empty() {
        list.push((0, false));
    }
    if let Some(t) = (1..=n).find(|t| !sides.contains(t)) {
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
        (
            '\u{f0c0}',
            format!(
                "{}   {members}",
                if dense {
                    team.to_string()
                } else {
                    Phrase::SeatSide.fill(lang, &[&team.to_string()])
                }
            ),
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
    if !game.yours {
        return;
    }
    let lang = kit.lang();
    let row = parts::row(c, kit, true);
    let padding = kit.m.px(10.);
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
            n.padding = UiRect::axes(padding, px(6));
            n.border_radius = BorderRadius::all(px(28));
            n.border = UiRect::all(px_fixed(1.));
            n.column_gap = px(8);
        });
    let destinations = targets(&current(game));
    let dense = destinations.len() > 5 || kit.m.touch();
    for (team, new) in destinations {
        let (icon, label) = label(game, lang, team, new, dense);
        let accent = if new { tokens::MUTED } else { tint(team) };
        let base = accent.with_alpha(if new { 0.06 } else { 0.14 });
        let face = c
            .spawn((
                Node {
                    border_radius: BorderRadius::all(kit.m.px(18.)),
                    border: UiRect::all(px_fixed(1.)),
                    padding: UiRect::axes(kit.m.px(if dense { 8. } else { 13. }), kit.m.px(8.)),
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
        let hit = controls::hit(
            c,
            kit,
            face,
            (Press::Room(RoomPress::TeamTarget(team)), Target(team)),
        );
        if state.team_batch.is_some() || state.lobby.busy() {
            c.entity(hit).insert(controls::Disabled);
        }
        controls::attach_tooltip(
            c,
            hit,
            kit,
            if new {
                Phrase::RoomTeamDrop
            } else {
                Phrase::RoomTeamDrag
            }
            .text(lang),
        );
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
        let all = targets(&[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(all.len(), 9);
        assert!(all.contains(&(8, false)));
        assert!(all.iter().all(|(_, new)| !*new));
    }
}
