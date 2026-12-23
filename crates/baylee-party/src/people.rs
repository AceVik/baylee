//! Who is at the party.

use baylee_party_trust::pass::{self, Mark};
use baylee_party_wire::door::{Pass, Turned};
use baylee_party_wire::limits::{COMING_IN, COMING_IN_PER_ADDRESS, OPENINGS, OPENINGS_IN, PEOPLE};
use baylee_party_wire::room::Person;
use baylee_party_wire::text;
use baylee_protocol::names;
use baylee_protocol::seatrate::Allowance;
use std::net::IpAddr;
use std::time::Instant;

struct Member {
    id: u32,
    name: String,
    mark: Mark,
    /// The room connections they have: one, or two while a new one replaces
    /// the old.
    here: bool,
    /// From where and until when they have to come in for the first time; `None`
    /// once they did.
    awaited: Option<(IpAddr, Instant)>,
    openings: Allowance,
}

/// Everybody who was let in and not removed, the host first.
#[derive(Default)]
pub(crate) struct People {
    members: Vec<Member>,
    last: u32,
}

impl People {
    /// Lets somebody in under the name they typed, or the nearest free one.
    pub fn admit(
        &mut self,
        typed: &str,
        from: IpAddr,
        now: Instant,
    ) -> Result<(u32, Pass), Turned> {
        if self.full() {
            return Err(Turned::Closed);
        }
        let name = names::username(typed).map_err(|_| Turned::Name)?;
        let name = self.free_name(&name.shown);
        let pass = pass::draw().map_err(|_| Turned::Closed)?;
        self.last += 1;
        self.members.push(Member {
            id: self.last,
            name,
            mark: Mark::of(&pass),
            here: false,
            awaited: Some((from, now + COMING_IN)),
            openings: Allowance::every(now, OPENINGS_IN / OPENINGS, OPENINGS),
        });
        Ok((self.last, Pass(pass)))
    }

    /// `name`, or with the first number nobody has: `Jonas-2`.
    fn free_name(&self, name: &str) -> String {
        let taken = |name: &str| {
            self.members
                .iter()
                .any(|member| member.name.eq_ignore_ascii_case(name))
        };
        if !taken(name) {
            return name.to_owned();
        }
        // One more than there can be others.
        (2..=PEOPLE + 1)
            .map(|number| {
                let end = format!("-{number}");
                let stem = names::nearest(&name[..name.len().min(text::PERSON - end.len())]);
                stem + &end
            })
            .find(|name| !taken(name))
            .unwrap_or_default()
    }

    pub fn full(&self) -> bool {
        self.members.len() >= PEOPLE
    }

    /// Whose pass this is.
    pub fn by_pass(&self, pass: &Pass) -> Option<u32> {
        let mark = Mark::of(&pass.0);
        // Everybody is compared, so the time says nothing about who it was.
        self.members.iter().fold(None, |found, member| {
            if member.mark.same(&mark) {
                Some(member.id)
            } else {
                found
            }
        })
    }

    /// Lets go of everybody who proved the code and did not come in time, and of the
    /// first ones of `from` when somebody else comes from there. Who that was.
    pub fn give_up(&mut self, from: Option<IpAddr>, now: Instant) -> Vec<u32> {
        let theirs = |member: &Member| {
            let waits = member.awaited.map(|(address, _)| address);
            waits.is_some() && waits == from
        };
        let waiting = self.members.iter().filter(|one| theirs(one)).count();
        let mut surplus = (waiting + 1).saturating_sub(COMING_IN_PER_ADDRESS);
        let mut gone = |member: &mut Member| {
            let replaced = surplus > 0 && theirs(member);
            surplus -= usize::from(replaced);
            replaced || member.awaited.is_some_and(|(_, until)| until <= now)
        };
        let gone = self.members.extract_if(.., |member| gone(member));
        gone.map(|member| member.id).collect()
    }

    /// Whether they may open another connection already. Each one of a seat has
    /// the engine describe the whole table, which everybody there waits for.
    pub fn may_open(&mut self, id: u32, now: Instant) -> bool {
        self.find_mut(id)
            .is_some_and(|member| member.openings.admit(now))
    }

    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.members.len();
        self.members.retain(|member| member.id != id);
        self.members.len() != before
    }

    /// `person` is `was`, who is gone: their name goes on.
    pub fn same(&mut self, person: u32, was: u32) -> bool {
        let Some(name) = self
            .find(was)
            .filter(|old| !old.here)
            .map(|m| m.name.clone())
        else {
            return false;
        };
        if person == was || self.find(person).is_none() {
            return false;
        }
        self.remove(was);
        if let Some(member) = self.find_mut(person) {
            member.name = name;
        }
        true
    }

    pub fn set_here(&mut self, id: u32, here: bool) {
        if let Some(member) = self.find_mut(id) {
            member.here = here;
        }
        if here {
            self.keep(id);
        }
    }

    /// They have their place until they are removed.
    pub fn keep(&mut self, id: u32) {
        if let Some(member) = self.find_mut(id) {
            member.awaited = None;
        }
    }

    pub fn contains(&self, id: u32) -> bool {
        self.find(id).is_some()
    }

    pub fn name(&self, id: u32) -> Option<&str> {
        self.find(id).map(|member| member.name.as_str())
    }

    /// Everybody who came in.
    pub fn list(&self) -> Vec<Person> {
        self.members
            .iter()
            .filter(|member| member.awaited.is_none())
            .map(|member| Person {
                id: member.id,
                name: member.name.clone(),
                here: member.here,
            })
            .collect()
    }

    fn find(&self, id: u32) -> Option<&Member> {
        self.members.iter().find(|member| member.id == id)
    }

    fn find_mut(&mut self, id: u32) -> Option<&mut Member> {
        self.members.iter_mut().find(|member| member.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    const HERE: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 0, 7));

    #[test]
    fn two_who_typed_the_same_get_a_number_within_the_length() {
        let mut people = People::default();
        let now = Instant::now();
        let long = "a".repeat(24);
        for typed in ["Jonas", "jonas", "JONAS", &long, &long] {
            let (id, _) = people.admit(typed, HERE, now).unwrap();
            people.set_here(id, true);
        }
        let names: Vec<_> = people.list().into_iter().map(|p| p.name).collect();
        assert_eq!(
            names,
            [
                "Jonas".to_owned(),
                "jonas-2".to_owned(),
                "JONAS-3".to_owned(),
                long.clone(),
                format!("{}-2", "a".repeat(22)),
            ]
        );
        assert!(names.iter().all(|name| names::username(name).is_ok()));
        assert_eq!(
            people.admit("no\u{202E}pe", HERE, now).unwrap_err(),
            Turned::Name
        );
    }

    #[test]
    fn a_pass_opens_for_its_person_until_they_are_removed() {
        let mut people = People::default();
        let now = Instant::now();
        let (mira, first) = people.admit("Mira", HERE, now).unwrap();
        let (jonas, second) = people.admit("Jonas", HERE, now).unwrap();
        assert_eq!(people.by_pass(&first), Some(mira));
        assert_eq!(people.by_pass(&second), Some(jonas));
        assert_eq!(people.by_pass(&Pass([0; 32])), None);
        assert!(people.remove(jonas));
        assert_eq!(people.by_pass(&second), None);
        // A number is never used again: whoever holds an old one is nobody.
        assert_ne!(people.admit("Jonas", HERE, now).unwrap().0, jonas);
    }

    #[test]
    fn a_full_party_admits_nobody() {
        let mut people = People::default();
        let now = Instant::now();
        for _ in 0..PEOPLE {
            people.admit("Jonas", HERE, now).unwrap();
        }
        assert_eq!(
            people.admit("Jonas", HERE, now).unwrap_err(),
            Turned::Closed
        );
    }

    #[test]
    fn a_newcomer_takes_the_name_of_who_they_were_only_when_that_one_is_gone() {
        let mut people = People::default();
        let now = Instant::now();
        let (old, pass) = people.admit("Jonas", HERE, now).unwrap();
        let (new, _) = people.admit("Jonas", HERE, now).unwrap();
        people.set_here(old, true);
        assert!(!people.same(new, old));
        people.set_here(old, false);
        assert!(!people.same(old, old) && !people.same(99, old));
        assert!(people.same(new, old));
        assert_eq!(people.name(new), Some("Jonas"));
        assert_eq!(people.by_pass(&pass), None);
    }

    #[test]
    fn whoever_proves_the_code_and_never_comes_takes_nobodys_place_for_long() {
        let mut people = People::default();
        let now = Instant::now();
        let (mira, _) = people.admit("Mira", HERE, now).unwrap();
        people.set_here(mira, true);
        for _ in 1..PEOPLE {
            people.admit("Jonas", HERE, now).unwrap();
        }
        assert!(people.full());
        // Nobody sees them, because nobody knows who they are.
        assert_eq!(people.list().len(), 1);
        assert!(people.give_up(None, now).is_empty());
        people.set_here(mira, false);
        assert_eq!(people.give_up(None, now + COMING_IN).len(), PEOPLE - 1);
        assert!(!people.full() && people.contains(mira));
    }

    #[test]
    fn one_address_never_holds_more_than_its_share_of_unseen_places() {
        let mut people = People::default();
        let now = Instant::now();
        let (mira, _) = people.admit("Mira", HERE, now).unwrap();
        people.set_here(mira, true);
        let elsewhere = IpAddr::V4(Ipv4Addr::new(192, 168, 0, 8));
        let (jonas, _) = people.admit("Jonas", elsewhere, now).unwrap();
        let mut held = Vec::new();
        for _ in 0..PEOPLE * 2 {
            let gone = people.give_up(Some(HERE), now);
            // The first ones make room.
            assert_eq!(gone, held.drain(..gone.len()).collect::<Vec<_>>());
            assert!(held.len() < COMING_IN_PER_ADDRESS);
            held.push(people.admit("Ana", HERE, now).unwrap().0);
        }
        // Whoever is in, or comes from elsewhere, keeps their place.
        assert_eq!(held.len(), COMING_IN_PER_ADDRESS);
        assert!(people.contains(mira) && people.contains(jonas));
    }
}
