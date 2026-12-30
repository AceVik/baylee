//! PLANE-DIE: the kit can deal a partial plane for a test.
use super::*;

#[test]
fn chaos_excludes_the_controller_of_the_creature_and_the_plane_stays_out() {
    let plane = card_index("43a23de7-0738-4b03-b87d-5a7d1144825c");
    assert!(!baylee_cards::planes().any(|d| d.index == plane));
    for (controller, other) in [(P0, P1), (P1, P0)] {
        let mut e = game(plane, "", "Grizzly Bears;1:Grizzly Bears");
        main_phase(&mut e);
        let bear = perm(&e, controller, "Grizzly Bears");
        chaos(&mut e);
        target(&mut e, bear);
        settle(&mut e);
        assert!(tokens_of(&e, controller).is_empty());
        let copies = tokens_of(&e, other);
        assert_eq!(copies.len(), 1);
        leave(&mut e);
        assert_eq!(power_of(&e, copies[0]), Some(2));
    }
}
