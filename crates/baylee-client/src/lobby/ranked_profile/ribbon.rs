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
    card: Option<Entity>,
    painted: Option<(u64, baylee_client_core::i18n::Lang)>,
}

pub(in crate::lobby) fn ribbon(
    commands: &mut Commands,
    kit: Kit,
    handle: &str,
    card: Option<Entity>,
) -> Entity {
    let compact = card.is_some() && kit.m.touch();
    let edge = kit.m.px(if compact { 21. } else { 26. });
    let type_size = kit.m.small * if compact { 0.88 } else { 1. };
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
            Node {
                min_width: px(0),
                ..default()
            },
            crate::hud::tf_bold(kit.fonts, type_size),
            TextLayout::no_wrap(),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let root = commands
        .spawn((
            Node {
                display: Display::None,
                width: percent(100),
                min_width: px(0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.),
                ..default()
            },
            Ribbon {
                handle: handle.into(),
                badge,
                caption,
                card,
                painted: None,
            },
            crate::ui_button::UiButton,
            OpenProfile(handle.into()),
        ))
        .id();
    // Elide against the space left after the badge and its gap.
    let words = commands
        .spawn((
            Node {
                min_width: px(0),
                flex_basis: px(0),
                flex_grow: 1.,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_child(caption);
    commands.entity(root).add_children(&[badge, words]);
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
        let standing = book
            .arrival_profile(&ribbon.handle)
            .and_then(model::Profile::best_standing);
        if let Some(card) = ribbon.card {
            let frame = standing.and_then(|s| model::frame(s.rank));
            commands
                .entity(card)
                .try_insert(crate::rank_art::table::SeatFrame::Player(frame));
        }
        let Some(s) = standing else {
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
        let line = format!("{rank} · {elo}");
        commands
            .entity(ribbon.caption)
            .insert((Text::new(&line), crate::buildui::ElideText::new(&line)));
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
