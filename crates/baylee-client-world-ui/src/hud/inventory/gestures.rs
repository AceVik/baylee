//! Native secondary clicks and drops share the shell's input gate with
//! primary clicks and keyboard actions. Never move an item speculatively.
use baylee_world_client_core::WorldUiSet;
use baylee_world_protocol::{Command as Intent, Item, Slot, Stack};
use bevy::{
    input::keyboard::Key,
    picking::{
        events::{PointerClick, PointerDragDrop},
        pointer::PointerButton,
    },
    prelude::*,
};

use super::details;
use crate::shell;

pub(crate) struct BagPlugin;
impl Plugin for BagPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BagGesture>()
            .add_observer(secondary)
            .add_observer(drop_item)
            // A new hover can replace the card on the same frame the old
            // animation finishes. Flush that replacement before animating.
            .add_systems(
                Update,
                (details::hover, shell::motion::previews)
                    .chain()
                    .after(shell::draw)
                    .in_set(WorldUiSet),
            );
    }
}

#[derive(Message)]
pub(crate) struct BagGesture(pub(crate) Intent);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cell {
    Bag { slot: u8, stack: Option<Stack> },
    Worn { slot: Slot, item: Option<Item> },
    Portrait,
}

impl Cell {
    pub(super) fn item(self) -> Option<Item> {
        match self {
            Self::Bag { stack, .. } => stack.map(|s| s.item),
            Self::Worn { item, .. } => item,
            Self::Portrait => None,
        }
    }

    pub(super) fn equip(self) -> Option<Intent> {
        let item = self.item().filter(|item| item.equippable())?;
        Some(Intent::Equip {
            item,
            equipped: matches!(self, Self::Bag { .. }),
        })
    }

    pub(super) fn consume(self) -> Option<(u8, Item)> {
        let Self::Bag {
            slot,
            stack: Some(stack),
        } = self
        else {
            return None;
        };
        stack.item.healing()?;
        Some((slot, stack.item))
    }

    pub(super) fn drop_on(self, target: Self, split: bool) -> Option<Intent> {
        match (self, target) {
            (
                Self::Bag {
                    slot: from,
                    stack: Some(stack),
                },
                Self::Bag {
                    slot: to,
                    stack: destination,
                },
            ) if from != to => {
                let count = if split && stack.count > 1 {
                    stack.count / 2
                } else {
                    stack.count
                };
                let count = match destination {
                    Some(other) if other.item == stack.item => {
                        count.min(stack.item.stack_limit().saturating_sub(other.count))
                    }
                    Some(_) if count < stack.count => return None,
                    _ => count,
                };
                (count > 0).then_some(Intent::MoveItem {
                    from,
                    to,
                    count,
                    item: stack.item,
                })
            }
            (Self::Bag { .. }, Self::Portrait) => self.equip(),
            (Self::Bag { .. }, Self::Worn { slot, .. }) if self.item()?.slot() == slot => {
                self.equip()
            }
            (
                Self::Worn {
                    item: Some(item), ..
                },
                Self::Bag { slot, stack: None },
            ) => Some(Intent::UnequipTo { item, slot }),
            (
                Self::Worn {
                    slot,
                    item: Some(_),
                },
                Self::Bag {
                    stack: Some(stack), ..
                },
            ) if stack.item.slot() == slot => target.equip(),
            _ => None,
        }
    }
}

fn secondary(
    event: On<PointerClick>,
    chat: Res<crate::chat::WorldChatFocus>,
    cells: Query<&Cell>,
    mut gestures: MessageWriter<BagGesture>,
) {
    if event.button == PointerButton::Secondary
        && !chat.typing
        && let Ok(cell) = cells.get(event.entity)
        && let Some(request) = cell
            .consume()
            .map(|(slot, item)| Intent::Consume { slot, item })
            .or_else(|| cell.equip())
    {
        gestures.write(BagGesture(request));
    }
}

fn drop_item(
    event: On<PointerDragDrop>,
    cells: Query<&Cell>,
    keys: Option<Res<ButtonInput<Key>>>,
    mut gestures: MessageWriter<BagGesture>,
) {
    let split = keys.is_some_and(|keys| keys.pressed(Key::Shift));
    if event.button == PointerButton::Primary
        && let (Ok(source), Ok(target)) = (cells.get(event.dropped), cells.get(event.entity))
        && let Some(request) = source.drop_on(*target, split)
    {
        gestures.write(BagGesture(request));
    }
}
