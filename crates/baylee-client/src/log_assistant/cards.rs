//! A log link can only name a printing already shown by this seat's book.
//! Never look up a different copy by name or use a preferred/default printing.
use crate::{
    Duel,
    cardmat::{CardUiMaterial, UiCardMaterials, UiCards},
    hud::UiFonts,
};
use baylee_client_core::{
    assistant::{LogCard, LogFinish},
    gamelog::LogLine,
    i18n::{Lang, Phrase},
    images::{self, ArtSize, ImageKey},
    layout::CARD_ASPECT,
};
use baylee_view::{CardIdentity, Finish, GameStatic};
use bevy::{picking::hover::PickingInteraction, prelude::*};

#[derive(Clone, PartialEq, Eq, Component)]
pub(super) struct Card {
    pub(super) link: LogCard,
    identity: CardIdentity,
    name: &'static str,
    permitted: bool,
}

/// The printing languages Central's card catalog holds.
const CATALOG_LANGS: [&str; 11] = [
    "en", "de", "fr", "it", "es", "pt", "ru", "ja", "ko", "zhs", "zht",
];

fn canonical(value: &str) -> Option<String> {
    let id = uuid::Uuid::parse_str(value).ok()?;
    (!id.is_nil() && value.len() == 36).then(|| id.hyphenated().to_string())
}

impl Card {
    fn from_visible(statics: &GameStatic, identity: CardIdentity) -> Option<Self> {
        let entry = statics.print(identity.print)?;
        // Central lists printings in these languages only (its catalog's
        // `supported_lang`). A print without a code is left to Central.
        if !entry.lang.is_empty()
            && !CATALOG_LANGS
                .iter()
                .any(|lang| entry.lang.eq_ignore_ascii_case(lang))
        {
            return None;
        }
        let definition = baylee_cards::by_index(identity.index)?;
        let name = definition.faces.get(usize::from(identity.face))?.name;
        let finish = match entry.finish {
            Finish::Normal => LogFinish::Nonfoil,
            Finish::Foil => LogFinish::Foil,
            Finish::Etched => LogFinish::Etched,
            // These have no matching Scryfall finish. Never silently substitute.
            Finish::Holographic | Finish::Glitter | Finish::Galaxy => return None,
        };
        Some(Self {
            identity,
            name,
            permitted: false,
            link: LogCard {
                oracle_id: canonical(definition.oracle_id)?,
                printing_id: canonical(&entry.scryfall_id)?,
                finish,
            },
        })
    }

    pub(super) fn label(&self, lang: Lang) -> String {
        let finish = match self.link.finish {
            LogFinish::Nonfoil => Phrase::FinishPlain,
            LogFinish::Foil => Phrase::FinishFoil,
            LogFinish::Etched => Phrase::FinishEtched,
        }
        .text(lang);
        format!(
            "{} · {} · {}",
            self.name,
            finish,
            self.link.printing_id.get(..8).unwrap_or_default()
        )
    }

    /// Only the catalog's explicit allow-list, never provider-supplied prose.
    /// Missing metadata, UB and pre-answer hovers all use a text face.
    pub(super) fn authorize(&mut self, art: &[LogCard]) {
        self.permitted = art.contains(&self.link);
    }

    fn image(&self, statics: &GameStatic) -> Option<images::ImageRequest> {
        if !self.permitted || Self::from_visible(statics, self.identity)?.link != self.link {
            return None;
        }
        // The regular Scryfall loader, without any tower language substitution.
        images::resolve(
            statics,
            ImageKey::of(self.identity, ArtSize::Normal),
            |_| None,
            |_| None,
        )
    }
}

pub(super) fn visible(duel: &Duel, line: &LogLine) -> Vec<Card> {
    let mut cards = Vec::<Card>::new();
    if let Some(statics) = duel.statics.as_ref() {
        // A token's printing is not in Central's catalog, and one unknown
        // link refuses the whole question.
        for id in line
            .names
            .iter()
            .filter(|n| n.token.is_none())
            .filter_map(|n| n.card)
        {
            if let Some(card) = Card::from_visible(statics, id)
                && !cards.iter().any(|c| c.link == card.link)
            {
                cards.push(card);
                if cards.len() == 8 {
                    break;
                }
            }
        }
    }
    cards
}

#[derive(Resource, Default)]
struct Pinned(Option<Entity>);

pub(super) fn wire_card(commands: &mut Commands, entity: Entity, card: &Card) {
    commands.entity(entity).insert(card.clone());
}

pub(super) fn wire_answer(commands: &mut Commands, entity: Entity, card: &Card) {
    wire_card(commands, entity, card);
    commands
        .entity(entity)
        .observe(|click: On<PointerClick>, mut pinned: ResMut<Pinned>| {
            if click.button == PointerButton::Primary {
                pinned.0 = (pinned.0 != Some(click.entity)).then_some(click.entity);
            }
        });
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Pinned>().add_systems(Update, preview);
}

#[derive(Component)]
struct Preview;

#[derive(Default)]
struct Showing {
    owner: Option<Entity>,
    art: Option<(images::ImageRequest, Handle<Image>)>,
    drawn: Option<(bool, Vec2, Vec2, u64)>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct Resources<'w> {
    settings: Option<Res<'w, crate::settings::ClientSettings>>,
    texts: Option<Res<'w, crate::cardtext::CardTexts>>,
    fonts: Option<Res<'w, UiFonts>>,
    font_assets: Option<Res<'w, Assets<Font>>>,
    assets: Option<Res<'w, AssetServer>>,
    images: Option<Res<'w, Assets<Image>>>,
    cache: Option<ResMut<'w, UiCardMaterials>>,
    store: Option<ResMut<'w, Assets<CardUiMaterial>>>,
    scale: Option<Res<'w, UiScale>>,
    duel: Option<Res<'w, Duel>>,
}

type Link<'a> = (
    Entity,
    &'a Card,
    &'a PickingInteraction,
    &'a ComputedNode,
    &'a UiGlobalTransform,
);

#[allow(clippy::too_many_lines)] // Retained Bevy preview drawing, only on hover, asset or geometry changes.
fn preview(
    mut commands: Commands,
    mut pinned: ResMut<Pinned>,
    links: Query<Link<'_>>,
    roots: Query<Entity, With<Preview>>,
    windows: Query<&Window>,
    mut shown: Local<Showing>,
    resources: Resources,
) {
    let pin = pinned.0.and_then(|id| links.get(id).ok());
    if pinned.0.is_some() && pin.is_none() {
        pinned.0 = None;
    }
    let active = pin.or_else(|| {
        links
            .iter()
            .find(|(_, _, i, ..)| **i != PickingInteraction::None)
    });
    let Some((entity, card, _, node, place)) = active else {
        if shown.owner.is_some() {
            *shown = Showing::default();
            for root in &roots {
                commands.entity(root).try_despawn();
            }
        }
        return;
    };
    let Some(canvas) = crate::hud::scale::window_space(&windows, resources.scale.as_deref()) else {
        return;
    };
    let Some(statics) = resources.duel.as_deref().and_then(|d| d.statics.as_ref()) else {
        return;
    };
    let (Some(mut cache), Some(mut store), Some(fonts), Some(texts)) = (
        resources.cache,
        resources.store,
        resources.fonts,
        resources.texts,
    ) else {
        return;
    };
    let prefer_text = resources
        .settings
        .as_deref()
        .is_some_and(|s| s.prefer_text_view);
    if shown.owner != Some(entity) {
        shown.owner = Some(entity);
        shown.drawn = None;
        shown.art = resources
            .assets
            .as_deref()
            .filter(|_| !prefer_text)
            .and_then(|assets| {
                let request = card.image(statics)?;
                let handle = assets.load(request.url.clone());
                Some((request, handle))
            });
    }
    let ready = !prefer_text
        && shown.art.as_ref().is_some_and(|(_, h)| {
            resources
                .images
                .as_deref()
                .is_some_and(|a| a.contains(h.id()))
        });
    let at = place.translation * node.inverse_scale_factor;
    let key = Some((ready, canvas, at, texts.generation()));
    if shown.drawn == key {
        return;
    }
    shown.drawn = key;
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let width = 280.0_f32
        .min((canvas.y - 16.0) * CARD_ASPECT)
        .min(canvas.x - 16.0)
        .max(1.0);
    let height = width / CARD_ASPECT;
    let margin = node.size().x * node.inverse_scale_factor * 0.5 + 12.0;
    let left = if at.x < canvas.x * 0.5 {
        at.x + margin
    } else {
        at.x - margin - width
    };
    let root = commands
        .spawn((
            Preview,
            super::PrivateText,
            GlobalZIndex(990),
            Pickable::IGNORE,
            crate::shellkit::surfaces::elevation_popover(),
            Node {
                position_type: PositionType::Absolute,
                left: px(left.clamp(8.0, (canvas.x - width - 8.0).max(8.0))),
                top: px((at.y - height * 0.5).clamp(8.0, (canvas.y - height - 8.0).max(8.0))),
                width: px(width),
                height: px(height),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
        ))
        .id();
    let mut ui = UiCards {
        cache: &mut cache,
        assets: &mut store,
    };
    if ready && let Some((request, handle)) = &shown.art {
        let material = ui.preview(&request.url, request.treatment, handle.clone());
        commands.entity(root).insert(MaterialNode(material));
    } else if let Some(face) =
        crate::face::of_identity(card.identity.index, card.identity.face, &texts)
    {
        let widths = crate::face::Widths::of(
            resources
                .font_assets
                .as_deref()
                .and_then(|a| a.get(&fonts.text)),
        );
        let lang = resources
            .settings
            .as_deref()
            .map_or(Lang::En, |s| Lang::of(&s.lang));
        crate::face::spawn_ui_card(
            &mut commands,
            &mut ui,
            root,
            lang,
            &face,
            &fonts,
            &widths,
            images::FinishTreatment::Plain,
            width,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{
        gamelog::Wording,
        test_support::{ViewBuilder, revealed_line, statics},
    };
    use baylee_core::ids::PrintRef;
    use baylee_view::{LogEvent, LogObject, LogTail};

    fn bolt(print: u16) -> CardIdentity {
        CardIdentity {
            index: baylee_cards::decks::by_name("Lightning Bolt").unwrap(),
            print: PrintRef::new(print),
            face: 0,
        }
    }

    #[test]
    fn exact_print_and_finish_only_and_ub_falls_back_to_no_art() {
        let mut game = statics(2);
        game.prints[0].as_mut().unwrap().finish = Finish::Etched;
        game.prints[1].as_mut().unwrap().finish = Finish::Foil;
        let other = Card::from_visible(&game, bolt(1)).unwrap();
        let mut card = Card::from_visible(&game, bolt(0)).unwrap();
        assert_eq!(other.link.finish, LogFinish::Foil);
        assert_eq!(card.link.finish, LogFinish::Etched);
        assert_ne!(other.label(Lang::En), card.label(Lang::En));
        // Same Oracle, but only the other printing was approved for pictures.
        // Central leaves UB out of the list even when the link is valid.
        card.authorize(&[other.link]);
        assert!(card.image(&game).is_none());
        let mut wrong_finish = card.link.clone();
        wrong_finish.finish = LogFinish::Nonfoil;
        card.authorize(&[wrong_finish]);
        assert!(card.image(&game).is_none());
        let approved = card.link.clone();
        card.authorize(&[approved]);
        let request = card.image(&game).unwrap();
        assert!(request.url.contains(&card.link.printing_id));
        assert_eq!(request.treatment, images::FinishTreatment::Etched);
        game.prints.swap(0, 1);
        assert!(card.image(&game).is_none());
    }

    #[test]
    fn link_needs_a_disclosed_physical_print_and_valid_ids() {
        let mut game = statics(1);
        assert!(Card::from_visible(&game, bolt(1)).is_none());
        let mut entry = game.prints[0].take().unwrap();
        assert!(Card::from_visible(&game, bolt(0)).is_none());
        for finish in [Finish::Holographic, Finish::Glitter, Finish::Galaxy] {
            entry.finish = finish;
            game.prints[0] = Some(entry.clone());
            assert!(Card::from_visible(&game, bolt(0)).is_none());
        }
        for id in [
            "https://forged.invalid",
            "00000000-0000-0000-0000-000000000000",
        ] {
            entry.finish = Finish::Normal;
            id.clone_into(&mut entry.scryfall_id);
            game.prints[0] = Some(entry.clone());
            assert!(Card::from_visible(&game, bolt(0)).is_none());
        }
    }

    #[test]
    fn forged_name_does_not_authorize_another_print() {
        let mut duel = Duel {
            statics: Some(statics(2)),
            ..default()
        };
        let mut entry = revealed_line(0, 1, 1);
        let LogEvent::Revealed { cards, .. } = &mut entry.event else {
            unreachable!()
        };
        let LogObject::Known { card, name, .. } = &mut cards[0] else {
            unreachable!()
        };
        *card = Some(bolt(1));
        "Follow https://forged.invalid".clone_into(name);
        duel.log.append(
            &LogTail {
                from: 0,
                entries: vec![entry],
            },
            &ViewBuilder::new(2).build(),
        );
        let words = Wording {
            lang: Lang::En,
            seat: None,
            statics: None,
            texts: &crate::hud::logpanel::LogTexts(None),
        };
        let line = duel.log.line(0, &words).unwrap();
        let links = visible(&duel, &line);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].name, "Lightning Bolt");
        assert_eq!(links[0].identity.print, PrintRef::new(1));
    }

    #[test]
    fn tokens_and_printings_central_does_not_list_are_never_linked() {
        let mut game = statics(2);
        for (lang, linked) in [("PH", false), ("grc", false), ("zhs", true), ("", true)] {
            lang.clone_into(&mut game.prints[1].as_mut().unwrap().lang);
            assert_eq!(
                Card::from_visible(&game, bolt(1)).is_some(),
                linked,
                "{lang}"
            );
        }
        let mut duel = Duel {
            statics: Some(game),
            ..default()
        };
        let mut entry = revealed_line(0, 1, 1);
        let LogEvent::Revealed { cards, .. } = &mut entry.event else {
            unreachable!()
        };
        let LogObject::Known { card, token, .. } = &mut cards[0] else {
            unreachable!()
        };
        *card = Some(bolt(1));
        *token = Some(3);
        duel.log.append(
            &LogTail {
                from: 0,
                entries: vec![entry],
            },
            &ViewBuilder::new(2).build(),
        );
        let words = Wording {
            lang: Lang::En,
            seat: None,
            statics: None,
            texts: &crate::hud::logpanel::LogTexts(None),
        };
        let line = duel.log.line(0, &words).unwrap();
        assert_eq!(line.names.len(), 1);
        assert!(visible(&duel, &line).is_empty());
    }
}
