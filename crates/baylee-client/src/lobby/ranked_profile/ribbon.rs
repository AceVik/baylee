//! Public player honours. A profile arriving after the room was drawn
//! updates just the badge and its caption, without rebuilding the chairs.
use super::{Book, LobbyState, OpenProfile, Track, model};
use crate::lobby::{hint::HoverHint, ranked};
use crate::shellkit::{controls::Kit, tokens};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Ribbon {
    handle: String,
    badge: Entity,
    caption: Entity,
    painted: Option<(u64, baylee_client_core::i18n::Lang)>,
}

pub(in crate::lobby) fn ribbon(commands: &mut Commands, kit: Kit, handle: &str) -> Entity {
    let edge = kit.m.px(26.);
    let badge = commands
        .spawn((
            Node {
                width: edge,
                height: edge,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let caption = commands
        .spawn((
            Text::default(),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextLayout::no_wrap(),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let root = commands
        .spawn((
            Node {
                display: Display::None,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.),
                ..default()
            },
            Ribbon {
                handle: handle.into(),
                badge,
                caption,
                painted: None,
            },
            crate::ui_button::UiButton,
            OpenProfile(handle.into()),
        ))
        .id();
    commands.entity(root).add_children(&[badge, caption]);
    root
}

pub(super) fn refresh(
    mut commands: Commands,
    book: Res<Book>,
    state: Res<LobbyState>,
    mut ribbons: Query<(Entity, &mut Ribbon, &mut Node)>,
) {
    let lang = state.lobby.lang();
    for (entity, mut ribbon, mut node) in &mut ribbons {
        let version = book
            .known
            .get(&ribbon.handle)
            .map_or(0, |entry| entry.version);
        if ribbon.painted == Some((version, lang)) {
            continue;
        }
        ribbon.painted = Some((version, lang));
        let Some(s) = book
            .arrival_profile(&ribbon.handle)
            .and_then(model::Profile::best_standing)
        else {
            node.display = Display::None;
            continue;
        };
        let Some(art) = model::badge(s.rank, Track::Player) else {
            node.display = Display::None;
            continue;
        };
        node.display = Display::Flex;
        commands.entity(ribbon.badge).insert(art);
        let rank = model::rank_name(s.rank, lang);
        let elo = Phrase::RankedElo.fill(lang, &[&s.elo.to_string()]);
        commands
            .entity(ribbon.caption)
            .insert(Text::new(format!("{rank} · {elo}")));
        let career = &s.career;
        let rate = ranked::win_rate(career.wins, career.games).unwrap_or_default();
        let stats = Phrase::RoomRecord.fill(lang, &[&career.games.to_string(), &rate.to_string()]);
        let format = model::format_name(s.format, lang);
        commands.entity(entity).insert(HoverHint(format!(
            "{} · {format}\n{rank} · {elo}\n{stats}",
            ribbon.handle
        )));
    }
}
