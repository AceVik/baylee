use std::time::Instant;

use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_core::preset::GamePreset;
use baylee_engine::choice::{Pending, PlayerAction, PriorityHold};
use baylee_engine::object::Status;
use baylee_engine::turn::{Phase, Step};
use baylee_engine::win::Victor;
use baylee_engine::zone::ZoneLocation;

use super::*;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

struct Driver {
    door: u8,
    session: Session,
    recorded: Vec<PlayerAction>,
}

impl Driver {
    fn new(door: u8) -> Self {
        let mut session = launch_local(door).expect("puzzle session starts");
        session.discard_frames();
        let _ = session.pump();
        Self {
            door,
            session,
            recorded: Vec::new(),
        }
    }

    fn pending(&self) -> &Pending {
        self.session.pending()
    }

    fn is_over(&self) -> bool {
        matches!(self.pending(), Pending::GameOver(_))
    }

    fn won(&self) -> bool {
        matches!(
            self.pending(),
            Pending::GameOver(res) if res.winner == Some(Victor::Player(P0))
        )
    }

    fn submit(&mut self, action: PlayerAction) {
        self.recorded.push(action.clone());
        let res = self.session.act(P0, action);
        assert!(
            res.is_ok(),
            "door {} refused action {:?} while pending {:?}: {:?}",
            self.door,
            self.recorded.last(),
            self.pending(),
            res.err()
        );
        if self.session.needs_pump() {
            let _ = self.session.pump();
        }
    }

    fn name_of(&self, id: ObjectId) -> &str {
        let state = self.session.state();
        let obj = state.object(id).expect("object exists");
        state.names.get(obj.characteristics().name)
    }

    fn find_hand(&self, name: &str) -> ObjectId {
        let state = self.session.state();
        state
            .zones
            .list(ZoneLocation::Hand(P0))
            .iter()
            .copied()
            .find(|&id| self.name_of(id) == name)
            .unwrap_or_else(|| panic!("door {}: card '{name}' not found in P0 hand", self.door))
    }

    fn find_graveyard(&self, name: &str) -> ObjectId {
        let state = self.session.state();
        state
            .zones
            .list(ZoneLocation::Graveyard(P0))
            .iter()
            .copied()
            .find(|&id| self.name_of(id) == name)
            .unwrap_or_else(|| {
                panic!(
                    "door {}: card '{name}' not found in P0 graveyard",
                    self.door
                )
            })
    }

    fn find_bf_all(&self, controller: PlayerId, name: &str) -> Vec<ObjectId> {
        let state = self.session.state();
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| {
                state.object(id).is_some_and(|o| o.controller == controller)
                    && self.name_of(id) == name
            })
            .collect()
    }

    fn find_bf(&self, controller: PlayerId, name: &str) -> ObjectId {
        *self
            .find_bf_all(controller, name)
            .first()
            .unwrap_or_else(|| {
                panic!(
                    "door {}: permanent '{name}' not found for seat {}",
                    self.door,
                    controller.get()
                )
            })
    }

    fn find_bf_untapped(&self, controller: PlayerId, name: &str) -> ObjectId {
        let state = self.session.state();
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .find(|&id| {
                state.object(id).is_some_and(|o| {
                    o.controller == controller && !o.status.contains(Status::TAPPED)
                }) && self.name_of(id) == name
            })
            .unwrap_or_else(|| {
                panic!(
                    "door {}: untapped permanent '{name}' not found for seat {}",
                    self.door,
                    controller.get()
                )
            })
    }

    fn find_stack(&self, name: &str) -> ObjectId {
        let state = self.session.state();
        state
            .zones
            .list(ZoneLocation::Stack)
            .iter()
            .copied()
            .find(|&id| self.name_of(id) == name)
            .unwrap_or_else(|| panic!("door {}: spell '{name}' not found on stack", self.door))
    }

    fn tap_mana(&mut self, name: &str) {
        let source = self.find_bf_untapped(P0, name);
        self.submit(PlayerAction::ActivateManaAbility { source });
    }

    fn tap_manas(&mut self, name: &str, count: usize) {
        for _ in 0..count {
            self.tap_mana(name);
        }
    }

    fn play_land(&mut self, name: &str) {
        let card = self.find_hand(name);
        self.submit(PlayerAction::PlayLand { card });
    }

    fn cast_hand(&mut self, name: &str) {
        let card = self.find_hand(name);
        self.submit(PlayerAction::CastSpell { card });
    }

    fn cast_graveyard(&mut self, name: &str) {
        let card = self.find_graveyard(name);
        self.submit(PlayerAction::CastSpell { card });
    }

    fn activate(&mut self, source: ObjectId, ability_index: u32) {
        self.submit(PlayerAction::ActivateAbility {
            source,
            ability_index,
        });
    }

    fn target_player(&mut self, player: PlayerId) {
        match self.pending() {
            Pending::ChooseTargets { .. } => self.submit(PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![player],
            }),
            Pending::ChoosePlayer { .. } => self.submit(PlayerAction::ChoosePlayer(player)),
            other => panic!(
                "door {}: expected target player prompt, got {other:?}",
                self.door
            ),
        }
    }

    fn target_objects(&mut self, objects: Vec<ObjectId>) {
        match self.pending() {
            Pending::ChooseTargets { .. } => self.submit(PlayerAction::ChooseTargets {
                objects,
                players: Vec::new(),
            }),
            Pending::ChooseCards { .. } => self.submit(PlayerAction::ChooseObjects { objects }),
            other => panic!(
                "door {}: expected target objects prompt, got {other:?}",
                self.door
            ),
        }
    }

    fn resolve_stack(&mut self) {
        for _ in 0..64 {
            if self.is_over() {
                return;
            }
            if self.session.state().zones.stack_is_empty() {
                return;
            }
            match self.pending() {
                Pending::Priority { player, .. } if *player == P0 => {
                    self.submit(PlayerAction::PassPriority);
                }
                other => panic!(
                    "door {}: unexpected prompt while resolving stack: {other:?}",
                    self.door
                ),
            }
        }
        panic!("door {}: stack did not empty", self.door);
    }

    fn pass_until_attackers(&mut self) {
        for _ in 0..64 {
            if matches!(self.pending(), Pending::ChooseAttackers { .. }) {
                return;
            }
            assert!(
                !self.is_over(),
                "door {}: game ended before attackers: {:?}",
                self.door,
                self.pending()
            );
            match self.pending() {
                Pending::Priority { player, .. } if *player == P0 => {
                    self.submit(PlayerAction::PassPriority);
                }
                other => panic!(
                    "door {}: unexpected prompt waiting for attackers: {other:?}",
                    self.door
                ),
            }
        }
        panic!("door {}: never reached ChooseAttackers", self.door);
    }

    fn attack_ids(&mut self, ids: Vec<ObjectId>) {
        self.pass_until_attackers();
        let attackers = ids
            .into_iter()
            .map(|id| (id, Defender::Player(P1)))
            .collect();
        self.submit(PlayerAction::DeclareAttackers { attackers });
    }

    fn pass_until_step(&mut self, target_phase: Phase, target_step: Step) {
        for _ in 0..128 {
            if self.is_over() {
                return;
            }
            let turn = self.session.state().turn;
            if turn.phase == target_phase
                && turn.step == target_step
                && matches!(self.pending(), Pending::Priority { player, .. } if *player == P0)
            {
                return;
            }
            match self.pending().clone() {
                Pending::Priority { player, .. } if player == P0 => {
                    self.submit(PlayerAction::PassPriority);
                }
                Pending::ChooseAttackers { player, .. } if player == P0 => {
                    self.submit(PlayerAction::DeclareAttackers {
                        attackers: Vec::new(),
                    });
                }
                Pending::ChooseBlockers { player, .. } if player == P0 => {
                    self.submit(PlayerAction::DeclareBlockers {
                        blockers: Vec::new(),
                    });
                }
                other => panic!(
                    "door {}: unexpected prompt advancing to ({target_phase:?}, {target_step:?}): {other:?}",
                    self.door
                ),
            }
        }
        panic!(
            "door {}: never reached ({target_phase:?}, {target_step:?})",
            self.door
        );
    }

    fn pass_until_over(&mut self) {
        for _ in 0..256 {
            if self.is_over() {
                return;
            }
            match self.pending().clone() {
                Pending::Priority { player, .. } if player == P0 => {
                    self.submit(PlayerAction::PassPriority);
                }
                Pending::ChooseAttackers { player, .. } if player == P0 => {
                    self.submit(PlayerAction::DeclareAttackers {
                        attackers: Vec::new(),
                    });
                }
                Pending::ChooseBlockers { player, .. } if player == P0 => {
                    self.submit(PlayerAction::DeclareBlockers {
                        blockers: Vec::new(),
                    });
                }
                other => panic!(
                    "door {}: unexpected prompt during pass_until_over: {other:?}",
                    self.door
                ),
            }
        }
        panic!(
            "door {}: game did not end during pass_until_over",
            self.door
        );
    }

    fn take_first_granted_action(&mut self) {
        let id = match self.pending() {
            Pending::Priority { player, legal } if *player == P0 => {
                legal
                    .granted_actions
                    .first()
                    .expect("granted action offered")
                    .id
            }
            other => panic!(
                "door {}: expected Priority with granted action, got {other:?}",
                self.door
            ),
        };
        self.submit(PlayerAction::TakeGrantedAction { id });
    }
}

#[allow(clippy::too_many_lines)]
fn witness_for(door: u8) -> Vec<PlayerAction> {
    let mut d = Driver::new(door);
    match door {
        // Door 1: Mountain + Grizzly Bears + Lightning Bolt vs 5 life
        1 => {
            d.tap_mana("Mountain");
            d.cast_hand("Lightning Bolt");
            d.target_player(P1);
            d.resolve_stack();
            let bear = d.find_bf(P0, "Grizzly Bears");
            d.attack_ids(vec![bear]);
            d.pass_until_over();
        }
        // Door 2: 2x Grizzly Bears + Giant Growth vs 1x Grizzly Bears at 5 life
        2 => {
            let bears = d.find_bf_all(P0, "Grizzly Bears");
            d.attack_ids(bears.clone());
            // Advance to DeclareBlockers priority (after AI declares blocker).
            d.pass_until_step(Phase::Combat, Step::DeclareBlockers);
            let blocked: Vec<ObjectId> = d
                .session
                .state()
                .combat
                .blockers
                .iter()
                .map(|b| b.attacker)
                .collect();
            let unblocked = bears
                .into_iter()
                .find(|id| !blocked.contains(id))
                .expect("one bear goes unblocked");
            d.tap_mana("Forest");
            d.cast_hand("Giant Growth");
            d.target_objects(vec![unblocked]);
            d.pass_until_over();
        }
        // Door 3: Doom Blade Serra Angel, attack with Sengir Vampire for 4
        3 => {
            d.tap_manas("Swamp", 2);
            d.cast_hand("Doom Blade");
            let angel = d.find_bf(P1, "Serra Angel");
            d.target_objects(vec![angel]);
            d.resolve_stack();
            let vamp = d.find_bf(P0, "Sengir Vampire");
            d.attack_ids(vec![vamp]);
            d.pass_until_over();
        }
        // Door 4: Unsummon Craw Wurm, attack with Hill Giant + Grizzly Bears for 5
        4 => {
            d.tap_mana("Island");
            d.cast_hand("Unsummon");
            let wurm = d.find_bf(P1, "Craw Wurm");
            d.target_objects(vec![wurm]);
            d.resolve_stack();
            let giant = d.find_bf(P0, "Hill Giant");
            let bear = d.find_bf(P0, "Grizzly Bears");
            d.attack_ids(vec![giant, bear]);
            d.pass_until_over();
        }
        // Door 5: Giant Growth on Fencing Ace (4/4 Double Strike = 8) + Grizzly Bears (2) = 10
        5 => {
            d.tap_mana("Forest");
            d.cast_hand("Giant Growth");
            let ace = d.find_bf(P0, "Fencing Ace");
            d.target_objects(vec![ace]);
            d.resolve_stack();
            let bear = d.find_bf(P0, "Grizzly Bears");
            d.attack_ids(vec![ace, bear]);
            d.pass_until_over();
        }
        // Door 6: Coat with Venom on Colossal Dreadmaw (7/8 Trample Deathtouch) vs 6/6 at 6 life
        6 => {
            d.tap_mana("Swamp");
            d.cast_hand("Coat with Venom");
            let maw = d.find_bf(P0, "Colossal Dreadmaw");
            d.target_objects(vec![maw]);
            d.resolve_stack();
            d.attack_ids(vec![maw]);
            d.pass_until_over();
        }
        // Door 7: Attack with Companion + Baloth, Titanic Growth on Garruk's Companion (Trample)
        7 => {
            let comp = d.find_bf(P0, "Garruk's Companion");
            let baloth = d.find_bf(P0, "Leatherback Baloth");
            d.attack_ids(vec![comp, baloth]);
            d.pass_until_step(Phase::Combat, Step::DeclareBlockers);
            d.tap_manas("Forest", 2);
            d.cast_hand("Titanic Growth");
            d.target_objects(vec![comp]);
            d.pass_until_over();
        }
        // Door 8: Lifelink Turnaround (3 turns): Hawk + Giant Growth -> survive 5 -> Hawk lethal T3
        8 => {
            let hawk = d.find_bf(P0, "Healer's Hawk");
            d.tap_mana("Forest");
            d.cast_hand("Giant Growth");
            d.target_objects(vec![hawk]);
            d.resolve_stack();
            d.attack_ids(vec![hawk]);
            // Advance through T1 end + T2 opponent's attack (take 5, survive at 3) to T3 attackers.
            d.pass_until_step(Phase::FirstMain, Step::Main);
            // Make sure we are on turn 3 (P0's second turn).
            while d.session.state().turn.number < 3 {
                d.submit(PlayerAction::PassPriority);
                d.pass_until_step(Phase::FirstMain, Step::Main);
            }
            let hawk = d.find_bf(P0, "Healer's Hawk");
            d.attack_ids(vec![hawk]);
            d.pass_until_over();
        }
        // Door 9: Shock Deadly Recluse before combat, fly over with Air Elemental for 4
        9 => {
            d.tap_mana("Mountain");
            d.cast_hand("Shock");
            let recluse = d.find_bf(P1, "Deadly Recluse");
            d.target_objects(vec![recluse]);
            d.resolve_stack();
            let elem = d.find_bf(P0, "Air Elemental");
            d.attack_ids(vec![elem]);
            d.pass_until_over();
        }
        // Door 10: Frost Breath tapping Giant Spider + Hill Giant, swing with Air Elemental + Bears
        10 => {
            d.tap_manas("Island", 3);
            d.cast_hand("Frost Breath");
            let spider = d.find_bf(P1, "Giant Spider");
            let giant = d.find_bf(P1, "Hill Giant");
            d.target_objects(vec![spider, giant]);
            d.resolve_stack();
            let elem = d.find_bf(P0, "Air Elemental");
            let bear = d.find_bf(P0, "Grizzly Bears");
            d.attack_ids(vec![elem, bear]);
            d.pass_until_over();
        }
        // Door 11: Counterspell on the stack against opponent's Doom Blade
        11 => {
            let elem = d.find_bf(P0, "Air Elemental");
            d.attack_ids(vec![elem]);
            // Opponent MUST cast Doom Blade on the stack, which we counter!
            let mut countered = false;
            for _ in 0..64 {
                if d.is_over() {
                    break;
                }
                let has_doom = d
                    .session
                    .state()
                    .zones
                    .list(ZoneLocation::Stack)
                    .iter()
                    .any(|&id| d.name_of(id) == "Doom Blade");
                if has_doom {
                    let doom = d.find_stack("Doom Blade");
                    d.tap_manas("Island", 2);
                    d.cast_hand("Counterspell");
                    d.target_objects(vec![doom]);
                    countered = true;
                    d.pass_until_over();
                    break;
                }
                d.submit(PlayerAction::PassPriority);
            }
            assert!(
                countered,
                "door 11 opponent must cast Doom Blade so Counterspell is actually required"
            );
        }
        // Door 12: Goblin Bombardment + Blood Artist sacrifice order (Blood Artist LAST)
        12 => {
            let bomb = d.find_bf(P0, "Goblin Bombardment");
            for name in ["Doomed Traveler", "Spirit", "Grizzly Bears", "Blood Artist"] {
                let crit = d.find_bf(P0, name);
                d.activate(bomb, 0);
                // CR 601.2c target before CR 601.2h sacrifice cost, then Blood Artist trigger target.
                while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                    match d.pending().clone() {
                        Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. } => {
                            d.target_player(P1);
                        }
                        Pending::ChooseCards { .. } => d.target_objects(vec![crit]),
                        other => panic!("door 12 unexpected prompt: {other:?}"),
                    }
                }
                d.resolve_stack();
            }
        }
        // Door 13: Cast Gifted Aetherborn FIRST (devotion 4->6), then Cloudshift Gray Merchant
        13 => {
            d.tap_manas("Swamp", 2);
            d.cast_hand("Gifted Aetherborn");
            d.resolve_stack();
            d.tap_mana("Plains");
            d.cast_hand("Cloudshift");
            let gary = d.find_bf(P0, "Gray Merchant of Asphodel");
            d.target_objects(vec![gary]);
            d.resolve_stack();
        }
        // Door 14: Act of Treason Colossal Dreadmaw -> Attack (6) -> Fling (6) = 12
        14 => {
            d.tap_manas("Mountain", 3);
            d.cast_hand("Act of Treason");
            let maw = d.find_bf(P1, "Colossal Dreadmaw");
            d.target_objects(vec![maw]);
            d.resolve_stack();
            d.attack_ids(vec![maw]);
            d.pass_until_step(Phase::SecondMain, Step::Main);
            d.tap_manas("Mountain", 2);
            d.cast_hand("Fling");
            d.target_player(P1);
            d.target_objects(vec![maw]);
            d.resolve_stack();
        }
        // Door 15: Play Swamp #4 -> Dark Ritual -> Cabal Coffers (+4B) -> 3 Swamps -> Exsanguinate X=6
        15 => {
            d.play_land("Swamp");
            d.tap_mana("Swamp");
            d.cast_hand("Dark Ritual");
            d.resolve_stack();
            let coffers = d.find_bf(P0, "Cabal Coffers");
            d.activate(coffers, 0);
            d.tap_manas("Swamp", 3);
            d.cast_hand("Exsanguinate");
            d.submit(PlayerAction::ChooseNumber(6));
            d.resolve_stack();
        }
        // Door 16: Reanimate Charging Monstrosaur -> Attack -> Fling = 8+ lethal
        16 => {
            d.tap_mana("Swamp");
            d.cast_hand("Reanimate");
            let dino_gy = d.find_graveyard("Charging Monstrosaur");
            d.target_objects(vec![dino_gy]);
            d.resolve_stack();
            let dino = d.find_bf(P0, "Charging Monstrosaur");
            d.attack_ids(vec![dino]);
            d.pass_until_step(Phase::SecondMain, Step::Main);
            d.tap_manas("Mountain", 2);
            d.cast_hand("Fling");
            d.target_player(P1);
            d.target_objects(vec![dino]);
            d.resolve_stack();
        }
        // Door 17: Tap Mountain -> Firebolt (2) -> Flashback Lava Dart sac tapped Mountain (1) -> Kiln Fiend (7)
        17 => {
            d.tap_mana("Mountain");
            d.cast_hand("Firebolt");
            d.target_player(P1);
            d.resolve_stack();
            let mtn = d.find_bf(P0, "Mountain");
            d.cast_graveyard("Lava Dart");
            // Handle cast mode / sacrifice cost / target prompts flexibly.
            while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                match d.pending().clone() {
                    Pending::ChooseCastMode { .. } => d.submit(PlayerAction::ChooseMode(0)),
                    Pending::ChooseCards { .. } => d.target_objects(vec![mtn]),
                    Pending::ChooseTargets { min: 0, .. } => {
                        d.submit(PlayerAction::ChooseTargets {
                            objects: Vec::new(),
                            players: Vec::new(),
                        });
                    }
                    Pending::ChooseTargets { .. } => d.target_player(P1),
                    other => panic!("door 17 unexpected prompt: {other:?}"),
                }
            }
            d.resolve_stack();
            let fiend = d.find_bf(P0, "Kiln Fiend");
            d.attack_ids(vec![fiend]);
            d.pass_until_over();
        }
        // Door 18: Kiki-Jiki + Deceiver Exarch x3 untap Kiki-Jiki, 4th tap Hill Giant -> swing 5
        18 => {
            let kiki = d.find_bf(P0, "Kiki-Jiki, Mirror Breaker");
            let exarch = d.find_bf(P0, "Deceiver Exarch");
            for step in 0..4 {
                d.activate(kiki, 0);
                d.target_objects(vec![exarch]);
                d.resolve_stack();
                // Triggered modal ETB of newly created Exarch token:
                while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                    match d.pending().clone() {
                        Pending::ChooseCastMode { .. } => {
                            let mode = usize::from(step >= 3);
                            d.submit(PlayerAction::ChooseMode(mode));
                        }
                        Pending::ChooseCards { .. } | Pending::ChooseTargets { .. } => {
                            let target = if step < 3 {
                                kiki
                            } else {
                                d.find_bf(P1, "Hill Giant")
                            };
                            d.target_objects(vec![target]);
                        }
                        other => panic!("door 18 unexpected prompt: {other:?}"),
                    }
                }
                d.resolve_stack();
            }
            let exarchs = d.find_bf_all(P0, "Deceiver Exarch");
            assert_eq!(exarchs.len(), 5, "should have 5 Deceiver Exarchs");
            d.attack_ids(exarchs);
            d.pass_until_over();
        }
        // Door 19: Dark Ritual -> Desperate Ritual -> Lightning Bolt -> Grapeshot (Storm 3 = 4 dmg)
        19 => {
            d.tap_mana("Swamp");
            d.cast_hand("Dark Ritual");
            d.resolve_stack();
            d.tap_mana("Mountain");
            d.cast_hand("Desperate Ritual");
            d.resolve_stack();
            d.cast_hand("Lightning Bolt");
            d.target_player(P1);
            d.resolve_stack();
            d.cast_hand("Grapeshot");
            d.target_player(P1);
            // Resolve Storm trigger & choose opponent for each storm copy if asked.
            for _ in 0..64 {
                if d.is_over() {
                    break;
                }
                match d.pending().clone() {
                    Pending::Priority { player, .. } if player == P0 => {
                        d.submit(PlayerAction::PassPriority);
                    }
                    Pending::ChooseTargets { min: 0, .. } => {
                        d.submit(PlayerAction::ChooseTargets {
                            objects: Vec::new(),
                            players: Vec::new(),
                        });
                    }
                    Pending::ChooseTargets { .. } => d.target_player(P1),
                    Pending::YesNo { .. } => d.submit(PlayerAction::YesNo(false)),
                    other => panic!("door 19 unexpected prompt: {other:?}"),
                }
            }
        }
        // Door 20: Flame Rift FIRST (Shadow 3/3->7/7, opp 16->12) -> Berserk (14/7 Trample) -> attack
        20 => {
            d.tap_manas("Mountain", 2);
            d.cast_hand("Flame Rift");
            d.resolve_stack();
            d.tap_mana("Forest");
            d.cast_hand("Berserk");
            let shadow = d.find_bf(P0, "Death's Shadow");
            d.target_objects(vec![shadow]);
            d.resolve_stack();
            d.attack_ids(vec![shadow]);
            d.pass_until_over();
        }
        // Door 21: Sac Fanatical Firebrand (1 dmg, Morbid ON) -> Brimstone Volley (5) -> Brimstone Volley (5)
        21 => {
            let firebrand = d.find_bf(P0, "Fanatical Firebrand");
            d.activate(firebrand, 0);
            d.target_player(P1);
            d.resolve_stack();
            d.tap_manas("Mountain", 3);
            d.cast_hand("Brimstone Volley");
            d.target_player(P1);
            d.resolve_stack();
            d.tap_manas("Mountain", 3);
            d.cast_hand("Brimstone Volley");
            d.target_player(P1);
            d.resolve_stack();
        }
        // Door 22: Attack Healer's Hawk FIRST (opp 7->6, P0 6->7) -> Main 2 Channel -> pay 6 life -> Fireball X=6
        22 => {
            let hawk = d.find_bf(P0, "Healer's Hawk");
            d.attack_ids(vec![hawk]);
            d.pass_until_step(Phase::SecondMain, Step::Main);
            d.tap_manas("Forest", 2);
            d.cast_hand("Channel");
            d.resolve_stack();
            for _ in 0..6 {
                d.take_first_granted_action();
            }
            d.tap_mana("Mountain");
            d.cast_hand("Fireball");
            while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                match d.pending().clone() {
                    Pending::ChooseNumber { .. } => d.submit(PlayerAction::ChooseNumber(6)),
                    Pending::ChooseTargets { .. } => d.target_player(P1),
                    other => panic!("door 22 unexpected prompt: {other:?}"),
                }
            }
            d.resolve_stack();
        }
        // Door 23: Tap Gaea's Cradle (4G) -> Garruk +1 untap Cradle+Forest -> Tap Cradle (8G) -> Craterhoof -> Swing all 5
        23 => {
            let cradle = d.find_bf(P0, "Gaea's Cradle");
            let forest = d.find_bf(P0, "Forest");
            let garruk = d.find_bf(P0, "Garruk Wildspeaker");
            d.activate(cradle, 0);
            d.activate(garruk, 0);
            d.target_objects(vec![cradle, forest]);
            d.resolve_stack();
            d.activate(cradle, 0);
            d.cast_hand("Craterhoof Behemoth");
            d.resolve_stack();
            let mut attackers = Vec::new();
            attackers.extend(d.find_bf_all(P0, "Elvish Mystic"));
            attackers.extend(d.find_bf_all(P0, "Grizzly Bears"));
            attackers.extend(d.find_bf_all(P0, "Craterhoof Behemoth"));
            d.attack_ids(attackers);
            d.pass_until_over();
        }
        // Door 24: Christmas Eve Finale — 4-color 17-damage line!
        24 => {
            // 1. Dark Ritual (BBB)
            d.tap_mana("Swamp");
            d.cast_hand("Dark Ritual");
            d.resolve_stack();
            // 2. Reanimate Gifted Aetherborn (BB floating, devotion = 5)
            d.cast_hand("Reanimate");
            let aether_gy = d.find_graveyard("Gifted Aetherborn");
            d.target_objects(vec![aether_gy]);
            d.resolve_stack();
            // 3. Cloudshift Gray Merchant of Asphodel (drains 5: opp 17->12)
            d.tap_mana("Plains");
            d.cast_hand("Cloudshift");
            let gary = d.find_bf(P0, "Gray Merchant of Asphodel");
            d.target_objects(vec![gary]);
            d.resolve_stack();
            // 4. Act of Treason opponent's Serra Angel (4/4 Flying)
            d.tap_mana("Mountain");
            d.cast_hand("Act of Treason");
            let angel = d.find_bf(P1, "Serra Angel");
            d.target_objects(vec![angel]);
            d.resolve_stack();
            // 5. Attack with stolen Serra Angel (opp 12->8)
            d.attack_ids(vec![angel]);
            d.pass_until_step(Phase::SecondMain, Step::Main);
            // 6. Sacrifice all 4 creatures to Goblin Bombardment (Blood Artist LAST!): 4 x 2 = 8 -> 0!
            let bomb = d.find_bf(P0, "Goblin Bombardment");
            for name in [
                "Serra Angel",
                "Gifted Aetherborn",
                "Gray Merchant of Asphodel",
                "Blood Artist",
            ] {
                let crit = d.find_bf(P0, name);
                d.activate(bomb, 0);
                while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                    match d.pending().clone() {
                        Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. } => {
                            d.target_player(P1);
                        }
                        Pending::ChooseCards { .. } => d.target_objects(vec![crit]),
                        other => panic!("door 24 unexpected prompt: {other:?}"),
                    }
                }
                d.resolve_stack();
            }
        }
        _ => unreachable!("invalid door {door}"),
    }
    assert!(
        d.won(),
        "door {door} witness did not win! pending={:?}, p0_life={}, p1_life={}",
        d.pending(),
        d.session.state().players[0].life,
        d.session.state().players[1].life,
    );
    d.recorded
}

#[test]
fn catalog_contains_24_bilingual_doors_in_order() {
    let entries = catalog();
    assert_eq!(entries.len(), usize::from(DOORS));
    for (idx, entry) in entries.iter().enumerate() {
        let expected_door = u8::try_from(idx + 1).unwrap();
        assert_eq!(entry.door, expected_door);
        assert_eq!(meta(expected_door), Some(entry));
        assert!(!entry.title.de.is_empty());
        assert!(!entry.title.en.is_empty());
        assert!(!entry.goal.de.is_empty());
        assert!(!entry.goal.en.is_empty());
        assert!(!entry.opponent.de.is_empty());
        assert!(!entry.opponent.en.is_empty());
        assert!((1..=3).contains(&entry.max_turns));
        for hint in entry.hints {
            assert!(!hint.de.is_empty());
            assert!(!hint.en.is_empty());
        }
    }
    assert!(meta(0).is_none());
    assert!(meta(25).is_none());
    assert_eq!(preset(0).unwrap_err(), PuzzleError::InvalidDoor(0));
    assert_eq!(preset(25).unwrap_err(), PuzzleError::InvalidDoor(25));
}

#[test]
fn all_24_doors_have_verified_winning_witnesses_and_fast_replay() {
    for door in 1..=DOORS {
        let witness = witness_for(door);
        assert!(
            !witness.is_empty(),
            "door {door} witness must contain player actions"
        );
        assert!(
            witness.len() <= MAX_SOLUTION_ACTIONS,
            "door {door} witness exceeds max action cap"
        );

        let started = Instant::now();
        let verified = verify_solution(door, &witness).expect("verification succeeds");
        let elapsed = started.elapsed();
        assert!(
            verified,
            "door {door} winning witness failed verify_solution"
        );

        // Determinism check: second launch produces the exact same opening state hash.
        let s1 = launch_local(door).unwrap();
        let s2 = launch_local(door).unwrap();
        assert_eq!(
            s1.snapshot_hash(),
            s2.snapshot_hash(),
            "door {door} initial state must be deterministic"
        );

        // A client's opening "full control" hold is the engine's default and
        // changes nothing in the replay.
        let mut with_auto = vec![PlayerAction::SetPriorityHold(PriorityHold::default())];
        with_auto.extend(witness.iter().cloned());
        assert!(
            verify_solution(door, &with_auto).unwrap(),
            "door {door} with the default hold up front"
        );

        eprintln!(
            "Door {door:02}: PASS ({} actions, verify={:.2}ms)",
            witness.len(),
            elapsed.as_secs_f64() * 1000.0
        );
    }
}

/// Door 1 won the way a player at the table does it: Lightning Bolt, then
/// "let the stack resolve" (a hold, `Duel::hold_action`) instead of passing
/// by hand. The engine passes for the seat while the hold stands, so those
/// passes are not in the trace; only replaying the hold reproduces the win.
#[test]
fn a_win_played_with_a_priority_hold_verifies_with_its_hold() {
    let mut d = Driver::new(1);
    d.tap_mana("Mountain");
    d.cast_hand("Lightning Bolt");
    d.target_player(P1);
    let depth = u16::try_from(d.session.state().zones.list(ZoneLocation::Stack).len()).unwrap();
    assert_eq!(depth, 1, "Lightning Bolt waits on the stack");
    d.submit(PlayerAction::SetPriorityHold(
        PriorityHold::UntilStackEmpty { depth },
    ));
    assert!(
        d.session.state().zones.stack_is_empty(),
        "the hold passed for the seat until Lightning Bolt resolved"
    );
    let bear = d.find_bf(P0, "Grizzly Bears");
    d.attack_ids(vec![bear]);
    d.pass_until_over();
    assert!(d.won(), "door 1 is won at the table");

    assert!(
        verify_solution(1, &d.recorded).unwrap(),
        "the trace with its hold verifies"
    );
    let without: Vec<_> = d
        .recorded
        .iter()
        .filter(|action| !action.is_automation_setting())
        .cloned()
        .collect();
    assert!(
        !verify_solution(1, &without).unwrap(),
        "without the hold the replay stops where the table had passed"
    );
}

/// The Forest drawn on turn three is optional. Verify the whole action
/// trace, including the holds that can remove a player's priority stops.
#[test]
fn door_eight_accepts_either_pump_timing_with_or_without_the_last_forest() {
    let preset = preset(8).unwrap();
    for late_pump in [false, true] {
        for play_forest in [false, true] {
            for hold in [PriorityHold::Always, PriorityHold::PassWhenNothingToDo] {
                let mut session = Session::new_recorded(&preset, "door-eight").unwrap();
                session.discard_frames();
                let _ = session.pump();
                let mut d = Driver {
                    door: 8,
                    session,
                    recorded: Vec::new(),
                };
                let hawk = d.find_bf(P0, "Healer's Hawk");
                if late_pump {
                    d.attack_ids(vec![hawk]);
                    d.pass_until_step(Phase::Combat, Step::DeclareBlockers);
                }
                d.tap_mana("Forest");
                // A second click on tapped mana must not poison the solution,
                // even if the click follows the first one in the same frame.
                let duplicate = d.recorded.last().unwrap().clone();
                assert!(d.session.act(P0, duplicate).is_err());
                d.cast_hand("Giant Growth");
                d.target_objects(vec![hawk]);
                d.resolve_stack();
                if !late_pump {
                    d.attack_ids(vec![hawk]);
                }
                d.submit(PlayerAction::SetPriorityHold(hold));
                d.pass_until_step(Phase::FirstMain, Step::Main);
                while d.session.state().turn.number < 3 && !d.is_over() {
                    d.submit(PlayerAction::PassPriority);
                    d.pass_until_step(Phase::FirstMain, Step::Main);
                }
                assert_eq!(d.session.state().turn.number, 3);
                if play_forest {
                    d.play_land("Forest");
                }
                d.attack_ids(vec![hawk]);
                d.pass_until_over();
                assert!(d.won());
                assert!(
                    verify_solution(8, &d.recorded).unwrap(),
                    "pump after blockers: {late_pump}, land: {play_forest}, hold: {hold:?}"
                );
                let record = d.session.take_record();
                let inputs =
                    baylee_record::winning_inputs(&record, &preset, 0, MAX_SOLUTION_ACTIONS)
                        .expect("recorded puzzle win");
                assert!(verify_solution(8, &inputs).unwrap());
                assert!(baylee_record::winning_inputs(&record, &preset, 1, 256).is_none());
                assert!(
                    baylee_record::winning_inputs(&record, &preset, 0, inputs.len() - 1).is_none()
                );
                let partial = &record[..record.len() - 1];
                assert!(baylee_record::winning_inputs(partial, &preset, 0, 256).is_none());
                let mut other = preset.clone();
                other.seed ^= 1;
                assert!(baylee_record::winning_inputs(&record, &other, 0, 256).is_none());
            }
        }
    }
}

#[test]
fn naive_pass_idle_loses_on_all_24_doors() {
    for door in 1..=DOORS {
        let mut d = Driver::new(door);
        d.pass_until_over();
        assert!(
            !d.won(),
            "door {door} MUST NOT be won by naive pass/idle! pending={:?}",
            d.pending()
        );
        assert!(
            !verify_solution(door, &d.recorded).unwrap(),
            "door {door} idle trace must fail verify_solution"
        );
        assert!(
            !verify_solution(door, &[]).unwrap(),
            "door {door} empty trace must fail verify_solution"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn wrong_sequencing_traps_fail_verification() {
    // Door 5 trap: pumping Grizzly Bears instead of Fencing Ace deals only 7 < 10.
    {
        let mut d = Driver::new(5);
        d.tap_mana("Forest");
        d.cast_hand("Giant Growth");
        let bear = d.find_bf(P0, "Grizzly Bears");
        let ace = d.find_bf(P0, "Fencing Ace");
        d.target_objects(vec![bear]);
        d.resolve_stack();
        d.attack_ids(vec![ace, bear]);
        d.pass_until_over();
        assert!(!d.won(), "door 5 trap (pumping bear) should lose");
        assert!(!verify_solution(5, &d.recorded).unwrap());
    }

    // Door 13 trap: blinking Gray Merchant BEFORE playing Gifted Aetherborn drains only 4 < 6.
    {
        let mut d = Driver::new(13);
        d.tap_mana("Plains");
        d.cast_hand("Cloudshift");
        let gary = d.find_bf(P0, "Gray Merchant of Asphodel");
        d.target_objects(vec![gary]);
        d.resolve_stack();
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 13 trap (blinking before Aetherborn) should lose"
        );
    }

    // Door 14 trap: Flinging Colossal Dreadmaw BEFORE attacking deals only 6 < 12.
    {
        let mut d = Driver::new(14);
        d.tap_manas("Mountain", 3);
        d.cast_hand("Act of Treason");
        let maw = d.find_bf(P1, "Colossal Dreadmaw");
        d.target_objects(vec![maw]);
        d.resolve_stack();
        d.tap_manas("Mountain", 2);
        d.cast_hand("Fling");
        d.target_player(P1);
        d.target_objects(vec![maw]);
        d.resolve_stack();
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 14 trap (flinging before combat) should lose"
        );
    }

    // Door 19 trap: Casting Grapeshot BEFORE Lightning Bolt deals only 3 + 3 = 6 < 7.
    {
        let mut d = Driver::new(19);
        d.tap_mana("Swamp");
        d.cast_hand("Dark Ritual");
        d.resolve_stack();
        d.tap_mana("Mountain");
        d.cast_hand("Desperate Ritual");
        d.resolve_stack();
        d.cast_hand("Grapeshot");
        d.target_player(P1);
        for _ in 0..32 {
            if matches!(d.pending(), Pending::Priority { .. })
                && d.session.state().zones.stack_is_empty()
            {
                break;
            }
            match d.pending().clone() {
                Pending::Priority { player, .. } if player == P0 => {
                    d.submit(PlayerAction::PassPriority);
                }
                Pending::ChooseTargets { min: 0, .. } => d.submit(PlayerAction::ChooseTargets {
                    objects: Vec::new(),
                    players: Vec::new(),
                }),
                Pending::ChooseTargets { .. } => d.target_player(P1),
                Pending::YesNo { .. } => d.submit(PlayerAction::YesNo(false)),
                other => panic!("door 19 trap unexpected prompt: {other:?}"),
            }
        }
        d.cast_hand("Lightning Bolt");
        d.target_player(P1);
        d.resolve_stack();
        d.pass_until_over();
        assert!(!d.won(), "door 19 trap (Grapeshot before Bolt) should lose");
    }

    // Door 21 trap: Casting Brimstone Volley BEFORE sacrificing Firebrand deals only 3 + 1 + 5 = 9 < 11.
    {
        let mut d = Driver::new(21);
        d.tap_manas("Mountain", 3);
        d.cast_hand("Brimstone Volley");
        d.target_player(P1);
        d.resolve_stack();
        let firebrand = d.find_bf(P0, "Fanatical Firebrand");
        d.activate(firebrand, 0);
        d.target_player(P1);
        d.resolve_stack();
        d.tap_manas("Mountain", 3);
        d.cast_hand("Brimstone Volley");
        d.target_player(P1);
        d.resolve_stack();
        d.pass_until_over();
        assert!(!d.won(), "door 21 trap (Volley before sac) should lose");
    }

    // Door 2 trap: casting Giant Growth BEFORE blockers lets AI block the 5/5 -> only 2 damage.
    {
        let mut d = Driver::new(2);
        let bears = d.find_bf_all(P0, "Grizzly Bears");
        d.tap_mana("Forest");
        d.cast_hand("Giant Growth");
        d.target_objects(vec![bears[0]]);
        d.resolve_stack();
        d.attack_ids(bears);
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 2 trap (pumping before blockers) should lose"
        );
    }

    // Door 6 trap: attacking with Colossal Dreadmaw without Coat with Venom is blocked for 0.
    {
        let mut d = Driver::new(6);
        let maw = d.find_bf(P0, "Colossal Dreadmaw");
        d.attack_ids(vec![maw]);
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 6 trap (attacking without Deathtouch) should lose"
        );
    }

    // Door 11 trap: attacking without Counterspell lets opponent Doom Blade Air Elemental.
    {
        let mut d = Driver::new(11);
        let elem = d.find_bf(P0, "Air Elemental");
        d.attack_ids(vec![elem]);
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 11 trap (not countering Doom Blade) should lose"
        );
    }

    // Door 12 trap: sacrificing Blood Artist FIRST loses triggers on remaining creatures.
    {
        let mut d = Driver::new(12);
        let bomb = d.find_bf(P0, "Goblin Bombardment");
        for name in ["Blood Artist", "Doomed Traveler", "Spirit", "Grizzly Bears"] {
            let crit = d.find_bf(P0, name);
            d.activate(bomb, 0);
            while !matches!(d.pending(), Pending::Priority { .. }) && !d.is_over() {
                match d.pending().clone() {
                    Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. } => {
                        d.target_player(P1);
                    }
                    Pending::ChooseCards { .. } => d.target_objects(vec![crit]),
                    other => panic!("door 12 trap unexpected prompt: {other:?}"),
                }
            }
            d.resolve_stack();
        }
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 12 trap (sacrificing Blood Artist first) should lose"
        );
    }

    // Door 20 trap: casting Berserk BEFORE Flame Rift only adds +3/+0 -> 12 total < 16.
    {
        let mut d = Driver::new(20);
        let shadow = d.find_bf(P0, "Death's Shadow");
        d.tap_mana("Forest");
        d.cast_hand("Berserk");
        d.target_objects(vec![shadow]);
        d.resolve_stack();
        d.tap_manas("Mountain", 2);
        d.cast_hand("Flame Rift");
        d.resolve_stack();
        d.attack_ids(vec![shadow]);
        d.pass_until_over();
        assert!(
            !d.won(),
            "door 20 trap (Berserk before Flame Rift) should lose"
        );
    }
}

#[test]
fn verify_solution_enforces_bounds_and_rejects_invalid_doors() {
    assert_eq!(verify_solution(0, &[]), Err(PuzzleError::InvalidDoor(0)));
    assert_eq!(verify_solution(25, &[]), Err(PuzzleError::InvalidDoor(25)));
    let oversized = vec![PlayerAction::PassPriority; MAX_SOLUTION_ACTIONS + 1];
    assert_eq!(
        verify_solution(1, &oversized),
        Err(PuzzleError::TooManyActions)
    );
}

#[test]
fn all_24_presets_roundtrip_json_ipc_and_recorded_session_envelopes() {
    for door in 1..=DOORS {
        let orig = preset(door).expect("preset builds");
        let json =
            serde_json::to_vec(&orig).expect("preset serializes for desktop ProcessHost IPC");
        let back: GamePreset =
            serde_json::from_slice(&json).expect("preset deserializes identically");
        assert_eq!(orig, back, "door {door} preset JSON roundtrip mismatch");

        let mut recorded = Session::new_recorded(&back, "advent-test")
            .expect("recorded session starts cleanly for LocalHost/ProcessHost");
        recorded.describe("local".into(), vec!["You".into(), "Opponent".into()]);
        let _statics = recorded.game_static_envelope(P0);
        let envelopes = recorded.pump();
        assert!(
            !envelopes.is_empty(),
            "door {door} opening pump must emit View + Choice envelopes for seat 0"
        );
        assert!(
            matches!(recorded.pending(), Pending::Priority { player, .. } if *player == P0),
            "door {door} must open directly into seat 0 Priority (mulligans skipped), got {:?}",
            recorded.pending()
        );
    }
}
