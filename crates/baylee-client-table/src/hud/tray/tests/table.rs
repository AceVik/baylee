//! The dialog as the table draws it, laid out in a window and with the systems
//! a press and a key go to. What goes in is what a window says, and what comes
//! out is what is seen, what the answer holds and what is sent.

use super::super::drag::{self, CardDrag, DropGap, Lifted, TrayPicture};
use super::super::settle::{self, CardSpots};
use super::*;
use crate::hud::ArrangeTray;
use crate::shellkit::InputClass;
use crate::test_hand::{Hand, wait, window};
use baylee_client_core::Interaction;
use baylee_client_core::arrange::Row;
use baylee_client_core::i18n::Phrase;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, ChoicePrompt, Pending};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::ui::{UiGlobalTransform, UiSystems};
use std::time::Duration;

pub(super) const ME: PlayerId = PlayerId::new(0);
/// No card.
pub(super) const NONE: [u32; 0] = [];
pub(super) const TOP: Row = Row::Pile(0);
pub(super) const BOTTOM: Row = Row::Pile(1);
/// A small desk, and a phone lying on its side in the canvas's units.
pub(super) const DESK: Vec2 = Vec2::new(1280.0, 800.0);
pub(super) const PHONE: Vec2 = Vec2::new(1055.0, 488.0);

pub(super) fn id(n: u32) -> ObjectId {
    ObjectId::new(n, 0)
}

/// The game asks this at a table that looks like this.
pub(super) fn duel(view: PlayerView, asked: Pending) -> crate::Duel {
    let mut duel = crate::Duel {
        statics: Some(statics()),
        ..Default::default()
    };
    duel.receive_view(view);
    duel.receive_choice(asked);
    assert!(duel.browser.answers_here(duel.interaction.as_ref()));
    duel
}

/// Scry over so many cards.
pub(super) fn scry(count: u32) -> crate::Duel {
    scry_with_room(count, count)
}

/// The same with a bottom that takes only so many.
pub(super) fn scry_with_room(count: u32, below: u32) -> crate::Duel {
    let cards: Vec<_> = (1..=count).map(|n| printed(n, 0, "Forest", 1)).collect();
    let asked = Pending::Arrange {
        player: ME,
        cards: cards.iter().map(|card| card.id).collect(),
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, count),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, below),
        ],
        prompt: ArrangePrompt::Scry,
    };
    duel(ViewBuilder::new(2).with_looking_at(cards).build(), asked)
}

/// Up to `max` of the first `offered` of `count` cards in the graveyard.
pub(super) fn choose(count: u32, offered: u32, max: u8) -> crate::Duel {
    let names = [
        "Forest",
        "Island",
        "Swamp",
        "Mountain",
        "Plains",
        "Ankh",
        "Geopede",
        "Dingus Egg",
        "Soul Warden",
        "Tuktuk",
    ];
    let cards: Vec<_> = (1..=count)
        .zip(names.into_iter().cycle())
        .map(|(n, name)| printed(n, 0, name, u16::try_from(n).expect("a few")))
        .collect();
    let asked = Pending::ChooseCards {
        player: ME,
        options: (1..=offered).map(id).collect(),
        min: 0,
        max,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    duel(ViewBuilder::new(2).with_graveyard(0, cards).build(), asked)
}

/// The table with its dialog open.
pub(super) struct Table {
    pub(super) app: App,
    pub(super) window: Entity,
}

pub(super) fn table(duel: crate::Duel, size: Vec2, input: InputClass) -> Table {
    let (mut app, fonts) = crate::face::testing::layout_app();
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    crate::ui_button::install(&mut app);
    super::super::presses::install(&mut app);
    let window = window(&mut app, size);
    crate::hud::lay_the_bar(&mut app, duel);
    app.insert_resource(fonts)
        .insert_resource(input)
        .init_resource::<crate::outside::OuterKeys>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::input::TrayGlide>()
        .init_resource::<bevy::input_focus::InputFocus>()
        .init_resource::<CardDrag>()
        .init_resource::<CardSpots>()
        .add_observer(settle::a_card_leaves)
        .add_observer(settle::a_chosen_card_leaves)
        .add_systems(
            Update,
            (
                (
                    crate::input::browser_takes_the_keyboard,
                    crate::input::keyboard,
                    crate::input::pointer_hover,
                    crate::input::pointer,
                    crate::aside::let_a_reason_go,
                    drag::press_the_cards,
                )
                    .chain()
                    .before(crate::hud::sync_overlay),
                (
                    settle::send_the_cards,
                    settle::settle_the_cards,
                    drag::carry_the_cards,
                    drag::light_the_chosen,
                )
                    .chain()
                    .after(sync_tray),
            ),
        )
        .add_systems(
            PostUpdate,
            (drag::draw_the_carried, settle::start_the_cards)
                .chain()
                .after(UiSystems::Layout)
                .before(UiSystems::PostLayout),
        );
    let mut table = Table { app, window };
    table.wait(200);
    table
}

impl Table {
    pub(super) fn wait(&mut self, ms: u64) {
        wait(&mut self.app, Duration::from_millis(ms));
    }

    pub(super) fn duel(&self) -> &crate::Duel {
        self.app.world().resource::<crate::Duel>()
    }

    pub(super) fn drag(&self) -> &CardDrag {
        self.app.world().resource::<CardDrag>()
    }

    pub(super) fn asked(&self) -> &Interaction {
        self.duel().interaction.as_ref().expect("a question")
    }

    /// The sentence that was said last.
    pub(super) fn says(&self) -> Option<Phrase> {
        match self.duel().last_error {
            Some(crate::Refusal::Said(sentence)) => Some(sentence),
            _ => None,
        }
    }

    pub(super) fn lies(&self, row: Row) -> Vec<u32> {
        let order = self.asked().arrangement().expect("an order");
        order.cards(row).iter().map(|card| card.slot()).collect()
    }

    pub(super) fn picked(&self) -> Vec<u32> {
        self.asked().selected().map(ObjectId::slot).collect()
    }

    /// Where the nodes with `T` that `is` names are drawn.
    pub(super) fn seen<T: Component>(&mut self, is: impl Fn(&T) -> bool) -> Vec<Rect> {
        let world = self.app.world_mut();
        let mut nodes = world.query::<(&T, &ComputedNode, &UiGlobalTransform)>();
        nodes
            .iter(world)
            .filter(|(it, node, _)| is(it) && node.size().x > 0.0)
            .map(|(_, node, at)| {
                let scale = at.matrix2.x_axis.length();
                Rect::from_center_size(at.translation, node.size() * scale)
            })
            .collect()
    }

    pub(super) fn card(&mut self, n: u32) -> Rect {
        self.seen::<TrayCard>(|card| card.object == id(n))[0]
    }

    /// How many times as large as laid out the card is drawn, and its picture.
    pub(super) fn drawn(&mut self, n: u32) -> (f32, f32) {
        let world = self.app.world_mut();
        let mut cards = world.query::<(Entity, &TrayCard)>();
        let mut cards = cards.iter(world);
        let (card, _) = cards.find(|(_, card)| card.object == id(n)).expect("shown");
        let mut next = vec![card];
        let picture = loop {
            let node = next.pop().expect("a card has its picture");
            if world.get::<TrayPicture>(node).is_some() {
                break node;
            }
            let inside = world.get::<Children>(node);
            next.extend(inside.into_iter().flatten());
        };
        let scale = |node| {
            let at = world.get::<UiGlobalTransform>(node).expect("laid out");
            at.to_scale_angle_translation().0.x
        };
        (scale(card), scale(picture))
    }

    /// Where that sentence is read.
    pub(super) fn reads(&mut self, sentence: Phrase) -> Vec<Rect> {
        let lang = Lang::of(
            &self
                .app
                .world()
                .resource::<crate::settings::ClientSettings>()
                .lang,
        );
        self.seen::<Text>(|text| text.0 == sentence.text(lang))
    }

    /// The card that stands `nth` in the list, counted from nothing.
    pub(super) fn listed(&mut self, nth: usize) -> u32 {
        let world = self.app.world_mut();
        let mut cards = world.query::<(&TrayCard, &UiGlobalTransform)>();
        let mut cards: Vec<_> = cards
            .iter(world)
            .map(|(card, at)| (at.translation.y, card.object.slot()))
            .collect();
        cards.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        cards[nth].1
    }

    pub(super) fn pile(&mut self, row: Row) -> Rect {
        self.seen::<ArrangeTray>(|tray| tray.0 == row)[0]
    }

    pub(super) fn hand(&self, touch: bool) -> Hand {
        if touch {
            Hand::finger(self.window, 1)
        } else {
            Hand::mouse(self.window)
        }
    }

    /// Takes hold of the card there, as this hand does.
    pub(super) fn takes_hold(&mut self, hand: &mut Hand, at: Vec2, touch: bool) {
        hand.presses(&mut self.app, at);
        if touch {
            self.wait(220);
        }
    }

    pub(super) fn key(&mut self, code: KeyCode, logical: Key) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: code,
                logical_key: logical.clone(),
                state,
                text: None,
                repeat: false,
                window: self.window,
            });
            self.app.update();
        }
    }

    /// Nothing went to the game, and nothing is held any more.
    pub(super) fn is_at_rest(&mut self) {
        self.wait(100);
        assert_eq!(self.duel().outbox(), [], "a drag sends nothing");
        assert!(!self.drag().carries() && !self.drag().takes_the_click());
        assert_eq!(self.seen::<DropGap>(|_| true), []);
        assert_eq!(self.seen::<Lifted>(|_| true), []);
        assert_eq!(self.duel().ability_menu, None);
    }
}

/// Each way a card is carried: on a desk with a mouse, on a desk with a
/// finger, and on a phone.
pub(super) const HANDS: [(Vec2, InputClass, bool); 3] = [
    (DESK, InputClass::Pointer, false),
    (DESK, InputClass::Touch, true),
    (PHONE, InputClass::Touch, true),
];
