//! When a card could be cast, as far as a seat's own view can tell.
//!
//! The engine answers this properly in `casting::timing_allows`, and what it
//! offers in `LegalActions::castable` is the authority. This is the *other*
//! half of the client's hand: [`crate::manaplan`] finds the lands that would
//! pay for a card the engine has **not** offered yet, and the client lights
//! that card and taps them on the player's behalf. That offer was made on
//! affordability alone. It never asked what turn it was.
//!
//! So a sorcery in hand lit up, and could be clicked, on an opponent's turn,
//! in the middle of combat, and — the case the owner reported — with a spell
//! still on the stack. The lands came tapped, and then the engine refused the
//! cast that was supposed to follow, which is worse than never offering: the
//! mana empties at the end of the step and the turn's lands are gone.
//!
//! # What a view cannot see
//!
//! Two effects move this line, and they are no longer the same case. Teferi's
//! `{2}{U}` static puts an opponent's every spell back to sorcery speed, and
//! **the view carries it** — `PlayerView::sorcery_lock`, the permanent
//! itself, since `VIEW_VERSION` 18 — so [`allows`] asks for it rather than
//! guessing. His +1, which gives its controller's sorceries flash, is also
//! read off `GameState` by the engine and projected via `sorceries_have_flash`.
//!
//! Because the view now carries both, the client correctly lights up sorceries
//! at instant speed when the +1 is active, avoiding the frustration of having
//! to manually float mana for the engine to allow the cast.

use baylee_core::types::TypeSet;
use baylee_view::{Phase, PlayerView};

/// Whether this seat is inside a window a sorcery could be cast in
/// (CR 307.1): a main phase of its own turn, with an empty stack.
///
/// Priority is the fourth condition and is not checked here, because the only
/// caller is inside a `Pending::Priority` addressed to this seat — the engine
/// asking the question *is* the seat having priority.
///
/// "Its own turn" is the turn of the player whose cards the decision uses
/// ([`crate::decision::resource_player`]): a seat that controls another
/// player's turn (Mindslaver, CR 724.5) casts that player's sorceries in
/// that player's main phase, which is not the seat's own turn.
#[must_use]
pub fn sorcery_window(view: &PlayerView) -> bool {
    matches!(view.phase, Phase::FirstMain | Phase::SecondMain)
        && view.is_active(crate::decision::resource_player(view))
        && view.stack.is_empty()
}

/// Whether a card with these characteristics could be cast right now.
///
/// `flash` is the printed keyword (CR 702.8a), which the caller looks up in
/// the card registry — a `HandObject` carries types but no keywords, and a
/// view has no reason to grow a field for something the client already has
/// the card for.
///
/// # The locks and the exceptions
///
/// [`PlayerView::sorcery_lock`] is Teferi, Time Raveler's static: this seat
/// may cast a spell only when it could cast a sorcery. So it does not merely
/// remove one of the three ways in — it replaces all of them, because the
/// rule is about *when a spell may be cast at all* and not about what an
/// instant is. Flash goes with it for the same reason: the keyword says this
/// card may be cast as though it were an instant (CR 702.8a), and the lock
/// has just said that an instant may not be cast either.
///
/// Conversely, [`PlayerView::sorceries_have_flash`] is Teferi's +1 ability,
/// which allows its controller to cast sorceries as though they had flash,
/// and [`PlayerView::flash_types`] the same for the types an effect such as
/// Alchemist's Refuge names.
#[must_use]
pub fn allows(view: &PlayerView, types: TypeSet, flash: bool) -> bool {
    if view.sorcery_lock.is_some() {
        return sorcery_window(view);
    }
    types.contains(TypeSet::INSTANT)
        || flash
        || sorcery_window(view)
        || (view.sorceries_have_flash && types.contains(TypeSet::SORCERY))
        || types.intersects(view.flash_types)
}

/// Whether the engine's offer lets `card` be cast now the way `kind` names,
/// its timing asked with every grant in play.
///
/// [`allows`] reads printed flash and the two grants the view carries. An
/// effect that lets spells matching a filter be cast as though they had
/// flash (`Modifier::GrantFlash`, CR 601.3b: Sigarda's Aid's "Aura and
/// Equipment spells", Hungering Yeti on itself) rides on no field of the
/// view, and the view stays at its version. The engine asked the timing
/// with it: a card in `castable` or `payable` may be cast now, and where it
/// names the card's ways (`cast_ways`) the way asked about is among them.
/// The card alone is not enough: `payable` holds a card for any of its ways,
/// and an Adventure's instant half, a back face or a disguise would let the
/// front through. Where no way is named, the ordinary one is offered only
/// for a card whose ways the engine never names ([`ordinary_alone`]).
#[must_use]
pub fn offered_way(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    card: baylee_core::ids::ObjectId,
    kind: baylee_engine::choice::CastModeKind,
) -> bool {
    if !legal.castable_once_paid(card) {
        return false;
    }
    let mut ways = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == card)
        .peekable();
    if ways.peek().is_none() {
        return kind == baylee_engine::choice::CastModeKind::Normal && ordinary_alone(view, card);
    }
    ways.any(|(_, way)| way.kind == kind)
}

/// [`offered_way`] for the ordinary cast, by the card's printed cost.
#[must_use]
pub fn offered_ordinary(
    view: &PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    card: baylee_core::ids::ObjectId,
) -> bool {
    offered_way(
        view,
        legal,
        card,
        baylee_engine::choice::CastModeKind::Normal,
    )
}

/// Whether the engine leaves `card`'s ways unnamed because the ordinary one
/// is all it has: a card in this seat's hand or command zone that prints no
/// way at a price of its own (`casting::has_priced_ways`). The engine names
/// the ways of every other card it offers (`offer_cast_ways`), so where it
/// names none for one — a card an effect has the seat cast while it
/// resolves, whose ways it skips, or one whose options failed — its offer
/// is no word on the ordinary way. A way an effect gives a card (a granted
/// alternative cost, sneak) also has the engine name its ways; the view
/// does not carry those grants, so this reads the print alone.
fn ordinary_alone(view: &PlayerView, card: baylee_core::ids::ObjectId) -> bool {
    let player = crate::decision::resource_player(view);
    crate::decision::hand(view)
        .iter()
        .find(|held| held.id == card)
        .map(|held| held.card)
        .or_else(|| {
            view.command
                .get(usize::from(player.get()))
                .and_then(|zone| zone.iter().find(|object| object.id == card))
                .and_then(|object| object.card)
        })
        .and_then(|printed| baylee_cards::by_index(printed.index))
        .is_some_and(|def| !baylee_engine::casting::has_priced_ways(def))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ViewBuilder, token};
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_view::Step;

    /// A seat in its own first main phase with nothing on the stack.
    fn open() -> PlayerView {
        ViewBuilder::new(2).build()
    }

    #[test]
    fn both_heads_have_a_main_phase_but_only_on_their_turn() {
        let mut view = ViewBuilder::new(4).build();
        let [a, b, c, d] = [0, 1, 2, 3].map(PlayerId::new);
        view.active = c;
        view.active_partner = Some(a);
        assert!(allows(&view, TypeSet::SORCERY, false));
        assert_eq!(crate::decision::turn_focus(&view), a);
        view.active = b;
        view.active_partner = Some(d);
        assert!(!allows(&view, TypeSet::SORCERY, false));
        assert!(crate::decision::shares_turn(&view, a, c));
        assert!(!crate::decision::shares_turn(&view, a, d));
    }

    /// Teferi, Time Raveler's +1 (`PlayerView::sorceries_have_flash`): this
    /// seat's sorceries are lit on somebody else's turn, as the engine's
    /// `casting::timing_allows` casts them — and only sorceries: a creature
    /// is not one. An opponent's lock still wins, as it does engine-side.
    #[test]
    fn teferis_plus_one_lights_sorceries_at_instant_speed_and_nothing_else() {
        let mut view = open();
        view.active = PlayerId::new(1);
        assert!(!allows(&view, TypeSet::SORCERY, false), "without the +1");

        view.sorceries_have_flash = true;
        assert!(allows(&view, TypeSet::SORCERY, false), "with it");
        assert!(
            !allows(&view, TypeSet::CREATURE, false),
            "it says sorceries, and a creature is not one"
        );

        view.sorcery_lock = Some(ObjectId::new(7, 0));
        assert!(
            !allows(&view, TypeSet::SORCERY, false),
            "an opponent's Teferi pulls it back to sorcery speed"
        );
    }

    /// Alchemist's Refuge or Leyline of Anticipation
    /// (`PlayerView::flash_types`): the types it names are lit on somebody
    /// else's turn, the rest are not, and an opponent's lock still wins.
    #[test]
    fn granted_flash_lights_the_types_it_names() {
        let mut view = open();
        view.active = PlayerId::new(1);
        assert!(!allows(&view, TypeSet::CREATURE, false), "without it");
        view.flash_types = TypeSet::CREATURE;
        assert!(allows(&view, TypeSet::CREATURE, false), "creatures");
        assert!(
            allows(&view, TypeSet::CREATURE.union(TypeSet::ARTIFACT), false),
            "an artifact creature is a creature"
        );
        assert!(!allows(&view, TypeSet::SORCERY, false), "not sorceries");
        view.sorcery_lock = Some(ObjectId::new(7, 0));
        assert!(!allows(&view, TypeSet::CREATURE, false), "the lock wins");
    }

    #[test]
    fn a_seats_own_empty_main_phase_is_a_sorcery_window() {
        assert!(sorcery_window(&open()));
    }

    #[test]
    fn a_spell_on_the_stack_closes_it() {
        let mut view = open();
        view.stack.push(token(9, 0, "Lightning Bolt", 0, 0));
        assert!(
            !sorcery_window(&view),
            "CR 307.1 wants an empty stack, and the reported fault was a \
             sorcery offered over one"
        );
        assert!(
            !allows(&view, TypeSet::SORCERY, false),
            "so the sorcery is not offered either"
        );
        assert!(
            allows(&view, TypeSet::INSTANT, false),
            "but an instant still is — that is the whole point of the window"
        );
        assert!(
            allows(&view, TypeSet::CREATURE, true),
            "and so is a creature with flash (CR 702.8a)"
        );
    }

    #[test]
    fn somebody_elses_turn_closes_it_too() {
        let mut view = open();
        view.active = PlayerId::new(1);
        assert!(!sorcery_window(&view));
        assert!(!allows(&view, TypeSet::CREATURE, false));
        assert!(allows(&view, TypeSet::INSTANT, false));
    }

    /// A decision this seat makes for the player whose turn it controls
    /// (CR 724.5) opens that player's main phase to their sorceries; the
    /// same main phase seen without the decision stays closed.
    #[test]
    fn a_controlled_players_main_phase_is_open_to_its_controller() {
        let mut view = open();
        view.active = PlayerId::new(1);
        view.decision_player = Some(PlayerId::new(1));
        view.awaiting = Some(view.seat);
        assert!(sorcery_window(&view));
        assert!(allows(&view, TypeSet::CREATURE, false));
        view.awaiting = Some(PlayerId::new(1));
        assert!(!sorcery_window(&view), "not this seat's decision");
        view.awaiting = Some(view.seat);
        view.active = view.seat;
        assert!(
            !sorcery_window(&view),
            "the seat's own turn is not the controlled player's"
        );
    }

    #[test]
    fn and_so_does_a_step_that_is_not_a_main_phase() {
        let mut view = open();
        view.phase = Phase::Combat;
        view.step = Step::DeclareBlockers;
        assert!(!sorcery_window(&view));
        assert!(
            !allows(&view, TypeSet::ARTIFACT, false),
            "an artifact is sorcery-speed like any other permanent (CR 301.1)"
        );
    }

    /// The second main phase is a main phase.
    ///
    /// Worth its own test only because the predicate is a `matches!` over an
    /// enum, and a `matches!` that lost an arm would pass every other test
    /// here.
    #[test]
    fn the_second_main_phase_is_one_as_well() {
        let mut view = open();
        view.phase = Phase::SecondMain;
        assert!(sorcery_window(&view));
    }

    /// Teferi, Time Raveler holding this seat to sorcery speed takes the
    /// instant with it, and takes flash with it too.
    ///
    /// The three ways in are not independent under this static: it says
    /// *when a spell may be cast at all*, so it replaces the predicate rather
    /// than removing one branch of it. Asserted on somebody else's turn,
    /// which is where an instant is the only thing that was ever offered —
    /// on this seat's own main phase the lock changes nothing and the next
    /// test is what says so.
    #[test]
    fn a_lock_takes_the_instant_and_the_flash_with_it() {
        let mut view = open();
        view.active = PlayerId::new(1);
        view.sorcery_lock = Some(ObjectId::new(4, 0));
        assert!(
            !allows(&view, TypeSet::INSTANT, false),
            "Teferi's static is not about what an instant is; it is about \
             when a spell may be cast (CR 613.1), so the instant goes with \
             the rest"
        );
        assert!(
            !allows(&view, TypeSet::CREATURE, true),
            "and flash says only that this may be cast as though it were an \
             instant (CR 702.8a), which has just been refused"
        );
    }

    /// And the lock is not a refusal of everything: inside this seat's own
    /// sorcery window every one of them is still offered.
    ///
    /// The pair matters more than either half. A predicate that answered
    /// `false` whenever the lock stood would pass the test above and would
    /// make the whole hand dark on the seat's own turn, which is the
    /// expensive direction of this module's trade rather than the cheap one.
    #[test]
    fn a_lock_leaves_the_seats_own_window_open() {
        let mut view = open();
        view.sorcery_lock = Some(ObjectId::new(4, 0));
        assert!(sorcery_window(&view));
        for (types, flash) in [
            (TypeSet::SORCERY, false),
            (TypeSet::INSTANT, false),
            (TypeSet::CREATURE, false),
            (TypeSet::CREATURE, true),
        ] {
            assert!(
                allows(&view, types, flash),
                "a sorcery window is exactly what the lock allows: {types:?}"
            );
        }
    }

    /// The engine's word on a way, read per way: a card offered with no
    /// ways named is offered its ordinary way and no other, and a card whose
    /// ways are named is offered exactly those. An Adventure's instant half
    /// in `payable` is no word on its creature.
    #[test]
    fn the_engine_s_offer_is_read_way_by_way() {
        use baylee_engine::choice::{CastModeDesc, CastModeKind, LegalActions};
        let (view, card, _) = bonesplitter_and_concealed_weapon();
        let mut legal = LegalActions::default();
        assert!(!offered_ordinary(&view, &legal, card), "not offered at all");

        legal.payable.push(card);
        assert!(
            offered_ordinary(&view, &legal, card),
            "offered, no ways named"
        );
        assert!(!offered_way(&view, &legal, card, CastModeKind::Disguise));

        legal.cast_ways.push((
            card,
            CastModeDesc {
                index: 0,
                kind: CastModeKind::Face(1),
                cost: baylee_core::mana::ManaCost::ZERO,
            },
        ));
        assert!(
            !offered_ordinary(&view, &legal, card),
            "only the back face is named, so only it is offered"
        );
        assert!(offered_way(&view, &legal, card, CastModeKind::Face(1)));

        legal.cast_ways.push((
            card,
            CastModeDesc {
                index: 1,
                kind: CastModeKind::Normal,
                cost: baylee_core::mana::ManaCost::ZERO,
            },
        ));
        assert!(
            offered_ordinary(&view, &legal, card),
            "and now the front too"
        );
    }

    /// An opponent's turn, this seat holding Bonesplitter (an Equipment that
    /// prints no way but its cost) and Concealed Weapon (an Equipment with
    /// disguise, a way at a price of its own), and their object ids.
    fn bonesplitter_and_concealed_weapon() -> (PlayerView, ObjectId, ObjectId) {
        use baylee_core::generated::index;
        let mut view = ViewBuilder::new(2)
            .with_hand(vec![("Bonesplitter", 1, 5), ("Concealed Weapon", 2, 6)])
            .build();
        view.active = PlayerId::new(1);
        view.hand[0].card.index = index::BONESPLITTER;
        view.hand[1].card.index = index::CONCEALED_WEAPON;
        (view, ObjectId::new(5, 0), ObjectId::new(6, 0))
    }

    /// No ways named is the ordinary way only for a card whose ways the
    /// engine never names. A card that prints a way of its own and comes
    /// with none named was skipped (a card an effect has the seat cast while
    /// it resolves) or failed: its offer says nothing about the front, and
    /// the house read it as a flash grant. A card this seat cannot see in its
    /// hand or command zone is no such card either.
    #[test]
    fn no_ways_named_is_the_ordinary_way_only_for_a_card_that_has_no_other() {
        use baylee_engine::choice::LegalActions;
        let (view, plain, disguised) = bonesplitter_and_concealed_weapon();
        let elsewhere = ObjectId::new(9, 0);
        let legal = LegalActions {
            payable: vec![plain, disguised, elsewhere],
            ..LegalActions::default()
        };
        assert!(
            offered_ordinary(&view, &legal, plain),
            "Bonesplitter has its cost alone, and the engine names no way for it"
        );
        assert!(
            !offered_ordinary(&view, &legal, disguised),
            "the engine names Concealed Weapon's ways; none named is no word on its front"
        );
        assert!(
            !offered_ordinary(&view, &legal, elsewhere),
            "a card outside the hand has its ways named"
        );
    }
}
