//! The name and the cost of a phone's hand cards, in letters large enough to
//! be read. The peeking hand shows the head of each card, and the print's own
//! line there is five points high.

use crate::cardtext::CardTexts;
use crate::hud::{
    HAND_CARD_W, HandCardVisual, HandRowCard, UiFonts, card_radius, palette, tf_bold,
};
use crate::{Duel, face};
use baylee_client_core::manapip;
use baylee_client_core::tableview::TableFrame;
use baylee_client_kit::elide::ElideText;
use baylee_core::ids::ObjectId;
use bevy::prelude::*;

/// How large the name is written, and the line it stands in.
const NAME_PT: f32 = 10.5;
const LINE: f32 = 18.0;
const PIP: f32 = 14.0;
/// The room at the card's rounded sides.
const SIDE: f32 = 4.0;
/// How far the line covers the print under it.
const GROUND: f32 = 0.9;

/// The line over a hand card's own name.
#[derive(Component)]
pub struct HandTitle;

/// The name in it, of this card.
#[derive(Component)]
pub struct HandName(ObjectId);

/// Writes every card's name and cost over the print's as its node arrives.
/// Only a phone's hand has them.
pub fn title_the_hand(
    mut commands: Commands,
    duel: Res<Duel>,
    texts: Option<Res<CardTexts>>,
    fonts: Option<Res<UiFonts>>,
    cards: Query<(Entity, &HandCardVisual), Added<HandRowCard>>,
) {
    if cards.is_empty() || duel.canvas_frame != Some(TableFrame::Phone) {
        return;
    }
    let (Some(fonts), Some(texts), Some(view)) = (fonts, texts, duel.view.as_ref()) else {
        return;
    };
    for (node, card) in &cards {
        let Some(held) = view.hand.iter().find(|held| held.id == card.object) else {
            continue;
        };
        let shown = face::of_hand(held, &texts);
        let name = commands
            .spawn((
                HandTitle,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(HAND_CARD_W),
                    height: px(LINE),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(px(SIDE)),
                    border_radius: BorderRadius {
                        bottom_left: px(0).into(),
                        bottom_right: px(0).into(),
                        ..card_radius(HAND_CARD_W)
                    },
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND.with_alpha(GROUND)),
                Pickable::IGNORE,
            ))
            .id();
        // A name is cut to its parent's whole width, margins included, so the
        // margins are the grandparent's.
        commands.entity(name).with_children(|line| {
            line.spawn((
                Node {
                    width: percent(100),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child((
                HandName(card.object),
                Text::new(shown.name.clone()),
                ElideText::new(shown.name),
                tf_bold(&fonts, NAME_PT),
                TextLayout::no_wrap(),
                TextColor(palette::DOCK_INK),
                Pickable::IGNORE,
            ));
        });
        commands.entity(node).add_child(name);
        if shown.cost.is_empty() {
            continue;
        }
        let cost = commands
            .spawn((
                HandTitle,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(0),
                    top: px(LINE),
                    height: px(PIP + 2.0),
                    align_items: AlignItems::Center,
                    column_gap: px(1),
                    padding: UiRect::horizontal(px(2)),
                    border_radius: BorderRadius::bottom_left(px(5)),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND.with_alpha(GROUND)),
                Pickable::IGNORE,
            ))
            .id();
        for symbol in shown.cost {
            let pip = crate::manaui::spawn_pip(&mut commands, &fonts, manapip::pip(symbol), PIP);
            commands.entity(cost).add_child(pip);
        }
        commands.entity(node).add_child(cost);
    }
}

/// A card's words in the player's language may arrive after its node.
#[allow(clippy::needless_pass_by_value)] // a Bevy system
pub fn name_the_hand_anew(
    duel: Res<Duel>,
    texts: Option<Res<CardTexts>>,
    mut names: Query<(&HandName, &mut Text, &mut ElideText)>,
) {
    let (Some(texts), Some(view)) = (texts, duel.view.as_ref()) else {
        return;
    };
    if !texts.is_changed() {
        return;
    }
    for (card, mut text, mut line) in &mut names {
        let Some(held) = view.hand.iter().find(|held| held.id == card.0) else {
            continue;
        };
        let name = face::of_hand(held, &texts).name;
        if line.full() != name {
            text.0.clone_from(&name);
            *line = ElideText::new(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> UiFonts {
        UiFonts {
            text: default(),
            medium: default(),
            bold: default(),
            italic: default(),
            medium_italic: default(),
            serif: default(),
            serif_italic: default(),
            icons: default(),
            signs: default(),
            mana: default(),
        }
    }

    fn titles(frame: TableFrame) -> usize {
        let mut duel = crate::reachable_tests::duel_holding_a_sorcery();
        duel.canvas_frame = Some(frame);
        let object = duel.view.as_ref().unwrap().hand[0].id;
        let mut app = App::new();
        app.insert_resource(duel)
            .init_resource::<CardTexts>()
            .insert_resource(fonts())
            .add_systems(Update, title_the_hand);
        app.world_mut()
            .spawn((HandCardVisual { object }, HandRowCard, Node::default()));
        app.update();
        app.update();
        let mut titles = app.world_mut().query::<&HandTitle>();
        titles.iter(app.world()).count()
    }

    #[test]
    fn a_phones_hand_is_titled_once_and_no_other() {
        assert_eq!(titles(TableFrame::Phone), 2, "its name and its cost");
        assert_eq!(titles(TableFrame::Wide), 0);
    }

    #[test]
    fn a_name_follows_the_cards_words_when_they_arrive_late() {
        let mut duel = crate::reachable_tests::duel_holding_a_sorcery();
        duel.canvas_frame = Some(TableFrame::Phone);
        let held = duel.view.as_ref().unwrap().hand[0].clone();
        let mut app = App::new();
        app.insert_resource(duel)
            .init_resource::<CardTexts>()
            .insert_resource(fonts())
            .add_systems(Update, (name_the_hand_anew, title_the_hand).chain());
        app.world_mut().spawn((
            HandCardVisual { object: held.id },
            HandRowCard,
            Node::default(),
        ));
        app.update();
        let said = |app: &mut App| {
            app.update();
            let mut names = app.world_mut().query_filtered::<&Text, With<HandName>>();
            names.single(app.world()).unwrap().0.clone()
        };
        assert_eq!(said(&mut app), held.name);
        let german = crate::cardtext::fixture::german(&held.name, "Ein deutscher Name", None);
        app.insert_resource(CardTexts::filed_for_its_language(german));
        assert_eq!(said(&mut app), "Ein deutscher Name");
    }
}
