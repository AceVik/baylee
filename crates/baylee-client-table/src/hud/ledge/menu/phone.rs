//! The game menu under a finger: three columns of one kind of row, all of them
//! in sight. On a phone it also has what a larger table keeps beside it, the
//! log, the chat and the standing orders.

use super::{Duel, MenuRevision, Place, answer};
use crate::hud::ledge::switches::{self, SWITCHES, ShelfSwitch};
use crate::hud::{ButtonWeight, MenuAction, MenuButton, UiFonts};
use crate::shellkit::phone;
use crate::ui_button::UiButton;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::social::ChatPhrase;
use bevy::prelude::*;

/// How many rows stand side by side.
const COLUMNS: u16 = 3;
/// The widest the panel is, and a page of it.
const WIDE: f32 = 800.0;
const PAGE: f32 = 520.0;

/// What the rows of the tools say.
#[derive(Clone, PartialEq, Debug)]
pub struct Tools {
    /// Whether each standing order holds, in the order of [`SWITCHES`].
    orders: Option<[bool; 2]>,
    reveal: Option<bool>,
    /// How much of the chat is unread; `None` where there is no chat.
    unread: Option<u32>,
    /// Whether the house's own log has anything in it.
    ai_log: bool,
}

impl Tools {
    pub(super) fn read(
        duel: &Duel,
        prefs: Option<&crate::prefs::Prefs>,
        news: Option<&crate::outside::ChatNews>,
    ) -> Self {
        let orders = prefs
            .filter(|_| switches::stand(duel))
            .map(crate::prefs::Prefs::auto);
        Self {
            orders: orders.map(|orders| SWITCHES.map(|rule| rule.get(orders))),
            reveal: duel.reveal_switch(),
            unread: news.filter(|news| news.door).map(|news| news.unread),
            ai_log: duel.ai_log_heard,
        }
    }
}

/// The panel's frame: from the glass's top to the hand, beside the doors, so
/// that the button that opened it stays free to close it.
pub(super) fn frame(floor: f32, page: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: px(phone::TOP),
        right: px(crate::hud::ledge::PHONE_DOORS),
        width: px(if page { PAGE } else { WIDE }),
        // A narrow phone's doors stay free all the same.
        max_width: Val::Vw(88.0),
        // As high as its rows are, and no higher than the room there is.
        max_height: Val::Px((phone::HEIGHT - phone::TOP - floor - phone::GAP).max(phone::ROW)),
        display: if page { Display::Flex } else { Display::Grid },
        flex_direction: FlexDirection::Column,
        grid_template_columns: RepeatedGridTrack::flex(COLUMNS, 1.0),
        grid_auto_rows: GridTrack::auto(),
        align_content: AlignContent::Start,
        align_items: AlignItems::Stretch,
        row_gap: px(phone::GAP),
        column_gap: px(phone::GAP),
        padding: UiRect::all(px(phone::PAD)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(super::super::STRIP_R)),
        overflow: Overflow::scroll_y(),
        ..default()
    }
}

/// The music's switch and its level are two rows in one cell of the grid.
/// Whoever fills the slot gives it a box of its own.
pub(super) fn in_a_cell(commands: &mut Commands, music: Entity) -> Entity {
    let cell = commands
        .spawn((
            Node {
                grid_row: GridPlacement::span(2),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_child(music);
    cell
}

/// The version and Scryfall's line stand side by side under a rule.
pub(super) fn foot(commands: &mut Commands, rule: Entity, [version, credit]: [Entity; 2]) {
    let across = |node: EntityCommands, from: i16, to: i16| {
        let mut node = node;
        node.entry::<Node>().and_modify(move |mut node| {
            node.grid_column = GridPlacement::start_end(from, to);
            node.margin = UiRect::ZERO;
        });
    };
    across(commands.entity(rule), 1, -1);
    across(commands.entity(version), 1, 2);
    across(commands.entity(credit), 2, -1);
}

/// The rows of what stands beside a larger table.
pub(super) fn rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    next: &MenuRevision,
    rows: &mut Vec<(Place, Entity)>,
) {
    let Some(tools) = &next.tools else {
        return;
    };
    let mut door = |label: &str, action: MenuAction| {
        let row = answer(commands, fonts, label, ButtonWeight::Secondary, None);
        commands.entity(row).insert(MenuButton { action });
        rows.push((Place::Everyday, row));
    };
    door(Phrase::GameLogTitle.text(lang), MenuAction::ToggleLog);
    if let Some(unread) = tools.unread {
        let label = if unread > 0 {
            ChatPhrase::ChatDoor.fill(lang, &[&unread.to_string()])
        } else {
            ChatPhrase::ChatTitle.text(lang).to_string()
        };
        door(&label, MenuAction::ToggleChat);
    }
    if tools.ai_log {
        let house = Phrase::RoomAi.text(lang);
        let label = format!("{house} · {}", Phrase::GameLogTitle.text(lang));
        door(&label, MenuAction::ToggleAiLog);
    }
    for (rule, on) in SWITCHES.into_iter().zip(tools.orders.into_iter().flatten()) {
        rows.push((
            Place::Orders,
            order(commands, fonts, lang, ShelfSwitch::Order(rule), on),
        ));
    }
    if let Some(on) = tools.reveal {
        rows.push((
            Place::Orders,
            order(commands, fonts, lang, ShelfSwitch::KeepRevealReady, on),
        ));
    }
}

/// A standing order's row, which says whether it holds.
fn order(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    rule: ShelfSwitch,
    on: bool,
) -> Entity {
    let state = if on {
        Phrase::SwitchOn
    } else {
        Phrase::SwitchOff
    };
    let label = format!("{}: {}", switches::name(rule).text(lang), state.text(lang));
    let row = answer(commands, fonts, &label, ButtonWeight::Secondary, None);
    let words = switches::words(lang, rule, on, None);
    commands.entity(row).insert((UiButton, rule, words));
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::a11y::AccessibilityNode;

    #[test]
    fn an_order_in_the_menu_says_whether_it_holds() {
        let mut world = World::new();
        for rule in SWITCHES
            .into_iter()
            .map(ShelfSwitch::Order)
            .chain([ShelfSwitch::KeepRevealReady])
        {
            for on in [true, false] {
                let fonts = UiFonts::default();
                let row = order(&mut world.commands(), &fonts, Lang::En, rule, on);
                world.flush();
                let spoken = world.get::<AccessibilityNode>(row).expect("it speaks");
                assert_eq!(spoken.role(), accesskit::Role::Switch);
                assert_eq!(spoken.toggled(), Some(accesskit::Toggled::from(on)));
                assert_eq!(world.get::<ShelfSwitch>(row), Some(&rule));
                let hint = world.get::<crate::hud::Hint>(row).expect("a hold tells");
                assert!(hint.0.contains(switches::name(rule).text(Lang::En)));
            }
        }
    }
}
