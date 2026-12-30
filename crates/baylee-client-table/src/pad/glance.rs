//! The large picture of the card the focus rests on.
//!
//! A mouse that stands on a card asks for its picture, and goes away from it
//! when it has been read. The focus of a controller always stands somewhere,
//! and a picture that followed it would stand over the table for whole turns.
//! So it comes when the focus was moved and then rests, and goes again by
//! itself; one button holds it open.

use baylee_core::ids::ObjectId;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::reach::{Reached, drawn_at};
use crate::Duel;
use crate::hud::{ChoicePreview, HandCardVisual, TrayCard};
use crate::table::{CardVisual, TableCamera};

/// How long the focus rests on a card before its picture comes, in seconds.
/// Whoever walks past a card does not ask for it.
const RESTS: f64 = 0.45;
/// How long the picture stands without another move.
const STAYS: f64 = 6.0;

/// What a frame of the controller means for the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Does {
    /// Nothing was touched.
    Nothing,
    /// The focus was sent somewhere.
    Moves,
    /// A page of what the picture says was turned.
    Reads,
    /// The button that holds the picture open.
    Holds,
    /// Anything else.
    Acts,
}

/// What has happened at the table so far: the question that stands, and the
/// last change of the game. Another one is somebody's action.
pub(super) type Scene = (u64, Option<u64>);

/// Whether the picture stands.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Glance {
    /// When the focus was moved, until the picture has come.
    moved: Option<f64>,
    /// Until when the picture stands.
    until: Option<f64>,
    /// It is held open.
    held: bool,
    scene: Scene,
}

impl Glance {
    /// Takes one frame. What is held open stays through everything the others
    /// do; the player lets go of it, by the button, by a move or by any deed.
    pub(super) fn turn(&mut self, does: Does, scene: Scene, now: f64) {
        if self.scene != scene {
            self.scene = scene;
            self.until = None;
        }
        match does {
            Does::Nothing => {}
            Does::Moves => {
                *self = Self {
                    moved: Some(now),
                    scene,
                    ..Self::default()
                }
            }
            Does::Reads => self.until = self.until.map(|_| now + STAYS),
            Does::Holds => {
                *self = Self {
                    held: !self.held,
                    scene,
                    ..Self::default()
                }
            }
            Does::Acts => self.goes(),
        }
        if self.moved.is_some_and(|moved| now - moved >= RESTS) {
            self.moved = None;
            self.until = Some(now + STAYS);
        }
        self.until = self.until.filter(|until| now < *until);
    }

    fn goes(&mut self) {
        *self = Self {
            scene: self.scene,
            ..Self::default()
        };
    }

    /// Whether it is held open.
    #[must_use]
    pub const fn held(&self) -> bool {
        self.held
    }

    const fn stands(&self) -> bool {
        self.held || self.until.is_some()
    }
}

/// A card and where it is drawn, in the window's own points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Card {
    /// The card.
    pub card: ObjectId,
    /// Where.
    pub place: Rect,
}

/// The card whose picture stands.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Looks {
    /// It, and where it was drawn as the picture came. A card in hand goes on
    /// moving under the focus, and the picture does not move with it.
    pub at: Card,
    /// The picture is held open.
    pub held: bool,
}

/// The card whose picture a controller asks for, for what draws it.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Looked(pub Option<Looks>);

/// The cards as they are drawn, and the one the focus stands on.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Cards<'w, 's> {
    duel: Option<Res<'w, Duel>>,
    reached: Option<Res<'w, Reached>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    rows: Query<
        'w,
        's,
        (
            Option<&'static ChoicePreview>,
            Option<&'static TrayCard>,
            Option<&'static HandCardVisual>,
        ),
    >,
    drawn: Query<
        'w,
        's,
        (
            &'static HandCardVisual,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    table: Query<'w, 's, (Entity, &'static CardVisual)>,
    places: Query<'w, 's, &'static GlobalTransform>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<TableCamera>>,
}

impl Cards<'_, '_> {
    /// The card the focus stands on: the ring's, or the cursor's where there is
    /// no ring.
    pub(super) fn focus(&self) -> Option<Card> {
        let points = |place: Rect| {
            let by = self.windows.single().map_or(1.0, Window::scale_factor);
            Rect::from_corners(place.min / by, place.max / by)
        };
        if let Some(at) = self.reached.as_deref().and_then(|reached| reached.0) {
            let (row, tray, hand) = self.rows.get(at.control).ok()?;
            let card = row
                .map(|row| row.object)
                .or_else(|| tray.map(|card| card.object))
                .or_else(|| hand.map(|card| card.object))?;
            let place = points(at.place);
            return Some(Card { card, place });
        }
        let duel = self.duel.as_deref()?;
        let card = duel.hovered?;
        let in_hand = self.drawn.iter().find(|(drawn, ..)| drawn.object == card);
        let place = in_hand
            .map(|(_, node, at)| points(drawn_at(node, at)))
            .or_else(|| {
                let (entity, _) = self.table.iter().find(|(_, drawn)| drawn.object == card)?;
                crate::input::card_on_screen(entity, &self.places, &self.camera)
            });
        // One that lies in a pile is drawn by no card of its own.
        let nowhere = || {
            duel.view.as_ref()?.object(card)?;
            let window = self.windows.single().ok()?;
            let middle = window.size() / 2.0;
            Some(Rect::from_corners(middle, middle))
        };
        let place = place.or_else(nowhere)?;
        Some(Card { card, place })
    }
}

/// Puts the picture up and takes it away. Held open over nothing, it is let go
/// of, so that the button means the next card.
pub(super) fn look(mut glance: ResMut<Glance>, cards: Cards, mut looked: ResMut<Looked>) {
    let at = glance.stands().then(|| cards.focus()).flatten();
    if at.is_none() && glance.held {
        glance.goes();
    }
    let held = glance.held;
    looked.set_if_neq(Looked(at.map(|at| {
        let stood = looked.0.filter(|looks| looks.at.card == at.card);
        Looks {
            at: stood.map_or(at, |looks| looks.at),
            held,
        }
    })));
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALM: Scene = (1, Some(7));

    /// The picture after `does`, and then after `rest` seconds of nothing.
    fn after(glance: &mut Glance, does: Does, now: &mut f64, rest: f64) -> bool {
        glance.turn(does, CALM, *now);
        *now += rest;
        glance.turn(Does::Nothing, CALM, *now);
        glance.stands()
    }

    #[test]
    fn it_comes_when_the_focus_rests_and_goes_by_itself() {
        let (mut glance, mut now) = (Glance::default(), 5.0);
        assert!(!after(&mut glance, Does::Nothing, &mut now, 60.0));
        // On the way from card to card nothing comes up.
        for _ in 0..8 {
            assert!(!after(&mut glance, Does::Moves, &mut now, 0.3));
        }
        assert!(after(&mut glance, Does::Nothing, &mut now, 0.3));
        // Read for a while, and read on by a page.
        assert!(after(&mut glance, Does::Nothing, &mut now, 5.0));
        assert!(after(&mut glance, Does::Reads, &mut now, 5.0));
        assert!(!after(&mut glance, Does::Nothing, &mut now, 1.5));
        assert!(!after(&mut glance, Does::Reads, &mut now, 0.1));
        assert!(!after(&mut glance, Does::Nothing, &mut now, 60.0));
    }

    #[test]
    fn a_deed_a_question_and_somebody_elses_action_end_it() {
        let (mut glance, mut now) = (Glance::default(), 5.0);
        assert!(after(&mut glance, Does::Moves, &mut now, 0.5));
        assert!(!after(&mut glance, Does::Acts, &mut now, 0.0));
        assert!(!after(&mut glance, Does::Nothing, &mut now, 3.0));
        for scene in [(2, Some(7)), (1, Some(8))] {
            assert!(after(&mut glance, Does::Moves, &mut now, 0.5));
            glance.turn(Does::Nothing, scene, now);
            assert!(!glance.stands(), "{scene:?}");
            // And it does not come back by itself.
            glance.turn(Does::Nothing, scene, now + 3.0);
            assert!(!glance.stands(), "{scene:?}");
        }
    }

    #[test]
    fn held_open_it_stays_until_the_player_goes_on() {
        let (mut glance, mut now) = (Glance::default(), 5.0);
        // With no picture up yet, the button brings it at once.
        assert!(after(&mut glance, Does::Holds, &mut now, 600.0));
        glance.turn(Does::Nothing, (9, Some(9)), now);
        assert!(glance.stands() && glance.held());
        glance.turn(Does::Holds, (9, Some(9)), now);
        assert!(!glance.stands());
        // A move goes on to the next card, whose picture is not held.
        after(&mut glance, Does::Holds, &mut now, 1.0);
        assert!(!after(&mut glance, Does::Moves, &mut now, 0.1));
        assert!(after(&mut glance, Does::Nothing, &mut now, 0.5) && !glance.held());
        after(&mut glance, Does::Holds, &mut now, 1.0);
        assert!(glance.held());
        assert!(!after(&mut glance, Does::Acts, &mut now, 1.0));
    }
}
