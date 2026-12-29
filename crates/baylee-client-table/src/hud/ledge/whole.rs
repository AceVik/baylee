//! *All* of a fanned pile, for a finger: what a mouse does with Shift.
//!
//! A pile of twelve tokens is opened to pick some of them. The question it
//! answers often wants every one, and a finger has no Shift to say so.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::ui_button::{Clicks, UiButton};

/// The button, with the pile it takes.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholePile(ObjectId);

/// The open pile the standing question may take whole, and how many it is.
pub(super) fn pile(duel: &Duel) -> Option<(ObjectId, usize)> {
    let asked = duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.is_mine() && i.legal_actions().is_none());
    let fan = duel.permanent_fan.as_ref().filter(|_| asked)?;
    let whole = fan.whole(duel.board.as_ref()?, fan.anchor())?;
    (whole.len() > 1).then(|| (fan.anchor(), whole.len()))
}

pub(super) fn button(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    controls: Controls,
    (anchor, count): (ObjectId, usize),
) -> Entity {
    let words = Phrase::WholePile.fill(lang, &[&count.to_string()]);
    let button = controls.answer(commands, fonts, &words, Weight::Secondary, None);
    commands
        .entity(button)
        .insert((WholePile(anchor), UiButton));
    button
}

/// Takes the whole pile into the answer, or out of it again.
pub fn take_the_whole_pile(mut presses: Clicks<WholePile>, mut duel: ResMut<Duel>) {
    for WholePile(anchor) in presses.read() {
        if pile(&duel).is_some_and(|(standing, _)| standing == anchor) {
            crate::input::activate(&mut duel, anchor, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_button::testing;
    use baylee_client_core::board::PermanentFan;
    use baylee_client_core::interaction::Interaction;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::ids::{Defender, PlayerId};
    use baylee_engine::choice::Pending;

    /// Six soldiers that may attack, their pile opened for a finger.
    fn soldiers() -> Duel {
        let me = PlayerId::new(0);
        let ids: Vec<ObjectId> = (7..13).map(|id| ObjectId::new(id, 0)).collect();
        let mut duel = Duel {
            view: Some(
                ViewBuilder::new(2)
                    .with_battlefield(0, (7..13).map(|id| token(id, 0, "Soldier", 1, 1)))
                    .build(),
            ),
            interaction: Some(Interaction::new(
                Pending::ChooseAttackers {
                    alone: Vec::new(),
                    minimum_required: None,
                    player: me,
                    attackers: ids.clone(),
                    defenders: vec![Defender::Player(PlayerId::new(1))],
                    required: Vec::new(),
                    limits: Vec::new(),
                },
                me,
            )),
            permanent_fan: Some(PermanentFan::first(ids[0])),
            ..Default::default()
        };
        crate::rebuild_board(&mut duel);
        duel
    }

    #[test]
    fn one_tap_takes_the_whole_pile_and_the_next_gives_it_back() {
        let duel = soldiers();
        let (anchor, count) = pile(&duel).expect("an open pile in a question");
        assert_eq!(count, 6);
        let mut app = testing::app();
        app.insert_resource(duel)
            .add_systems(Update, take_the_whole_pile);
        let button = app.world_mut().spawn((WholePile(anchor), UiButton)).id();
        for taken in [6, 0] {
            testing::click(&mut app, button);
            app.update();
            let duel = app.world().resource::<Duel>();
            assert_eq!(
                duel.interaction.as_ref().unwrap().selected().count(),
                taken,
                "the pile was not taken whole"
            );
            assert!(duel.outbox().is_empty(), "taking is not sending");
        }
    }

    #[test]
    fn a_shut_pile_and_a_free_turn_offer_nothing_to_take() {
        let mut duel = soldiers();
        duel.permanent_fan = None;
        crate::rebuild_board(&mut duel);
        assert!(pile(&duel).is_none());
        let mut duel = soldiers();
        duel.interaction = None;
        assert!(pile(&duel).is_none());
    }
}
