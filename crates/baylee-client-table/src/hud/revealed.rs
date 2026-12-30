//! Reveals and the local notebook use the zone dialog's paper. A question
//! can take the space back without changing a page or answering the host.
use super::{
    CardLens, HudRoot, LogLink, MenuAction, UiFonts, Z_LOG, card_radius, palette, spawn_card_art,
    tray,
};
use crate::Duel;
use crate::cardmat::{CardLook, CardUiMaterial, UiCardMaterials, UiCards, finish_of};
use crate::shellkit::phone;
use crate::textures::CardTextures;
use baylee_client_core::deckbuilder::Group;
use baylee_client_core::i18n::{Lang, Phrase, seat_name};
use baylee_client_core::images::{ArtSize, ImageKey};
use baylee_client_core::reveals::{Action, Display, Preferences, Reveal, ShownCard};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::{CardIdentity, LogZone};
use bevy::prelude::*;

mod contents;
mod controls;
pub(crate) use controls::{can_page, finished, keys, read_filter, read_row, reads_column, swipe};

pub(crate) fn act(duel: &mut Duel, action: Action) {
    if matches!(action, Action::Book(_, _)) {
        duel.log_open = false;
    }
    duel.reveals.act(action);
}

pub(crate) fn visible(duel: &Duel) -> bool {
    controls::free(duel)
        && (duel.reveals.notebook.open.is_some()
            || (duel.ending().is_none() && duel.reveals.current().is_some()))
}
mod edges;
mod frame;
pub(crate) use edges::peek;
mod motion;
pub use motion::{leave, tick};
mod place;

/// Widest single print in logical pixels.
pub const WIDEST: f32 = 240.;
const GAP: f32 = 12.;
const _: () = assert!(Z_LOG < super::Z_SHEET && Z_LOG < super::Z_PREVIEW);

/// Root retained when the rest of the overlay changes.
#[derive(Component)]
pub struct RevealSheet;
/// A print with a log preview.
#[derive(Component)]
pub struct RevealCard;
/// The button that restores a minimised reveal.
#[derive(Component)]
pub struct RevealPill;

/// Everything that can change the standing sheet.
#[derive(Resource, Default, PartialEq, Debug)]
#[allow(clippy::struct_excessive_bools)] // Independent display switches in the redraw key.
pub struct RevealRevision {
    number: Option<u64>,
    first: Option<ShownCard>,
    total: usize,
    menu: bool,
    folded: bool,
    position: (usize, usize),
    waiting: usize,
    times: u32,
    book: Option<PlayerId>,
    revision: u64,
    hand: bool,
    tiles: bool,
    kind: Option<Group>,
    options: bool,
    preferences: Preferences,
    window: Vec2,
    phone: bool,
    lang: Option<Lang>,
    arrivals: usize,
    faces: (u64, bool, bool),
    anchors: Vec<(PlayerId, Rect)>,
    pins: Vec<(PlayerId, CardIdentity)>,
    lands: (usize, usize),
    yielding: bool,
    ending: bool,
}

/// What draws a revealed card's text face where its art is not there (the
/// table's own fallback, `face::wants_face`): an art-less gateway, the text
/// view, the held key, or art still in flight.
#[derive(bevy::ecs::system::SystemParam)]
pub struct RevealFaces<'w> {
    texts: Option<Res<'w, crate::cardtext::CardTexts>>,
    mode: Option<Res<'w, crate::face::FaceMode>>,
}

impl RevealFaces<'_> {
    pub(super) fn revision(&self, settings: &crate::settings::ClientSettings) -> (u64, bool, bool) {
        (
            self.texts
                .as_deref()
                .map_or(0, crate::cardtext::CardTexts::generation),
            self.mode.as_deref().is_some_and(|m| m.held),
            settings.prefer_text_view,
        )
    }

    /// The face to draw for `card` instead of its art, or `None` for the art.
    pub(super) fn face(
        &self,
        card: Option<baylee_view::CardIdentity>,
        settings: &crate::settings::ClientSettings,
        textures: &CardTextures,
        key: ImageKey,
    ) -> Option<baylee_client_core::card_face::CardFace> {
        let held = crate::face::FaceMode::default();
        let mode = self.mode.as_deref().unwrap_or(&held);
        let card = card?;
        let texts = self.texts.as_deref()?;
        crate::face::wants_face(mode, settings, textures, Some(key))
            .then(|| crate::face::of_identity(card.index, card.face, texts))
            .flatten()
    }
}

/// Shared table geometry, preferences and card texts.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Extras<'w, 's> {
    plates: Query<
        'w,
        's,
        (
            &'static super::ledge::players::PlayerButton,
            &'static ComputedNode,
            &'static bevy::ui::UiGlobalTransform,
        ),
    >,
    offsets: Local<'s, controls::Offsets>,
    columns: Query<'w, 's, (&'static controls::Reading, &'static ScrollPosition)>,
    outgoing: motion::Outgoing<'w, 's>,
    faces: RevealFaces<'w>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    font_assets: Option<Res<'w, Assets<Font>>>,
    shown: Option<Res<'w, crate::table::ShownRig>>,
}

fn link(card: &ShownCard) -> LogLink {
    LogLink {
        card: card.card,
        token: card.token,
    }
}

fn noted(note: &baylee_client_core::reveals::Note) -> ShownCard {
    ShownCard {
        id: ObjectId::new(0, 0),
        card: Some(note.card),
        token: None,
        from: None,
        to: note.zone,
        previous: Some(note.turn),
        certain: note.certain,
    }
}

/// Persist just a deliberate change of display mode.
pub fn save_mode(mut duel: ResMut<Duel>, mut settings: ResMut<crate::settings::ClientSettings>) {
    if duel.reveals.changed_preferences {
        settings.reveals = duel.reveals.preferences;
        settings.save();
        duel.reveals.changed_preferences = false;
    }
}

/// Build the page on changes to its own model or geometry.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Gather the Bevy resources once, then lend the art builder to both surfaces.
pub fn sync(
    mut commands: Commands,
    duel: Res<Duel>,
    roots: Query<Entity, With<HudRoot>>,
    standing: Query<Entity, (With<RevealSheet>, Without<motion::Leaving>)>,
    mut revision: ResMut<RevealRevision>,
    mut textures: ResMut<CardTextures>,
    assets: Res<AssetServer>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    mut extras: Extras,
) {
    let r = &duel.reveals;
    let book = &r.notebook;
    for (column, offset) in &extras.columns {
        extras.offsets.remember(*column, offset.0);
    }
    let ending = duel.ending().is_some();
    let yielding = !controls::free(&duel);
    let open = book.open.filter(|_| !yielding);
    let shown = r
        .current()
        .filter(|_| !ending && !yielding && open.is_none());
    if !ending
        && !yielding
        && revision.number.is_some()
        && revision.number == r.dismissed
        && shown.map(|s| s.number) != revision.number
        && let Ok(root) = roots.single()
    {
        extras.outgoing.send(&mut commands, root);
    }
    let auxiliary = !yielding
        && !ending
        && (!book.pins.is_empty()
            || duel.view.as_ref().is_some_and(|v| {
                v.seats.iter().any(|s| {
                    book.page(s.player)
                        .is_some_and(|p| p.hand().next().is_some())
                })
            }));
    if open.is_none() && shown.is_none() && !auxiliary {
        if !standing.is_empty() {
            for sheet in &standing {
                commands.entity(sheet).try_despawn();
            }
            if yielding {
                revision.yielding = true;
            } else {
                *revision = default();
                *extras.offsets = default();
            }
        }
        return;
    }
    let Some(statics) = duel.told_statics() else {
        return;
    };
    let window =
        super::scale::window_space(&windows, ui.as_deref()).unwrap_or(Vec2::new(1280., 720.));
    let phone = super::sheet_edges(window).1 < super::HAND_ZONE_H
        || windows.single().is_ok_and(|w| w.height() < 500.);
    let lang = Lang::of(&settings.lang);
    let faces = &extras.faces;
    let folded = shown.is_some_and(|s| s.small != duel.reveal_fold.is_folded(Some(s.number)));
    let mut anchors = place::anchors(
        &duel,
        extras.shown.as_deref(),
        window,
        settings.text_size.factor(),
    );
    if phone {
        // The narrow table has a fixed column of plates in place of
        // the seats projected through the camera. Follow its actual layout.
        anchors = extras
            .plates
            .iter()
            .filter_map(|(button, node, at)| {
                let scale = node.inverse_scale_factor();
                let rect = Rect::from_center_size(
                    (at.translation * scale).round(),
                    (node.size() * scale).round(),
                );
                (!rect.is_empty() && rect.min.y >= 0. && rect.max.y < window.y - 60.)
                    .then_some((button.player, rect))
            })
            .collect();
        anchors.sort_by_key(|(player, _)| *player);
    }
    let mut lands = (0, 0);
    if let Some(reveal) = shown
        && let Some(view) = &duel.view
    {
        for obj in &view.battlefield {
            if obj.controller == reveal.player
                && obj.types.contains(baylee_core::types::TypeSet::LAND)
            {
                lands.0 += 1;
                lands.1 += usize::from(!obj.status.is_tapped());
            }
        }
    }
    let arrived = |link: LogLink| {
        link.art(ArtSize::Normal)
            .is_some_and(|k| textures.has_arrived(k))
    };
    let page = open.and_then(|p| book.page(p));
    let arrivals = shown
        .into_iter()
        .flat_map(|s| &s.cards)
        .filter(|c| arrived(link(c)))
        .count()
        + page
            .into_iter()
            .flat_map(|p| &p.cards)
            .filter(|n| {
                arrived(LogLink {
                    card: Some(n.card),
                    token: None,
                })
            })
            .count()
        + book
            .pins
            .iter()
            .filter(|(_, card)| {
                arrived(LogLink {
                    card: Some(*card),
                    token: None,
                })
            })
            .count();
    let next = RevealRevision {
        number: shown.map(|s| s.number),
        first: shown.and_then(|s| s.cards.first().copied()),
        total: shown.map_or(0, |s| s.cards.len()),
        menu: duel.game_menu,
        folded,
        waiting: r.waiting(),
        position: r.position(),
        times: shown.map_or(0, |s| s.times),
        book: open,
        hand: book.hand_only || (!duel.watching && open == Some(statics.your_seat)),
        tiles: r.tiles,
        kind: r.kind,
        options: r.options,
        preferences: r.preferences,
        window,
        phone,
        lang: Some(lang),
        arrivals,
        faces: faces.revision(&settings),
        revision: if open.is_some() || auxiliary {
            book.revision
        } else {
            0
        },
        pins: book.pins.clone(),
        anchors,
        lands,
        yielding,
        ending,
    };
    if *revision == next && !standing.is_empty() {
        return;
    }
    let entering = next.number != revision.number || revision.folded;
    if next.number != revision.number
        || next.book != revision.book
        || next.hand != revision.hand
        || next.tiles != revision.tiles
    {
        *extras.offsets = default();
    } else if next.kind != revision.kind {
        extras.offsets.body = Vec2::ZERO;
    }
    *revision = next;
    for sheet in &standing {
        commands.entity(sheet).try_despawn();
    }
    let Ok(root) = roots.single() else { return };
    let mut materials = ui_materials.zip(material_assets);
    let mut cards = materials.as_mut().map(|(cache, assets)| UiCards {
        cache: cache.as_mut(),
        assets: assets.as_mut(),
    });
    let back = textures.card_back();
    let mut card = |commands: &mut Commands, link: LogLink, width: f32| {
        let height = width * 88.0 / 63.0;
        let Some(key) = link.art(ArtSize::Normal) else {
            return blank(commands, width, height);
        };
        let built = faces.face(link.card, &settings, &textures, key);
        let image = textures.get(key, statics, &assets);
        let card = spawn_card_art(
            commands,
            lang,
            image,
            built.as_ref(),
            width,
            height,
            crate::face::Detail::Full,
            &fonts,
            CardLook::art(key, finish_of(statics, Some(key))),
            cards.as_mut(),
            &crate::face::Widths::of(None),
        );
        commands.entity(card).insert((
            Node {
                width: px(width),
                height: px(height),
                flex_shrink: 0.0,
                border_radius: card_radius(width),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ));
        card
    };
    let band = commands
        .spawn((
            RevealSheet,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            ZIndex(if ending {
                super::Z_WAITING + 1
            } else if duel.game_menu {
                super::Z_MENU + 1
            } else {
                Z_LOG
            }),
            Pickable::IGNORE,
        ))
        .id();
    if ending {
        commands.entity(band).insert(GlobalZIndex(super::G_FINISH));
    }
    super::add_child_if_alive(&mut commands, root, band);
    let mut paper = Paper {
        compact: false,
        offsets: *extras.offsets,
        duel: &duel,
        fonts: &fonts,
        font_assets: extras.font_assets.as_deref(),
        lang,
        rev: &revision,
        texts: faces.texts.as_deref(),
        card: &mut card,
        back,
        entering,
        reduced: extras.prefs.is_some_and(|p| p.all().reduce_motion),
        lens: extras
            .shown
            .as_deref()
            .and_then(|s| s.rig())
            .map(|rig| crate::table::Lens::new(rig, window)),
    };
    if auxiliary {
        edges::draw(&mut commands, &mut paper, band);
    }
    let notes;
    let reveal = if let Some(player) = open {
        notes = page.map_or_else(Vec::new, |page| {
            if revision.hand {
                page.known_hand().map(noted).collect()
            } else {
                page.cards.iter().map(noted).collect()
            }
        });
        frame::Content {
            player,
            cards: &notes,
            event: None,
        }
    } else if let Some(s) = shown {
        frame::Content {
            player: s.player,
            cards: &s.cards,
            event: Some(s),
        }
    } else {
        return;
    };
    frame::sheet(&mut commands, &mut paper, band, &reveal);
}

struct Paper<'a> {
    compact: bool,
    offsets: controls::Offsets,
    duel: &'a Duel,
    fonts: &'a UiFonts,
    font_assets: Option<&'a Assets<Font>>,
    texts: Option<&'a crate::cardtext::CardTexts>,
    lang: Lang,
    rev: &'a RevealRevision,
    card: &'a mut dyn FnMut(&mut Commands, LogLink, f32) -> Entity,
    entering: bool,
    back: Handle<Image>,
    reduced: bool,
    lens: Option<crate::table::Lens>,
}

/// Lights the revealed card the pointer is on (`Duel::hovered_log`), so the
/// player sees which card the preview beside it is of: the candle edge a
/// zone dialog's tile wears, on the picture's own edge. Written only where
/// it changes, so a resting pointer costs nothing.
pub fn light_the_hovered(
    mut commands: Commands,
    duel: Res<Duel>,
    lenses: Query<&ChildOf, With<CardLens>>,
    cards: Query<(Entity, Has<Outline>), With<RevealCard>>,
) {
    let lit = duel
        .hovered_log
        .and_then(|hover| lenses.get(hover.span).ok())
        .map(ChildOf::parent);
    for (card, outlined) in &cards {
        let want = lit == Some(card);
        if want && !outlined {
            commands
                .entity(card)
                .try_insert(Outline::new(px(2), px(2), palette::CANDLE));
        } else if !want && outlined {
            commands.entity(card).try_remove::<Outline>();
        }
    }
}

/// A card with no picture to draw: a token whose art is not in this build.
pub(super) fn blank(commands: &mut Commands, width: f32, height: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                flex_shrink: 0.0,
                border_radius: card_radius(width),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LIT),
            Pickable::IGNORE,
        ))
        .id()
}

#[cfg(test)]
mod tests;
