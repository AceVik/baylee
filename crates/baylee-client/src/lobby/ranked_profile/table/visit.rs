//! All non-table controls bring the same small set of public facts.
use super::{Book, Medal, Record, UiFonts, draw, face, model};
use crate::shellkit::avatar;
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;

#[derive(Component, Default, Clone, PartialEq)]
#[require(bevy::picking::hover::PickingInteraction)]
pub(crate) struct Preview {
    pub(crate) key: Option<String>,
    pub(crate) name: String,
    pub(crate) deck: String,
    pub(crate) format: String,
    pub(crate) commanders: Vec<String>,
    pub(crate) note: Option<String>,
    pub(crate) place: Option<usize>,
    pub(crate) total: Option<usize>,
    pub(crate) medals: Vec<Medal>,
    pub(in crate::lobby) record: Option<Record>,
    pub(crate) detail: Option<String>,
    pub(crate) streak: Option<usize>,
    pub(crate) against: Option<[usize; 2]>,
    pub(crate) friend: bool,
    pub(crate) published: Option<Published>,
    pub(crate) identity: String,
    pub(crate) printings: Vec<String>,
    pub(crate) fallback: Option<String>,
    pub(crate) social: bool,
    pub(crate) local_record: Option<String>,
    pub(crate) presence: Option<String>,
    pub(crate) actions: Vec<crate::social::card::Action>,
    pub(crate) room: Option<(String, u32)>,
}

/// A published cover and the best past finish can arrive together.
/// Neither a current deck rating nor its name identifies a printing.
#[derive(Clone, PartialEq)]
pub(crate) struct Published {
    pub(crate) cover: Option<baylee_client_core::lobby::shelf::DeckArt>,
    pub(crate) previous: Option<baylee_account::ranked::Rank>,
}

impl Preview {
    pub(super) fn info(&self, book: Option<&Book>) -> Record {
        self.record.unwrap_or_else(|| {
            Record::from_profile(
                self.key.as_deref().and_then(|k| book?.arrival_profile(k)),
                None,
                None,
            )
        })
    }
    pub(super) fn has_deck(&self) -> bool {
        !self.deck.is_empty()
            || !self.commanders.is_empty()
            || !self.identity.is_empty()
            || self.record.is_some_and(|r| r.deck.is_some())
            || (!self.social && !self.format.is_empty())
            || (self.room.is_some() && !self.format.is_empty())
    }
    pub(crate) fn width(&self) -> f32 {
        if self.has_deck() {
            face::WIDTH
        } else {
            face::NARROW
        }
    }
    pub(crate) fn foot(&self) -> f32 {
        if self.social
            && !self.has_deck()
            && self.info(None) == Record::default()
            && self.medals.is_empty()
        {
            127.
        } else {
            face::FOOT
        }
    }
    pub(super) fn arrange(
        &self,
        commands: &mut Commands,
        row: face::NameRow,
        book: Option<&Book>,
        scale: f32,
    ) {
        let player = self
            .key
            .as_deref()
            .and_then(|key| book?.arrival_profile(key));
        let info = self
            .record
            .unwrap_or_else(|| Record::from_profile(player, None, None));
        let deck = info.deck.is_some()
            || !self.deck.is_empty()
            || !self.format.is_empty()
            || !self.commanders.is_empty();
        let rank = info.player.is_some()
            || info.award.is_some()
            || !self.medals.is_empty()
            || self.streak.is_some();
        row.arrange(
            commands,
            scale,
            deck,
            rank || self.social || info.deck.is_some(),
        );
    }
    pub(crate) fn selected(&mut self, deck: &baylee_client_core::lobby::DeckSummary) {
        self.identity.clone_from(&deck.identity);
        self.commanders.clone_from(&deck.commanders);
        self.printings = deck
            .leaders
            .iter()
            .take(2)
            .map(|p| p.scryfall_id.clone())
            .collect();
        self.published = deck.art().map(|cover| Published {
            cover: Some(cover),
            previous: None,
        });
    }
    pub(super) fn complete(
        &mut self,
        book: &Book,
        state: Option<&crate::lobby::LobbyState>,
        host: Option<&crate::social::SocialHost>,
    ) {
        use baylee_client_core::{replay::library::Outcome, social::card::Relation};
        let board = self.place.is_some();
        super::covers::apply(self, book);
        let Some(key) = self.key.as_deref() else {
            return;
        };
        if let Some(machine) = host.and_then(crate::social::SocialHost::machine) {
            self.friend = matches!(
                machine.person_card(key, false).relation,
                Relation::Friend { .. }
            );
        }
        if let Some(profile) = book.arrival_profile(key) {
            let format = board.then_some(()).and_then(|()| {
                profile
                    .formats
                    .iter()
                    .find(|s| s.format.as_str() == self.format)
                    .map(|s| s.format)
            });
            let known = Record::from_profile(Some(profile), format, None);
            if let Some(record) = &mut self.record {
                if self.room.is_some() || self.place.is_some() {
                    record.player = record.player.or(known.player);
                    record.award = record.award.or(known.award);
                }
            } else {
                self.record = Some(known);
            }
            if let Some(awards) = book.card_awards(key) {
                self.medals.clone_from(&awards.medals);
            }
            self.streak = book
                .known
                .get(key)
                .and_then(|e| e.streak)
                .or_else(|| book.games.streak(key));
            self.place = self
                .place
                .or_else(|| self.record?.player?.rank.champion_place.map(usize::from));
        }
        let Some(state) = state else { return };
        let mut tally = [0, 0];
        for entry in state.replays.library.entries() {
            if entry.players.len() != 2
                || !entry.players.iter().any(|p| p.you)
                || !entry
                    .players
                    .iter()
                    .any(|p| !p.you && !p.former && p.name == key)
            {
                continue;
            }
            match entry.result {
                Outcome::Lost => tally[0] += 1,
                Outcome::Won => tally[1] += 1,
                _ => {}
            }
        }
        self.against = (tally != [0, 0]).then_some(tally);
    }

    pub(crate) fn person(name: String, guest: bool) -> Self {
        Self {
            key: (!guest && model::valid_handle(&name)).then(|| name.clone()),
            name,
            ..default()
        }
    }

    pub(crate) fn standing(
        row: &baylee_account::ranked::Row,
        position: usize,
        total: Option<usize>,
        lang: Lang,
    ) -> Self {
        use baylee_account::ranked::{PreviewSource, Track};
        let handle = row
            .name
            .as_ref()
            .zip(row.tag)
            .map(|(name, tag)| format!("{name}#{tag:04x}"));
        let name = handle
            .clone()
            .or_else(|| row.name.clone())
            .unwrap_or_else(|| super::Phrase::RankedUnnamed.text(lang).into());
        let key = Some(handle.unwrap_or_else(|| model::account_key(row.account)));
        let standing = &row.standing;
        let mut info = Record::default();
        match standing.track {
            Track::Player => info.player = Some(standing.into()),
            Track::Deck => {
                info.deck = Some(standing.into());
                info.deck_id = standing.deck;
                info.source = Some(PreviewSource::Recorded);
                info.season = (standing.games > 0).then_some([
                    standing.wins,
                    standing.losses,
                    standing.draws,
                ]);
            }
        }
        Self {
            name,
            key,
            record: Some(info),
            social: true,
            place: Some(position),
            total,
            format: standing.format.as_str().to_owned(),
            detail: row
                .ai
                .as_ref()
                .map(|ai| baylee_client_core::aiplayers::spoken(ai, lang)),
            ..default()
        }
    }
}

#[derive(Component)]
pub(in crate::lobby::ranked_profile) struct Visiting {
    source: Entity,
    revision: (u64, u64),
    frame: draw::Frame,
    content: Entity,
    target: Vec2,
    card: Preview,
    scale: f32,
}

#[derive(Component)]
pub(in crate::lobby::ranked_profile) struct Opening {
    offset: Vec2,
    progress: f32,
    old: Option<Entity>,
    new: Entity,
}

fn fade(
    commands: &mut Commands,
    entity: Entity,
    alpha: f32,
    children: &Query<&Children>,
    inks: &mut Query<(&mut TextColor, Option<&face::OriginalInk>)>,
) {
    face::fade_ink(commands, entity, alpha, children, inks);
}

pub(in crate::lobby::ranked_profile) fn rise(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut cards: Query<(Entity, &mut UiTransform, &mut Opening)>,
    children: Query<&Children>,
    mut inks: Query<(&mut TextColor, Option<&face::OriginalInk>)>,
) {
    for (entity, mut transform, mut opening) in &mut cards {
        let span = if opening.old.is_some() { 0.09 } else { 0.12 };
        let t = baylee_client_kit::motion::step(
            opening.progress,
            span,
            time.delta_secs(),
            prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        );
        opening.progress = t;
        let amount = t * t * (3. - 2. * t);
        let offset = opening.offset * (1. - amount);
        transform.translation = Val2::px(offset.x, offset.y);
        if let Some(old) = opening.old {
            fade(&mut commands, old, 1. - amount, &children, &mut inks);
            if t >= 1. {
                commands.entity(old).try_despawn();
            }
        }
        fade(&mut commands, opening.new, amount, &children, &mut inks);
        if t >= 1. {
            commands.entity(entity).remove::<Opening>();
        }
    }
}

fn words(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    card: &Preview,
    lang: Lang,
    book: Option<&Book>,
    scale: f32,
) -> Entity {
    let layer = face::layer(commands, root, scale);
    draw::content(commands, layer, fonts, lang, scale, card, book);
    let disc = avatar::disc(commands, fonts, &card.name, 72. * scale);
    if let Some(art) = card
        .record
        .and_then(|r| r.decoration().player)
        .filter(|a| a.is_placed())
    {
        commands.entity(disc).insert(super::super::BoardPortrait);
        commands.queue(move |world: &mut World| {
            if let Some(plate) = world.get::<avatar::Avatar>(disc).map(|d| d.plate) {
                world
                    .entity_mut(plate)
                    .insert(UiTransform::from_scale(Vec2::splat(art.portrait_scale())));
            }
        });
        commands.spawn((
            art,
            face::area(0., 0., 72., 72., scale),
            ZIndex(1),
            Pickable::IGNORE,
            ChildOf(disc),
        ));
    }
    if card.key.is_none() {
        commands.entity(disc).insert(super::super::Guest);
    }
    let ai = card
        .key
        .as_deref()
        .and_then(|key| book?.arrival_profile(key)?.ai.as_ref());
    let detail = card
        .detail
        .clone()
        .or_else(|| ai.map(|ai| baylee_client_core::aiplayers::spoken(ai, lang)));
    let row = face::identity(commands, layer, fonts, disc, &card.name, detail, scale);
    card.arrange(commands, row, book, scale);
    if card.social {
        crate::social::card::actions(commands, layer, fonts, card, lang, scale);
    } else if let Some(key) = &card.key {
        face::book(commands, layer, fonts, key.clone(), lang, scale, true);
    }
    layer
}

#[cfg(feature = "dev-control")]
pub(crate) fn show(
    commands: &mut Commands,
    fonts: &UiFonts,
    card: &Preview,
    lang: Lang,
    book: Option<&Book>,
    scale: f32,
    pinned: bool,
) -> Entity {
    let root = commands
        .spawn((face::paper(scale, pinned), GlobalZIndex(1199)))
        .id();
    let frame = draw::Frame::new(commands, root);
    frame.dress(commands, scale, card, card.info(book));
    words(commands, root, fonts, card, lang, book, scale);
    let width = card.width();
    let height = card.foot() + 44.;
    let social = card.social;
    commands
        .entity(root)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = px(width * scale);
            if social {
                n.padding = UiRect::ZERO;
            }
            if !pinned {
                n.min_height = px(height * scale);
            }
        });
    root
}

#[derive(Resource, Default)]
pub(in crate::lobby::ranked_profile) struct Rest {
    pub(in crate::lobby::ranked_profile) over: Option<Entity>,
    since: f32,
    left: f32,
    corridor: Option<Rect>,
}

impl Rest {
    fn track(&mut self, now: f32, source: Option<Entity>, open: bool, within: bool, hide: bool) {
        if hide {
            self.over = None;
        } else if let Some(source) = source {
            if self.over != Some(source) {
                self.since = now;
                self.over = Some(source);
            }
            self.left = now;
        } else if within {
            self.left = now;
        } else if !open || now - self.left >= 0.16 {
            self.over = None;
        }
    }
}

#[derive(Clone, Copy)]
struct Site {
    owner: Rect,
    parent: Option<(Rect, bool)>,
    canvas: Vec2,
    source: Entity,
    revision: (u64, u64),
}

impl Site {
    fn target(self, card: &Preview) -> Option<(Vec2, f32)> {
        let size = Vec2::new(card.width(), card.foot() + 44.);
        position(self.owner, self.parent, size, self.canvas)
    }

    fn unchanged(self, old: &Visiting, context: &Context) -> bool {
        old.source == self.source
            && old.revision == self.revision
            && !context.2.as_ref().is_some_and(Res::is_changed)
            && !context.0.as_ref().is_some_and(Res::is_changed)
            && self.target(&old.card) == Some((old.target, old.scale))
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::lobby::ranked_profile) fn inspect(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    time: Res<Time>,
    context: Context,
    settings: Res<crate::settings::ClientSettings>,
    book: Res<Book>,
    page: Res<super::super::Page>,
    subjects: Query<(
        Entity,
        Ref<Preview>,
        &bevy::picking::hover::PickingInteraction,
    )>,
    papers: Query<
        &bevy::picking::hover::PickingInteraction,
        Or<(With<face::Paper>, With<face::BookLink>)>,
    >,
    opened: Query<(Entity, &Visiting, &UiTransform, Option<&Opening>)>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    mut rest: ResMut<Rest>,
    (focus, ring, touches): (
        Option<Res<bevy::input_focus::InputFocus>>,
        Option<Res<bevy::input_focus::InputFocusVisible>>,
        Option<Res<Touches>>,
    ),
    hover: Option<Res<bevy::picking::hover::HoverMap>>,
    (parents, panels, children, geometry): (
        Query<&ChildOf>,
        Query<
            (
                &ComputedNode,
                &UiGlobalTransform,
                Has<crate::social::drawer::Drawer>,
            ),
            Or<(
                With<crate::social::drawer::Drawer>,
                With<crate::social::window::ChatSurface>,
                With<crate::social::window::LobbyChat>,
            )>,
        >,
        Query<&Children>,
        Query<(&ComputedNode, &UiGlobalTransform)>,
    ),
) {
    use bevy::picking::hover::PickingInteraction;
    let now = time.elapsed_secs();
    let keyed = focus
        .as_ref()
        .filter(|_| ring.as_ref().is_some_and(|r| r.0))
        .and_then(|f| f.get());
    let hits = hover
        .as_ref()
        .and_then(|map| map.get(&bevy::picking::pointer::PointerId::Mouse));
    let ancestors = || {
        hits.into_iter()
            .flat_map(|hits| hits.keys())
            .flat_map(|&hit| std::iter::once(hit).chain(parents.iter_ancestors(hit)))
    };
    let pointer = ancestors().find(|&e| subjects.contains(e));
    let current = opened.iter().next();
    let Ok(window) = windows.single() else { return };
    let ui_scale = ui.as_ref().map_or(1., |u| u.0);
    let source = pointer.or(keyed).or_else(|| {
        subjects
            .iter()
            .find(|(_, _, i, ..)| **i == PickingInteraction::Hovered)
            .map(|s| s.0)
    });
    let within = current.is_some_and(|(root, ..)| ancestors().any(|e| e == root))
        || papers.iter().any(|i| *i != PickingInteraction::None)
        || window
            .cursor_position()
            .zip(rest.corridor)
            .is_some_and(|(pos, rect)| rect.contains(pos / ui_scale));
    rest.track(
        now,
        source.filter(|s| subjects.contains(*s)),
        current.is_some(),
        within,
        page.visible() || touches.is_some_and(|t| t.iter().next().is_some()),
    );
    let Some(source) = rest.over else {
        if let Some((entity, ..)) = current {
            commands.entity(entity).despawn();
        }
        rest.corridor = None;
        return;
    };
    if current.is_none() && now - rest.since < 0.32 {
        return;
    }
    let Ok((_, preview, _)) = subjects.get(source) else {
        return;
    };
    // Inline message names are TextSpans. Their enclosing line owns the layout.
    let Some((node, at)) = std::iter::once(source)
        .chain(parents.iter_ancestors(source))
        .find_map(|e| geometry.get(e).ok())
    else {
        return;
    };
    let canvas = crate::hud::scale::space(window, ui.as_deref());
    let owner = bounds(node, at);
    let revision = revisions(&book, &context);
    let parent = parents
        .iter_ancestors(source)
        .filter_map(|e| panels.get(e).ok())
        .map(|(n, t, drawer)| (bounds(n, t), drawer))
        .max_by(|a, b| a.0.width().total_cmp(&b.0.width()));
    let site = Site {
        owner,
        parent,
        canvas,
        source,
        revision,
    };
    if !preview.is_changed()
        && !settings.is_changed()
        && current.is_some_and(|(_, old, ..)| site.unchanged(old, &context))
    {
        return;
    }
    let lang = Lang::of(&settings.lang);
    let card = prepare(
        &preview,
        current.map(|(_, old, ..)| old),
        &book,
        &context,
        lang,
    );
    present(
        commands,
        &fonts,
        &book,
        &children,
        current,
        &mut rest,
        settings.is_changed(),
        card,
        lang,
        site,
    );
}

type Context<'w> = (
    Option<Res<'w, crate::lobby::LobbyState>>,
    Option<Res<'w, crate::social::SocialHost>>,
    Option<Res<'w, crate::lobby::ranked::native::RoomRating>>,
    Option<Res<'w, State<crate::DuelPhase>>>,
    Option<Res<'w, crate::prefs::Prefs>>,
    Option<Res<'w, crate::social::call::state::Calls>>,
);

fn revisions(book: &Book, context: &Context) -> (u64, u64) {
    let social = context
        .1
        .as_deref()
        .and_then(crate::social::SocialHost::machine);
    (
        book.revision,
        social.map_or(0, baylee_client_core::social::Social::revision) * 2
            // A call that begins or ends changes what the card offers.
            + u64::from(context.5.as_ref().is_some_and(|calls| calls.busy())),
    )
}

fn prepare(
    preview: &Preview,
    current: Option<&Visiting>,
    book: &Book,
    context: &Context,
    lang: Lang,
) -> Preview {
    let mut card = preview.clone();
    if let Some((game, seat)) = &card.room
        && let Some(rating) = context
            .2
            .as_ref()
            .and_then(|r| r.for_seat(game, *seat, &card.deck, &card.format))
    {
        card.record = Some(Record::from_profile(None, None, Some(rating)));
    }
    card.complete(book, context.0.as_deref(), context.1.as_deref());
    if card.social {
        crate::social::card::fill(
            &mut card,
            context.4.as_deref(),
            context.1.as_deref(),
            context.0.as_deref(),
            context.5.as_deref(),
            context
                .3
                .as_deref()
                .is_some_and(|v| *v.get() != crate::DuelPhase::Closed),
            lang,
        );
    }
    if let Some(old) = current
        && old.card.key == card.key
        && old.card.name == card.name
        && !old.card.has_deck()
        && card.social
    {
        card.deck.clear();
        card.identity.clear();
        card.commanders.clear();
        card.printings.clear();
        card.fallback = None;
        if let Some(info) = &mut card.record {
            info.deck = None;
        }
    }
    card
}

#[allow(clippy::too_many_arguments)]
fn present(
    mut commands: Commands,
    fonts: &UiFonts,
    book: &Book,
    children: &Query<&Children>,
    current: Option<(Entity, &Visiting, &UiTransform, Option<&Opening>)>,
    rest: &mut Rest,
    language_changed: bool,
    card: Preview,
    lang: Lang,
    site: Site,
) {
    let Site {
        owner,
        revision,
        source,
        ..
    } = site;
    let size = Vec2::new(card.width(), card.foot() + 44.);
    let Some((target, k)) = site.target(&card) else {
        return;
    };
    let rect = Rect::from_corners(target, target + size * k);
    rest.corridor = gap(owner, rect);
    let (root, frame, offset, old) = if let Some((root, old, transform, opening)) = current {
        if old.card == card
            && old.target == target
            && !language_changed
            && old.scale.to_bits() == k.to_bits()
            && old.source == source
        {
            if old.revision != revision {
                commands
                    .entity(root)
                    .entry::<Visiting>()
                    .and_modify(move |mut v| v.revision = revision);
            }
            return;
        }
        if let Some(stale) = opening.and_then(|m| m.old) {
            commands.entity(stale).try_despawn();
        }
        let delta = match transform.translation {
            Val2 {
                x: Val::Px(x),
                y: Val::Px(y),
            } => Vec2::new(x, y),
            _ => Vec2::ZERO,
        };
        let switched = old.card.key != card.key || old.card.name != card.name;
        if switched {
            for id in children.iter_descendants(old.content) {
                commands
                    .entity(id)
                    .remove::<(face::BookLink, crate::social::drawer::DrawerPress)>()
                    .insert(Pickable::IGNORE);
            }
        } else {
            commands.entity(old.content).despawn();
        }
        (
            root,
            old.frame,
            old.target + delta - target,
            switched.then_some(old.content),
        )
    } else {
        let root = commands
            .spawn((face::paper(k, false), GlobalZIndex(1199)))
            .id();
        (
            root,
            draw::Frame::new(&mut commands, root),
            Vec2::Y * 6.,
            None,
        )
    };
    frame.dress(&mut commands, k, &card, card.info(Some(book)));
    let content = words(&mut commands, root, fonts, &card, lang, Some(book), k);
    commands
        .entity(root)
        .insert((
            Visiting {
                source,
                revision,
                frame,
                content,
                target,
                card,
                scale: k,
            },
            Opening {
                offset,
                progress: if old.is_none() && current.is_some() {
                    1.
                } else {
                    0.
                },
                old,
                new: content,
            },
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.left = px(target.x);
            n.top = px(target.y);
            n.width = px(size.x * k);
            n.min_height = px(size.y * k);
            n.padding = UiRect::ZERO;
        });
}

fn bounds(n: &ComputedNode, t: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(
        t.translation * n.inverse_scale_factor(),
        n.size() * n.inverse_scale_factor(),
    )
}

fn gap(owner: Rect, paper: Rect) -> Option<Rect> {
    let y = owner.center().y.clamp(paper.min.y, paper.max.y);
    let (a, b) = if owner.max.x <= paper.min.x {
        (owner.max.x, paper.min.x)
    } else if paper.max.x <= owner.min.x {
        (paper.max.x, owner.min.x)
    } else {
        return None;
    };
    Some(Rect::new(
        a,
        owner.min.y.min(y) - 4.,
        b,
        owner.max.y.max(y) + 4.,
    ))
}

fn position(
    owner: Rect,
    parent: Option<(Rect, bool)>,
    size: Vec2,
    canvas: Vec2,
) -> Option<(Vec2, f32)> {
    if let Some((bounds, left)) = parent {
        for west in [left, !left] {
            let x = if west {
                bounds.min.x - 10. - size.x
            } else {
                bounds.max.x + 10.
            };
            if x >= 12. && x + size.x <= canvas.x - 12. && canvas.y >= size.y + 24. {
                let y = owner.min.y.clamp(12., canvas.y - size.y - 12.);
                return Some((Vec2::new(x, y), 1.));
            }
        }
    }
    let (centre, k) =
        crate::hud::hint::seat::beside(owner, size, Rect::from_corners(Vec2::ZERO, canvas), None)?;
    Some((centre - size * k * 0.5, k))
}

impl Book {
    pub(super) fn card_awards(&self, key: &str) -> Option<&baylee_client_core::awards::Awards> {
        self.arrival_profile(key)?;
        if self.mine.as_deref() == Some(key) {
            return self.private.awards.as_ref();
        }
        self.known.get(key)?.honours.as_ref()
    }
}

#[cfg(test)]
mod tests;
