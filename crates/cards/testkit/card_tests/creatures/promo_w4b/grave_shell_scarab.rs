//! `crates/cards/sets/2005/src/rav/grave_shell_scarab.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn grave_shell_scarab() -> CardIndex {
    card_index("9d954def-0045-4860-b154-cb64b6835fe0")
}

/// Grave-Shell Scarab ({2}{B}{G}{G} 4/4 Insect):
/// "{1}, Sacrifice this creature: Draw a card."
/// "Dredge 1."
#[test]
fn grave_shell_scarab_sacrifices_to_draw_or_immediately_dredge_1_itself() {
    for dredge in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(dredge),
            &[grave_shell_scarab()],
            &[],
            &[],
            &[],
        );
        let scarab = lk::obj(&e, lk::P0, grave_shell_scarab());
        let lib_before = library_size(&e, lk::P0);

        // Ability 1: {1}, Sacrifice -> Scarab enters GY first, so its own draw offers Dredge 1.
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, lk::P0, grave_shell_scarab(), 1);
        assert_eq!(lk::zone_of(&e, scarab), Zone::Graveyard);

        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::Dredge,
                    ..
                }
            )
        });
        let Pending::ChooseCards {
            options, min, max, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 1));
        assert_eq!(options, vec![scarab]);

        let choice = if dredge { vec![scarab] } else { vec![] };
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: choice })
            .unwrap();
        lk::settle(&mut e);

        assert_eq!(library_size(&e, lk::P0), lib_before - 1);
        if dredge {
            assert_eq!(lk::zone_of(&e, scarab), Zone::Hand);
            assert_eq!(
                e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
                1,
                "1 card milled to graveyard"
            );
        } else {
            assert_eq!(lk::zone_of(&e, scarab), Zone::Graveyard);
            assert_eq!(hand_size(&e, lk::P0), 1, "drew 1 card normally");
        }
    }
}
