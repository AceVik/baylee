//! The hover preview: one entity behind an epoch counter, deliberately
//! outside the retained node tree.
//!
//! Rebuilding two hundred rows per pointer move would make the pool list
//! unusable, so the preview is built and dropped on its own.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

pub(crate) mod editions;

// ------------------------------------------------------------ hover preview

/// The hover preview's band: over the lobby's sheets and menus and over
/// the chat window and its pop-ups (`social::window::G_PANEL` to `+ 30`:
/// a card linked in the chat previews beside it).
pub const PREVIEW_Z: i32 = 940;

/// A centred import dialog can leave room on either side for the card.
#[derive(Component)]
pub(crate) struct ImportSheet;

/// A row that has a card behind it, and what that card looks like.
///
/// The URL is worked out when the row is spawned rather than when it is
/// hovered: the row already knows which printing it is showing, and a hover
/// that had to go looking would be doing it on the pointer's schedule.
#[derive(Component, Clone, PartialEq)]
pub struct HoverCard {
    /// The card's art, if there is a printing to fetch.
    pub url: Option<String>,
    /// The back face's art, for a card that is printed on both sides.
    ///
    /// `None` for a card with one picture, and that is the whole check: a URL
    /// for the back can be built for any printing and Scryfall answers 404 for
    /// the ones that have no back, so what decides is `has_back_image` on the
    /// pool row — read off the printing, never off the registry's compiled
    /// face count, which said yes to nine Adventures and two Splits (#115).
    pub back_url: Option<String>,
    /// How the printing is finished, so a foil previews as one.
    pub finish: FinishTreatment,
    /// The pool card's registry index, for its text face (#259). The face is
    /// built when the row is hovered, not for every row the list spawns.
    pub index: Option<u32>,
    /// Why no game takes the card, where none does: every picture drawn from
    /// this wears the red sign for it.
    pub waiting: Option<baylee_client_core::deckbuilder::Waiting>,
}

/// The card the pointer is over, and where the pointer was.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Hovered {
    /// What to draw, or `None` when the pointer is over nothing.
    card: Option<HoverCard>,
    source: Option<Entity>,
    /// Where to draw it, in logical pixels.
    at: Vec2,
    /// How wide it may be there, in the interface's own pixels.
    most: Option<f32>,
    /// Bumped whenever either changes, so the preview knows to redraw
    /// without comparing an image handle.
    epoch: u64,
    /// What the pointer is over now, which is not always what is previewed:
    /// on its way to a preview it crosses other rows (#289).
    under: Under,
    /// Where the pointer last was on the row being previewed: the corner of
    /// the way to its preview.
    apex: Option<Vec2>,
}

impl Hovered {
    /// Nothing is under the pointer any more: what was is gone, or covered.
    pub(in crate::lobby) fn leave(&mut self) {
        self.source = None;
        self.under = Under::Nothing;
        self.apex = None;
        if self.card.take().is_some() {
            self.epoch = self.epoch.wrapping_add(1);
        }
    }
}

#[cfg(test)]
impl Hovered {
    pub(in crate::lobby) fn card(&self) -> Option<&HoverCard> {
        self.card.as_ref()
    }
}

/// What the pointer is over, as the picking messages last said.
#[derive(Default, Clone, PartialEq)]
enum Under {
    /// Nothing that previews.
    #[default]
    Nothing,
    /// A row with a card behind it, and where the pointer came onto it.
    Row(Entity, HoverCard, Vec2),
    /// The preview itself.
    Preview,
}

/// The preview node itself.
#[derive(Component)]
pub(crate) struct CardPreview {
    canvas: Vec2,
    /// The epoch this node was drawn for.
    epoch: u64,
    /// Where it stands, in logical pixels.
    rect: Rect,
    /// Whether the pointer may go onto it (#289): a text face, whose rules
    /// text may run over and is scrolled by a wheel over it. A picture has
    /// nothing to scroll, and stays out of the pointer's way.
    takes_pointer: bool,
    /// 0.0 (just appeared / fully closed) to 1.0 (fully visible).
    appear: f32,
    /// Whether this preview is animating out after the pointer left.
    closing: bool,
}

/// The cards of an open pack and the room they stand in.
type Pack<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Has<super::drafting::Area>,
    ),
    Or<(With<super::drafting::Beside>, With<super::drafting::Area>)>,
>;

/// Whether something stands over the rows, so that none of them is meant. On
/// the House templates tab only the open template's sheet previews cards.
fn covered(state: &LobbyState) -> bool {
    let house_tab_without_preview = !matches!(state.lobby.screen(), Screen::Build)
        && state.reads(Chapter::Decks)
        && !state.echoes.opened
        && state.decks.tab == decks::DecksTab::House
        && state.lobby.library().page == Some(client_core::lobby::library::Page::House)
        && state.decks.preview.is_none();
    // A deck's history sheet previews its own diff rows; its scrim keeps the
    // pointer off whatever stands under it.
    state.confirmation.is_some()
        || state.echoes.confirmation.is_some()
        || state.lobby.builder().picker().is_some()
        || state
            .lobby
            .builder()
            .import_review()
            .is_some_and(|r| r.reading().is_some())
        || house_tab_without_preview
}

/// The card a chat link or a chosen card of the pack holds in the preview.
fn pinned(
    chat: Option<Res<crate::social::window::preview::Pinned>>,
    draft: Option<Res<super::drafting::Pinned>>,
    cards: &Query<&HoverCard>,
) -> Option<Under> {
    let (entity, at) = chat
        .and_then(|pin| pin.0)
        .or_else(|| draft.and_then(|pin| pin.0))?;
    let card = cards.get(entity).ok()?;
    Some(Under::Row(entity, card.clone(), at))
}

/// Tracks which row the pointer is over, and keeps a text face's preview
/// while the pointer travels onto it (#289).
///
/// The preview stands beside the pointer, so on the way to it the pointer
/// crosses the rows above or below its own. Those are passed over while the
/// pointer is inside the triangle between where it last was on its row and
/// the preview's near edge, the way a menu lets a pointer cut across to its
/// submenu: heading for the preview, it keeps the card; turning away, the
/// row under it takes over at once. Straight down a list is never inside
/// that triangle, so reading down the pool is as quick as it was.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn hovers(
    mut overs: MessageReader<PointerOver>,
    mut outs: MessageReader<PointerOut>,
    cards: Query<&HoverCard>,
    parents: Query<&ChildOf>,
    previews: Query<&CardPreview>,
    windows: Query<&Window>,
    mut hovered: ResMut<Hovered>,
    state: Res<LobbyState>,
    ui: Option<Res<UiScale>>,
    chat_pin: Option<Res<crate::social::window::preview::Pinned>>,
    chat_links: Query<(), With<crate::social::rows::ChatCardLink>>,
    draft_pin: Option<Res<super::drafting::Pinned>>,
    beside: Pack,
    hand: Option<Res<super::carry::Hand>>,
) {
    if covered(&state) || hand.is_some_and(|h| h.active) {
        overs.clear();
        outs.clear();
        hovered.leave();
        return;
    }
    let is_preview = |entity: Entity| lineage(entity, &parents).any(|e| previews.contains(e));
    let mut under = hovered.under.clone();
    if let Under::Row(entity, ..) = under
        && cards.get(entity).is_err()
    {
        under = Under::Nothing;
    }
    for out in outs.read() {
        let left = match &under {
            Under::Row(entity, ..) => lineage_card(out.entity, &cards, &parents)
                .is_some_and(|(found, _)| found == *entity),
            Under::Preview => is_preview(out.entity),
            Under::Nothing => false,
        };
        if left {
            under = Under::Nothing;
        }
    }
    for over in overs.read() {
        // A moving finger may be scrolling. Open the inspector or pinned
        // chat preview only after the release is recognised as a tap.
        if over.pointer.id.is_touch()
            && (matches!(state.lobby.screen(), Screen::Build)
                || state.room_setup_seat.is_some()
                || state.draft.fills(&state)
                || chat_links.contains(over.entity))
        {
            under = Under::Nothing;
            continue;
        }
        if is_preview(over.entity) {
            under = Under::Preview;
        } else if let Some((entity, card)) = lineage_card(over.entity, &cards, &parents) {
            under = Under::Row(entity, card.clone(), over.pointer.position);
        }
    }

    let cursor = windows.iter().next().and_then(Window::cursor_position);
    // The preview drawn for the card shown now, if the pointer may go to it.
    let reach = previews
        .iter()
        .find(|p| {
            !p.closing && p.takes_pointer && p.epoch == hovered.epoch && hovered.card.is_some()
        })
        .map(|p| {
            let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
            Rect::from_corners(p.rect.min * scale, p.rect.max * scale)
        })
        // On the way to it lie the other cards of a pack, each worth a look.
        .filter(|_| hovered.source.is_none_or(|row| !beside.contains(row)));
    let (mut next, mut source, mut at) = (hovered.card.clone(), hovered.source, hovered.at);
    let mut most = None;
    if source.is_some_and(|entity| cards.get(entity).is_err()) {
        next = None;
        source = None;
    }
    let pinned = pinned(chat_pin, draft_pin, &cards);
    match pinned.as_ref().unwrap_or(&under) {
        // On the preview, or back on its own row: the card stays.
        Under::Preview => {}
        Under::Row(entity, ..) if Some(*entity) == source => hovered.apex = cursor,
        _ if pinned.is_none() && travelling(hovered.apex, cursor, reach) => {}
        Under::Row(entity, card, entered) => {
            next = Some(card.clone());
            source = Some(*entity);
            at = *entered;
            hovered.apex = cursor.or(Some(*entered));
        }
        Under::Nothing => {
            next = None;
            source = None;
            hovered.apex = None;
        }
    }
    hovered.under = under;
    let moved = source != hovered.source;
    if let Some((node, place, _)) = source.and_then(|row| beside.get(row).ok())
        && let Some(window) = windows.iter().next()
    {
        let canvas = crate::hud::scale::space(window, ui.as_deref());
        (at, most) = beside_at(drawn(node, place), laid_out(&beside), canvas);
        at *= ui.as_deref().map_or(1.0, |ui| ui.0);
    }
    hovered.source = source;
    if next != hovered.card || moved {
        hovered.card = next;
        hovered.at = at;
        hovered.most = most;
        hovered.epoch = hovered.epoch.wrapping_add(1);
    }
}

/// Where a node is drawn, in the interface's own pixels.
pub(super) fn drawn(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor();
    Rect::from_center_size(place.translation * scale, node.size() * scale)
}

/// The pack's room, and where the last of its cards ends.
fn laid_out(beside: &Pack) -> Option<(Rect, f32)> {
    let drawn_as = |wanted: bool| {
        let nodes = beside.iter().filter(move |(.., area)| *area == wanted);
        nodes.map(|(node, place, _)| drawn(node, place))
    };
    let pack = drawn_as(true).next()?;
    Some((pack, last_edge(pack, drawn_as(false))))
}

/// Where the last of the cards in `pack` ends.
pub(in crate::lobby) fn last_edge(pack: Rect, cards: impl Iterator<Item = Rect>) -> f32 {
    cards
        .filter(|card| pack.contains(card.center()))
        .map(|card| card.max.x)
        .fold(pack.min.x, f32::max)
}

/// The point a preview is placed from, and how wide it may be there, so that
/// it leaves free what the player compares: a card of the `pack` (its
/// rectangle, and where its last card ends) is shown over the column beside
/// the pack, where there is one, and never over the page's head or its foot
/// with the button.
pub(in crate::lobby) fn beside_at(
    rect: Rect,
    pack: Option<(Rect, f32)>,
    canvas: Vec2,
) -> (Vec2, Option<f32>) {
    /// The foot of a page: its row of buttons and the air round it.
    const FOOT: f32 = 64.0;
    /// What `place` keeps between the point and the card, less the gap
    /// that is wanted beside a row.
    const REACH: f32 = 12.0;
    /// What `place` wants free at the right of a preview, and a pixel.
    const EDGE: f32 = 33.0;
    /// The air right of a preview that stands so, and left of it.
    const AIR: f32 = 9.0 + 6.0;
    /// How much of its size a preview may give for that column.
    const LEAST: f32 = 0.85;
    let shown = self::place(rect.center(), canvas).size();
    let highest = pack.map_or(0.0, |(pack, _)| pack.min.y) + shown.y / 2.0;
    if let Some((pack, last)) = pack
        && pack.contains(rect.center())
        && canvas.x - last - AIR >= shown.x * LEAST
    {
        let point = Vec2::new(canvas.x - shown.x - EDGE, highest);
        return (point, Some(canvas.x - last - AIR));
    }
    let right = rect.max.x - REACH;
    let x = if right + shown.x + 32.0 < canvas.x {
        right
    } else {
        rect.min.x + REACH
    };
    let lowest = (canvas.y - FOOT - shown.y / 2.0).max(shown.y / 2.0);
    (Vec2::new(x, rect.center().y.max(highest).min(lowest)), None)
}

/// [`place`], but no wider than `most`: its upper right corner stays.
pub(in crate::lobby) fn place_within(at: Vec2, most: Option<f32>, canvas: Vec2) -> Rect {
    let rect = place(at, canvas);
    let share = most.map_or(1.0, |most| (most / rect.width()).min(1.0));
    Rect::from_corners(
        Vec2::new(rect.max.x, rect.min.y),
        Vec2::new(
            rect.max.x - rect.width() * share,
            rect.min.y + rect.height() * share,
        ),
    )
}

/// Whether a pointer at `cursor` is on its way from `apex` to the preview
/// standing at `reach`: inside the triangle between the two (a few pixels
/// wider, for a hand that is not a ruler), or on the preview already.
fn travelling(apex: Option<Vec2>, cursor: Option<Vec2>, reach: Option<Rect>) -> bool {
    /// How much wider than the preview the triangle's far side is.
    const SLACK: f32 = 12.0;
    let (Some(apex), Some(cursor), Some(rect)) = (apex, cursor, reach) else {
        return false;
    };
    if rect.contains(cursor) {
        return true;
    }
    let edge = if rect.min.x >= apex.x {
        rect.min.x
    } else {
        rect.max.x
    };
    let top = Vec2::new(edge, rect.min.y - SLACK);
    let foot = Vec2::new(edge, rect.max.y + SLACK);
    // The same side of all three edges, by the sign of each cross product.
    let side = |a: Vec2, b: Vec2| (b - a).perp_dot(cursor - a);
    let signs = [side(apex, top), side(top, foot), side(foot, apex)];
    signs.iter().all(|s| *s >= 0.0) || signs.iter().all(|s| *s <= 0.0)
}

/// `entity` and every ancestor above it, nearest first.
fn lineage<'a>(entity: Entity, parents: &'a Query<&ChildOf>) -> impl Iterator<Item = Entity> + 'a {
    std::iter::successors(Some(entity), move |e| {
        parents.get(*e).ok().map(ChildOf::parent)
    })
}

/// Scrolls a preview's rules text under a wheel over the preview (#289):
/// the wheel scrolls what is under the pointer, and once the pointer is on
/// a text face's preview, that is its text.
pub(super) fn scroll_the_preview(
    mut wheels: MessageReader<PointerScroll>,
    parents: Query<&ChildOf>,
    previews: Query<(), With<CardPreview>>,
    mut boxes: Query<(Entity, &mut ScrollPosition, &ComputedNode), With<crate::face::FaceTextBox>>,
) {
    for wheel in wheels.read() {
        let Some(preview) = lineage(wheel.entity, &parents).find(|e| previews.contains(*e)) else {
            continue;
        };
        let travel = match wheel.unit {
            bevy::input::mouse::MouseScrollUnit::Line => wheel.y * super::scrolling::WHEEL_LINE,
            bevy::input::mouse::MouseScrollUnit::Pixel => wheel.y,
        };
        for (text_box, mut position, computed) in &mut boxes {
            if lineage(text_box, &parents).any(|e| e == preview) {
                position.y = crate::hud::scrolled(
                    position.y,
                    -travel,
                    computed.size().y,
                    computed.content_size().y,
                    computed.inverse_scale_factor(),
                );
            }
        }
    }
}

/// The nearest [`HoverCard`] at or above an entity.
fn lineage_card<'a>(
    entity: Entity,
    cards: &'a Query<&HoverCard>,
    parents: &Query<&ChildOf>,
) -> Option<(Entity, &'a HoverCard)> {
    let mut current = Some(entity);
    while let Some(e) = current {
        if let Ok(found) = cards.get(e) {
            return Some((e, found));
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    None
}

use baylee_client_core::card_face::CardFace;

/// What drawing a pool card as its text face reads (#259).
///
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Reading<'w, 's> {
    settings: Option<Res<'w, crate::settings::ClientSettings>>,
    state: Option<Res<'w, LobbyState>>,
    fonts: Option<Res<'w, UiFonts>>,
    font_assets: Option<Res<'w, Assets<Font>>>,
    /// What says already that the cards in decks are written first.
    soon: Query<'w, 's, (), With<crate::shellkit::waiting::Soon>>,
}

impl Reading<'_, '_> {
    /// The text face `card` previews as, and the fonts to set it in: where
    /// there is no picture to show, and where the player reads text rather
    /// than art (the setting the table reads too). Built here, on the hover,
    /// and not for every row the list spawns.
    fn face(&self, card: &HoverCard) -> Option<(CardFace, &UiFonts)> {
        let reads_text = self.settings.as_deref().is_some_and(|s| s.prefer_text_view);
        if card.url.is_some() && !reads_text {
            return None;
        }
        let builder = self.state.as_deref()?.lobby.builder();
        let pool = builder.pool();
        // The builder's pool once it has come; until then (a card linked in
        // the chat, say) the compiled one, which is the same rows.
        let row = match pool.iter().find(|c| Some(c.index) == card.index) {
            Some(row) => row.clone(),
            None => compiled_row(card.index?)?,
        };
        let mut face = crate::face::of_pool(&row);
        // The foot's Set · Artist (WP6), where the builder has been told about
        // the printing the row shows: its art's id is the URL's last part.
        face.credit = card.index.and_then(|index| {
            let id = card
                .url
                .as_deref()
                .and_then(|url| url.rsplit('/').next())
                .map_or("", |file| file.trim_end_matches(".jpg"));
            builder.printing_credit(index, id)
        });
        Some((face, self.fonts.as_deref()?))
    }

    /// Spawns a text face as the front side of the preview `frame`, in the
    /// printing's finish.
    fn spawn(
        &self,
        commands: &mut Commands,
        cards: &mut UiCards,
        frame: Entity,
        finish: FinishTreatment,
        (face, fonts): &(CardFace, &UiFonts),
        width: f32,
    ) {
        let lang = self.state.as_deref().map_or(Lang::En, |s| s.lobby.lang());
        let widths =
            crate::face::Widths::of(self.font_assets.as_deref().and_then(|a| a.get(&fonts.text)));
        crate::face::spawn_ui_card(
            commands, cards, frame, lang, face, fonts, &widths, finish, width,
        );
    }
}

/// Draws the hovered card beside the pointer.
///
/// Its own entity, spawned and despawned on its own: rebuilding the whole
/// builder on every hover would mean tearing down two hundred rows to show
/// one picture.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[allow(clippy::too_many_lines)] // one picture, top to bottom
pub(super) fn preview(
    mut commands: Commands,
    hovered: Res<Hovered>,
    mut existing: Query<(Entity, &mut CardPreview)>,
    windows: Query<&Window>,
    assets: Option<Res<AssetServer>>,
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    reading: Reading,
    import: Query<&ComputedNode, With<ImportSheet>>,
    ui: Option<Res<UiScale>>,
    (parting, heat): (
        Option<Res<super::shell::parting::Parting>>,
        Option<Res<super::home::light::Heat>>,
    ),
) {
    let canvas = windows
        .iter()
        .next()
        .map_or(Vec2::new(1280.0, 800.0), |win| {
            crate::hud::scale::space(win, ui.as_deref())
        });
    let current = existing
        .iter()
        .find(|(_, p)| !p.closing)
        .map(|(_, p)| (p.epoch, p.canvas));
    if hovered.card.is_some() && current == Some((hovered.epoch, canvas)) {
        return;
    }
    let (Some(card), Some(assets)) = (hovered.card.as_ref(), assets) else {
        for (entity, mut p) in &mut existing {
            if !p.closing {
                p.closing = true;
                p.takes_pointer = false;
                commands.entity(entity).try_insert(Pickable::IGNORE);
            }
        }
        return;
    };
    // The page this card is on is still coming up, and nobody pointed at it.
    if parting.is_some_and(|parting| parting.lies())
        || heat.is_some_and(|heat| heat.over_the_page().is_some())
    {
        return;
    }
    let text = reading.face(card);
    if text.is_none() && card.url.is_none() {
        for (entity, mut p) in &mut existing {
            if !p.closing {
                p.closing = true;
                p.takes_pointer = false;
                commands.entity(entity).try_insert(Pickable::IGNORE);
            }
        }
        return;
    }
    let warm = existing.iter().any(|(_, p)| !p.closing);
    for (entity, _) in &existing {
        commands.entity(entity).try_despawn();
    }
    let (Some(mut cache), Some(mut store)) = (ui_materials, material_assets) else {
        return;
    };
    let mut cards = UiCards {
        cache: &mut cache,
        assets: &mut store,
    };

    let at = hovered.at / ui.as_deref().map_or(1.0, |scale| scale.0);
    let mut rect = place_within(at, hovered.most, canvas);
    if let Ok(sheet) = import.single() {
        rect = beside_import(
            rect,
            at,
            canvas,
            sheet.size().x * sheet.inverse_scale_factor(),
        );
    }
    let (turning, rect, card_box) = standing(card, text.is_none(), rect, at, canvas);
    let (left, top, width, height) = (
        card_box.min.x,
        card_box.min.y,
        card_box.width(),
        card_box.height(),
    );
    let initial_appear: f32 = if warm { 0.68 } else { 0.0 };
    let initial_t = 1.0 - (1.0 - initial_appear).powi(3);
    let mut initial_transform = crate::flip::rest_transform(turning);
    initial_transform.scale *= 0.91 + 0.09 * initial_t;
    initial_transform.translation = Val2::px(0.0, (1.0 - initial_t) * 7.0);

    // The frame that turns: it holds the position and the scale, and each
    // face fills it. Two nodes rather than one swapped material, so the back
    // can carry the mirroring that cancels the parent's negative scale.
    let frame = commands
        .spawn((
            CardPreview {
                canvas,
                epoch: hovered.epoch,
                rect,
                takes_pointer: text.is_some(),
                appear: initial_appear,
                closing: false,
            },
            crate::flip::Flip {
                reading: turning,
                ..default()
            },
            initial_transform,
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(width),
                height: px(height),
                ..default()
            },
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.65 * initial_t),
                px(0),
                px(12),
                px(3),
                px(28),
            ),
            GlobalZIndex(PREVIEW_Z),
            // A picture is passed over by the pointer. A text face takes it
            // (#289), so its rules text can be scrolled; it stands beside
            // the pointer and never over the row it previews, so it never
            // eats the click that would add the card.
            if text.is_some() {
                Pickable::default()
            } else {
                Pickable::IGNORE
            },
        ))
        .id();

    if let Some(text) = &text {
        reading.spawn(&mut commands, &mut cards, frame, card.finish, text, width);
    }

    let mut face = |url: &str, side: crate::flip::Side| {
        let material = cards.preview(url, card.finish, assets.load(url.to_string()));
        let node = commands
            .spawn((
                MaterialNode(material),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                side,
                // Hidden until the turn passes the quarter, where the card is
                // edge-on and the swap cannot be seen.
                if side == crate::flip::Side::Back {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(frame).add_child(node);
    };
    if text.is_none()
        && let Some(url) = &card.url
    {
        face(url, crate::flip::Side::Front);
    }
    // A card read by rotating has no back to turn to: the owner's rule for a
    // card with two faces on its front.
    if turning.over {
        let back = card.back_url.clone().unwrap_or_else(|| {
            baylee_client_core::images::back_url(baylee_client_core::images::ArtSize::Normal)
        });
        face(&back, crate::flip::Side::Back);
    }
    if let (Some(why), Some(fonts)) = (card.waiting, reading.fonts.as_deref()) {
        let lang = reading
            .state
            .as_deref()
            .map_or(Lang::En, |state| state.lobby.lang());
        let soon = reading.soon.is_empty();
        let sign = crate::shellkit::waiting::on_preview(
            &mut commands,
            fonts,
            lang,
            why,
            text.is_none(),
            soon,
        );
        commands
            .entity(sign)
            .insert((crate::flip::Side::Front, Visibility::Inherited));
        commands.entity(frame).add_child(sign);
    }
}

/// Smoothly animates the card preview's entrance and exit (`appear: 0.0 <-> 1.0`).
pub(super) fn animate_preview(
    mut commands: Commands,
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut previews: Query<(
        Entity,
        &mut CardPreview,
        &crate::flip::Flip,
        &mut UiTransform,
        &mut BoxShadow,
    )>,
) {
    let dt = time.map_or(0.0, |t| t.delta_secs().min(0.05));
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, mut preview, flip, mut transform, mut shadow) in &mut previews {
        if preview.closing {
            if still || dt <= 0.0 {
                commands.entity(entity).try_despawn();
                continue;
            }
            preview.appear = (preview.appear - dt * 11.5).max(0.0);
            if preview.appear <= 0.01 {
                commands.entity(entity).try_despawn();
                continue;
            }
        } else if still || dt <= 0.0 {
            preview.appear = 1.0;
        } else if preview.appear < 1.0 {
            preview.appear = (preview.appear + dt * 9.5).min(1.0);
        }
        let t = 1.0 - (1.0 - preview.appear).powi(3);
        let (squeeze, _) = crate::flip::faces(flip.turn);
        let (base_scale, rotation) = crate::flip::pose(flip.reading, flip.turn, squeeze);
        transform.scale = base_scale * (0.91 + 0.09 * t);
        transform.rotation = rotation;
        transform.translation = Val2::px(0.0, (1.0 - t) * 7.0);
        if let Some(style) = shadow.0.first_mut() {
            style.color = Color::srgba(0.0, 0.0, 0.0, 0.65 * t);
        }
    }
}

/// How the hovered printing stands in the preview placed at `upright`: its
/// reading (owner, 13.10.2026: a split card or a battle lies across, a flip
/// or an Aftermath card rotates to its other half under shift; only a scan
/// is turned, `picture`), the preview's box — landscape for a card lying
/// across, beside the pointer — and the card's own, upright box inside it,
/// which is the frame's.
fn standing(
    card: &HoverCard,
    picture: bool,
    upright: Rect,
    at: Vec2,
    canvas: Vec2,
) -> (crate::flip::Reading, Rect, Rect) {
    let turning = match card.index {
        Some(index) if picture => crate::flip::Reading::of(
            baylee_cards::sides::quarter_turns(baylee_core::ids::CardIndex::new(index)),
            0,
            card.back_url.is_some(),
        ),
        _ => crate::flip::Reading::UPRIGHT,
    };
    if !turning.lies_across() {
        return (turning, upright, upright);
    }
    let rect = across(upright, at, canvas);
    let size = Vec2::new(rect.height(), rect.width());
    (turning, rect, Rect::from_center_size(rect.center(), size))
}

/// The preview's place `upright` turned into a landscape one for a card
/// lying across: as wide as the upright card is tall, on the same side of
/// the pointer, centred on the same height, inside the window.
fn across(upright: Rect, at: Vec2, canvas: Vec2) -> Rect {
    let (wide, tall) = (upright.height(), upright.width());
    let left = if upright.min.x >= at.x {
        upright.min.x
    } else {
        upright.max.x - wide
    };
    let left = left.clamp(8.0, (canvas.x - wide - 8.0).max(8.0));
    let top = (upright.center().y - tall / 2.0).clamp(8.0, (canvas.y - tall - 8.0).max(8.0));
    Rect::new(left, top, left + wide, top + tall)
}

/// Where the preview of a row the pointer came onto at `at` stands, in a
/// window of `canvas` logical pixels.
///
/// Big enough to read the art, small enough to leave the list visible;
/// beside the pointer, flipped to the other side when there is no room, and
/// clamped so a row near the bottom does not push it off screen.
fn place(at: Vec2, canvas: Vec2) -> Rect {
    let (w, h) = (canvas.x, canvas.y);
    let height = (h * 0.65).clamp(280.0, 520.0).min((h - 32.0).max(100.0));
    let width = height * baylee_client_core::layout::CARD_ASPECT;
    let left = if at.x + width + 32.0 < w {
        at.x + 24.0
    } else {
        (at.x - width - 24.0).max(8.0)
    };
    let left = left.min((w - width - 8.0).max(8.0));
    let top = (at.y - height / 2.0).clamp(8.0, (h - height - 8.0).max(8.0));
    Rect::new(left, top, left + width, top + height)
}

/// Use the nearest gutter if it fits a readable card. On smaller displays
/// keep the normal preview size and leave the pointer free to move.
fn beside_import(rect: Rect, at: Vec2, canvas: Vec2, sheet_width: f32) -> Rect {
    let gap = 10.;
    let gutter = (canvas.x - sheet_width) * 0.5;
    let width = (gutter - 2. * gap).min(rect.width());
    if sheet_width <= 0. || width < rect.width() * 0.85 {
        return rect;
    }
    let height = rect.height() * width / rect.width();
    let left = if at.x < canvas.x * 0.5 {
        gutter - gap - width
    } else {
        canvas.x - gutter + gap
    };
    Rect::from_center_size(
        Vec2::new(left + width * 0.5, rect.center().y),
        Vec2::new(width, height),
    )
}

/// Takes the preview down when the builder does.
pub(super) fn despawn_preview(mut commands: Commands, previews: Query<Entity, With<CardPreview>>) {
    for entity in previews {
        commands.entity(entity).try_despawn();
    }
}

/// This build's own row for `index`, as the builder's pool has it.
fn compiled_row(index: u32) -> Option<baylee_client_core::deckbuilder::PoolCard> {
    baylee_cards::pool::row_of(baylee_core::ids::CardIndex::new(index))
        .map(client_core::deckbuilder::PoolCard::from_registry)
}

/// Whether one of `cards` can still be written, so that a page may say that the
/// cards in decks come first.
pub(super) fn any_comes(cards: &[u32]) -> bool {
    let waiting = |card: &u32| compiled_row(*card)?.waiting()?.soon();
    cards.iter().any(|card| waiting(card).is_some())
}

/// What a card linked by its registry index previews (a chat link): the
/// compiled pool's printing, else its text face alone.
pub(crate) fn hover_of_index(index: u32) -> HoverCard {
    compiled_row(index).map_or(
        HoverCard {
            url: None,
            back_url: None,
            finish: FinishTreatment::Plain,
            index: Some(index),
            waiting: None,
        },
        |row| hover_of_card(&row),
    )
}

/// Reuse the builder's exact-print preview for frozen challenge/run rewards.
pub(crate) fn hover_of_print(index: u32, print: &baylee_core::deckrow::PrintChoice) -> HoverCard {
    compiled_row(index).map_or_else(|| hover_of_index(index), |row| hover_of_entry(&row, print))
}

/// The art a pool row previews: the printing the registry names.
pub(crate) fn hover_of_card(card: &baylee_client_core::deckbuilder::PoolCard) -> HoverCard {
    let entry = baylee_view::PrintEntry {
        scryfall_id: card.scryfall_id.clone(),
        lang: "en".to_string(),
        finish: baylee_view::Finish::Normal,
    };
    HoverCard {
        url: baylee_client_core::images::image_url(
            &entry,
            baylee_client_core::images::Face::Front,
            baylee_client_core::images::ArtSize::Normal,
        ),
        back_url: card
            .has_back_image
            .then(|| {
                baylee_client_core::images::image_url(
                    &entry,
                    baylee_client_core::images::Face::Back,
                    baylee_client_core::images::ArtSize::Normal,
                )
            })
            .flatten(),
        finish: FinishTreatment::Plain,
        index: Some(card.index),
        waiting: card.waiting(),
    }
}

/// The art a deck row previews: the printing that row actually names.
pub(crate) fn hover_of_entry(
    card: &baylee_client_core::deckbuilder::PoolCard,
    print: &baylee_core::deckrow::PrintChoice,
) -> HoverCard {
    let finish = print.finish_or_default();
    let entry = baylee_view::PrintEntry {
        // A row that named an exact printing previews that one; one that only
        // narrowed by set has no id to fetch with, so it falls back to the
        // art the pool row shows.
        scryfall_id: print
            .scryfall_id
            .clone()
            .unwrap_or_else(|| card.scryfall_id.clone()),
        lang: print.lang_or_default().to_string(),
        finish: match finish {
            Finish::Foil => baylee_view::Finish::Foil,
            Finish::Etched => baylee_view::Finish::Etched,
            Finish::Holographic => baylee_view::Finish::Holographic,
            Finish::Glitter => baylee_view::Finish::Glitter,
            Finish::Galaxy => baylee_view::Finish::Galaxy,
            Finish::Normal => baylee_view::Finish::Normal,
        },
    };
    HoverCard {
        url: baylee_client_core::images::image_url(
            &entry,
            baylee_client_core::images::Face::Front,
            baylee_client_core::images::ArtSize::Normal,
        ),
        back_url: card
            .has_back_image
            .then(|| {
                baylee_client_core::images::image_url(
                    &entry,
                    baylee_client_core::images::Face::Back,
                    baylee_client_core::images::ArtSize::Normal,
                )
            })
            .flatten(),
        finish: crate::buildui::treatment(finish),
        index: Some(card.index),
        waiting: card.waiting(),
    }
}

/// The starter deck's rows, in the `"N Card Name"` form `POST /decks` takes.
#[cfg(test)]
pub(super) fn starter_rows() -> Vec<String> {
    use baylee_core::acceptance::Zone;

    baylee_core::acceptance::parse_decks(&crate::host::acceptance_text())
        .unwrap_or_default()
        .into_iter()
        .filter(|row| row.deck == STARTER && row.zone == Zone::Main)
        .map(|row| format!("{} {}", row.count, row.name))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn import_gutters_keep_the_entire_review_visible_when_room_allows() {
        let canvas = Vec2::new(1728., 1000.);
        for at in [Vec2::new(420., 120.), Vec2::new(1200., 970.)] {
            let original = place(at, canvas);
            let fitted = beside_import(original, at, canvas, 960.);
            assert!(fitted.max.x < 384. || fitted.min.x > 1344.);
            assert!(fitted.min.x > 0. && fitted.max.x < canvas.x);
            assert!(fitted.min.y > 0. && fitted.max.y < canvas.y);
            assert_eq!(beside_import(original, at, canvas, 1500.), original);
        }
    }

    use super::*;
    use baylee_client_core::deckbuilder::PoolCard;

    fn pointer_event<E: crate::test_pointer::Aim>(entity: Entity, event: E, x: f32) -> E::Event {
        use bevy::picking::pointer::{Location, PointerId};
        crate::test_pointer::aim(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::Window(
                    bevy::window::WindowRef::Entity(Entity::PLACEHOLDER)
                        .normalize(None)
                        .unwrap(),
                ),
                position: Vec2::new(x, 100.0),
            },
            event,
            entity,
        )
    }

    #[test]
    fn a_chat_tap_holds_the_preview_until_dismissed_without_leaving_a_fake_hover() {
        use crate::social::window::preview::Pinned;
        let (mut app, _) = hover_app();
        let span = app
            .world_mut()
            .spawn(hover_of_card(&row(false, false)))
            .id();
        app.insert_resource(Pinned(Some((span, Vec2::new(240., 140.)))));
        app.update();
        assert_eq!(app.world().resource::<Hovered>().source, Some(span));
        app.world_mut().resource_mut::<Pinned>().0 = None;
        app.update();
        assert!(app.world().resource::<Hovered>().source.is_none());
    }

    #[test]
    fn identical_art_moves_to_the_new_row_and_ignores_unrelated_out_events() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<LobbyState>()
            .init_resource::<Hovered>()
            .add_message::<PointerOver>()
            .add_message::<PointerOut>()
            .add_systems(Update, hovers);
        let art = hover_of_card(&row(false, false));
        let first = app.world_mut().spawn(art.clone()).id();
        let second = app.world_mut().spawn(art).id();
        let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().write_message(pointer_event(
            first,
            crate::test_pointer::Over { hit: hit.clone() },
            100.0,
        ));
        app.update();
        let epoch = app.world().resource::<Hovered>().epoch;
        // A nested icon must still resolve to the row, however many layout wrappers it has.
        let mut leaf = second;
        for _ in 0..12 {
            let child = app.world_mut().spawn_empty().id();
            app.world_mut().entity_mut(leaf).add_child(child);
            leaf = child;
        }
        app.world_mut().write_message(pointer_event(
            leaf,
            crate::test_pointer::Over { hit: hit.clone() },
            600.0,
        ));
        app.update();
        let hovered = app.world().resource::<Hovered>();
        assert_eq!(hovered.source, Some(second));
        assert!(hovered.epoch > epoch);
        assert_eq!(hovered.at, Vec2::new(600.0, 100.0));
        app.world_mut().write_message(pointer_event(
            first,
            crate::test_pointer::Out { hit },
            100.0,
        ));
        app.update();
        assert_eq!(app.world().resource::<Hovered>().source, Some(second));
        assert!(app.world().resource::<Hovered>().card.is_some());
    }

    /// The builder's hover, with a window whose pointer the test moves.
    fn hover_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<LobbyState>()
            .init_resource::<Hovered>()
            .add_message::<PointerOver>()
            .add_message::<PointerOut>()
            .add_systems(Update, hovers);
        let window = app.world_mut().spawn(Window::default()).id();
        (app, window)
    }

    /// Moves the pointer to `at`, says it left `from` and came onto `onto`
    /// (either may be nothing), and runs a frame.
    fn step(
        app: &mut App,
        window: Entity,
        at: Vec2,
        from: Option<Entity>,
        onto: Option<Entity>,
    ) -> u64 {
        use bevy::picking::pointer::{Location, PointerId};
        let location = Location {
            target: bevy::camera::NormalizedRenderTarget::Window(
                bevy::window::WindowRef::Entity(window)
                    .normalize(None)
                    .unwrap(),
            ),
            position: at,
        };
        let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(at));
        if let Some(from) = from {
            app.world_mut().write_message(crate::test_pointer::aim(
                PointerId::Mouse,
                location.clone(),
                crate::test_pointer::Out { hit: hit.clone() },
                from,
            ));
        }
        if let Some(onto) = onto {
            app.world_mut().write_message(crate::test_pointer::aim(
                PointerId::Mouse,
                location,
                crate::test_pointer::Over { hit },
                onto,
            ));
        }
        app.update();
        app.world().resource::<Hovered>().epoch
    }

    /// Stands a preview for the card hovered now, as `preview` would.
    fn stand_preview(app: &mut App, rect: Rect, takes_pointer: bool) -> Entity {
        let epoch = app.world().resource::<Hovered>().epoch;
        app.world_mut()
            .spawn(CardPreview {
                canvas: Vec2::new(1280.0, 800.0),
                epoch,
                rect,
                takes_pointer,
                appear: 1.0,
                closing: false,
            })
            .id()
    }

    fn source(app: &App) -> Option<Entity> {
        app.world().resource::<Hovered>().source
    }

    /// #289: a text face's preview keeps its card while the pointer cuts
    /// across the rows between it and the preview, and on the preview; off
    /// the preview, onto nothing, it goes. The preview stands where it was
    /// drawn throughout: its card's epoch never moves.
    #[test]
    fn a_text_preview_keeps_its_card_while_the_pointer_travels_onto_it() {
        let (mut app, window) = hover_app();
        let art = hover_of_card(&row(false, false));
        let first = app.world_mut().spawn(art.clone()).id();
        let second = app.world_mut().spawn(art).id();
        let start = Vec2::new(100.0, 100.0);
        let epoch = step(&mut app, window, start, None, Some(first));
        assert_eq!(source(&app), Some(first));
        let preview = stand_preview(&mut app, Rect::new(124.0, -50.0, 424.0, 350.0), true);

        // Diagonally towards it, over the next row: still the first card.
        let crossing = Vec2::new(110.0, 130.0);
        assert_eq!(
            step(&mut app, window, crossing, Some(first), Some(second)),
            epoch
        );
        assert_eq!(source(&app), Some(first), "the row crossed on the way");
        // On the preview.
        let on = Vec2::new(150.0, 130.0);
        assert_eq!(
            step(&mut app, window, on, Some(second), Some(preview)),
            epoch
        );
        assert_eq!(source(&app), Some(first), "on the preview");
        // Off it, onto nothing and away from it: gone.
        step(
            &mut app,
            window,
            Vec2::new(500.0, 600.0),
            Some(preview),
            None,
        );
        assert_eq!(source(&app), None);
        assert!(app.world().resource::<Hovered>().card.is_none());
    }

    /// The other side of the same rule: straight down the list is never on
    /// the way to the preview, so the next row takes over at once; and a
    /// pointer that turns away while over a crossed row lands on that row.
    #[test]
    fn a_pointer_that_is_not_heading_for_the_preview_moves_on_at_once() {
        let (mut app, window) = hover_app();
        let art = hover_of_card(&row(false, false));
        let first = app.world_mut().spawn(art.clone()).id();
        let second = app.world_mut().spawn(art).id();
        step(&mut app, window, Vec2::new(100.0, 100.0), None, Some(first));
        stand_preview(&mut app, Rect::new(124.0, -50.0, 424.0, 350.0), true);
        step(
            &mut app,
            window,
            Vec2::new(100.0, 130.0),
            Some(first),
            Some(second),
        );
        assert_eq!(source(&app), Some(second), "straight down");

        let (mut app, window) = hover_app();
        let art = hover_of_card(&row(false, false));
        let first = app.world_mut().spawn(art.clone()).id();
        let second = app.world_mut().spawn(art).id();
        step(&mut app, window, Vec2::new(100.0, 100.0), None, Some(first));
        stand_preview(&mut app, Rect::new(124.0, -50.0, 424.0, 350.0), true);
        step(
            &mut app,
            window,
            Vec2::new(110.0, 130.0),
            Some(first),
            Some(second),
        );
        assert_eq!(source(&app), Some(first), "heading for it");
        // Turned back left, still over the crossed row: no new message, and
        // the row under the pointer takes over.
        step(&mut app, window, Vec2::new(80.0, 132.0), None, None);
        assert_eq!(source(&app), Some(second), "turned away");
    }

    /// A picture's preview takes no pointer, so nothing is kept for it.
    #[test]
    fn a_picture_preview_keeps_nothing_on_the_way() {
        let (mut app, window) = hover_app();
        let art = hover_of_card(&row(false, false));
        let first = app.world_mut().spawn(art.clone()).id();
        let second = app.world_mut().spawn(art).id();
        step(&mut app, window, Vec2::new(100.0, 100.0), None, Some(first));
        stand_preview(&mut app, Rect::new(124.0, -50.0, 424.0, 350.0), false);
        step(
            &mut app,
            window,
            Vec2::new(110.0, 130.0),
            Some(first),
            Some(second),
        );
        assert_eq!(source(&app), Some(second));
    }

    /// A wheel over the preview scrolls its own rules text (#289), and no
    /// other text box.
    #[test]
    fn a_wheel_over_a_preview_scrolls_its_text() {
        use bevy::picking::pointer::{Location, PointerId};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<PointerScroll>()
            .add_systems(Update, scroll_the_preview);
        let text_box = || {
            (
                crate::face::FaceTextBox,
                ScrollPosition::default(),
                ComputedNode {
                    size: Vec2::new(200.0, 100.0),
                    content_size: Vec2::new(200.0, 400.0),
                    ..default()
                },
            )
        };
        let preview = app
            .world_mut()
            .spawn(CardPreview {
                canvas: Vec2::ZERO,
                epoch: 0,
                rect: Rect::default(),
                takes_pointer: true,
                appear: 1.0,
                closing: false,
            })
            .id();
        let face = app.world_mut().spawn(ChildOf(preview)).id();
        let inside = app.world_mut().spawn((text_box(), ChildOf(face))).id();
        let elsewhere = app.world_mut().spawn(text_box()).id();
        let window = app.world_mut().spawn(Window::default()).id();
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::Window(
                    bevy::window::WindowRef::Entity(window)
                        .normalize(None)
                        .unwrap(),
                ),
                position: Vec2::ZERO,
            },
            crate::test_pointer::Scroll {
                unit: bevy::input::mouse::MouseScrollUnit::Line,
                x: 0.0,
                y: -1.0,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                phase: bevy::input::touch::TouchPhase::Moved,
            },
            preview,
        ));
        app.update();
        let at = |e: Entity| app.world().get::<ScrollPosition>(e).unwrap().y;
        assert!(at(inside) > 0.0, "the preview's text moved");
        assert!(at(elsewhere).abs() < f32::EPSILON, "and nothing else");
    }

    #[test]
    fn resizing_the_window_repositions_a_stationary_preview() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<CardUiMaterial>()
            .init_resource::<UiCardMaterials>()
            .insert_resource(Hovered {
                card: Some(hover_of_card(&row(false, false))),
                at: Vec2::new(1100.0, 600.0),
                ..default()
            })
            .add_systems(Update, preview);
        let window = app.world_mut().spawn(Window::default()).id();
        app.update();
        let first = app
            .world_mut()
            .query_filtered::<Entity, With<CardPreview>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(640.0, 480.0);
        app.update();
        assert!(app.world().get_entity(first).is_err());
        let (_, node) = app
            .world_mut()
            .query::<(&CardPreview, &Node)>()
            .single(app.world())
            .unwrap();
        let (Val::Px(left), Val::Px(width)) = (node.left, node.width) else {
            panic!("pixel placement")
        };
        assert!(left + width <= 640.0);
    }

    /// The page under the preview says it, or the preview does.
    #[test]
    fn a_screen_says_once_that_a_card_comes() {
        use baylee_client_core::deckbuilder::{Never, Waiting};
        let said = |why: Waiting, page: bool| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Image>()
                .init_asset::<CardUiMaterial>()
                .init_resource::<UiCardMaterials>()
                .insert_resource(UiFonts::default())
                .insert_resource(Hovered {
                    card: Some(HoverCard {
                        waiting: Some(why),
                        ..hover_of_card(&row(false, false))
                    }),
                    at: Vec2::new(100.0, 300.0),
                    ..default()
                })
                .add_systems(Update, preview);
            if page {
                app.world_mut().spawn(crate::shellkit::waiting::Soon);
            }
            app.update();
            let soon = baylee_client_core::i18n::Phrase::CardSoon.text(Lang::En);
            let mut texts = app.world_mut().query::<&Text>();
            texts
                .iter(app.world())
                .filter(|text| text.0 == soon)
                .count()
        };
        assert_eq!(said(Waiting::Yet, false), 1);
        assert_eq!(said(Waiting::InPart, false), 1);
        assert_eq!(said(Waiting::Yet, true), 0, "the page says it");
        assert_eq!(said(Waiting::Never(Never::Dexterity), false), 0);
    }

    /// A pool row the registry compiles a face for: a one-mana green
    /// creature with rules text.
    fn birds() -> PoolCard {
        PoolCard {
            index: baylee_cards::decks::by_name("Birds of Paradise")
                .expect("in the pool")
                .get(),
            name: "Birds of Paradise".to_string(),
            english_name: "Birds of Paradise".to_string(),
            colors: "G".to_string(),
            ..row(false, false)
        }
    }

    /// What the preview draws for `card` over a pool holding [`birds`]:
    /// whether a rules text box stands in it, and each front side's
    /// material, with whether it carries a picture.
    fn drawn(card: HoverCard, reads_text: bool) -> (bool, Vec<(bool, crate::cardmat::CardParams)>) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_asset::<CardUiMaterial>()
            .init_resource::<UiCardMaterials>()
            .init_resource::<LobbyState>()
            .insert_resource(crate::settings::ClientSettings {
                prefer_text_view: reads_text,
                ..default()
            })
            .insert_resource(UiFonts {
                text: Handle::default(),
                medium: Handle::default(),
                bold: Handle::default(),
                italic: Handle::default(),
                medium_italic: Handle::default(),
                serif: Handle::default(),
                serif_italic: Handle::default(),
                icons: Handle::default(),
                mana: Handle::default(),
                signs: Handle::default(),
            })
            .insert_resource(Hovered {
                card: Some(card),
                at: Vec2::new(100.0, 300.0),
                ..default()
            })
            .add_systems(Update, preview);
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .builder_mut()
            .set_pool(vec![birds()], true);
        app.world_mut().spawn(Window::default());
        app.update();
        let world = app.world_mut();
        let text_box = world
            .query_filtered::<(), With<crate::face::FaceTextBox>>()
            .iter(world)
            .count()
            > 0;
        // A text face takes the pointer (#289), and a picture never does.
        let (preview, pickable) = world
            .query::<(&CardPreview, &Pickable)>()
            .single(world)
            .expect("one preview");
        assert_eq!(preview.takes_pointer, text_box);
        assert_eq!(pickable.should_block_lower, text_box);
        assert_eq!(pickable.is_hoverable, text_box);
        let fronts: Vec<_> = world
            .query::<(&crate::flip::Side, &MaterialNode<CardUiMaterial>)>()
            .iter(world)
            .filter(|(side, _)| **side == crate::flip::Side::Front)
            .map(|(_, node)| node.0.clone())
            .collect();
        let materials = world.resource::<Assets<CardUiMaterial>>();
        let fronts = fronts
            .iter()
            .map(|handle| {
                let material = materials.get(handle).expect("a material");
                (material.art.is_some(), material.params)
            })
            .collect();
        (text_box, fronts)
    }

    /// A card with no printing to fetch previews as its text face, where it
    /// used to preview as nothing at all (#259).
    #[test]
    fn a_card_with_no_picture_previews_as_its_text_face() {
        let card = HoverCard {
            url: None,
            ..hover_of_card(&birds())
        };
        let (text, fronts) = drawn(card, false);
        assert!(text, "the rules text stands in the face");
        let [(art, params)] = fronts[..] else {
            panic!("one front, not {}", fronts.len())
        };
        assert!(!art, "no picture under the face");
        assert_ne!(params.face, 0, "drawn as a text face, not a flat tint");
    }

    /// The table's preference reaches the builder, both ways: a player who
    /// reads text sees the text face where there is a picture, and nothing
    /// under it; one who does not sees the picture and no text.
    #[test]
    fn a_player_who_reads_text_previews_the_text_face_over_the_picture() {
        let (text, fronts) = drawn(hover_of_card(&birds()), true);
        assert!(text, "the text face is drawn");
        assert!(
            fronts.iter().all(|(art, _)| !art),
            "and the picture is not drawn under it"
        );
        let (text, fronts) = drawn(hover_of_card(&birds()), false);
        assert!(!text, "the picture alone");
        assert!(matches!(fronts[..], [(true, _)]), "{} fronts", fronts.len());
    }

    /// A foil printing read as text is still a foil.
    #[test]
    fn a_text_face_keeps_the_printing_s_finish() {
        let card = HoverCard {
            finish: FinishTreatment::Foil,
            ..hover_of_card(&birds())
        };
        let (_, fronts) = drawn(card, true);
        let [(_, params)] = fronts[..] else {
            panic!("one front, not {}", fronts.len())
        };
        assert_ne!(params.face, 0);
        assert_eq!(
            params.finish,
            crate::cardmat::finish_code(FinishTreatment::Foil)
        );
    }

    /// A pool row with one printing id and whichever sides flags a test wants.
    fn row(has_back_image: bool, double_faced: bool) -> PoolCard {
        PoolCard {
            // A well-formed Scryfall id, or `image_url` refuses before the
            // question this test is asking is ever reached.
            scryfall_id: "2f40613b-1bde-4939-86ad-6bd40f9db0d6".to_string(),
            has_back_image,
            double_faced,
            ..PoolCard::default()
        }
    }

    /// The preview offers a back only for a card that has one.
    ///
    /// Both directions, because the front URL is built either way and a
    /// preview that offered a flip on everything would look identical here
    /// to one that offered it on nothing.
    #[test]
    fn only_a_card_with_a_second_picture_is_offered_a_back() {
        assert!(
            hover_of_card(&row(true, true)).back_url.is_some(),
            "a double-faced card has a back to preview"
        );
        assert!(
            hover_of_card(&row(false, false)).back_url.is_none(),
            "an ordinary card has none"
        );
        assert!(
            hover_of_card(&row(true, true)).url.is_some(),
            "the front is built either way, so the back is what this measures"
        );
    }

    /// The **rules** answer does not reach this preview, and must not.
    ///
    /// A meld card is double-faced under CR 712.1 and Scryfall serves no
    /// second picture for it, so a preview keyed on `double_faced` would
    /// build a URL that answers 404 — which is exactly the failure #115 was
    /// about, one field standing in for two questions. Injected from the
    /// other side too: a printing with a back that the rules do not call
    /// double-faced still gets its back, because what the preview needs is a
    /// picture and not a classification.
    #[test]
    fn the_preview_asks_for_a_picture_and_not_for_a_classification() {
        assert!(
            hover_of_card(&row(false, true)).back_url.is_none(),
            "a meld card is double-faced with nothing at the back shelf"
        );
        assert!(
            hover_of_card(&row(true, false)).back_url.is_some(),
            "a printing with a second picture has one whatever it is called"
        );
    }
}
