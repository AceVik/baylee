use super::*;

fn request(groups: &mut Groups, from: Uuid, target: Uuid, to: Uuid, now: Instant) -> Uuid {
    assert_eq!(groups.invite(from, target, now), Ok(to));
    let offer = groups.invitation(to).unwrap();
    assert_eq!(offer.leader, from);
    assert_eq!(offer.id.get_version_num(), 7);
    assert_eq!(usize::from(offer.size), groups.roster(from).len().max(1));
    offer.id
}

fn pair(groups: &mut Groups, leader: Uuid, member: Uuid, now: Instant) {
    let invitation = request(groups, leader, member, member, now);
    groups
        .answer(member, leader, invitation, true, now)
        .unwrap();
}

#[test]
fn delayed_answers_cannot_affect_a_new_offer_from_the_same_player() {
    let now = Instant::now();
    let [a, b, c] = std::array::from_fn(|_| Uuid::now_v7());
    let mut groups = Groups::default();
    let old = request(&mut groups, a, b, b, now);
    pair(&mut groups, a, c, now);
    let new = request(&mut groups, a, b, b, now);
    assert_ne!(old, new);
    for accept in [true, false] {
        assert_eq!(groups.answer(b, a, old, accept, now), Err(Notice::Party));
        assert_eq!(groups.invitation(b).unwrap().id, new);
    }
    groups.answer(b, a, new, true, now).unwrap();
    assert_eq!(groups.roster(b), [a, c, b]);
}

#[test]
fn a_solo_request_reaches_only_the_leader_and_preserves_existing_seats() {
    let mut groups = Groups::default();
    let now = Instant::now();
    let [a, b, c, d] = std::array::from_fn(|_| Uuid::now_v7());
    pair(&mut groups, a, b, now);
    let first = request(&mut groups, c, b, a, now);
    assert_eq!(groups.invitation(b), None);
    assert_eq!(groups.invite(d, a, now), Err(Notice::Party));
    assert_eq!(groups.answer(b, c, first, true, now), Err(Notice::Party));
    assert_eq!(groups.answer(a, d, first, true, now), Err(Notice::Party));
    assert_eq!(groups.roster(b), [a, b]);
    assert!(groups.roster(c).is_empty());
    groups.answer(a, c, first, true, now).unwrap();
    assert_eq!(groups.roster(c), [a, b, c]);
    assert_eq!(groups.answer(a, c, first, true, now), Err(Notice::Party));
    let second = request(&mut groups, d, a, a, now);
    groups.answer(a, d, second, true, now).unwrap();
    for member in [a, b, c, d] {
        assert_eq!(groups.roster(member), [a, b, c, d]);
    }
}

#[test]
fn two_pairs_merge_in_inviting_leader_order_and_can_join_a_members_fight() {
    let mut groups = Groups::default();
    let now = Instant::now();
    let [a, b, c, d] = std::array::from_fn(|_| Uuid::now_v7());
    pair(&mut groups, a, b, now);
    pair(&mut groups, c, d, now);
    assert_eq!(groups.invite(b, d, now), Err(Notice::Party));
    assert_eq!(groups.invite(a, b, now), Err(Notice::Party));
    let first = request(&mut groups, a, d, c, now);
    assert_eq!(groups.answer(d, a, first, false, now), Err(Notice::Party));
    groups.answer(c, a, first, false, now).unwrap();
    assert_eq!(groups.answer(c, a, first, true, now), Err(Notice::Party));
    assert_eq!(groups.roster(a), [a, b]);
    assert_eq!(groups.roster(c), [c, d]);
    let second = request(&mut groups, c, b, a, now);
    groups.answer(a, c, second, true, now).unwrap();
    for member in [a, b, c, d] {
        assert_eq!(groups.roster(member), [c, d, a, b]);
        assert!(groups.invitation(member).is_none());
    }
    groups
        .propose(a, Uuid::now_v7(), 9, &[b, d, c], now)
        .unwrap();
    let check = groups.prompt(b, now).unwrap().id;
    for member in [d, c] {
        assert_eq!(groups.vote(member, check, true, now), Ok(None));
    }
    assert_eq!(groups.vote(b, check, true, now), Ok(Some(a)));
    assert_eq!(groups.take_team(a, now), Some((9, vec![a, c, d, b])));
}

#[test]
fn a_roster_change_cancels_both_sides_offers_and_never_admits_a_fifth() {
    let mut groups = Groups::default();
    let now = Instant::now();
    let [a, b, c, d, solo, other, guest] = std::array::from_fn(|_| Uuid::now_v7());
    pair(&mut groups, a, b, now);
    pair(&mut groups, c, d, now);
    let untouched = request(&mut groups, other, guest, guest, now);
    let first = request(&mut groups, a, d, c, now);
    let second = request(&mut groups, c, b, a, now);
    let joined = request(&mut groups, a, solo, solo, now);
    groups.answer(solo, a, joined, true, now).unwrap();
    assert_eq!(groups.answer(c, a, first, true, now), Err(Notice::Party));
    assert_eq!(groups.answer(a, c, second, true, now), Err(Notice::Party));
    assert_eq!(groups.invite(a, c, now), Err(Notice::Party));
    assert_eq!(groups.invite(c, solo, now), Err(Notice::Party));
    assert_eq!(groups.roster(a), [a, b, solo]);
    assert_eq!(groups.roster(d), [c, d]);
    assert_eq!(groups.invitation(guest).unwrap().id, untouched);
    groups.leave(solo);
    assert_eq!(groups.answer(c, a, first, true, now), Err(Notice::Party));
    assert_eq!(groups.answer(a, c, second, true, now), Err(Notice::Party));
    assert_eq!(groups.invite(a, d, now), Ok(c));
}

#[test]
fn a_transfer_disconnect_or_ready_check_on_either_side_revokes_consent() {
    let now = Instant::now();
    let [a, b, c, d] = std::array::from_fn(|_| Uuid::now_v7());
    for member in [a, b, c, d] {
        let mut groups = Groups::default();
        pair(&mut groups, a, b, now);
        pair(&mut groups, c, d, now);
        let travel = request(&mut groups, a, d, c, now);
        groups.cancel(member);
        assert_eq!(groups.answer(c, a, travel, true, now), Err(Notice::Party));
        let ready = request(&mut groups, a, d, c, now);
        let leader = groups.roster(member)[0];
        let partner = groups.roster(member)[1];
        groups
            .propose(leader, Uuid::now_v7(), 7, &[partner], now)
            .unwrap();
        assert_eq!(groups.answer(c, a, ready, true, now), Err(Notice::Party));
        assert_eq!(groups.invite(a, d, now), Err(Notice::Party));
        groups.cancel_challenges(7);
        assert_eq!(groups.answer(c, a, ready, true, now), Err(Notice::Party));
        let leave = request(&mut groups, a, d, c, now);
        groups.leave(member);
        assert_eq!(groups.invitation(c), None);
        assert_eq!(groups.answer(c, a, leave, true, now), Err(Notice::Party));
    }
}
