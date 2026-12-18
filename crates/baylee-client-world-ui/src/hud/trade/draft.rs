//! Keep both sides local until a reviewed offer is sent. A gold edit has
//! a separate value so Escape restores the original amount.
use super::{Character, Intent, Item, Snapshot, TradeSide, Uuid, available};
use baylee_client_core::Phrase;
use bevy::input::keyboard::Key;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    Give,
    Receive,
}

impl Side {
    pub(super) fn label(self) -> Phrase {
        match self {
            Self::Give => Phrase::WorldGive,
            Self::Receive => Phrase::WorldReceive,
        }
    }

    pub(super) fn limit(self, me: &Character) -> u32 {
        match self {
            Self::Give => me.gold,
            Self::Receive => u32::MAX - me.gold,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Edit {
    Items(Side),
    Select(Item),
    Remove(Side),
    Gold(Side),
    Digit(u8),
    Erase,
    Clear,
    Step(i32),
    All,
    Done,
    Back,
    Review,
}

impl Edit {
    pub(crate) fn key(key: &Key) -> Option<Self> {
        match key {
            Key::Character(s) if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {
                Some(Self::Digit(s.as_bytes()[0] - b'0'))
            }
            Key::Backspace => Some(Self::Erase),
            Key::Delete => Some(Self::Clear),
            Key::Enter => Some(Self::Done),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Amount {
    pub side: Side,
    // Keep an excessive amount visible and uncommittable. Never silently
    // turn a mistyped large amount into a valid, smaller payment.
    pub value: u64,
    pub replace: bool,
}

impl Amount {
    pub fn valid(self, me: &Character) -> bool {
        self.value <= u64::from(self.side.limit(me))
    }

    fn apply(&mut self, me: &Character, edit: Edit) {
        let limit = u64::from(self.side.limit(me));
        self.value = match edit {
            Edit::Digit(n) => {
                let base = if self.replace { 0 } else { self.value };
                if base > u64::from(u32::MAX) {
                    return;
                }
                base * 10 + u64::from(n)
            }
            Edit::Erase if !self.replace => self.value / 10,
            Edit::Clear | Edit::Erase => 0,
            Edit::Step(delta) if self.valid(me) => self
                .value
                .saturating_add_signed(i64::from(delta))
                .min(limit),
            Edit::All if self.side == Side::Give => limit,
            _ => return,
        };
        self.replace = false;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Page {
    #[default]
    Terms,
    Items(Side),
    Gold(Amount),
    Review,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct OfferDraft {
    pub(super) give: TradeSide,
    pub(super) receive: TradeSide,
    pub(super) page: Page,
}

impl OfferDraft {
    pub(crate) fn typing(self) -> bool {
        matches!(self.page, Page::Gold(_))
    }

    pub(crate) fn back(&mut self) -> bool {
        std::mem::take(&mut self.page) != Page::Terms
    }

    pub(super) fn side(self, side: Side) -> TradeSide {
        match side {
            Side::Give => self.give,
            Side::Receive => self.receive,
        }
    }

    fn set_item(&mut self, side: Side, item: Option<Item>) {
        match side {
            Side::Give => self.give.item = item,
            Side::Receive => self.receive.item = item,
        }
    }

    pub(super) fn allows_gold(self, side: Side) -> bool {
        match side {
            Side::Give => self.receive.gold == 0,
            Side::Receive => self.give.gold == 0,
        }
    }

    pub(super) fn allowed(self, me: &Character, side: Side, item: Item) -> bool {
        match side {
            Side::Give => Some(item) != self.receive.item && me.can_give(item),
            Side::Receive => me
                .barter(
                    self.give,
                    TradeSide {
                        item: Some(item),
                        gold: self.receive.gold,
                    },
                )
                .is_some(),
        }
    }

    pub(super) fn valid(self, me: &Character) -> bool {
        self.give.valid_offer(self.receive) && me.barter(self.give, self.receive).is_some()
    }

    pub(crate) fn request(self, view: &Snapshot, with: Uuid) -> Option<Intent> {
        (self.page == Page::Review
            && view.trade.is_none()
            && available(view, with)
            && self.valid(&view.me))
        .then_some(Intent::Barter {
            with,
            give: self.give,
            receive: self.receive,
        })
    }

    pub(crate) fn apply(&mut self, me: &Character, edit: Edit) {
        match (self.page, edit) {
            (_, Edit::Back) => self.page = Page::Terms,
            (Page::Terms, Edit::Items(side)) => self.page = Page::Items(side),
            (Page::Terms, Edit::Remove(side)) => self.set_item(side, None),
            (Page::Items(side), Edit::Select(item)) if self.allowed(me, side, item) => {
                self.set_item(side, Some(item));
                self.page = Page::Terms;
            }
            (Page::Terms, Edit::Gold(side)) if self.allows_gold(side) => {
                self.page = Page::Gold(Amount {
                    side,
                    value: u64::from(self.side(side).gold),
                    replace: true,
                });
            }
            (Page::Gold(amount), Edit::Done) if amount.valid(me) => {
                match amount.side {
                    Side::Give => self.give.gold = amount.value as u32,
                    Side::Receive => self.receive.gold = amount.value as u32,
                }
                self.page = Page::Terms;
            }
            (Page::Gold(mut amount), _) => {
                amount.apply(me, edit);
                self.page = Page::Gold(amount);
            }
            (Page::Terms, Edit::Review) if self.valid(me) => self.page = Page::Review,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;

    #[test]
    fn a_reviewed_mixed_offer_is_rechecked_against_the_current_snapshot() {
        let mut view = snapshot();
        let other = view.actors[0].id;
        assert!(view.me.grant(Item::Band));
        let mut offer = OfferDraft::default();
        for action in [
            Edit::Items(Side::Give),
            Edit::Select(Item::Band),
            Edit::Gold(Side::Give),
            Edit::Digit(5),
            Edit::Done,
            Edit::Items(Side::Receive),
            Edit::Select(Item::Charm),
        ] {
            offer.apply(&view.me, action);
        }
        assert!(offer.request(&view, other).is_none());
        offer.apply(&view.me, Edit::Review);
        assert_eq!(
            offer.request(&view, other),
            Some(Intent::Barter {
                with: other,
                give: TradeSide {
                    item: Some(Item::Band),
                    gold: 5
                },
                receive: Item::Charm.into(),
            })
        );
        view.me.gold = 4;
        assert!(offer.request(&view, other).is_none());
        view.me.gold = 5;
        view.actors[0].busy = true;
        assert!(offer.request(&view, other).is_none());
        view.actors[0].busy = false;
        assert!(offer.back());
        assert!(offer.request(&view, other).is_none());
    }

    #[test]
    fn excessive_amounts_stay_visible_until_corrected_and_never_wrap() {
        let mut view = snapshot();
        view.me.gold = u32::MAX;
        let mut offer = OfferDraft::default();
        offer.apply(&view.me, Edit::Gold(Side::Give));
        for digit in "4294967296".bytes() {
            offer.apply(&view.me, Edit::Digit(digit - b'0'));
        }
        offer.apply(&view.me, Edit::Done);
        assert!(offer.typing() && offer.give.is_empty());
        offer.apply(&view.me, Edit::Erase);
        offer.apply(&view.me, Edit::Digit(5));
        offer.apply(&view.me, Edit::Done);
        assert_eq!(offer.give.gold, u32::MAX);
        assert!(!offer.typing());
    }
}
