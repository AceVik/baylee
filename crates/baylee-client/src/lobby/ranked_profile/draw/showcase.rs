//! An owner's banner and pins never leak into another player's public view.
use super::super::journal::{Choice, Journal};
use super::{
    Kit, Live, ORDER, Panel, Phrase, Profile, Weight, column, controls, gallery, icon, label,
    model, section, tokens,
};
use crate::{
    hud::glyph,
    lobby::{LobbyState, deck_picker, orders, parts},
};
use baylee_client_core::lobby::DeckSummary;
use bevy::prelude::*;
use uuid::Uuid;

const THEMES: [&str; 6] = ["", "WR", "UB", "GU", "BR", "GW"];
const PER_PAGE: usize = 6;

pub(super) fn button(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    choice: Choice,
    selected: bool,
    stop: (&'static str, usize),
) -> Entity {
    let symbol = match choice {
        Choice::Panel(Panel::Overview) | Choice::Reward(_) => Some(glyph::TROPHY),
        Choice::Panel(Panel::Journey) | Choice::Replay(_) => Some(glyph::HISTORY),
        Choice::Panel(Panel::Showcase) => Some(glyph::CROWN),
        Choice::Retry => Some(glyph::REFRESH),
        _ if selected => Some(glyph::CHECK),
        _ => None,
    };
    let slice = match choice {
        Choice::Banner(n) if n != 0 => THEMES
            .get(usize::from(n))
            .map(|theme| parts::identity_discs(c, kit, theme)),
        _ => None,
    };
    let e = controls::button_compact_with(
        c,
        kit,
        symbol,
        text,
        if selected {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        Live::Yes,
        slice.as_slice(),
        choice,
    );
    orders::item(c, e, &ORDER, stop.0, stop.1);
    c.entity(parent).add_child(e);
    e
}

fn decks(state: &LobbyState) -> impl Iterator<Item = ([u8; 16], &DeckSummary)> {
    state
        .lobby
        .decks()
        .iter()
        .filter(|d| state.lobby.staged_delete() != Some(&d.id))
        .filter_map(|d| Some((Uuid::parse_str(&d.id).ok()?.into_bytes(), d)))
}

pub(super) fn header(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    p: &Profile,
    j: &Journal,
    state: &LobbyState,
) {
    let lang = kit.lang();
    let favourite = j
        .data
        .favourite
        .and_then(|id| decks(state).find(|(k, _)| *k == id).map(|(_, d)| d));
    let identity = THEMES
        .get(usize::from(j.data.banner))
        .copied()
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| favourite.map_or("WU", |d| d.identity.as_str()));
    let hero = c
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.),
                row_gap: kit.m.space(1),
                padding: UiRect::all(kit.m.px(12.)),
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(kit.m.px(12.)),
                ..default()
            },
            parts::identity_gradient(identity),
            BackgroundColor(tokens::PANEL),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(hero);
    if let Some(art) = favourite.and_then(DeckSummary::art) {
        let e = parts::art_with_credit(c, kit, lang, &art, kit.m.scaled(92.));
        c.entity(hero).add_child(e);
    }
    let body = column(c, hero, kit);
    let name = favourite.map_or(p.season.name.as_str(), |d| d.name.as_str());
    let title = label(c, body, kit, name, tokens::GOLD);
    c.entity(title)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.text));
    label(
        c,
        body,
        kit,
        if favourite.is_some() {
            Phrase::ProfileFavourite.text(lang)
        } else {
            Phrase::RankedPlayerProfile.text(lang)
        },
        tokens::MUTED,
    );
    if let Some(record) = p
        .best_standing()
        .filter(|record| record.rank.league != super::League::Unranked)
    {
        let line = format!(
            "{} · {} · {} Elo",
            model::format_name(record.format, lang),
            model::rank_name(record.rank, lang),
            record.elo
        );
        label(c, body, kit, &line, tokens::ACCENT);
    }
    let mut pins = j
        .data
        .pins
        .iter()
        .filter(|a| p.awards.contains(a))
        .peekable();
    if pins.peek().is_none()
        && let Some(rank) = p.best()
        && let Some(badge) = model::badge(rank, super::Track::Player)
    {
        icon(c, hero, kit, badge, 54.);
    }
    for award in pins {
        if let Some(badge) = model::badge(award.rank, award.track) {
            icon(c, hero, kit, badge, 54.);
        }
    }
    tabs(c, parent, kit, j);
}

fn tabs(c: &mut Commands, parent: Entity, kit: Kit, j: &Journal) {
    let lang = kit.lang();
    let bar = gallery(c, parent, kit);
    for (i, (panel, name)) in [
        (Panel::Overview, Phrase::ProfileCareer),
        (Panel::Journey, Phrase::ProfileJourney),
        (Panel::Showcase, Phrase::ProfileShowcase),
    ]
    .into_iter()
    .enumerate()
    {
        button(
            c,
            bar,
            kit,
            name.text(lang),
            Choice::Panel(panel),
            panel == j.panel,
            ("panel", i),
        );
    }
    if j.failed || (j.panel == Panel::Journey && j.archive.failed) {
        let reason = if j.failed {
            Phrase::ProfileSaveFailed
        } else {
            Phrase::ProfileReadFailed
        };
        label(c, bar, kit, reason.text(lang), tokens::MUTED);
        button(
            c,
            bar,
            kit,
            Phrase::ProfileReadAgain.text(lang),
            Choice::Retry,
            false,
            ("retry", 0),
        );
    }
}

pub(super) fn editor(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    p: &Profile,
    j: &Journal,
    state: &LobbyState,
) {
    let lang = kit.lang();
    if !j.loaded {
        if !j.failed {
            label(
                c,
                parent,
                kit,
                Phrase::ChallengeLoading.text(lang),
                tokens::MUTED,
            );
        }
        return;
    }
    let banner = section(
        c,
        parent,
        kit,
        &format!(
            "{} · {}",
            Phrase::ProfileBanner.text(lang),
            Phrase::ShellThisDevice.text(lang)
        ),
    );
    let row = gallery(c, banner, kit);
    for (n, tone) in (0u8..).zip(THEMES) {
        let text = if tone.is_empty() {
            Phrase::ArrAsDefault.text(lang)
        } else {
            ""
        };
        let e = button(
            c,
            row,
            kit,
            text,
            Choice::Banner(n),
            n == j.data.banner,
            ("banner", usize::from(n)),
        );
        if n > 0 {
            c.entity(e).insert(parts::identity_gradient(tone));
        }
    }
    awards(c, parent, kit, p, j);
    favourite(c, parent, kit, state, j);
}

fn awards(c: &mut Commands, parent: Entity, kit: Kit, p: &Profile, j: &Journal) {
    let lang = kit.lang();
    let pins = section(c, parent, kit, Phrase::ProfilePins.text(lang));
    if p.awards.is_empty() {
        label(
            c,
            pins,
            kit,
            Phrase::ProfileNoAwards.text(lang),
            tokens::MUTED,
        );
    }
    let grid = gallery(c, pins, kit);
    for (i, a) in p.awards.iter().enumerate() {
        let text = format!(
            "{} · {} · {}",
            model::rank_name(a.rank, lang),
            model::format_name(a.format, lang),
            if a.track == super::Track::Deck {
                Phrase::ProfileDeck
            } else {
                Phrase::ProfilePlayer
            }
            .text(lang)
        );
        let compact = parts::row(c, kit, false);
        c.entity(grid).add_child(compact);
        if let Some(badge) = model::badge(a.rank, a.track) {
            icon(c, compact, kit, badge, 40.);
        }
        button(
            c,
            compact,
            kit,
            &text,
            Choice::Pin(i),
            j.data.pins.contains(a),
            ("pin", i),
        );
    }
}

fn favourite(c: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, j: &Journal) {
    let lang = kit.lang();
    let fav = section(c, parent, kit, Phrase::ProfileFavourite.text(lang));
    let list = decks(state).collect::<Vec<_>>();
    if list.is_empty() {
        let empty = if state.lobby.busy() {
            Phrase::ChallengeLoading
        } else {
            Phrase::DeckAppearanceNoDecks
        };
        label(c, fav, kit, empty.text(lang), tokens::MUTED);
    }
    let pages = list.len().div_ceil(PER_PAGE);
    let page = j.page.min(pages.saturating_sub(1));
    let nav = gallery(c, fav, kit);
    button(
        c,
        nav,
        kit,
        Phrase::ArrAsDefault.text(lang),
        Choice::Favourite(None),
        j.data.favourite.is_none(),
        ("favourite", 0),
    );
    if page > 0 {
        button(
            c,
            nav,
            kit,
            Phrase::ChallengePrevious.text(lang),
            Choice::Page(page - 1),
            false,
            ("pages", 0),
        );
    }
    if pages > 1 {
        label(
            c,
            nav,
            kit,
            &format!("{} / {}", page + 1, pages),
            tokens::MUTED,
        );
    }
    if page + 1 < pages {
        button(
            c,
            nav,
            kit,
            Phrase::ChallengeNext.text(lang),
            Choice::Page(page + 1),
            false,
            ("pages", 1),
        );
    }
    let tiles = list
        .into_iter()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
        .map(|(i, (id, d))| {
            let e = deck_picker::choice_card(
                c,
                kit,
                d,
                None,
                j.data.favourite == Some(id),
                Choice::Favourite(Some(id)),
            );
            orders::item(c, e, &ORDER, "favourite", i + 1);
            e
        })
        .collect::<Vec<_>>();
    let grid = deck_picker::choice_grid(c, kit, &tiles);
    c.entity(fav).add_child(grid);
}
