//! A player's metal on the perimeter and a separate, inset deck mount.
#[allow(clippy::wildcard_imports)]
use super::*;
use face::{MUTED, area};

pub(super) const PLAYER_WASH: f32 = 0.054;
pub(super) const DECK_WASH: f32 = 0.042;

pub(super) fn lettering(art: RankArt) -> Color {
    art.label_ink().mix(&Color::WHITE, 0.46)
}

struct Pen<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    fonts: &'a UiFonts,
    lang: Lang,
    scale: f32,
}

impl Pen<'_, '_, '_> {
    fn line(&mut self, root: Entity, bounds: [f32; 4], text: &str, pt: f32, ink: Color) {
        let [x, y, w, h] = bounds;
        let clip = self
            .commands
            .spawn((
                Node {
                    overflow: Overflow::clip(),
                    ..area(x, y, w, h, self.scale)
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        self.commands.spawn((
            ElideText::new(text),
            Text::new(text),
            TextLayout::no_wrap(),
            if pt >= 11. {
                tf_bold(self.fonts, pt * self.scale)
            } else {
                tf(self.fonts, pt * self.scale)
            },
            TextColor(ink),
            Pickable::IGNORE,
            ChildOf(clip),
        ));
    }
    fn badge(&mut self, root: Entity, art: RankArt, x: f32, y: f32, size: f32) {
        self.commands.spawn((
            art,
            area(x, y, size, size, self.scale),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
    fn grade(&mut self, root: Entity, r: Rating, track: Track, estimated: bool, card: &Preview) {
        let player = track == Track::Player;
        let x = if player { face::LEFT } else { 264. };
        let end = if player { face::RIGHT } else { 468. };
        let art = model::badge(r.rank, track).filter(|a| a.is_placed() && !estimated);
        let y = 96.;
        let left = x + 51.;
        if let Some(art) = art {
            self.badge(root, art, x, y, 44.);
            if player && r.rank.league >= League::Master {
                self.badge(
                    root,
                    art,
                    card.width() * 0.5 - 17.,
                    if self.scale > 1. { 0. } else { -12. },
                    34.,
                );
            }
        }
        let ink = art.map_or(palette::DIALOG_INK, lettering);
        if r.rank.league == League::Unranked {
            if let Some(done) = r.placements.filter(|done| *done > 0) {
                let text = Phrase::RankedPlacements.fill(self.lang, &[&done.to_string()]);
                self.line(root, [x, y + 8., end - x, 24.], &text, 11., MUTED);
            }
        } else {
            self.line(
                root,
                [left, y, end - left, 23.],
                &model::rank_name(r.rank, self.lang),
                13.,
                ink,
            );
            let mut elo = Phrase::RankedElo.fill(self.lang, &[&r.elo.to_string()]);
            if estimated {
                elo = format!("{} · {elo}", Phrase::PlateEstimated.text(self.lang));
            }
            self.line(root, [left, y + 22., end - left, 20.], &elo, 10.5, MUTED);
        }
        if let Some(values) = r.record {
            self.figures(root, values, x, end, art.map_or(MUTED, RankArt::metal));
        }
    }

    fn right(&mut self, root: Entity, bounds: [f32; 4], text: &str, ink: Color, mark: bool) {
        let [x, y, w, h] = bounds;
        let row = self
            .commands
            .spawn((
                Node {
                    justify_content: JustifyContent::FlexEnd,
                    ..area(x, y, w, h, self.scale)
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        if mark {
            self.commands.spawn((
                Node {
                    width: px(5. * self.scale),
                    height: px(5. * self.scale),
                    margin: UiRect::right(px(5. * self.scale)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(ink),
                Pickable::IGNORE,
                ChildOf(row),
            ));
        }
        self.commands.spawn((
            Text::new(text),
            TextLayout::no_wrap(),
            tf_bold(self.fonts, 11. * self.scale),
            TextColor(ink),
            Pickable::IGNORE,
            ChildOf(row),
        ));
    }

    fn figures(&mut self, root: Entity, [w, l, d]: [u32; 3], x: f32, end: f32, metal: Color) {
        let games = u64::from(w) + u64::from(l) + u64::from(d);
        if games == 0 {
            return;
        }
        let share = (u64::from(w) * 100 + games / 2) / games;
        let words = format!(
            "{w} {}  ·  {l} {}  ·  {d} {}",
            Phrase::ArrivalWinsShort.text(self.lang),
            Phrase::ArrivalLossesShort.text(self.lang),
            Phrase::ArrivalDrawsShort.text(self.lang)
        );
        self.line(
            root,
            [x, 141., end - x - 45., 21.],
            &words,
            11.,
            palette::DIALOG_INK,
        );
        self.right(
            root,
            [end - 46., 141., 46., 21.],
            &format!("{share} %"),
            palette::DIALOG_INK,
            false,
        );
        let bar = self
            .commands
            .spawn((
                area(x, 165., end - x, 3., self.scale),
                BackgroundColor(metal.with_alpha(0.23)),
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        self.commands.spawn((
            Node {
                width: percent(u16::try_from(share).unwrap_or(100)),
                height: percent(100),
                ..default()
            },
            BackgroundColor(metal),
            Pickable::IGNORE,
            ChildOf(bar),
        ));
    }

    fn honours(&mut self, root: Entity, medals: &[Medal], award: Option<(Rank, Track)>) {
        let best = baylee_client_core::awards::best(medals, medals.len());
        let mut x = face::LEFT;
        if let Some((rank, track)) = award
            && let Some(art) = model::badge(rank, track)
        {
            self.badge(root, art, x, 175., 32.);
            x += 34.;
        }
        for medal in best.iter().take(5) {
            let bounds = area(x, 177., 28., 28., self.scale);
            if let Some(kind) = Motif::of(medal.kind) {
                self.commands.spawn((
                    Insignia {
                        kind,
                        tier: medal.tier,
                    },
                    bounds,
                    Pickable::IGNORE,
                    ChildOf(root),
                ));
            } else {
                self.commands.spawn((
                    Text::new(glyph::BUG.to_string()),
                    icon_tf(self.fonts, 15. * self.scale),
                    TextColor(palette::CANDLE),
                    bounds,
                    Pickable::IGNORE,
                    ChildOf(root),
                ));
            }
            x += 29.;
        }
        if best.len() > 5 {
            self.line(
                root,
                [x, 179., face::RIGHT - x, 24.],
                &format!("+{}", best.len() - 5),
                10.,
                MUTED,
            );
        }
    }

    fn deck(&mut self, root: Entity, card: &Preview, info: Record) {
        if !card.has_deck() {
            return;
        }
        let x = 264.;
        let width = 204.;
        let format = if card.format.is_empty() {
            String::new()
        } else {
            format_label(self.lang, &card.format)
        };
        let title = if card.deck.is_empty() {
            card.commanders.first().unwrap_or(&format)
        } else {
            &card.deck
        };
        let sparse = info.player.is_none() && info.deck.is_none() && !card.social;
        let offset = if sparse { 47. } else { 0. };
        self.line(
            root,
            [x, 31. + offset, width, 27.],
            title,
            16.,
            palette::DIALOG_INK,
        );
        let row = self
            .commands
            .spawn((
                Node {
                    column_gap: px(2. * self.scale),
                    justify_content: JustifyContent::FlexEnd,
                    ..area(x, 58. + offset, width, 20., self.scale)
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        let mut room = width;
        for letter in ["W", "U", "B", "R", "G"] {
            if card.identity.contains(letter)
                && let Some(pip) = baylee_client_core::manapip::symbol(letter)
            {
                let icon = baylee_client_kit::manaui::spawn_pip(
                    self.commands,
                    self.fonts,
                    pip,
                    15. * self.scale,
                );
                self.commands.entity(row).add_child(icon);
                room -= 17.;
            }
        }
        if title != &format {
            self.line(root, [x, 58. + offset, room, 20.], &format, 11., MUTED);
        }
        if let Some(mut value) = info.deck {
            value.record = info.season.or(value.record);
            self.grade(
                root,
                value,
                Track::Deck,
                info.source != Some(PreviewSource::Recorded),
                card,
            );
        } else if !card.deck.is_empty() {
            for (i, name) in (0_u8..2).zip(&card.commanders) {
                self.line(
                    root,
                    [
                        x,
                        (if sparse { 126. } else { 101. }) + f32::from(i) * 21.,
                        width,
                        21.,
                    ],
                    name,
                    11.,
                    MUTED,
                );
            }
        }
        if let Some(text) = &card.note {
            self.line(root, [x, 144., width, 20.], text, 10., MUTED);
        }
    }

    fn ground(&mut self, root: Entity, card: &Preview, book: Option<&Book>, info: Record) {
        if let Some(gradient) = book
            .filter(|b| b.mine.is_some() && b.mine == card.key)
            .and_then(|b| super::super::draw::banner(b.journal.data.banner))
        {
            self.commands.spawn((
                area(9., 10., 230., 200., self.scale),
                gradient,
                Pickable::IGNORE,
                ChildOf(root),
            ));
        } else if let Some(art) = info
            .player
            .and_then(|r| model::badge(r.rank, Track::Player))
            .filter(|a| a.is_placed())
        {
            let emblem = self
                .commands
                .spawn((
                    area(44., 11., 194., 194., self.scale),
                    Pickable::IGNORE,
                    ChildOf(root),
                ))
                .id();
            self.commands.queue(move |world: &mut World| {
                if let Some(handle) = world
                    .get_resource::<AssetServer>()
                    .and_then(|server| art.warm(server))
                    && let Ok(mut e) = world.get_entity_mut(emblem)
                {
                    e.insert(ImageNode::new(handle).with_color(Color::WHITE.with_alpha(0.029)));
                }
            });
        }
        if !card.has_deck() {
            return;
        }
        let tint = info.decoration().deck.map_or(MUTED, RankArt::gem);
        let colours = [
            ('W', Color::srgb(1., 0.87, 0.52)),
            ('U', Color::srgb(0.17, 0.61, 1.)),
            ('B', Color::srgb(0.6, 0.39, 0.77)),
            ('R', Color::srgb(1., 0.29, 0.12)),
            ('G', Color::srgb(0.16, 0.85, 0.46)),
        ];
        let mut stops = Vec::new();
        for (symbol, ink) in colours {
            let band = if card.identity.contains(symbol) {
                ink.with_alpha(if symbol == 'W' { 0.058 } else { 0.09 })
            } else {
                tint.with_alpha(DECK_WASH)
            };
            stops.push(ColorStop::auto(band));
            stops.push(ColorStop::auto(band));
        }
        self.commands.spawn((
            Node {
                border_radius: BorderRadius::all(px(11. * self.scale)),
                ..area(251., 17., 230., 193., self.scale)
            },
            BackgroundGradient::from(LinearGradient::new(1.12, stops)),
            Pickable::IGNORE,
            ChildOf(root),
        ));
        let local = card.published.as_ref().and_then(|p| p.cover.clone());
        if card.printings.is_empty() && local.is_none() && card.fallback.is_none() {
            return;
        }
        let image = self
            .commands
            .spawn((
                area(251., 17., 230., 193., self.scale),
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        let mut credit = |y| {
            self.commands
                .spawn((
                    Text::default(),
                    TextLayout::no_wrap(),
                    tf(self.fonts, 10. * self.scale),
                    TextColor(MUTED),
                    area(264., y, 204., 16., self.scale),
                    Pickable::IGNORE,
                    ChildOf(root),
                ))
                .id()
        };
        let partner = credit(171.);
        let credit = credit(187.);
        self.commands.entity(image).insert(covers::Picture {
            ids: card.printings.clone(),
            images: Vec::new(),
            fallback: card.fallback.clone(),
            local,
            credit,
            partner,
        });
    }
}

/// The three pieces of the setting survive a handover between people.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) rim: Entity,
    inner: Entity,
    deck: Entity,
}

impl Frame {
    pub(super) fn new(commands: &mut Commands, parent: Entity) -> Self {
        let mut spawn = || {
            commands
                .spawn((Pickable::IGNORE, ChildOf(parent), ZIndex(2)))
                .id()
        };
        Self {
            rim: spawn(),
            inner: spawn(),
            deck: spawn(),
        }
    }
    pub(super) fn dress(self, commands: &mut Commands, scale: f32, card: &Preview, info: Record) {
        let art = info.decoration().player.filter(|a| a.is_placed());
        let tint = art.map_or(palette::CANDLE, RankArt::metal);
        let tier = info
            .player
            .map_or(0, |p| crate::feltmat::ranked_tier_index(p.rank.league));
        commands.entity(self.rim).insert((
            Node {
                height: percent(100),
                width: percent(100),
                border_radius: BorderRadius::all(px(crate::shellkit::tokens::RADIUS_PANEL * scale)),
                border: UiRect::all(px(1.)),
                ..area(0., 0., card.width(), face::HEIGHT, scale)
            },
            BorderColor::all(tint.with_alpha(0.47)),
        ));
        if let Some(art) = art.filter(|_| tier >= 2) {
            commands.entity(self.rim).insert(SeatFrame::Card(art));
        } else {
            commands.entity(self.rim).insert(SeatFrame::Player(None));
        }
        commands.entity(self.inner).insert((
            Node {
                display: if tier >= 5 {
                    Display::Flex
                } else {
                    Display::None
                },
                height: Val::Auto,
                width: Val::Auto,
                right: px(5. * scale),
                bottom: px(5. * scale),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10. * scale)),
                ..area(5., 5., 0., 0., scale)
            },
            BorderColor::all(tint.with_alpha(0.34)),
        ));
        commands.entity(self.deck).insert((
            Node {
                display: if card.has_deck() {
                    Display::Flex
                } else {
                    Display::None
                },
                ..area(249., 15., 234., 197., scale)
            },
            SeatFrame::Cover(info.decoration().deck),
        ));
    }
}

pub(super) fn record(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lang: Lang,
    scale: f32,
    card: &Preview,
    book: Option<&Book>,
) {
    let frame = Frame::new(commands, root);
    frame.dress(commands, scale, card, card.info(book));
    content(commands, root, fonts, lang, scale, card, book);
}

pub(super) fn content(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lang: Lang,
    scale: f32,
    card: &Preview,
    book: Option<&Book>,
) {
    let info = card.info(book);
    let mut pen = Pen {
        commands,
        fonts,
        lang,
        scale,
    };
    let tint = info
        .decoration()
        .player
        .map_or(palette::CANDLE, RankArt::metal);
    pen.commands
        .entity(root)
        .insert(BackgroundGradient::from(LinearGradient::new(
            2.2,
            vec![
                ColorStop::auto(tint.with_alpha(PLAYER_WASH)),
                ColorStop::auto(tint.with_alpha(0.01)),
            ],
        )));
    pen.ground(root, card, book, info);
    if let Some(rating) = info.player {
        pen.grade(root, rating, Track::Player, false, card);
    }
    if let Some(wins) = card.streak.filter(|n| *n >= 3) {
        let text = Phrase::PlayerCardStreak.fill(lang, &[&wins.to_string()]);
        pen.right(root, [144., 118., 90., 20.], &text, palette::CANDLE, true);
    }
    if let Some([w, l]) = card.against {
        let text = format!("{}  {w} : {l}", Phrase::PlayerCardAgainst.text(lang));
        pen.line(
            root,
            if !card.social && !card.has_deck() {
                [face::LEFT, 184., 130., 22.]
            } else if card.social {
                [
                    face::LEFT,
                    card.foot() - 11.,
                    (card.width()
                        - 78.
                        - 38. * f32::from(u8::try_from(card.actions.len()).unwrap_or(4)))
                    .max(0.),
                    22.,
                ]
            } else {
                [274., face::FOOT - 11., 107., 22.]
            },
            &text,
            10.,
            MUTED,
        );
    }
    if card.friend {
        pen.commands.spawn((
            Text::new(glyph::FRIENDS.to_string()),
            icon_tf(fonts, 11. * scale),
            TextColor(palette::CANDLE),
            area(215., 61., 19., 18., scale),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
    pen.deck(root, card, info);
    let known = card.key.as_deref().and_then(|key| book?.card_awards(key));
    let medals = known.map_or(card.medals.as_slice(), |a| a.medals.as_slice());
    pen.honours(
        root,
        medals,
        info.award
            .map(|(rank, track, _)| (rank, track))
            .or_else(|| Some((card.published.as_ref()?.previous?, Track::Player))),
    );
    if let Some(position) = card.place {
        let text = card.total.map_or_else(
            || Phrase::BookPosition.fill(lang, &[&position.to_string()]),
            |total| {
                Phrase::PlayerCardPlace.fill(lang, &[&position.to_string(), &total.to_string()])
            },
        );
        pen.right(root, [117., 74., 117., 19.], &text, MUTED, false);
    }
    if let Some(text) = &card.local_record {
        pen.line(
            root,
            [face::LEFT, card.foot() - 11., card.width() - 84., 22.],
            text,
            10.,
            MUTED,
        );
    }
    if let Some(place) = &card.presence
        && card.place.is_none()
        && card.detail.is_none()
    {
        pen.line(root, [101., 73., 133., 18.], place, 10., MUTED);
    }
}
