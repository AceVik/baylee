//! All non-table controls bring the same small set of public facts.
use super::{Book, Medal, Record, UiFonts, draw, face, model};
use crate::shellkit::avatar;
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;

#[derive(Component, Default, Clone)]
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
    pub(crate) room: Option<(String, u32)>,
}

/// A published cover and the best past finish can arrive together.
/// Neither a current deck rating nor its name identifies a printing.
#[derive(Clone)]
pub(crate) struct Published {
    pub(crate) cover: Option<baylee_client_core::lobby::shelf::DeckArt>,
    pub(crate) previous: Option<baylee_account::ranked::Rank>,
}

impl Preview {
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
        row.arrange(commands, scale, deck, rank);
    }
    pub(crate) fn selected(&mut self, deck: &baylee_client_core::lobby::DeckSummary) {
        self.identity.clone_from(&deck.identity);
        self.commanders.clone_from(&deck.commanders);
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
        let Some(key) = self.key.as_deref() else {
            return;
        };
        let Some(profile) = book.arrival_profile(key) else {
            return;
        };
        self.friend = host
            .and_then(crate::social::SocialHost::machine)
            .is_some_and(|s| matches!(s.person_card(key, false).relation, Relation::Friend { .. }));
        // A table record already chose its format. A better result on
        // another ladder cannot fill a gap in that one.
        if let Some(record) = &mut self.record
            && (self.room.is_some() || self.place.is_some())
        {
            let format = self.place.and_then(|_| {
                profile
                    .formats
                    .iter()
                    .find(|s| s.format.as_str() == self.format)
                    .map(|s| s.format)
            });
            let known = Record::from_profile(Some(profile), format, None);
            record.player = record.player.or(known.player);
            record.award = record.award.or(known.award);
        }
        self.streak = book
            .known
            .get(key)
            .and_then(|entry| entry.streak)
            .or_else(|| book.games.streak(key));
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
pub(in crate::lobby::ranked_profile) struct Visiting(Entity, u64, Vec2);

#[derive(Component)]
pub(in crate::lobby::ranked_profile) struct Opening {
    top: f32,
    progress: f32,
}

pub(in crate::lobby::ranked_profile) fn rise(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut cards: Query<(Entity, &mut Node, &mut Opening)>,
    children: Query<&Children>,
    mut inks: Query<(&mut TextColor, Option<&face::OriginalInk>)>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, mut node, mut opening) in &mut cards {
        opening.progress =
            baylee_client_kit::motion::step(opening.progress, 0.12, time.delta_secs(), still);
        node.top = px(opening.top + 6. * (1. - opening.progress));
        face::reveal(
            &mut commands,
            entity,
            opening.progress,
            &children,
            &mut inks,
        );
        if opening.progress >= 1. {
            commands.entity(entity).remove::<Opening>();
        }
    }
}

#[allow(clippy::too_many_arguments)]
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
    let layer = face::layer(commands, root, scale);
    draw::record(commands, layer, fonts, lang, scale, card, book);
    let disc = avatar::disc(commands, fonts, &card.name, 64. * scale);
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
            face::area(0., 0., 64., 64., scale),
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
    let row = face::identity(commands, root, fonts, disc, &card.name, detail, scale);
    card.arrange(commands, row, book, scale);
    if let Some(key) = &card.key {
        face::book(commands, root, fonts, key.clone(), lang, scale);
    }
    root
}

#[derive(Default)]
pub(in crate::lobby::ranked_profile) struct Rest {
    over: Option<Entity>,
    since: f32,
    left: f32,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::lobby::ranked_profile) fn inspect(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    time: Res<Time>,
    context: (
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::social::SocialHost>>,
        Option<Res<crate::lobby::ranked::native::RoomRating>>,
    ),
    settings: Res<crate::settings::ClientSettings>,
    book: Res<Book>,
    page: Res<super::super::Page>,
    subjects: Query<(
        Entity,
        &Preview,
        &bevy::picking::hover::PickingInteraction,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
    papers: Query<
        &bevy::picking::hover::PickingInteraction,
        Or<(With<face::Paper>, With<face::BookLink>)>,
    >,
    opened: Query<(Entity, &Visiting)>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    mut rest: Local<Rest>,
    (focus, ring, touches): (
        Option<Res<bevy::input_focus::InputFocus>>,
        Option<Res<bevy::input_focus::InputFocusVisible>>,
        Option<Res<Touches>>,
    ),
    hover: Option<Res<bevy::picking::hover::HoverMap>>,
    parents: Query<&ChildOf>,
) {
    use bevy::picking::hover::PickingInteraction;
    let now = time.elapsed_secs();
    let keyed = focus
        .as_ref()
        .filter(|_| ring.as_ref().is_some_and(|r| r.0))
        .and_then(|f| f.get());
    let pointer = hover
        .as_ref()
        .and_then(|map| map.get(&bevy::picking::pointer::PointerId::Mouse))
        .and_then(|hits| {
            hits.keys()
                .flat_map(|&hit| std::iter::once(hit).chain(parents.iter_ancestors(hit)))
                .find(|&e| subjects.contains(e))
        });
    if touches.is_some_and(|t| t.iter().next().is_some()) {
        rest.over = None;
    } else if let Some((source, ..)) = subjects
        .iter()
        .find(|(e, _, i, ..)| **i == PickingInteraction::Hovered || Some(*e) == pointer.or(keyed))
    {
        if rest.over != Some(source) {
            rest.since = now;
            rest.over = Some(source);
        }
        rest.left = now;
    } else if papers.iter().any(|i| *i != PickingInteraction::None) {
        rest.left = now;
    } else if opened.is_empty() || now - rest.left > 0.22 {
        rest.over = None;
    }
    let wanted = rest
        .over
        .filter(|_| now - rest.since >= 0.4 && !page.visible())
        .and_then(|e| subjects.get(e).ok());
    for (entity, visiting) in &opened {
        if wanted.is_some_and(|(source, ..)| source == visiting.0)
            && visiting.1 == book.revision
            && !context.2.as_ref().is_some_and(Res::is_changed)
            && !settings.is_changed()
            && windows.single().is_ok_and(|win| win.size() == visiting.2)
            && !ui.as_ref().is_some_and(Res::is_changed)
        {
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some((source, card, _, node, at)) = wanted else {
        return;
    };
    let Ok(window) = windows.single() else { return };
    let canvas = crate::hud::scale::space(window, ui.as_deref());
    let owner = Rect::from_center_size(
        at.translation * node.inverse_scale_factor(),
        node.size() * node.inverse_scale_factor(),
    );
    let size = Vec2::new(face::WIDTH, face::HEIGHT);
    let Some((center, k)) =
        crate::hud::hint::seat::beside(owner, size, Rect::from_corners(Vec2::ZERO, canvas), None)
    else {
        return;
    };
    let mut card = card.clone();
    if let Some((game, seat)) = &card.room
        && let Some(rating) = context
            .2
            .as_ref()
            .and_then(|r| r.for_seat(game, *seat, &card.deck, &card.format))
    {
        card.record = Some(Record::from_profile(None, None, Some(rating)));
    }
    card.complete(&book, context.0.as_deref(), context.1.as_deref());
    let root = show(
        &mut commands,
        &fonts,
        &card,
        Lang::of(&settings.lang),
        Some(&book),
        k,
        false,
    );
    if opened.is_empty() {
        commands.entity(root).insert(Opening {
            top: center.y - size.y * k * 0.5,
            progress: 0.,
        });
    }
    commands
        .entity(root)
        .insert(Visiting(source, book.revision, window.size()))
        .entry::<Node>()
        .and_modify(move |mut node| {
            let corner = center - size * k * 0.5;
            node.left = px(corner.x);
            node.top = px(corner.y);
        });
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
