//! Child of `transforms_remaining`. Actual Brass resolution with oversized hand.
#[allow(clippy::wildcard_imports)]
use super::*;
#[test]
fn brass_discard_offers_the_whole_hand_once_and_draws_the_full_count() {
    for select_all in [false, true] {
        // Real card definitions unchanged; extra ordinary Forests provide the
        // large hand and a sufficiently large library without drawing empty.
        let mut opening = vec![index::FOREST; 900];
        opening.push(index::BRASS_S_TUNNEL_GRINDER);
        let mut e = prepared(&opening, &[], &[]);
        let forests: Vec<_> = e
            .state
            .zones
            .list(ZoneLocation::Hand(P0))
            .iter()
            .copied()
            .filter(|id| {
                e.state
                    .object(*id)
                    .unwrap()
                    .card
                    .is_some_and(|c| c.index == index::FOREST)
            })
            .collect();
        for id in forests.iter().take(600) {
            e.state
                .move_object(
                    *id,
                    ZoneLocation::Library(P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
        let hand_before = e.state.zones.list(ZoneLocation::Hand(P0)).len();
        let library_before = library_size(&e, P0);
        let graveyard_before = e.state.zones.list(ZoneLocation::Graveyard(P0)).len();
        cast(&mut e, index::BRASS_S_TUNNEL_GRINDER);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            options,
            min: 0,
            max,
            ..
        } = e.pending().clone()
        else {
            panic!("expected one hand selection");
        };
        assert_eq!(options.len(), hand_before - 1);
        assert_eq!(max as usize, options.len());
        assert!(max > 255);
        assert_eq!(
            e.state.zones.list(ZoneLocation::Graveyard(P0)).len(),
            graveyard_before
        );
        assert_eq!(library_size(&e, P0), library_before);
        let selected = if select_all { options } else { Vec::new() };
        choose(&mut e, selected.clone());
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        pass_until(&mut e, stack_is_empty);
        assert_eq!(selected.len(), if select_all { hand_before - 1 } else { 0 });
        assert_eq!(
            e.state.zones.list(ZoneLocation::Graveyard(P0)).len(),
            graveyard_before + selected.len()
        );
        assert_eq!(library_size(&e, P0), library_before - selected.len() - 1);
        assert_eq!(
            e.state.zones.list(ZoneLocation::Hand(P0)).len(),
            hand_before
        );
    }
}
