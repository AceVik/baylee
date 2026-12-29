//! What stands beside a phone's hand at its right end, on the hand and not
//! on the bar: a chevron that opens it and lets it sink, for whoever does not
//! find the swipe, and once it is open the order its cards are sorted by.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::hand_order::HandOrder;
use crate::shellkit::phone;
use crate::ui_button::Clicks;

/// The column, which rides the hand.
#[derive(Component)]
pub struct HandTools;

/// Opens the hand, or lets it sink.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandChevron;

/// What the column was last drawn from.
#[derive(Resource, Default, Clone, PartialEq)]
pub struct HandToolsRevision {
    /// `None` while there is none.
    stands: Option<(Controls, HandOrder)>,
    lang: Option<Lang>,
    open: bool,
    /// A question asks for the hand: it stays open and has no chevron.
    asked: bool,
}

/// Spawns the column, empty, with the shelf's other retained nodes.
pub(in crate::hud) fn spawn(commands: &mut Commands) -> Entity {
    let hidden = Node {
        display: Display::None,
        ..default()
    };
    commands
        .spawn((
            HandTools,
            crate::hud::hand_drawer::RidesTheHand,
            hidden,
            ZIndex(Z_HAND),
            Pickable::IGNORE,
        ))
        .id()
}

/// Draws the column anew when what it says changes, and answers its chevron.
/// The order's button is a menu's, and answered with those.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub fn sync_hand_tools(
    mut commands: Commands,
    mut presses: Clicks<HandChevron>,
    mut duel: ResMut<Duel>,
    fonts: Option<Res<UiFonts>>,
    settings: Res<crate::settings::ClientSettings>,
    (input, ui): (
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<UiScale>>,
    ),
    mut revision: ResMut<HandToolsRevision>,
    column: Query<(Entity, Option<&Children>), With<HandTools>>,
) {
    if !presses.read().is_empty() {
        duel.toggle_hand_drawer();
    }
    let (Ok((column, inside)), Some(fonts)) = (column.single(), fonts) else {
        return;
    };
    let controls = Controls::of(&duel, input.as_deref(), ui.as_deref());
    let stands = duel.hand_keeps > 0.0 && duel.ending().is_none();
    let next = HandToolsRevision {
        stands: stands.then_some((controls, duel.hand_order)),
        lang: Some(Lang::of(&settings.lang)),
        open: duel.hand_drawer_open(),
        asked: baylee_client_core::handdrawer::needs_the_hand(
            duel.view.as_ref(),
            duel.interaction
                .as_ref()
                .map(baylee_client_core::Interaction::pending),
        ),
    };
    if *revision == next {
        return;
    }
    revision.clone_from(&next);
    for old in inside.into_iter().flatten() {
        commands.entity(*old).try_despawn();
    }
    let (Some((controls, order)), Some(lang)) = (next.stands, next.lang) else {
        commands.entity(column).insert(Node {
            display: Display::None,
            ..default()
        });
        return;
    };
    commands.entity(column).insert(Node {
        position_type: PositionType::Absolute,
        right: px(phone::EDGE),
        // From the bar's lower edge down, so that the upper of the two stands
        // on the hand that peeks.
        bottom: px(0),
        height: px(hand::HAND_ZONE_H - hand::LEDGE_H - phone::HAND_AIR),
        flex_direction: FlexDirection::Column,
        row_gap: px(2.0 * phone::GAP),
        ..default()
    });
    if !next.asked {
        let mark = if next.open {
            crate::hud::glyph::CHEVRON_DOWN
        } else {
            crate::hud::glyph::CHEVRON_UP
        };
        let look = icons::Look::door(false);
        let chevron = icons::icon_button(&mut commands, &fonts, controls, mark, look);
        commands.entity(chevron).insert((
            HandChevron,
            crate::hud::Hint(Phrase::ActHandDrawer.text(lang).to_owned()),
        ));
        commands.entity(column).add_child(chevron);
    }
    if next.open {
        let sort = tools::one(&mut commands, &fonts, lang, controls, order);
        commands.entity(column).add_child(sort);
    }
}
