//! "Whenever a creature dealt damage by enchanted creature this turn dies":
//! an ability of the Aura (`Trigger::DiesAfterDamageByAttached`).

use super::*;
use baylee_cards_dsl::{Amount, CounterKind, Filter, Trigger, activated, triggered};
use baylee_core::generated::subtypes::artifact;

const AURA: u32 = 99_840;
const HOST: u32 = 99_841;
const OTHER: u32 = 99_842;
const VICTIM: u32 = 99_843;
const WIPE: u32 = 99_844;

static EMBRACE: &[AbilityDef] = &[triggered!(
    Trigger::DiesAfterDamageByAttached(&Filter::CREATURE),
    &[Effect::AddCounterFilter {
        filter: &Filter::AttachedToBySource,
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1),
    }]
)];
static WIPES: &[AbilityDef] = &[activated!(
    baylee_cards_dsl::Cost::FREE,
    &[Effect::DestroyAll {
        filter: &Filter::OPPONENT_CREATURE,
        no_regen: false,
    }]
)];

struct Table {
    engine: Bench,
    aura: ObjectId,
    host: ObjectId,
    other: ObjectId,
    victim: ObjectId,
}

fn table() -> Table {
    let creature = |index: u32, name: &'static str| {
        card(
            index,
            creature_face(name, "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let mut engine = bench_now(
        99_840,
        vec![
            card(
                AURA,
                FaceDef {
                    subtypes: &[artifact::EQUIPMENT],
                    ..face("Test embrace", "{0}", TypeSet::ARTIFACT)
                },
                KeywordSet::EMPTY,
                EMBRACE,
            ),
            creature(HOST, "Test host"),
            creature(OTHER, "Test other"),
            creature(VICTIM, "Test victim"),
            card(
                WIPE,
                face("Test wipe", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                WIPES,
            ),
        ],
        [
            Seat::with(&[AURA, HOST, OTHER, WIPE]),
            Seat::with(&[VICTIM]),
        ],
    );
    to_main(&mut engine, me());
    let on = |index| the(&engine, ZoneLocation::Battlefield, index);
    let (aura, host, other, victim) = (on(AURA), on(HOST), on(OTHER), on(VICTIM));
    Table {
        engine,
        aura,
        host,
        other,
        victim,
    }
}

impl Table {
    fn damages(&mut self, source: ObjectId) {
        let state = &mut self.engine.state;
        state.record_permanent_damage(source, None, self.victim, 1, false);
    }

    fn attach(&mut self, host: ObjectId) {
        self.engine.state.attach(self.aura, host);
        self.engine.state.refresh_characteristics();
    }

    /// Destroys the victim and says how many counters each creature has.
    fn counters(&mut self) -> [u16; 2] {
        let wipe = the(&self.engine, ZoneLocation::Battlefield, WIPE);
        activate(&mut self.engine, me(), wipe, 0);
        settle(&mut self.engine, me());
        [self.host, self.other].map(|id| {
            self.engine
                .state()
                .object(id)
                .map_or(0, |it| it.counters.get(CounterKind::P1P1))
        })
    }
}

#[test]
fn it_asks_the_creature_it_is_attached_to_as_the_other_dies() {
    let mut table = table();
    let (host, other) = (table.host, table.other);
    // The damage was dealt before the Aura came.
    table.damages(host);
    table.attach(host);
    assert_eq!(table.counters(), [1, 0]);

    let mut table = self::table();
    table.attach(host);
    table.damages(host);
    table.attach(other);
    assert_eq!(table.counters(), [0, 0], "the other one dealt none");
}

#[test]
fn it_is_the_attachments_ability_and_its_controllers() {
    // The enchanted creature is another player's and has lost its abilities:
    // the Aura still triggers, once, for its own controller.
    let mut table = table();
    let host = table.host;
    table.attach(host);
    table.engine.state.object_mut(host).unwrap().controller = them();
    table.engine.state.refresh_characteristics();
    table.damages(host);
    let from = table.engine.state.journal.last_seq();
    let victim = table.victim;
    let death = table.engine.state.damage_death_snapshot(victim).unwrap();
    assert_eq!(death.attached.len(), 1);
    assert_eq!(death.attached[0].object.controller, me());
    let owner = table.engine.state.object(victim).unwrap().owner;
    table
        .engine
        .state
        .move_object(
            victim,
            ZoneLocation::Graveyard(owner),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::StateBased,
        )
        .unwrap();
    let heard: Vec<_> = crate::trigger::collect(&table.engine.state, &table.engine.lookup, from)
        .into_iter()
        .map(|it| (it.source, it.controller, it.event_object))
        .collect();
    assert_eq!(heard, [(table.aura, me(), Some(victim))]);
}

#[test]
fn a_death_nothing_attached_asks_about_is_kept_as_before() {
    let mut table = table();
    let host = table.host;
    table.damages(host);
    let death = table
        .engine
        .state
        .damage_death_snapshot(table.victim)
        .unwrap();
    assert_eq!((death.sources.len(), death.attached.len()), (1, 0));
}
