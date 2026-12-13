//! Pure, server-owned transitions. A rejected request leaves its input untouched.
use baylee_world_engine::World;
use baylee_world_protocol::{
    Appearance, Character, Item, Notice, Npc, NpcRole, Outcome, Point, Quest, Zone,
};
use uuid::Uuid;

pub(super) fn create(appearance: Appearance, starter: u8, at: Point) -> Result<Character, Notice> {
    let c = Character {
        id: Uuid::now_v7(),
        revision: 1,
        appearance,
        starter,
        zone: Zone::Town,
        at,
        gold: 12,
        inventory: vec![],
        equipped: vec![],
        completed: vec![],
        active: None,
        won: false,
        earned: false,
        victories: 0,
    };
    c.valid().then_some(c).ok_or(Notice::Unavailable)
}

pub(super) fn quest<'w>(world: &'w World, c: &Character) -> Option<&'w Quest> {
    world.quests().iter().find(|q| {
        c.active
            .map_or_else(|| !c.completed.contains(&q.id), |id| q.id == id)
    })
}

pub(super) fn accept(c: &mut Character, q: &Quest) -> Result<(), Notice> {
    if c.active.is_some() || c.completed.contains(&q.id) {
        return Err(Notice::Objective);
    }
    c.active = Some(q.id);
    c.won = false;
    Ok(())
}

pub(super) fn complete(c: &mut Character, q: &Quest) -> Result<(), Notice> {
    if c.active != Some(q.id) || (q.win && !c.won) || c.completed.contains(&q.id) {
        return Err(Notice::Objective);
    }
    c.gold = c
        .gold
        .checked_add(u32::from(q.gold))
        .ok_or(Notice::Unavailable)?;
    c.earned |= q.card;
    c.completed.push(q.id);
    c.active = None;
    c.won = false;
    Ok(())
}

pub(super) fn purchase(c: &mut Character, npc: &Npc, item: Item) -> Result<(), Notice> {
    if npc.role != NpcRole::Merchant {
        return Err(Notice::Unavailable);
    }
    let offer = npc
        .offers
        .iter()
        .find(|o| o.item == item)
        .ok_or(Notice::Unavailable)?;
    if c.inventory.contains(&item) {
        return Err(Notice::Owned);
    }
    c.gold = c
        .gold
        .checked_sub(u32::from(offer.price))
        .ok_or(Notice::Poor)?;
    c.inventory.push(item);
    Ok(())
}

pub(super) fn equip(c: &mut Character, item: Item, wear: bool) -> Result<(), Notice> {
    if !c.inventory.contains(&item) {
        return Err(Notice::Unavailable);
    }
    if wear && !c.equipped.contains(&item) {
        c.equipped.push(item);
    }
    if !wear {
        c.equipped.retain(|i| *i != item);
    }
    Ok(())
}

pub(super) fn reward(world: &World, c: &mut Character, result: Outcome) -> Notice {
    match result {
        Outcome::Victory => {
            c.victories = c.victories.saturating_add(1);
            c.gold = c.gold.saturating_add(6);
            if quest(world, c).is_some_and(|q| q.win && c.active == Some(q.id)) {
                c.won = true;
            }
            Notice::Victory
        }
        Outcome::Defeat => Notice::Defeat,
        Outcome::Draw => Notice::Draw,
        Outcome::Aborted | Outcome::Active => Notice::Interrupted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rewards_require_a_confirmed_victory_during_the_quest() {
        let w = World::builtin().unwrap();
        let mut c = create(Appearance::default(), 0, Point::default()).unwrap();
        let first = quest(&w, &c).unwrap();
        assert_eq!(complete(&mut c, first), Err(Notice::Objective));
        accept(&mut c, first).unwrap();
        complete(&mut c, first).unwrap();
        let paid = c.clone();
        assert_eq!(complete(&mut c, first), Err(Notice::Objective));
        assert_eq!(c, paid);
        let hunt = quest(&w, &c).unwrap();
        assert!(hunt.win);
        reward(&w, &mut c, Outcome::Victory);
        accept(&mut c, hunt).unwrap();
        let before = c.clone();
        for outcome in [
            Outcome::Aborted,
            Outcome::Defeat,
            Outcome::Draw,
            Outcome::Active,
        ] {
            reward(&w, &mut c, outcome);
            assert_eq!(complete(&mut c, hunt), Err(Notice::Objective));
            assert_eq!(c, before);
        }
        reward(&w, &mut c, Outcome::Victory);
        complete(&mut c, hunt).unwrap();
        assert!(c.earned && !c.won && c.active.is_none());
        assert_eq!(c.gold, before.gold + 6 + u32::from(hunt.gold));
    }

    #[test]
    fn shop_charges_once_and_slots_are_owned() {
        let w = World::builtin().unwrap();
        let (_, merchant) = w.npc(3).unwrap();
        let mut c = create(Appearance::default(), 1, Point::default()).unwrap();
        assert!(equip(&mut c, Item::Band, true).is_err());
        purchase(&mut c, merchant, Item::Band).unwrap();
        let paid = c.clone();
        assert_eq!(purchase(&mut c, merchant, Item::Band), Err(Notice::Owned));
        assert_eq!(purchase(&mut c, merchant, Item::Boots), Err(Notice::Poor));
        assert_eq!(c, paid);
        equip(&mut c, Item::Band, true).unwrap();
        equip(&mut c, Item::Band, true).unwrap();
        assert_eq!(c.equipped, vec![Item::Band]);
        equip(&mut c, Item::Band, false).unwrap();
        assert!(c.equipped.is_empty());
    }
}
