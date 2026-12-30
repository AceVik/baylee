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
    fn grade(&mut self, root: Entity, r: Rating, track: Track, y: f32, estimated: bool) {
        let player = track == Track::Player;
        let art = model::badge(r.rank, track).filter(|a| a.is_placed() && !estimated);
        let x = if player { 18. } else { 13. };
        let elite = player && r.rank.league >= League::Master;
        let mut left = x;
        if let Some(art) = art {
            if elite {
                self.badge(
                    root,
                    art,
                    211.,
                    if self.scale > 1. { 0. } else { -15. },
                    38.,
                );
            } else {
                self.badge(root, art, x, y, 46.);
                left += 51.;
            }
        }
        let edge = if player { 225. } else { 191. };
        let ink = art.map_or(palette::DIALOG_INK, lettering);
        if r.rank.league == League::Unranked {
            if let Some(done) = r.placements.filter(|done| *done > 0) {
                let progress = Phrase::RankedPlacements.fill(self.lang, &[&done.to_string()]);
                self.line(
                    root,
                    [left, y + 9., edge - left, 26.],
                    &progress,
                    11.,
                    MUTED,
                );
            }
            return;
        }
        let rank = model::rank_name(r.rank, self.lang);
        self.line(root, [left, y + 2., edge - left, 22.], &rank, 12.5, ink);
        let mut value = Phrase::RankedElo.fill(self.lang, &[&r.elo.to_string()]);
        if estimated {
            value = format!("{} · {value}", Phrase::PlateEstimated.text(self.lang));
        }
        self.line(root, [left, y + 23., edge - left, 20.], &value, 10.5, MUTED);
    }

    fn figures(&mut self, root: Entity, record: [u32; 2], x: f32, y: f32, width: f32) {
        let [games, wins] = record;
        if games == 0 {
            return;
        }
        let share = (u64::from(wins) * 100 + u64::from(games) / 2) / u64::from(games);
        let text = Phrase::PlayerCardFigures.fill(
            self.lang,
            &[&games.to_string(), &wins.to_string(), &share.to_string()],
        );
        self.line(root, [x, y, width, 21.], &text, 10.5, palette::DIALOG_INK);
    }

    fn honours(&mut self, root: Entity, medals: &[Medal], award: Option<(Rank, Track)>) {
        let best = baylee_client_core::awards::best(medals, medals.len());
        let mut x = 18.;
        if let Some((rank, track)) = award
            && let Some(art) = model::badge(rank, track)
        {
            self.badge(root, art, x, 149., 32.);
            x += 34.;
        }
        for medal in best.iter().take(5) {
            let bounds = area(x, 151., 28., 28., self.scale);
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
                [x, 153., 32., 24.],
                &format!("+{}", best.len() - 5),
                10.,
                MUTED,
            );
        }
    }

    fn jacket(
        &mut self,
        tile: Entity,
        cover: Option<&baylee_client_core::lobby::shelf::DeckArt>,
        identity: &str,
    ) {
        if let Some(art) = cover {
            let picture = crate::lobby::thumbnails::art_band(
                self.commands,
                &art.url,
                px(49. * self.scale),
                px(49. * 457. / 626. * self.scale),
            );
            let x = 137. * self.scale;
            let y = 45. * self.scale;
            self.commands
                .entity(picture)
                .insert(ChildOf(tile))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.position_type = PositionType::Absolute;
                    n.left = px(x);
                    n.top = px(y);
                });
            self.line(tile, [13., 132., 179., 16.], &art.artist, 9., MUTED);
        }
        if !identity.is_empty() {
            let row = self
                .commands
                .spawn((
                    Node {
                        column_gap: px(2. * self.scale),
                        justify_content: JustifyContent::FlexEnd,
                        ..area(115., 9., 77., 16., self.scale)
                    },
                    Pickable::IGNORE,
                    ChildOf(tile),
                ))
                .id();
            for letter in ["W", "U", "B", "R", "G"] {
                if identity.contains(letter)
                    && let Some(pip) = baylee_client_core::manapip::symbol(letter)
                {
                    let icon = baylee_client_kit::manaui::spawn_pip(
                        self.commands,
                        self.fonts,
                        pip,
                        13. * self.scale,
                    );
                    self.commands.entity(row).add_child(icon);
                }
            }
        }
    }

    fn deck_title(&self, card: &Preview) -> String {
        let format = if card.format.is_empty() {
            String::new()
        } else {
            format_label(self.lang, &card.format)
        };
        match (format.as_str(), card.deck.as_str()) {
            ("", name) => name.to_owned(),
            (_, "") => format,
            (_, name) => format!("{format} · {name}"),
        }
    }

    fn deck(&mut self, root: Entity, card: &Preview, info: Record) {
        let title = self.deck_title(card);
        if title.is_empty() && info.deck.is_none() && card.commanders.is_empty() {
            return;
        }
        let art = info.decoration().deck;
        let tint = art.map_or(MUTED, RankArt::gem);
        let tile = self
            .commands
            .spawn((
                Node {
                    border_radius: BorderRadius::all(px(11. * self.scale)),
                    ..area(243., 16., 201., 163., self.scale)
                },
                BackgroundGradient::from(LinearGradient::new(
                    1.1,
                    vec![
                        ColorStop::auto(tint.with_alpha(DECK_WASH)),
                        ColorStop::auto(tint.with_alpha(0.012)),
                    ],
                )),
                SeatFrame::deck(art),
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        let top = if info.deck.is_some() {
            12.
        } else if card.commanders.is_empty() {
            70.
        } else {
            56.
        };
        let cover = card
            .published
            .as_ref()
            .and_then(|Published { cover, .. }| cover.as_ref())
            .filter(|art| {
                !art.artist.trim().is_empty()
                    && art.artist.chars().count() <= 24
                    && card.commanders.len() < 2
            });
        self.jacket(tile, cover, &card.identity);
        let top = if !card.identity.is_empty() && info.deck.is_some() {
            24.
        } else if cover.is_some() {
            12.
        } else {
            top
        };
        if !title.is_empty() {
            self.line(
                tile,
                [14., top, 179., 24.],
                &title,
                12.,
                palette::DIALOG_INK,
            );
        }
        if let Some(value) = info.deck {
            self.grade(
                tile,
                value,
                Track::Deck,
                if card.identity.is_empty() { 42. } else { 46. },
                info.source != Some(PreviewSource::Recorded),
            );
            if let Some([w, l, d]) = info.season {
                self.figures(
                    tile,
                    [w.saturating_add(l).saturating_add(d), w],
                    14.,
                    91.,
                    180.,
                );
                if card.commanders.is_empty() && cover.is_none() {
                    let result = format!(
                        "{w} {}   ·   {l} {}   ·   {d} {}",
                        Phrase::ArrivalWinsShort.text(self.lang),
                        Phrase::ArrivalLossesShort.text(self.lang),
                        Phrase::ArrivalDrawsShort.text(self.lang)
                    );
                    self.line(tile, [14., 116., 180., 22.], &result, 10., MUTED);
                }
            }
        }
        for (i, name) in (0_u8..2).zip(&card.commanders) {
            let y = if info.deck.is_some() { 110. } else { 90. };
            self.line(
                tile,
                [14., y + 18. * f32::from(i), 179., 18.],
                name,
                10.,
                MUTED,
            );
        }
    }
}

fn frame(
    commands: &mut Commands,
    root: Entity,
    scale: f32,
    card: &Preview,
    book: Option<&Book>,
    info: Record,
) {
    let art = info.decoration().player.filter(|a| a.is_placed());
    let tint = art.map_or(palette::CANDLE, RankArt::metal);
    let rim = commands
        .spawn((
            Node {
                height: percent(100),
                border_radius: BorderRadius::all(px(crate::shellkit::tokens::RADIUS_PANEL * scale)),
                border: UiRect::all(px(1.)),
                ..area(0., 0., face::WIDTH, face::HEIGHT, scale)
            },
            BorderColor::all(tint.with_alpha(0.47)),
            BackgroundGradient::from(LinearGradient::new(
                2.2,
                vec![
                    ColorStop::auto(tint.with_alpha(PLAYER_WASH)),
                    ColorStop::auto(tint.with_alpha(0.01)),
                ],
            )),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    if let Some(book) = book
        && let Some(key) = card.key.as_deref()
        && book.mine.as_deref() == Some(key)
        && let Some(gradient) = super::super::draw::banner(book.journal.data.banner)
    {
        commands.entity(rim).insert(gradient);
    }
    if let Some(art) = art {
        let tier = info.player.map_or(0, |player| {
            crate::feltmat::ranked_tier_index(player.rank.league)
        });
        if tier >= 2 {
            commands.entity(rim).insert(SeatFrame::Card(art));
        }
        if tier >= 5 {
            commands.spawn((
                Node {
                    height: Val::Auto,
                    bottom: px(5. * scale),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10. * scale)),
                    ..area(5., 5., 450., 254., scale)
                },
                BorderColor::all(tint.with_alpha(0.34)),
                Pickable::IGNORE,
                ChildOf(root),
            ));
        }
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
    let profile = card
        .key
        .as_deref()
        .and_then(|key| book?.arrival_profile(key));
    let info = card
        .record
        .unwrap_or_else(|| Record::from_profile(profile, None, None));
    frame(commands, root, scale, card, book, info);
    let mut pen = Pen {
        commands,
        fonts,
        lang,
        scale,
    };
    if let Some(rating) = info.player {
        pen.grade(root, rating, Track::Player, 80., false);
        if let Some(record) = rating.record {
            pen.figures(root, record, 18., 127., 209.);
        }
    }
    if let Some(wins) = card.streak.filter(|n| *n > 0) {
        let text = format!("{} {wins}", Phrase::PlayerCardStreak.text(lang));
        pen.line(root, [126., 103., 100., 20.], &text, 9.5, MUTED);
    }
    if let Some([w, l]) = card.against {
        let text = format!(
            "{}   {w} {}  ·  {l} {}",
            Phrase::PlayerCardAgainst.text(lang),
            Phrase::ArrivalWinsShort.text(lang),
            Phrase::ArrivalLossesShort.text(lang)
        );
        pen.line(root, [270., 198., 174., 18.], &text, 10., MUTED);
    }
    if card.friend {
        pen.commands.spawn((
            Text::new(glyph::FRIENDS.to_string()),
            icon_tf(fonts, 12. * scale),
            TextColor(palette::CANDLE),
            area(192., 62., 22., 15., scale),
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
        pen.line(root, [18., 191., 201., 22.], &text, 11., MUTED);
    }
    if let Some(note) = &card.note {
        pen.line(root, [18., 211., 350., 32.], note, 11., MUTED);
    }
}
