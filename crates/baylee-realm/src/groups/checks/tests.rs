use super::*;

fn party(now: Instant) -> (Groups, [Uuid; 4]) {
    let mut groups = Groups::default();
    let members @ [leader, a, b, c] = std::array::from_fn(|_| Uuid::now_v7());
    for member in [a, b, c] {
        groups.invite(leader, member, now).unwrap();
        let token = groups.invitation(member).unwrap().id;
        groups.answer(member, leader, token, true, now).unwrap();
    }
    (groups, members)
}

#[test]
fn leadership_does_not_confer_a_veto_and_answers_are_final() {
    let now = Instant::now();
    let (mut groups, [leader, host, a, b]) = party(now);
    let hero = Uuid::now_v7();
    groups.propose(host, hero, 7, &[a, leader], now).unwrap();
    let check = groups.prompt(leader, now).unwrap();
    assert_eq!(check.initiator, hero);
    assert_eq!(check.seconds, 12);
    assert!(groups.proposed(leader).is_none());
    assert!(groups.prompt(b, now).is_none());
    assert!(groups.ready_for(a, host));
    assert!(!groups.ready_for(b, host));
    assert_eq!(groups.vote(b, check.id, true, now), Err(Notice::Party));
    assert_eq!(groups.vote(host, check.id, false, now), Err(Notice::Party));
    assert_eq!(groups.vote(leader, check.id, false, now), Ok(None));
    assert!(groups.prompt(leader, now).is_none());
    assert_eq!(groups.vote(leader, check.id, true, now), Err(Notice::Party));
    assert_eq!(groups.vote(a, check.id, true, now), Ok(Some(host)));
    assert!(groups.ready_for(host, a));
    assert_eq!(groups.vote(a, check.id, false, now), Err(Notice::Party));
    assert_eq!(groups.take_team(host, now), Some((7, vec![host, a])));
    assert_eq!(groups.take_team(host, now), None);
    assert_eq!(groups.roster(host), [leader, host, a, b]);
    groups.propose(host, hero, 7, &[leader], now).unwrap();
    assert_eq!(groups.vote(leader, check.id, true, now), Err(Notice::Party));
    let next = groups.prompt(leader, now).unwrap();
    assert_ne!(next.id, check.id);
    assert_eq!(groups.vote(leader, next.id, false, now), Ok(Some(host)));
    assert_eq!(groups.take_team(host, now), Some((7, vec![host])));
}

#[test]
fn expiry_freezes_only_positive_votes_and_never_drops_the_host() {
    let now = Instant::now();
    for accepted in [false, true] {
        let (mut groups, [host, a, b, _]) = party(now);
        groups
            .propose(host, Uuid::now_v7(), 7, &[a, b], now)
            .unwrap();
        let deadline = now + Duration::from_secs(12);
        let early = deadline - Duration::from_nanos(1);
        let check = groups.prompt(a, early).unwrap();
        assert_eq!(check.seconds, 1);
        assert!(groups.due(early).is_empty());
        assert_eq!(groups.take_team(host, early), None);
        assert_eq!(groups.vote(a, check.id, accepted, early), Ok(None));
        assert_eq!(groups.vote(b, check.id, true, deadline), Err(Notice::Party));
        assert!(groups.prompt(b, deadline).is_none());
        assert_eq!(groups.due(deadline), [host]);
        let team = if accepted { vec![host, a] } else { vec![host] };
        assert_eq!(groups.take_team(host, deadline), Some((7, team)));
        assert!(groups.due(deadline).is_empty());
    }
}

#[test]
fn concurrent_fights_never_share_a_guest_or_target() {
    let now = Instant::now();
    let (mut groups, [a, b, c, d]) = party(now);
    groups.propose(a, Uuid::now_v7(), 7, &[b], now).unwrap();
    assert!(groups.pending_enemy(7));
    assert!(groups.propose(c, Uuid::now_v7(), 7, &[d], now).is_err());
    assert!(groups.propose(c, Uuid::now_v7(), 8, &[b], now).is_err());
    assert!(groups.propose(b, Uuid::now_v7(), 8, &[d], now).is_err());
    groups.propose(c, Uuid::now_v7(), 8, &[d], now).unwrap();
    let first = groups.prompt(b, now).unwrap().id;
    let second = groups.prompt(d, now).unwrap().id;
    assert!(!groups.ready_for(b, c));
    assert!(!groups.ready_for(d, a));
    assert_eq!(groups.vote(b, second, true, now), Err(Notice::Party));
    groups.cancel(b);
    assert_eq!(groups.vote(b, first, true, now), Err(Notice::Party));
    assert_eq!(groups.take_team(a, now), Some((7, vec![a])));
    assert_eq!(groups.vote(d, second, true, now), Ok(Some(c)));
    assert_eq!(groups.take_team(c, now), Some((8, vec![c, d])));
}

#[test]
fn disconnect_revokes_only_the_departing_session_or_a_dissolved_roster() {
    let now = Instant::now();
    let (mut groups, [leader, host, a, b]) = party(now);
    groups
        .propose(host, Uuid::now_v7(), 7, &[a, b], now)
        .unwrap();
    let check = groups.prompt(a, now).unwrap().id;
    assert_eq!(groups.vote(a, check, true, now), Ok(None));
    groups.leave(a);
    assert!(groups.prompt(b, now).is_some());
    assert_eq!(groups.vote(b, check, true, now), Ok(Some(host)));
    assert_eq!(groups.take_team(host, now), Some((7, vec![host, b])));
    groups.propose(host, Uuid::now_v7(), 8, &[b], now).unwrap();
    groups.leave(leader);
    assert!(groups.prompt(b, now).is_none());
    assert_eq!(groups.take_team(host, now), Some((8, vec![host])));

    let (mut groups, [host, guest, _, _]) = party(now);
    groups
        .propose(host, Uuid::now_v7(), 9, &[guest], now)
        .unwrap();
    groups.leave(host);
    assert!(!groups.pending_enemy(9));
    assert!(groups.prompt(guest, now).is_none());
    assert!(groups.take_team(host, now).is_none());
}
