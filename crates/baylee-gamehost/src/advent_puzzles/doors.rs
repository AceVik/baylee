//! All 24 handcrafted Advent Calendar MTG tactical puzzle blueprints (`1..=24`).

use baylee_core::preset::ScenarioStartStep;

use super::{
    AdventPuzzleMeta, DOORS, DoorBlueprint, LocalizedText, PermanentSpec, PuzzleDifficulty,
    SeatBoardSpec,
};

const fn txt(de: &'static str, en: &'static str) -> LocalizedText {
    LocalizedText { de, en }
}

const fn u(name: &'static str) -> PermanentSpec {
    PermanentSpec::untapped(name)
}
const fn t(name: &'static str) -> PermanentSpec {
    PermanentSpec::tapped(name)
}

const EMPTY_CARDS: &[&str] = &[];
const LIB_PLAINS: &[&str] = &["Plains", "Plains", "Plains", "Plains", "Plains", "Plains"];
const LIB_ISLANDS: &[&str] = &["Island", "Island", "Island", "Island", "Island", "Island"];
const LIB_SWAMPS: &[&str] = &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp"];
const LIB_MOUNTAINS: &[&str] = &[
    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
];
const LIB_FORESTS: &[&str] = &["Forest", "Forest", "Forest", "Forest", "Forest", "Forest"];

// --- Permanent arrays per door ---

const D1_P_BF: &[PermanentSpec] = &[u("Mountain"), u("Grizzly Bears")];
const D1_O_BF: &[PermanentSpec] = &[t("Plains"), t("Plains")];

const D2_P_BF: &[PermanentSpec] = &[u("Forest"), u("Grizzly Bears"), u("Grizzly Bears")];
const D2_O_BF: &[PermanentSpec] = &[t("Swamp"), t("Swamp"), u("Grizzly Bears")];

const D3_P_BF: &[PermanentSpec] = &[u("Swamp"), u("Swamp"), u("Sengir Vampire")];
const D3_O_BF: &[PermanentSpec] = &[
    t("Plains"),
    t("Plains"),
    t("Plains"),
    t("Plains"),
    t("Plains"),
    u("Serra Angel"),
];

const D4_P_BF: &[PermanentSpec] = &[u("Island"), u("Hill Giant"), u("Grizzly Bears")];
const D4_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    t("Forest"),
    t("Forest"),
    u("Craw Wurm"),
];

const D5_P_BF: &[PermanentSpec] = &[u("Forest"), u("Fencing Ace"), u("Grizzly Bears")];
const D5_O_BF: &[PermanentSpec] = &[t("Island"), t("Island"), t("Island")];

const D6_P_BF: &[PermanentSpec] = &[u("Swamp"), u("Colossal Dreadmaw")];
const D6_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    t("Forest"),
    t("Forest"),
    u("Colossal Dreadmaw"),
];

const D7_P_BF: &[PermanentSpec] = &[
    u("Forest"),
    u("Forest"),
    u("Garruk's Companion"),
    u("Leatherback Baloth"),
];
const D7_O_BF: &[PermanentSpec] = &[
    t("Plains"),
    t("Plains"),
    u("Grizzly Bears"),
    u("Elvish Mystic"),
];

const D8_P_BF: &[PermanentSpec] = &[u("Forest"), u("Healer's Hawk")];
const D8_O_BF: &[PermanentSpec] = &[
    t("Mountain"),
    t("Mountain"),
    t("Mountain"),
    t("Mountain"),
    u("Hill Giant"),
    u("Grizzly Bears"),
];

const D9_P_BF: &[PermanentSpec] = &[u("Mountain"), u("Air Elemental"), u("Grizzly Bears")];
const D9_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    t("Forest"),
    u("Deadly Recluse"),
    u("Grizzly Bears"),
];

const D10_P_BF: &[PermanentSpec] = &[
    u("Island"),
    u("Island"),
    u("Island"),
    u("Air Elemental"),
    u("Grizzly Bears"),
];
const D10_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    t("Forest"),
    t("Forest"),
    u("Giant Spider"),
    u("Hill Giant"),
];

const D11_P_BF: &[PermanentSpec] = &[u("Island"), u("Island"), u("Air Elemental")];
const D11_O_BF: &[PermanentSpec] = &[u("Swamp"), u("Swamp")];

const D12_P_BF: &[PermanentSpec] = &[
    u("Blood Artist"),
    u("Goblin Bombardment"),
    u("Doomed Traveler"),
    u("Grizzly Bears"),
];
const D12_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    u("Colossal Dreadmaw"),
    u("Craw Wurm"),
];

const D13_P_BF: &[PermanentSpec] = &[
    u("Swamp"),
    u("Swamp"),
    u("Plains"),
    u("Gray Merchant of Asphodel"),
    u("Black Knight"),
];
const D13_O_BF: &[PermanentSpec] = &[
    t("Plains"),
    t("Plains"),
    u("Serra Angel"),
    u("Colossal Dreadmaw"),
];

const D14_P_BF: &[PermanentSpec] = &[
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
];
const D14_O_BF: &[PermanentSpec] = &[
    t("Forest"),
    t("Forest"),
    t("Forest"),
    t("Forest"),
    u("Colossal Dreadmaw"),
];

const D15_P_BF: &[PermanentSpec] = &[u("Swamp"), u("Swamp"), u("Swamp"), u("Cabal Coffers")];
const D15_O_BF: &[PermanentSpec] = &[t("Plains"), t("Plains"), u("Serra Angel")];

const D16_P_BF: &[PermanentSpec] = &[u("Swamp"), u("Mountain"), u("Mountain")];
const D16_O_BF: &[PermanentSpec] = &[t("Plains"), t("Plains"), u("Grizzly Bears")];

const D17_P_BF: &[PermanentSpec] = &[u("Mountain"), u("Kiln Fiend")];
const D17_O_BF: &[PermanentSpec] = &[t("Island"), t("Island")];

const D18_P_BF: &[PermanentSpec] = &[u("Kiki-Jiki, Mirror Breaker"), u("Deceiver Exarch")];
const D18_O_BF: &[PermanentSpec] = &[t("Mountain"), t("Mountain"), t("Mountain"), u("Hill Giant")];

const D19_P_BF: &[PermanentSpec] = &[u("Swamp"), u("Mountain")];
const D19_O_BF: &[PermanentSpec] = &[t("Forest"), t("Forest"), u("Colossal Dreadmaw")];

const D20_P_BF: &[PermanentSpec] = &[
    u("Mountain"),
    u("Mountain"),
    u("Forest"),
    u("Death's Shadow"),
];
const D20_O_BF: &[PermanentSpec] = &[t("Plains"), t("Plains"), u("Grizzly Bears")];

const D21_P_BF: &[PermanentSpec] = &[
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Mountain"),
    u("Fanatical Firebrand"),
];
const D21_O_BF: &[PermanentSpec] = &[t("Plains"), t("Plains"), u("Serra Angel")];

const D22_P_BF: &[PermanentSpec] = &[u("Forest"), u("Forest"), u("Mountain"), u("Healer's Hawk")];
const D22_O_BF: &[PermanentSpec] = &[t("Forest"), t("Forest"), u("Craw Wurm")];

const D23_P_BF: &[PermanentSpec] = &[
    u("Gaea's Cradle"),
    u("Forest"),
    u("Garruk Wildspeaker"),
    u("Elvish Mystic"),
    u("Elvish Mystic"),
    u("Grizzly Bears"),
    u("Grizzly Bears"),
];
const D23_O_BF: &[PermanentSpec] = &[
    t("Plains"),
    t("Plains"),
    u("Hill Giant"),
    u("Grizzly Bears"),
];

const D24_P_BF: &[PermanentSpec] = &[
    u("Swamp"),
    u("Mountain"),
    u("Plains"),
    u("Blood Artist"),
    u("Goblin Bombardment"),
    u("Gray Merchant of Asphodel"),
];
const D24_O_BF: &[PermanentSpec] = &[
    t("Plains"),
    t("Forest"),
    u("Serra Angel"),
    u("Colossal Dreadmaw"),
];

const BLUEPRINTS: [DoorBlueprint; DOORS as usize] = [
    // =========================================================================
    // Tier 1: Beginner (Doors 1–4)
    // =========================================================================
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 1,
            difficulty: PuzzleDifficulty::Beginner,
            title: txt("Erster Funke", "First Spark"),
            goal: txt("Gewinne in diesem Zug.", "Win this turn."),
            hints: [
                txt(
                    "Deine Grizzlybären allein reichen noch nicht — kombiniere Angriff und Zauber.",
                    "Grizzly Bears alone is short — combine combat damage with direct burn.",
                ),
                txt(
                    "Greife mit den Grizzlybären (2) an und wirke Blitzschlag (3) auf den Gegner.",
                    "Attack with Grizzly Bears (2) and cast Lightning Bolt (3) at your opponent.",
                ),
            ],
            opponent: txt("Frostwichtel", "Frost Imp"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D1_P_BF,
            hand: &["Lightning Bolt"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D1_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 2,
            difficulty: PuzzleDifficulty::Beginner,
            title: txt("Riesenwuchs", "Giant Growth"),
            goal: txt(
                "Gewinne in diesem Zug trotz Blocker.",
                "Win this turn past the blocker.",
            ),
            hints: [
                txt(
                    "Wirke deinen Kampftrick erst NACHDEM Blocker deklariert wurden!",
                    "Wait to cast your combat trick until AFTER blockers are declared!",
                ),
                txt(
                    "Greife mit beiden Bären an und stärke den ungeblockten Bären mit Riesenwuchs.",
                    "Attack with both Bears, then cast Giant Growth on the unblocked Bear.",
                ),
            ],
            opponent: txt("Schneebär-Hüter", "Snowbear Keeper"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D2_P_BF,
            hand: &["Giant Growth"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D2_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 3,
            difficulty: PuzzleDifficulty::Beginner,
            title: txt("Weg frei!", "Clear the Path"),
            goal: txt(
                "Räume den Blocker aus dem Weg und gewinne heute.",
                "Remove the blocker and win this turn.",
            ),
            hints: [
                txt(
                    "Der gegnerische Engel fängt deinen Vampir in der Luft ab.",
                    "The opponent's Angel can block your flying Vampire.",
                ),
                txt(
                    "Zerstöre Serra-Engel mit Schicksalsklinge vor dem Kampf und greife für 4 an.",
                    "Cast Doom Blade on Serra Angel before combat, then attack for 4.",
                ),
            ],
            opponent: txt("Dämmerwächter", "Dusk Warden"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D3_P_BF,
            hand: &["Doom Blade"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 4,
            battlefield: D3_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 4,
            difficulty: PuzzleDifficulty::Beginner,
            title: txt("Rückstoß", "Bounce the Wall"),
            goal: txt(
                "Schicke den Riesenwurm zurück und gewinne diesen Zug.",
                "Bounce the giant blocker and win this turn.",
            ),
            hints: [
                txt(
                    "Ein zurückgeschickter Blocker kann nicht mehr blocken.",
                    "A bounced blocker cannot stand in your way.",
                ),
                txt(
                    "Wirke Wegzaubern auf den Kriechwurm und greife mit beiden Kreaturen für 5 an.",
                    "Cast Unsummon on Craw Wurm, then attack with both creatures for 5.",
                ),
            ],
            opponent: txt("Eisstrom-Magier", "Frosttide Mage"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D4_P_BF,
            hand: &["Unsummon"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_ISLANDS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D4_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    // =========================================================================
    // Tier 2: Combat Keywords & Instant Removal (Doors 5–10)
    // =========================================================================
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 5,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Doppelschlag-Mathematik", "Double Strike Math"),
            goal: txt(
                "Teile genau 10 Kampfschaden aus.",
                "Deal exact 10 combat damage this turn.",
            ),
            hints: [
                txt(
                    "Doppelschlag teilt sowohl Erstschlag- als auch regulären Kampfschaden aus — jeder Stärkebonus zählt doppelt!",
                    "Double strike deals both first-strike and regular damage — every +1 power counts twice!",
                ),
                txt(
                    "Stärke das Fechtass (+3/+3 → 4/4 Doppelschlag = 8) und greife mit beiden an (8 + 2 = 10).",
                    "Pump Fencing Ace (+3/+3 → 4/4 double strike = 8) and attack with both (8 + 2 = 10).",
                ),
            ],
            opponent: txt("Winterklinge", "Winterblade"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D5_P_BF,
            hand: &["Giant Growth"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 10,
            battlefield: D5_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_ISLANDS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 6,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Giftiger Durchschlag", "Venomous Trample"),
            goal: txt(
                "Nutze Todesberührung + Trampelschaden für 6 Schaden.",
                "Combine Deathtouch and Trample for 6 lethal damage.",
            ),
            hints: [
                txt(
                    "Mit Todesberührung gilt bereits 1 Schaden als tödlich für einen Blocker — der gesamte Rest trampelt durch!",
                    "With deathtouch, just 1 damage is lethal to a blocker — every remaining point tramples over!",
                ),
                txt(
                    "Wirke Giftüberzug auf deinen Kolossalen Schreckensschlund (7/8 Trampel + Todesberührung): 1 auf den Blocker, 6 auf den Gegner.",
                    "Cast Coat with Venom on Colossal Dreadmaw (7/8 Trample Deathtouch): 1 to the blocker, 6 to the opponent.",
                ),
            ],
            opponent: txt("Schluchten-Bestie", "Gorge Beast"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D6_P_BF,
            hand: &["Coat with Venom"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 6,
            battlefield: D6_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 7,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Trampelpfad", "Trample Through"),
            goal: txt(
                "Durchbrich beide Blocker in diesem Zug.",
                "Break through both blockers for lethal this turn.",
            ),
            hints: [
                txt(
                    "Ein riesiger Baloth ohne Trampeln bleibt an einem 1/1-Blocker hängen.",
                    "A huge Baloth without trample gets chump-blocked for 0 damage.",
                ),
                txt(
                    "Greife mit beiden an und wirke Titanisches Wachstum auf Garruks Gefährten (7/6 Trampeln).",
                    "Attack with both and cast Titanic Growth on Garruk's Companion (7/6 Trample).",
                ),
            ],
            opponent: txt("Waldläufer des Nordens", "Northern Ranger"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D7_P_BF,
            hand: &["Titanic Growth"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D7_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 8,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Lebensband-Wende", "Lifelink Turnaround"),
            goal: txt(
                "Überlebe den Gegenangriff und gewinne innerhalb von 3 Zügen.",
                "Survive the counterattack and win within 3 turns.",
            ),
            hints: [
                txt(
                    "Der Gegner hat 5 Stärke am Boden — ohne zusätzliche Lebenspunkte verlierst du in seinem Zug!",
                    "Your opponent has 5 power on the ground — without gaining life, you die on their turn!",
                ),
                txt(
                    "Greife mit dem Heilerfalken an und wirke Riesenwuchs (+4 Leben auf 8, Gegner auf 1); überlebe die 5 Schaden und fliege im Zug 3 zum Sieg.",
                    "Attack with Healer's Hawk and cast Giant Growth (+4 life to 8, opponent to 1), survive 5 damage, then finish on turn 3.",
                ),
            ],
            opponent: txt("Glutklauen-Räuber", "Emberclaw Raider"),
            max_turns: 3,
        },
        player: SeatBoardSpec {
            life: 4,
            battlefield: D8_P_BF,
            hand: &["Giant Growth"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D8_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 9,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Himmel geräumt", "Clear the Skies"),
            goal: txt(
                "Schalte die Reichweite aus und gewinne aus der Luft.",
                "Eliminate the Reach blocker and win in the air.",
            ),
            hints: [
                txt(
                    "Die Tödliche Einsiedlerin hat Reichweite UND Todesberührung — sie stoppt deinen Luftelementar.",
                    "Deadly Recluse has both Reach and Deathtouch — it stops your Air Elemental cold.",
                ),
                txt(
                    "Wirke Schock auf die Tödliche Einsiedlerin (statt auf den Gegner) und greife mit dem Luftelementar für 4 an.",
                    "Cast Shock on Deadly Recluse (not the opponent's face), then fly in with Air Elemental for 4.",
                ),
            ],
            opponent: txt("Netzspinnerin", "Webspinner"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D9_P_BF,
            hand: &["Shock"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 4,
            battlefield: D9_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 10,
            difficulty: PuzzleDifficulty::Keywords,
            title: txt("Vor den Blockern", "Before Blockers"),
            goal: txt(
                "Friere beide Blocker vor dem Kampf ein und gewinne.",
                "Freeze both blockers before combat and win.",
            ),
            hints: [
                txt(
                    "Riesenspinne hat Reichweite, Hügelriese hält den Boden — beide müssen getappt sein.",
                    "Giant Spider has Reach and Hill Giant guards the ground — both must be tapped.",
                ),
                txt(
                    "Wirke Frostatem auf Riesenspinne und Hügelriese vor den Blockern, dann greife mit beiden für 6 an.",
                    "Cast Frost Breath targeting Giant Spider and Hill Giant before blockers, then attack with both for 6.",
                ),
            ],
            opponent: txt("Gletscherhüter", "Glacier Sentinel"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D10_P_BF,
            hand: &["Frost Breath"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_ISLANDS,
        },
        opponent: SeatBoardSpec {
            life: 6,
            battlefield: D10_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    // =========================================================================
    // Tier 3: Stack, Sacrifice, Blink, Bounce, Mana & Graveyard (Doors 11–17)
    // =========================================================================
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 11,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Gegenzauber im Stapel", "Counter on the Stack"),
            goal: txt(
                "Schütze deinen Luftelementar auf dem Stapel und gewinne.",
                "Protect your Air Elemental on the stack and win.",
            ),
            hints: [
                txt(
                    "Der Gegner hält zwei ungetappte Sümpfe und einen Zerstörungszauber offen!",
                    "Your opponent holds two untapped Swamps and instant removal!",
                ),
                txt(
                    "Greife mit dem Luftelementar an und neutralisiere gegnerische Schicksalsklinge auf dem Stapel mit Gegenzauber.",
                    "Attack with Air Elemental, then respond on the stack with Counterspell targeting Doom Blade.",
                ),
            ],
            opponent: txt("Schattenweber", "Shadow Weaver"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D11_P_BF,
            hand: &["Counterspell"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_ISLANDS,
        },
        opponent: SeatBoardSpec {
            life: 4,
            battlefield: D11_O_BF,
            hand: &["Doom Blade"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 12,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Letztes Opfer", "Final Sacrifice"),
            goal: txt(
                "Gewinne ohne Kampf durch die richtige Opfer-Reihenfolge.",
                "Win without combat using the right sacrifice order.",
            ),
            hints: [
                txt(
                    "Blutkünstler sieht sich selbst sterben — opfere ihn daher als ALLERLETZTEN!",
                    "Blood Artist sees itself die — so sacrifice it LAST!",
                ),
                txt(
                    "Opfere an Goblin-Bombardement auf den Gegner: Verurteilter Reisender → Geist-Spielstein → Grizzlybären → Blutkünstler (4 × 2 = 8).",
                    "Sacrifice to Goblin Bombardment at opponent: Doomed Traveler → Spirit token → Grizzly Bears → Blood Artist (4 × 2 = 8).",
                ),
            ],
            opponent: txt("Knochenfürst", "Bone Sovereign"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D12_P_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 8,
            battlefield: D12_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 13,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Hingabe & Lichtblitz", "Devotion & Blink"),
            goal: txt(
                "Maximier deine schwarze Hingabe vor dem Blinken für 6 Schaden.",
                "Maximize black devotion before blinking for exact 6 life drain.",
            ),
            hints: [
                txt(
                    "Grauer Händler von Asphodel zählt alle {B}-Symbole deiner bleibenden Karten erst beim Wiedereintritt.",
                    "Gray Merchant of Asphodel counts all {B} symbols on your permanents when it re-enters.",
                ),
                txt(
                    "Wirke ZUERST Begabter Äthergeborener (+2 Hingabe auf 6), dann Wolkenverschiebung auf den Grauen Händler.",
                    "Cast Gifted Aetherborn FIRST (raising devotion to 6), then Cloudshift on Gray Merchant of Asphodel.",
                ),
            ],
            opponent: txt("Asphodel-Schatten", "Asphodel Shade"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D13_P_BF,
            hand: &["Gifted Aetherborn", "Cloudshift"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 6,
            battlefield: D13_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 14,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Raub und Wurf", "Steal & Fling"),
            goal: txt(
                "Nutze die gegnerische Bestie doppelt für 12 Schaden.",
                "Use the opponent's own beast twice for 12 lethal damage.",
            ),
            hints: [
                txt(
                    "Schleudern vor dem Kampf reicht nur für 6 — greife zuerst mit der geraubten Kreatur an!",
                    "Flinging before combat only deals 6 — attack with the stolen creature first!",
                ),
                txt(
                    "Wirke Akt des Verrats auf den Schreckensschlund, greife für 6 an und wirke danach Schleudern (6) auf den Gegner.",
                    "Cast Act of Treason on Colossal Dreadmaw, attack for 6, then cast Fling sacrificing it at opponent for 6.",
                ),
            ],
            opponent: txt("Dschungel-Tyrann", "Jungle Tyrant"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D14_P_BF,
            hand: &["Act of Treason", "Fling"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 12,
            battlefield: D14_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 15,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Schatzkammer der Sümpfe", "Cabal Sequencing"),
            goal: txt(
                "Erzeuge genug Mana für Ausbluten mit X = 6.",
                "Sequence your mana for Exsanguinate at X = 6.",
            ),
            hints: [
                txt(
                    "Spiele deinen vierten Sumpf aus, BEVOR du die Kabbala-Schatzkammer aktivierst!",
                    "Play your fourth Swamp BEFORE activating Cabal Coffers!",
                ),
                txt(
                    "Sumpf spielen → Dunkles Ritual ({B}{B}{B}) → {2} für Kabbala-Schatzkammer (+4 {B}) → restliche 3 Sümpfe tappen (8 {B}) → Ausbluten X = 6.",
                    "Play Swamp → Dark Ritual ({B}{B}{B}) → spend {2} on Cabal Coffers (+4 {B}) → tap remaining 3 Swamps (8 {B}) → Exsanguinate X = 6.",
                ),
            ],
            opponent: txt("Kabbala-Schatzmeister", "Cabal Treasurer"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D15_P_BF,
            hand: &["Swamp", "Dark Ritual", "Exsanguinate"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 6,
            battlefield: D15_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 16,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Aus dem Grab", "From the Grave"),
            goal: txt(
                "Belebe deinen Friedhof wieder und gewinne diesen Zug.",
                "Reanimate from your graveyard and win this turn.",
            ),
            hints: [
                txt(
                    "Schau in deinen Friedhof: dort wartet ein 5/5-Dinosaurier mit Eile und Trampeln!",
                    "Check your graveyard: a 5/5 Trample Haste dinosaur is waiting there!",
                ),
                txt(
                    "Belebe den Stürmenden Monstrosaurier mit Wiederbelebung, greife an (mind. 3 Trampelschaden) und schleudere ihn danach für 5.",
                    "Cast Reanimate on Charging Monstrosaur, attack (at least 3 trample damage), then Fling it at the opponent for 5.",
                ),
            ],
            opponent: txt("Gruftwächter", "Crypt Keeper"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D16_P_BF,
            hand: &["Reanimate", "Fling"],
            graveyard: &["Charging Monstrosaur"],
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 8,
            battlefield: D16_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 17,
            difficulty: PuzzleDifficulty::Synergy,
            title: txt("Glut aus der Asche", "Embers from Ash"),
            goal: txt(
                "Zünde deinen Friedhof mit nur einem Gebirge für 10 Schaden.",
                "Fuel Kiln Fiend from the graveyard using a single Mountain for 10 lethal.",
            ),
            hints: [
                txt(
                    "Lavapfeil im Friedhof kostet Rückblende: Opfere ein Gebirge — nutze das Gebirge ZUERST für Mana!",
                    "Lava Dart in your graveyard flashes back by sacrificing a Mountain — tap that Mountain for mana FIRST!",
                ),
                txt(
                    "Wirke Feuerblitz (2 Schaden, Ofenunhold 4/2), dann Rückblende Lavapfeil (opfert das getappte Gebirge, 1 Schaden, Ofenunhold 7/2), dann Angriff für 7.",
                    "Cast Firebolt (2 dmg, Kiln Fiend 4/2), Flashback Lava Dart sacrificing the tapped Mountain (1 dmg, Kiln Fiend 7/2), then attack for 7.",
                ),
            ],
            opponent: txt("Asche-Alchemist", "Ash Alchemist"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D17_P_BF,
            hand: &["Firebolt"],
            graveyard: &["Lava Dart"],
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 10,
            battlefield: D17_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_ISLANDS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    // =========================================================================
    // Tier 4: Master Multi-Step Lines & Finale (Doors 18–24)
    // =========================================================================
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 18,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Spiegel-Zwillinge", "Mirror Twins"),
            goal: txt(
                "Nutze Kiki-Jiki & Exarch für genau 5 ungeblockte Schaden.",
                "Loop Kiki-Jiki & Deceiver Exarch for exact 5 unblocked damage.",
            ),
            hints: [
                txt(
                    "Jede Kopie von Täuschungs-Exarch kann Kiki-Jiki enttappen — aber vergiss nicht den Blocker!",
                    "Each Deceiver Exarch copy can untap Kiki-Jiki — but don't forget the opponent's blocker!",
                ),
                txt(
                    "Kopiere Exarch 3× mit Modus 1 (enttappe Kiki-Jiki), dann ein 4. Mal mit Modus 2 (tappe den Hügelriesen) und greife mit allen 5 Exarchen an.",
                    "Copy Deceiver Exarch 3× choosing untap Kiki-Jiki, then a 4th time choosing tap Hill Giant, and attack with all 5 Exarchs.",
                ),
            ],
            opponent: txt("Spiegelmeister", "Mirror Master"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D18_P_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 5,
            battlefield: D18_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 19,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Traubenschauer-Sturm", "Grapeshot Storm"),
            goal: txt(
                "Erreiche Sturm-Zähler 3 vor Traubenschauer für 7 Schaden.",
                "Build Storm count 3 before Grapeshot for exact 7 damage.",
            ),
            hints: [
                txt(
                    "Sturm kopiert Traubenschauer für jeden zuvor in diesem Zug gewirkten Zauber — wirke Traubenschauer ganz zum Schluss!",
                    "Storm copies Grapeshot for each spell cast earlier this turn — cast Grapeshot very last!",
                ),
                txt(
                    "Dunkles Ritual → Verzweifeltes Ritual → Blitzschlag auf Gegner (3) → Traubenschauer auf Gegner (1 + 3 Kopien = 4).",
                    "Dark Ritual → Desperate Ritual → Lightning Bolt opponent (3) → Grapeshot opponent (1 + 3 storm copies = 4).",
                ),
            ],
            opponent: txt("Sturmrufer", "Stormcaller"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D19_P_BF,
            hand: &[
                "Dark Ritual",
                "Desperate Ritual",
                "Lightning Bolt",
                "Grapeshot",
            ],
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 7,
            battlefield: D19_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 20,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Schatten-Rechnung", "Death's Shadow Math"),
            goal: txt(
                "Senke dein eigenes Leben in der richtigen Reihenfolge für 16 Schaden.",
                "Lower your own life in the right order for exact 16 lethal.",
            ),
            hints: [
                txt(
                    "Berserker verdoppelt die AKTUELLE Stärke bei Verrechnung — lass den Schatten des Todes ZUERST wachsen!",
                    "Berserk doubles CURRENT power on resolution — grow Death's Shadow FIRST!",
                ),
                txt(
                    "Wirke Flammenspalt (beide -4 Leben → Schatten wird 7/7), dann Berserker auf Schatten (14/7 Trampeln), Angriff trampelt für 12 über den Bären.",
                    "Cast Flame Rift (both -4 life → Shadow grows to 7/7), then Berserk on Shadow (14/7 Trample); attack tramples 12 past the Bear.",
                ),
            ],
            opponent: txt("Schattenklinge", "Shadowblade"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D20_P_BF,
            hand: &["Flame Rift", "Berserk"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 16,
            battlefield: D20_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 21,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Morbide Salve", "Morbid Volley"),
            goal: txt(
                "Aktiviere Morbid vor beiden Salven für genau 11 Schaden.",
                "Turn on Morbid before both Volleys for exact 11 damage.",
            ),
            hints: [
                txt(
                    "Schwefelsalve verursacht 5 statt 3 Schaden, wenn in diesem Zug bereits eine Kreatur gestorben ist.",
                    "Brimstone Volley deals 5 instead of 3 if a creature has already died this turn.",
                ),
                txt(
                    "Opfere ZUERST den Fanatischen Brandstifter für 1 Schaden auf den Gegner, dann wirke beide Schwefelsalven (5 + 5 = 10).",
                    "Sacrifice Fanatical Firebrand at opponent FIRST (1 dmg, enabling Morbid), then cast both Brimstone Volleys (5 + 5 = 10).",
                ),
            ],
            opponent: txt("Schwefelkanonier", "Brimstone Gunner"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D21_P_BF,
            hand: &["Brimstone Volley", "Brimstone Volley"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_MOUNTAINS,
        },
        opponent: SeatBoardSpec {
            life: 11,
            battlefield: D21_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 22,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Kanal-Feuerball (1993)", "Channel Fireball (1993)"),
            goal: txt(
                "Gewinne mit der legendären 1993er Kombo — auf genau 1 Leben!",
                "Win with the legendary 1993 combo — surviving at exactly 1 life!",
            ),
            hints: [
                txt(
                    "Bei 6 Leben kannst du nur 5 Leben zahlen — hol dir zuerst einen Lebenspunkt im Kampf!",
                    "At 6 life you can only pay 5 life safely — swing first to gain 1 life!",
                ),
                txt(
                    "Greife mit dem Heilerfalken an (Gegner 6, du 7), wirke Kanalisieren in Hauptphase 2, zahle 6× 1 Leben und wirke Feuerball für X = 6.",
                    "Attack with Healer's Hawk (opponent 6, you 7), cast Channel in Main 2, pay 1 life 6 times, then Fireball for X = 6.",
                ),
            ],
            opponent: txt("Archiv-Zauberer 1993", "1993 Archmage"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 6,
            battlefield: D22_P_BF,
            hand: &["Channel", "Fireball"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 7,
            battlefield: D22_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 23,
            difficulty: PuzzleDifficulty::Master,
            title: txt("Hufschlag des Behemoths", "Hoof Stampede"),
            goal: txt(
                "Wirke Kraterhuf-Behemoth ohne Angreifer zu tappen für 28+ Schaden.",
                "Cast Craterhoof Behemoth without tapping attackers for 28+ lethal.",
            ),
            hints: [
                txt(
                    "Nutze Garruks +1-Fähigkeit, um Gaeas Wiege ein zweites Mal zu tappen — alle Elfen bleiben wach!",
                    "Use Garruk's +1 ability to untap Gaea's Cradle for a second tap — every creature stays untapped!",
                ),
                txt(
                    "Tappe Gaeas Wiege (4 {G}) → Garruk +1 auf Wiege & Wald → tappe Wiege erneut (8 {G}) → Kraterhuf-Behemoth → greife mit allen 5 Kreaturen an!",
                    "Tap Gaea's Cradle (4 {G}) → Garruk +1 untapping Cradle & Forest → tap Cradle again (8 {G}) → Craterhoof Behemoth → attack with all 5!",
                ),
            ],
            opponent: txt("Gipfel-Koloss", "Summit Colossus"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 10,
            battlefield: D23_P_BF,
            hand: &["Craterhoof Behemoth"],
            graveyard: EMPTY_CARDS,
            library_top: LIB_FORESTS,
        },
        opponent: SeatBoardSpec {
            life: 28,
            battlefield: D23_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
    DoorBlueprint {
        meta: AdventPuzzleMeta {
            door: 24,
            difficulty: PuzzleDifficulty::Master,
            title: txt(
                "Heiligabend-Finale: Stern von Dominaria",
                "Christmas Eve Finale: Star of Dominaria",
            ),
            goal: txt(
                "Finde die 4-Farben-Meisterlinie für genau 17 Schaden!",
                "Solve the 4-color grand finale line for exact 17 lethal!",
            ),
            hints: [
                txt(
                    "Reihenfolge ist alles: Ritual → Friedhof wiederbeleben → Grauen Händler blinken (5 Hingabe!) → Engel rauben & angreifen → alle Kreaturen opfern.",
                    "Order is everything: Ritual → Reanimate graveyard → Blink Gray Merchant (5 devotion!) → Steal & attack with Angel → Sacrifice everything.",
                ),
                txt(
                    "Dunkles Ritual → Wiederbelebung auf Äthergeborenen → Wolkenverschiebung auf Grauen Händler (-5) → Akt des Verrats auf Serra-Engel → Angriff (-4) → alle 4 Kreaturen an Bombardement opfern, Blutkünstler ZULETZT (-8)!",
                    "Dark Ritual → Reanimate Gifted Aetherborn → Cloudshift Gray Merchant (-5) → Act of Treason Serra Angel → Attack (-4) → Sac all 4 to Bombardment with Blood Artist LAST (-8)!",
                ),
            ],
            opponent: txt("Krampus, Fürst des Winters", "Krampus, Lord of Winter"),
            max_turns: 1,
        },
        player: SeatBoardSpec {
            life: 6,
            battlefield: D24_P_BF,
            hand: &["Dark Ritual", "Reanimate", "Cloudshift", "Act of Treason"],
            graveyard: &["Gifted Aetherborn"],
            library_top: LIB_SWAMPS,
        },
        opponent: SeatBoardSpec {
            life: 17,
            battlefield: D24_O_BF,
            hand: EMPTY_CARDS,
            graveyard: EMPTY_CARDS,
            library_top: LIB_PLAINS,
        },
        start_step: ScenarioStartStep::FirstMain,
    },
];

pub(super) const CATALOG: [AdventPuzzleMeta; DOORS as usize] = [
    BLUEPRINTS[0].meta,
    BLUEPRINTS[1].meta,
    BLUEPRINTS[2].meta,
    BLUEPRINTS[3].meta,
    BLUEPRINTS[4].meta,
    BLUEPRINTS[5].meta,
    BLUEPRINTS[6].meta,
    BLUEPRINTS[7].meta,
    BLUEPRINTS[8].meta,
    BLUEPRINTS[9].meta,
    BLUEPRINTS[10].meta,
    BLUEPRINTS[11].meta,
    BLUEPRINTS[12].meta,
    BLUEPRINTS[13].meta,
    BLUEPRINTS[14].meta,
    BLUEPRINTS[15].meta,
    BLUEPRINTS[16].meta,
    BLUEPRINTS[17].meta,
    BLUEPRINTS[18].meta,
    BLUEPRINTS[19].meta,
    BLUEPRINTS[20].meta,
    BLUEPRINTS[21].meta,
    BLUEPRINTS[22].meta,
    BLUEPRINTS[23].meta,
];

pub(super) fn blueprint(door: u8) -> Option<&'static DoorBlueprint> {
    if !(1..=DOORS).contains(&door) {
        return None;
    }
    BLUEPRINTS.get(usize::from(door - 1))
}
