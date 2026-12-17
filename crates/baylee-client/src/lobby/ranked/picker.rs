//! The modal lives beside the retained ranked page: typing into it never
//! expands the ranked rail, resets the standings or restarts the search.
use super::{
    Action, Format, Hub, Kit, LobbyState, Phrase, Press, Scrolled, draw, orders, parts, preview,
    queue, rank_name, tokens,
};
use crate::lobby::{
    Field, List,
    deck_picker::{self, Dialog, TileConfig},
};
use crate::shellkit::{ShellMetrics, px_fixed};
use baylee_client_core::lobby::DeckSummary;
use bevy::prelude::*;
use uuid::Uuid;

const PAGE: usize = 6;

#[derive(Component)]
pub(super) struct Layer(ShellMetrics);

pub(super) fn layer(commands: &mut Commands, root: Entity, kit: Kit) {
    commands.entity(root).with_child((
        Layer(kit.m),
        Node {
            position_type: PositionType::Absolute,
            top: px_fixed(0.0),
            left: px_fixed(0.0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

#[derive(PartialEq, Eq)]
pub(super) struct Painted {
    layer: Entity,
    format: Format,
    preview: preview::Look,
    page: usize,
    filters: u64,
    query: String,
}

pub(super) fn patch(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    fonts: Option<Res<crate::hud::UiFonts>>,
    mut scrolled: ResMut<Scrolled>,
    layers: Query<(Entity, &Layer)>,
    mut painted: Local<Option<Painted>>,
) {
    let (Ok((layer, metrics)), Some(fonts)) = (layers.single(), fonts.as_deref()) else {
        *painted = None;
        return;
    };
    let changed = state.is_changed();
    let state = state.bypass_change_detection();
    if state.hub != Hub::Ranked || !state.has_central_account() || !state.ranked.show_decks {
        if painted.take().is_some() {
            commands.entity(layer).despawn_children();
        }
        return;
    }
    let query = state.lobby.field(Field::DeckSearch);
    if painted.as_ref().is_some_and(|last| last.query != query) {
        state.ranked.deck_page = 0;
        scrolled.set(List::DeckPicker, 0.0);
    }
    let format = queue::effective_format(state);
    let preview = preview::look(state);
    if !changed
        && painted.as_ref().is_some_and(|last| {
            last.layer == layer
                && last.format == format
                && last.preview == preview
                && last.filters == state.deck_picker.revision
                && last.page == state.ranked.deck_page
                && last.query == query
        })
    {
        return;
    }
    let look = Painted {
        layer,
        format,
        preview,
        page: state.ranked.deck_page,
        filters: state.deck_picker.revision,
        query: query.to_owned(),
    };
    let kit = Kit {
        m: metrics.0,
        fonts,
        language: state.lobby.lang(),
    };
    commands.entity(layer).despawn_children();
    draw_picker(&mut commands, state, kit, &scrolled, &look);
    *painted = Some(look);
}

fn draw_picker(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
    view: &Painted,
) {
    let format = view.format.as_str();
    let decks = state.lobby.decks();
    let matches: Vec<_> = deck_picker::filter_and_sort(
        decks,
        state.lobby.staged_delete(),
        Some(format),
        &view.query,
        &state.deck_picker,
    )
    .into_iter()
    .filter_map(|index| {
        let deck = &decks[index];
        Uuid::parse_str(&deck.id).ok().map(|id| (id, deck))
    })
    .collect();
    let pages = matches.len().div_ceil(PAGE);
    let page = view.page.min(pages.saturating_sub(1));
    let tiles: Vec<_> = matches
        .iter()
        .skip(page * PAGE)
        .take(PAGE)
        .enumerate()
        .map(|(index, &(id, deck))| tile(commands, kit, view, index, id, deck))
        .collect();
    let mut footer = Vec::new();
    if pages > 1 {
        let row = parts::row(commands, kit, false);
        if page > 0 {
            draw::btn(
                commands,
                row,
                kit,
                Phrase::ChallengePrevious.text(kit.lang()),
                Action::DeckPage(page - 1),
                (&orders::PICKER, "pages", 0),
                false,
            );
        }
        draw::label(
            commands,
            row,
            kit,
            &format!("{} / {pages}", page + 1),
            kit.m.small,
            tokens::INK,
        );
        if page + 1 < pages {
            draw::btn(
                commands,
                row,
                kit,
                Phrase::ChallengeNext.text(kit.lang()),
                Action::DeckPage(page + 1),
                (&orders::PICKER, "pages", 1),
                false,
            );
        }
        footer.push(row);
    }
    deck_picker::dialog(
        commands,
        view.layer,
        state,
        kit,
        scrolled,
        Dialog {
            format: Some(format),
            close: Press::Ranked(Action::ToggleDecks),
            tiles: &tiles,
            extra: &[],
            matches: matches.len(),
            footer: &footer,
        },
    );
}

fn tile(
    commands: &mut Commands,
    kit: Kit,
    view: &Painted,
    index: usize,
    id: Uuid,
    deck: &DeckSummary,
) -> Entity {
    let lang = kit.lang();
    let selected = Some(id) == view.preview.selected;
    let mut rank = None;
    let mut estimate = None;
    if let Some(rating) = view.preview.result.filter(|_| selected) {
        let text = format!(
            "{} · {}",
            rank_name(rating.rank, lang),
            Phrase::RankedElo.fill(lang, &[&rating.elo.to_string()])
        );
        if rating.source == super::api::PreviewSource::Recorded {
            rank = Some(text);
        } else {
            estimate = Some(deck_picker::StatusBadge {
                icon: None,
                text: format!("≈ {text}"),
                color: tokens::MUTED,
            });
        }
    }
    let enabled = !deck.legality.illegal();
    let tile = deck_picker::deck_tile(
        commands,
        kit,
        lang,
        deck,
        TileConfig {
            selected,
            enabled,
            press: Press::Ranked(Action::Deck(id)),
            disabled_hint: (!enabled).then(|| Phrase::DeckPickerNotLegalHere.text(lang).to_owned()),
            rank_badge: rank.as_deref(),
            extra_badge: estimate,
            compact: true,
        },
    );
    if selected && enabled {
        commands.entity(tile).insert(view.preview.frame());
    }
    if enabled {
        orders::item(commands, tile, &orders::PICKER, "tiles", index);
    }
    tile
}
