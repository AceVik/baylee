//! What the hand lifts. The print and its text face occupy the same space,
//! even while the asset is coming in.
use super::{Grip, Page, action::Source};
use crate::{
    lobby::{drafting, room, thumbnails},
    shellkit::{avatar, controls::Kit, px_fixed, tokens},
};
use baylee_client_core::{PoolCard, layout::CARD_ASPECT};
use bevy::prelude::*;

pub(super) struct Face {
    pub entity: Entity,
    pub size: Vec2,
}

impl Face {
    pub fn spawn(
        c: &mut Commands,
        page: &Page,
        kit: Kit,
        grip: &Grip,
        unit: f32,
        phone: bool,
    ) -> Self {
        let w = if phone { 72. } else { 96. } * unit;
        let size = match grip.source {
            Source::Seat(..) => Vec2::splat(w * 0.78),
            Source::Deck(..) => Vec2::new(1.5 * w, w * 1.5 * 457. / 626. + 19. * unit),
            _ => Vec2::new(w, w / CARD_ASPECT),
        };
        let radius = if matches!(grip.source, Source::Seat(..)) {
            w
        } else {
            w * 0.065
        };
        let entity = c
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(0),
                    left: px(0),
                    width: px_fixed(size.x),
                    height: px_fixed(size.y),
                    border_radius: BorderRadius::all(px(radius)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(tokens::PANEL),
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.65),
                    px(0),
                    px(w * 0.09),
                    px(1),
                    px(w * 0.21),
                ),
                Outline {
                    width: px(1.5),
                    offset: px(0),
                    color: tokens::GOLD,
                },
                GlobalZIndex(tokens::z::TOOLTIP + 3),
                Pickable::IGNORE,
            ))
            .id();
        let face = Self { entity, size };
        let deck = page.state.lobby.builder();
        match grip.source {
            Source::Seat(i, ..) => {
                let handle = room::host_game(&page.state)
                    .and_then(|game| game.seats.get(usize::from(i)))
                    .and_then(|s| s.player.as_deref())
                    .unwrap_or(&grip.name);
                let disc = avatar::disc(c, kit.fonts, handle, size.x);
                c.entity(entity).add_child(disc);
            }
            Source::Deck(_, ref subject) => {
                if let crate::lobby::press::subject::Subject::Id(id) = subject
                    && let Some(deck) = page.state.lobby.decks().iter().find(|deck| deck.id == *id)
                {
                    face.cover(c, kit, deck, unit);
                }
            }
            Source::Card(card, ..) => {
                if let Some(data) = card.slot(deck).and_then(|slot| deck.card(slot)) {
                    face.card(c, kit, page, data, grip, false);
                }
            }
            Source::Pack(slot, ..) => {
                if let Some(data) = drafting::held_card(&page.state, slot) {
                    face.card(c, kit, page, &data, grip, true);
                }
            }
        }
        face
    }

    fn card(
        &self,
        c: &mut Commands,
        kit: Kit,
        page: &Page,
        data: &PoolCard,
        grip: &Grip,
        pack: bool,
    ) {
        let text = drafting::cell(c, kit, data, self.size);
        c.entity(self.entity).add_child(text);
        if page.settings.as_ref().is_some_and(|s| s.prefer_text_view) {
            return;
        }
        let hover = grip
            .preview
            .clone()
            .unwrap_or_else(|| crate::lobby::hover_of_card(data));
        let Some(url) = hover.url.as_ref() else {
            return;
        };
        let image = if pack {
            let image = c.spawn(Pickable::IGNORE).id();
            drafting::print(c, image, url.clone());
            image
        } else {
            let image = thumbnails::spawn(c, &hover);
            c.entity(image).remove::<BackgroundColor>();
            image
        };
        c.entity(image).insert((
            ChildOf(self.entity),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                border_radius: BorderRadius::all(px(self.size.x * 0.0475)),
                ..default()
            },
        ));
    }

    fn cover(
        &self,
        c: &mut Commands,
        kit: Kit,
        deck: &baylee_client_core::lobby::DeckSummary,
        unit: f32,
    ) {
        let high = self.size.x * 457. / 626.;
        let mut words = deck.name.clone();
        let back = c
            .spawn((
                ChildOf(self.entity),
                Node {
                    width: percent(100),
                    height: px(high),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                crate::lobby::parts::identity_gradient(&deck.identity),
                Pickable::IGNORE,
            ))
            .id();
        let signs = crate::manaui::spawn_identity(c, kit.fonts, &deck.identity, 16. * unit, px(3));
        c.entity(back).add_child(signs);
        if let Some(art) = deck.art() {
            let band = thumbnails::art_band(c, &art.url, px(self.size.x), px(high));
            c.entity(band)
                .entry::<Node>()
                .and_modify(|mut n| n.position_type = PositionType::Absolute);
            c.entity(back).add_child(band);
            words = art.artist;
        }
        let credit = crate::lobby::parts::clipped_line(
            c,
            &words,
            crate::hud::tf(kit.fonts, 11. * unit),
            tokens::INK,
        );
        c.entity(credit).entry::<Node>().and_modify(|mut n| {
            n.max_width = percent(96);
        });
        c.entity(self.entity).add_child(credit);
    }
}
