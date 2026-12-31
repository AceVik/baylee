//! The sheet of the own games and the own look, over the book. It keeps its
//! shell, scroll offset and focused controls while the confirmed numbers
//! change.
use super::journal::Panel;
use super::{Action, Book, ORDER, Page, Profile, Stop, model};
use crate::hud::UiFonts;
use crate::shellkit::{
    InputClass, ShellMetrics, avatar,
    controls::{self, Kit, Live, Weight},
    surfaces::{self, SheetHeader, SheetWidth},
    tokens,
};
use baylee_account::ranked::{Format, League, Rank, Record, Standing, Track};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;
mod journey;
mod showcase;
pub(super) fn banner(index: u8) -> Option<BackgroundGradient> {
    let theme = *showcase::THEMES.get(usize::from(index))?;
    (!theme.is_empty()).then(|| crate::lobby::parts::identity_gradient(theme))
}

#[derive(Component)]
pub(super) struct Root;
#[derive(Component)]
pub(super) struct Body;

#[derive(Default)]
pub(super) struct Paint {
    journal: (u64, u64, usize, usize, bool),
    decks: Vec<baylee_client_core::lobby::DeckSummary>,
    deleting: Option<String>,
    shell: Option<(String, Lang, ShellMetrics)>,
    version: Option<u64>,
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn draw(
    mut commands: Commands,
    page: Res<Page>,
    book: Res<Book>,
    inventory: Option<Res<crate::lobby::advent::Book>>,
    state: Res<super::LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    windows: Query<&Window>,
    input: Option<Res<InputClass>>,
    mut last: Local<Paint>,
    roots: Query<Entity, With<Root>>,
    bodies: Query<Entity, With<Body>>,
) {
    let Some(handle) = book.mine.as_deref().filter(|_| page.sheet) else {
        if last.shell.take().is_some() {
            for e in &roots {
                commands.entity(e).try_despawn();
            }
            last.version = None;
            last.decks.clear();
            last.deleting = None;
        }
        return;
    };
    let lang = state.lobby.lang();
    let (width, height) = windows
        .iter()
        .next()
        .map_or((1024.0, 720.0), |w| (w.width(), w.height()));
    let metrics = super::super::header::kit_metrics(
        width,
        height,
        settings.as_deref().map_or_default(|s| s.text_size),
        input.as_deref().copied().unwrap_or_default(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    let entry = book.known.get(handle);
    let same = last
        .shell
        .as_ref()
        .is_some_and(|(old, l, m)| old == handle && *l == lang && *m == metrics);
    let version = entry.map_or(0, |e| e.version);
    let items = inventory.as_deref().filter(|items| {
        book.owner
            .as_ref()
            .is_some_and(|handle| items.belongs_to(handle))
    });
    let personal = entry
        .and_then(|e| e.profile.as_ref())
        .is_some_and(|profile| {
            book.owner.as_ref().and_then(|owner| owner.public_id) == Some(profile.account)
        });
    let j = &book.journal;
    let needs_decks = personal && (j.panel == Panel::Showcase || j.data.favourite.is_some());
    let decks = if needs_decks {
        state.lobby.decks()
    } else {
        &[]
    };
    let deleting = if needs_decks {
        state.lobby.staged_delete()
    } else {
        None
    };
    let journal = if personal {
        (
            j.revision,
            items.map_or(0, crate::lobby::advent::Book::inventory_revision),
            decks.len(),
            state.replays.library.entries().len(),
            j.panel == Panel::Showcase && decks.is_empty() && state.lobby.busy(),
        )
    } else {
        (0, 0, 0, 0, false)
    };
    if same
        && last.journal == journal
        && (!state.is_changed() || (last.decks == decks && last.deleting.as_deref() == deleting))
        && last.version == Some(version)
    {
        return;
    }
    let content = if same && let Some(body) = bodies.iter().next() {
        commands.entity(body).despawn_children();
        body
    } else {
        for e in &roots {
            commands.entity(e).try_despawn();
        }
        let body = sheet_body(&mut commands, kit, handle);
        last.shell = Some((handle.to_owned(), lang, metrics));
        body
    };
    if personal && let Some(p) = entry.and_then(|e| e.profile.as_ref()) {
        showcase::header(&mut commands, content, kit, p, j, &state);
        match j.panel {
            Panel::Journey => journey::draw(&mut commands, content, kit, p, j, &state, items),
            Panel::Showcase => showcase::editor(&mut commands, content, kit, p, j, &state),
        }
    }
    if entry.is_some_and(|e| e.failed) {
        label(
            &mut commands,
            content,
            kit,
            Phrase::ProfileReadFailed.text(lang),
            tokens::MUTED,
        );
    } else if entry.and_then(|e| e.profile.as_ref()).is_none() {
        label(
            &mut commands,
            content,
            kit,
            Phrase::ChallengeLoading.text(lang),
            tokens::MUTED,
        );
    }
    if last.decks != decks || last.deleting.as_deref() != deleting {
        last.decks = decks.to_vec();
        last.deleting = deleting.map(str::to_owned);
    }
    last.journal = journal;
    last.version = Some(version);
}

fn sheet_body(commands: &mut Commands, kit: Kit, handle: &str) -> Entity {
    let lang = kit.lang();
    let body = commands
        .spawn((
            Body,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(10.0),
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .id();
    let anonymous = model::account_id(handle).is_some();
    let name = if anonymous {
        Phrase::RankedUnnamed.text(lang)
    } else {
        handle
    };
    let size = kit.m.scaled(62.0);
    let image = avatar::disc(commands, kit.fonts, name, size);
    if anonymous {
        commands
            .entity(image)
            .insert(super::PortraitKey(handle.to_owned()));
    }
    let header = SheetHeader::new(name)
        .lead(image)
        .subtitle(Phrase::RankedPlayerProfile.text(lang))
        .close((Action::Close, Stop::new(ORDER.name, "close")));
    let sheet = surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Large,
        header,
        &[body],
        &[],
        (),
    );
    let root = surfaces::scrim(
        commands,
        kit,
        crate::social::window::G_PANEL + 88,
        (),
        sheet,
    );
    commands.entity(root).insert(Root);
    body
}

#[cfg(test)]
mod pointer_tests;

/// The signed-in owner's record against AIs on this device, if it has one.
pub(super) fn own_record<'a>(
    state: &super::LobbyState,
    settings: Option<&'a crate::settings::ClientSettings>,
) -> Option<&'a baylee_client_core::aiplayers::Record> {
    let account = state.central_handle()?.public_id?;
    settings?
        .ranked_against_ai
        .of(&uuid::Uuid::from_bytes(account).to_string())
        .filter(|record| !record.is_empty())
}

fn section(commands: &mut Commands, root: Entity, kit: Kit, title: &str) -> Entity {
    let panel = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(12.0)),
                row_gap: kit.m.px(6.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(kit.m.px(9.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BorderColor::all(tokens::BORDER),
        ))
        .id();
    commands.entity(root).add_child(panel);
    let heading = label(commands, panel, kit, title, tokens::GOLD);
    commands
        .entity(heading)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.text));
    panel
}

fn label(commands: &mut Commands, root: Entity, kit: Kit, words: &str, ink: Color) -> Entity {
    let e = crate::shellkit::text::wrapping(commands, kit, words, kit.m.small, ink);
    commands.entity(root).add_child(e);
    e
}

fn row(commands: &mut Commands, root: Entity, kit: Kit) -> Entity {
    let e = commands
        .spawn(Node {
            width: percent(100),
            align_items: AlignItems::Center,
            column_gap: kit.m.px(12.0),
            flex_shrink: 0.0,
            ..default()
        })
        .id();
    commands.entity(root).add_child(e);
    e
}

fn column(commands: &mut Commands, root: Entity, kit: Kit) -> Entity {
    let e = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            min_width: px(0),
            flex_shrink: 1.0,
            row_gap: kit.m.px(3.0),
            ..default()
        })
        .id();
    commands.entity(root).add_child(e);
    e
}

fn icon(commands: &mut Commands, root: Entity, kit: Kit, visual: impl Bundle, size: f32) -> Entity {
    let e = commands
        .spawn((
            Node {
                width: kit.m.px(size),
                height: kit.m.px(size),
                flex_shrink: 0.0,
                ..default()
            },
            visual,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(e);
    e
}

fn gallery(commands: &mut Commands, root: Entity, kit: Kit) -> Entity {
    let grid = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.space(1),
                row_gap: kit.m.space(1),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(grid);
    grid
}

fn stats(kit: Kit, title: Phrase, r: Record) -> String {
    let rate = if r.games == 0 {
        String::from("—")
    } else {
        format!(
            "{}%",
            (100 * u64::from(r.wins) + u64::from(r.games) / 2) / u64::from(r.games)
        )
    };
    Phrase::ProfileResults.fill(
        kit.lang(),
        &[
            title.text(kit.lang()),
            &r.games.to_string(),
            &r.wins.to_string(),
            &r.losses.to_string(),
            &r.draws.to_string(),
            &rate,
        ],
    )
}

fn standing(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    format: Format,
    track: Track,
    s: Option<&Standing>,
) {
    let lang = kit.lang();
    let rank = s.map_or(
        Rank {
            league: League::Unranked,
            division: None,
            champion_place: None,
        },
        |s| s.rank,
    );
    let line = row(commands, root, kit);
    standing_icon(commands, line, kit, rank, track);
    let words = column(commands, line, kit);
    let track = if track == Track::Deck {
        Phrase::ProfileDeck
    } else {
        Phrase::ProfilePlayer
    };
    let name = format!(
        "{} · {} · {}",
        model::format_name(format, lang),
        track.text(lang),
        model::rank_name(rank, lang)
    );
    let heading = label(commands, words, kit, &name, tokens::INK);
    commands
        .entity(heading)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.text));
    if rank.league == League::Unranked {
        let placed = s.map_or(0, |s| s.placement_games);
        label(
            commands,
            words,
            kit,
            &Phrase::RankedPlacements.fill(lang, &[&placed.to_string()]),
            tokens::ACCENT,
        );
    } else if let Some(s) = s {
        let points = format!("{} Elo", s.elo);
        label(commands, words, kit, &points, tokens::ACCENT);
        if let Some(next) = model::next(rank) {
            label(
                commands,
                words,
                kit,
                &Phrase::ProfileNext.fill(lang, &[&model::rank_name(next, lang)]),
                tokens::MUTED,
            );
        }
    }
    if let Some(s) = s {
        let season = Record {
            games: s.games,
            wins: s.wins,
            losses: s.losses,
            draws: s.draws,
        };
        for text in [
            stats(kit, Phrase::ProfileSeason, season),
            stats(kit, Phrase::ProfileCareer, s.career),
        ] {
            label(commands, words, kit, &text, tokens::MUTED);
        }
    }
}

fn standing_icon(commands: &mut Commands, line: Entity, kit: Kit, rank: Rank, track: Track) {
    if let Some(badge) = model::badge(rank, track) {
        if track == Track::Deck
            && let Some(frame) = model::deck_frame(rank)
        {
            let disc = icon(commands, line, kit, (), 62.0);
            let width = frame.portrait_scale() * 100.0;
            let inset = percent((100.0 - width) * 0.5);
            let fan = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: inset,
                        left: inset,
                        width: percent(width),
                        height: percent(width),
                        ..default()
                    },
                    badge,
                    Pickable::IGNORE,
                ))
                .id();
            let e = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    frame,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(disc).add_children(&[fan, e]);
        } else {
            icon(commands, line, kit, badge, 62.0);
        }
    }
}
