//! The counters Magic prints that carry no rule of their own.
//!
//! [`CounterKind`] names counters with intrinsic rules: signed P/T,
//! loyalty, Saga lore, suspend/vanishing time, player counters, keyword
//! counters (CR 122.1b), Equipment hone counters (CR 122.1j), and level counters.
//! An engine that did not know those rules would play the card wrong.
//!
//! A great many other counters are **a name and a number**. A depletion
//! counter does nothing at all; the card that prints it says what happens
//! when it runs out, and the rules have never heard of it. Counted over
//! every `//! Oracle:` header on 2026-09-16, this pool's 1536 cards print
//! **38** distinct counter words and ten of them have a variant here, so
//! twenty-eight do not — in one pool, before any set ships. Giving each one
//! a variant would grow the enum, and with it the wire-stable enum in
//! `baylee-view` that [`crate::CounterKind`] is projected onto, to teach
//! the engine nothing.
//!
//! **A word that earns a rule earns a variant**, and that line is not
//! decorative: shield, stun and finality counters are in those twenty-eight
//! and each has a rule of its own (CR 122.1c, CR 122.1d, CR 122.1h), so
//! each belongs in the enum when it is written and not in the table below.
//! `every_assigned_counter_is_a_custom_id` is where that is enforced.
//!
//! So they are [`CounterKind::Custom`] ids, and this module is the place the
//! ids are **assigned**. Before it there was one: Luminarch Ascension wrote
//! a bare `CounterKind::Custom(1)` for its quest counters, which is a number
//! the next card had no way to know was taken. A constant with a doc comment
//! is the same zero-cost value and says which word it stands for.
//!
//! What a client draws for one of these is still a bare dot — the view
//! carries the id and has no table to turn it into a name. That is a real
//! hole and it is named in `docs/history/engine-gaps.md`; the answer is a counter
//! name table in `GameStatic`, not a variant per word.

use crate::effect::CounterKind;

/// Quest counters (Luminarch Ascension).
pub const QUEST: CounterKind = CounterKind::Custom(1);

/// Depletion counters.
///
/// **Two cycles print the word**, which is the reason this constant exists
/// rather than a number per card. The five Mercadian Masques lands —
/// Hickory Woodlot, Peat Bog, Remote Farm, Sandstone Needle, Saprazzan
/// Skerry — arrive with two and sacrifice themselves at nought. The five
/// Mirage ones — Land Cap, Lava Tubes, River Delta, Timberline Ridge,
/// Veldt — *put* a depletion counter on themselves, do not untap while one
/// is there and take it off at upkeep, which is `engine-gaps.md`'s G5 and
/// is not written yet. When it is, it is this id: two ids for one printed
/// word would be two counters a Doubling Season and a proliferate could
/// tell apart and a player could not.
pub const DEPLETION: CounterKind = CounterKind::Custom(2);

/// Mining counters (Gemstone Mine).
pub const MINING: CounterKind = CounterKind::Custom(3);

/// Storage counters — the seventeen lands that bank mana a turn at a time
/// (Fountain of Cho, Mage-Ring Network, Calciform Pools, …).
pub const STORAGE: CounterKind = CounterKind::Custom(4);

/// Wish counters (Wishclaw Talisman).
pub const WISH: CounterKind = CounterKind::Custom(5);

/// Hatchling counters (Eumidian Hatchery).
pub const HATCHLING: CounterKind = CounterKind::Custom(6);

/// Dread counters (Grasping Shadows // Shadows' Lair).
pub const DREAD: CounterKind = CounterKind::Custom(7);

/// Landmark counters (Treasure Map).
pub const LANDMARK: CounterKind = CounterKind::Custom(8);

/// Void counters (Dauthi Voidwalker).
pub const VOID: CounterKind = CounterKind::Custom(9);

/// Age counters — cumulative upkeep's (CR 702.24a; Mystic Remora). The rules
/// name the counter and give it no rule of its own: the ability that puts it
/// there counts it.
pub const AGE: CounterKind = CounterKind::Custom(10);

/// Corpse counters (Scavenging Ghoul).
pub const CORPSE: CounterKind = CounterKind::Custom(11);

/// Vitality counters (Living Artifact).
pub const VITALITY: CounterKind = CounterKind::Custom(12);

/// Mire counters (Cyclopean Tomb).
pub const MIRE: CounterKind = CounterKind::Custom(13);

/// Matrix counters (Life Matrix).
pub const MATRIX: CounterKind = CounterKind::Custom(14);

/// Carrion counters (Osai Vultures).
pub const CARRION: CounterKind = CounterKind::Custom(15);

/// Oil counters (The Monumental Facade).
pub const OIL: CounterKind = CounterKind::Custom(16);

/// Pressure counters (Hellion Crucible).
pub const PRESSURE: CounterKind = CounterKind::Custom(17);

/// Pupa counters (Cocoon).
pub const PUPA: CounterKind = CounterKind::Custom(18);
/// Sleep counters (Venarian Gold).
pub const SLEEP: CounterKind = CounterKind::Custom(19);
/// Pin counters (Voodoo Doll).
pub const PIN: CounterKind = CounterKind::Custom(20);
/// Dream counters (Rasputin Dreamweaver).
pub const DREAM: CounterKind = CounterKind::Custom(21);

/// Doom counters accumulated by Armageddon Clock.
pub const DOOM: CounterKind = CounterKind::Custom(22);
/// Eon counters mark stored turns on Magosi.
pub const EON: CounterKind = CounterKind::Custom(23);

/// Burden counters accumulated by The One Ring.
pub const BURDEN: CounterKind = CounterKind::Custom(24);

/// Intervention counters (Divine Intervention: the game is a draw when the
/// last one is removed).
pub const INTERVENTION: CounterKind = CounterKind::Custom(25);

/// Wind counters (Cyclone).
pub const WIND: CounterKind = CounterKind::Custom(26);

/// Glyph counters (Glyph of Delusion).
pub const GLYPH: CounterKind = CounterKind::Custom(27);

/// Scream counters (All Hallow's Eve).
pub const SCREAM: CounterKind = CounterKind::Custom(28);

/// Soul counters (Hostile Hostel).
pub const SOUL: CounterKind = CounterKind::Custom(29);

/// Luck counters (Gemstone Caverns).
pub const LUCK: CounterKind = CounterKind::Custom(30);

/// Ice counters (Dark Depths).
pub const ICE: CounterKind = CounterKind::Custom(31);

/// Hunger counters (Fasting).
pub const HUNGER: CounterKind = CounterKind::Custom(32);

/// Spore counters (Thallid, Elvish Farmer, Spore Flower, Fungal Bloom, …).
pub const SPORE: CounterKind = CounterKind::Custom(33);

/// Javelin counters (Icatian Javelineers).
pub const JAVELIN: CounterKind = CounterKind::Custom(34);

/// Credit counters (Icatian Moneychanger).
pub const CREDIT: CounterKind = CounterKind::Custom(35);

/// Tide counters (Homarid, Tidal Influence).
pub const TIDE: CounterKind = CounterKind::Custom(36);

/// Cube counters (Delif's Cube).
pub const CUBE: CounterKind = CounterKind::Custom(37);

/// Net counters (Merseine).
pub const NET: CounterKind = CounterKind::Custom(38);

/// Healing counters (Fylgja).
pub const HEALING: CounterKind = CounterKind::Custom(39);

/// Sleight counters (Chromatic Armor).
pub const SLEIGHT: CounterKind = CounterKind::Custom(40);

/// Paralyzation counters (Dread Wight).
pub const PARALYZATION: CounterKind = CounterKind::Custom(41);

/// Music counters (Musician).
pub const MUSIC: CounterKind = CounterKind::Custom(42);

/// Arrowhead counters (Serrated Arrows).
pub const ARROWHEAD: CounterKind = CounterKind::Custom(43);

/// Currency counters (Trade Caravan).
pub const CURRENCY: CounterKind = CounterKind::Custom(44);

/// Infection counters (Diseased Vermin).
pub const INFECTION: CounterKind = CounterKind::Custom(45);

/// Wage counters (Rogue Skycaptain).
pub const WAGE: CounterKind = CounterKind::Custom(46);

/// Velocity counters (Tornado).
pub const VELOCITY: CounterKind = CounterKind::Custom(47);

/// Vortex counters (Energy Vortex).
pub const VORTEX: CounterKind = CounterKind::Custom(48);

/// Growth counters (Malignant Growth).
pub const GROWTH: CounterKind = CounterKind::Custom(49);

/// Fungus counters (Mindbender Spores).
pub const FUNGUS: CounterKind = CounterKind::Custom(50);

/// Echo counters (Soul Echo).
pub const ECHO: CounterKind = CounterKind::Custom(51);

/// Death counters (Bogardan Phoenix).
pub const DEATH: CounterKind = CounterKind::Custom(52);

/// Rust counters (Corrosion).
pub const RUST: CounterKind = CounterKind::Custom(53);

/// Fuse counters (Goblin Bomb).
pub const FUSE: CounterKind = CounterKind::Custom(54);

/// Shell counters (Roc Hatchling).
pub const SHELL: CounterKind = CounterKind::Custom(55);

/// Bounty counters (Bounty Hunter).
pub const BOUNTY: CounterKind = CounterKind::Custom(56);

/// Elixir counters (Essence Bottle).
pub const ELIXIR: CounterKind = CounterKind::Custom(57);

/// Treasure counters (Legacy's Allure).
pub const TREASURE: CounterKind = CounterKind::Custom(58);

/// Magnet counters (Magnetic Web).
pub const MAGNET: CounterKind = CounterKind::Custom(59);

/// Pain counters (Torture Chamber).
pub const PAIN: CounterKind = CounterKind::Custom(60);

/// Study counters (Pursuit of Knowledge).
pub const STUDY: CounterKind = CounterKind::Custom(61);

/// Page counters (Barrin's Codex).
pub const PAGE: CounterKind = CounterKind::Custom(62);

/// Verse counters (Discordant Dirge, Serra's Hymn, Recantation, …).
pub const VERSE: CounterKind = CounterKind::Custom(63);

/// Petal counters (Lotus Blossom).
pub const PETAL: CounterKind = CounterKind::Custom(64);

/// Soot counters (Smokestack).
pub const SOOT: CounterKind = CounterKind::Custom(65);

/// Arrow counters (Archery Training).
pub const ARROW: CounterKind = CounterKind::Custom(66);

/// Fade counters (Fading N, CR 702.32a).
pub const FADE: CounterKind = CounterKind::Custom(67);

/// Feather counters (Soulcatchers' Aerie).
pub const FEATHER: CounterKind = CounterKind::Custom(68);

/// Fate counters (Oblivion Stone).
pub const FATE: CounterKind = CounterKind::Custom(69);

/// Hit counters (Mari, the Killing Quill).
pub const HIT: CounterKind = CounterKind::Custom(70);

/// Plague counters (Withering Hex).
pub const PLAGUE: CounterKind = CounterKind::Custom(71);

/// Fellowship counters (Banner of Kinship).
pub const FELLOWSHIP: CounterKind = CounterKind::Custom(72);

/// Gem counters (Briber's Purse).
pub const GEM: CounterKind = CounterKind::Custom(73);

/// Hope counters (Dawn of a New Age).
pub const HOPE: CounterKind = CounterKind::Custom(74);

/// Fire counters (Fated Firepower).
pub const FIRE: CounterKind = CounterKind::Custom(75);

/// Task counters (Heliod's Punishment).
pub const TASK: CounterKind = CounterKind::Custom(76);

/// Suspect counters (Investigator's Journal).
pub const SUSPECT: CounterKind = CounterKind::Custom(77);

/// Reprieve counters (Magnanimous Magistrate).
pub const REPRIEVE: CounterKind = CounterKind::Custom(78);

/// Hour counters (Midnight Oil).
pub const HOUR: CounterKind = CounterKind::Custom(79);

/// Divinity counters (Myojin cycle).
pub const DIVINITY: CounterKind = CounterKind::Custom(80);

/// Revival counters (Nine-Lives Familiar).
pub const REVIVAL: CounterKind = CounterKind::Custom(81);

/// Film counters (Peter Parker's Camera).
pub const FILM: CounterKind = CounterKind::Custom(82);

/// Crystal counters (Prism Array).
pub const CRYSTAL: CounterKind = CounterKind::Custom(83);

/// Isolation counters (Quarantine Field).
pub const ISOLATION: CounterKind = CounterKind::Custom(84);

/// Brick counters (Sunset Pyramid).
pub const BRICK: CounterKind = CounterKind::Custom(85);

/// Kick counters (Zethi, Arcane Blademaster / Chun-Li, Countless Kicks).
pub const KICK: CounterKind = CounterKind::Custom(86);
/// Acorn counters.
pub const ACORN: CounterKind = CounterKind::Custom(87);
/// Acquired taste counters.
pub const ACQUIREDTASTE: CounterKind = CounterKind::Custom(88);
/// Aegis counters.
pub const AEGIS: CounterKind = CounterKind::Custom(89);
/// Aim counters.
pub const AIM: CounterKind = CounterKind::Custom(90);
/// Awakening counters.
pub const AWAKENING: CounterKind = CounterKind::Custom(91);
/// Bait counters.
pub const BAIT: CounterKind = CounterKind::Custom(92);
/// Blaze counters.
pub const BLAZE: CounterKind = CounterKind::Custom(93);
/// Blessing counters.
pub const BLESSING: CounterKind = CounterKind::Custom(94);
/// Blight counters.
pub const BLIGHT: CounterKind = CounterKind::Custom(95);
/// Blood counters.
pub const BLOOD: CounterKind = CounterKind::Custom(96);
/// Bloodline counters.
pub const BLOODLINE: CounterKind = CounterKind::Custom(97);
/// Bloodstain counters.
pub const BLOODSTAIN: CounterKind = CounterKind::Custom(98);
/// Book counters.
pub const BOOK: CounterKind = CounterKind::Custom(99);
/// Brain counters.
pub const BRAIN: CounterKind = CounterKind::Custom(100);
/// Bribery counters.
pub const BRIBERY: CounterKind = CounterKind::Custom(101);
/// Cage counters.
pub const CAGE: CounterKind = CounterKind::Custom(102);
/// Cell counters.
pub const CELL: CounterKind = CounterKind::Custom(103);
/// Chorus counters.
pub const CHORUS: CounterKind = CounterKind::Custom(104);
/// Coin counters.
pub const COIN: CounterKind = CounterKind::Custom(105);
/// Collection counters.
pub const COLLECTION: CounterKind = CounterKind::Custom(106);
/// Component counters.
pub const COMPONENT: CounterKind = CounterKind::Custom(107);
/// Conqueror counters.
pub const CONQUEROR: CounterKind = CounterKind::Custom(108);
/// Contested counters.
pub const CONTESTED: CounterKind = CounterKind::Custom(109);
/// Corruption counters.
pub const CORRUPTION: CounterKind = CounterKind::Custom(110);
/// Croak counters.
pub const CROAK: CounterKind = CounterKind::Custom(111);
/// Delay counters.
pub const DELAY: CounterKind = CounterKind::Custom(112);
/// Descent counters.
pub const DESCENT: CounterKind = CounterKind::Custom(113);
/// Despair counters.
pub const DESPAIR: CounterKind = CounterKind::Custom(114);
/// Devotion counters.
pub const DEVOTION: CounterKind = CounterKind::Custom(115);
/// Discovery counters.
pub const DISCOVERY: CounterKind = CounterKind::Custom(116);
/// Egg counters.
pub const EGG: CounterKind = CounterKind::Custom(117);
/// Ember counters.
pub const EMBER: CounterKind = CounterKind::Custom(118);
/// Enlightened counters.
pub const ENLIGHTENED: CounterKind = CounterKind::Custom(119);
/// Eruption counters.
pub const ERUPTION: CounterKind = CounterKind::Custom(120);
/// Everything counters.
pub const EVERYTHING: CounterKind = CounterKind::Custom(121);
/// Exposure counters.
pub const EXPOSURE: CounterKind = CounterKind::Custom(122);
/// Eyeball counters.
pub const EYEBALL: CounterKind = CounterKind::Custom(123);
/// Eyestalk counters.
pub const EYESTALK: CounterKind = CounterKind::Custom(124);
/// Feeding counters.
pub const FEEDING: CounterKind = CounterKind::Custom(125);
/// Fetch counters.
pub const FETCH: CounterKind = CounterKind::Custom(126);
/// Filibuster counters.
pub const FILIBUSTER: CounterKind = CounterKind::Custom(127);
/// Flame counters.
pub const FLAME: CounterKind = CounterKind::Custom(128);
/// Flood counters.
pub const FLOOD: CounterKind = CounterKind::Custom(129);
/// Foreshadow counters.
pub const FORESHADOW: CounterKind = CounterKind::Custom(130);
/// Funk counters.
pub const FUNK: CounterKind = CounterKind::Custom(131);
/// Fury counters.
pub const FURY: CounterKind = CounterKind::Custom(132);
/// Ghostform counters.
pub const GHOSTFORM: CounterKind = CounterKind::Custom(133);
/// Glass counters.
pub const GLASS: CounterKind = CounterKind::Custom(134);
/// Gold counters.
pub const GOLD: CounterKind = CounterKind::Custom(135);
/// Harmony counters.
pub const HARMONY: CounterKind = CounterKind::Custom(136);
/// Hatching counters.
pub const HATCHING: CounterKind = CounterKind::Custom(137);
/// Hoofprint counters.
pub const HOOFPRINT: CounterKind = CounterKind::Custom(138);
/// Hourglass counters.
pub const HOURGLASS: CounterKind = CounterKind::Custom(139);
/// Husk counters.
pub const HUSK: CounterKind = CounterKind::Custom(140);
/// Impostor counters.
pub const IMPOSTOR: CounterKind = CounterKind::Custom(141);
/// Incarnation counters.
pub const INCARNATION: CounterKind = CounterKind::Custom(142);
/// Incubation counters.
pub const INCUBATION: CounterKind = CounterKind::Custom(143);
/// Influence counters.
pub const INFLUENCE: CounterKind = CounterKind::Custom(144);
/// Intel counters.
pub const INTEL: CounterKind = CounterKind::Custom(145);
/// Invasion counters.
pub const INVASION: CounterKind = CounterKind::Custom(146);
/// Invitation counters.
pub const INVITATION: CounterKind = CounterKind::Custom(147);
/// Judgment counters.
pub const JUDGMENT: CounterKind = CounterKind::Custom(148);
/// Ki counters.
pub const KI: CounterKind = CounterKind::Custom(149);
/// Knowledge counters.
pub const KNOWLEDGE: CounterKind = CounterKind::Custom(150);
/// Loot counters.
pub const LOOT: CounterKind = CounterKind::Custom(151);
/// Manabond counters.
pub const MANABOND: CounterKind = CounterKind::Custom(152);
/// Mannequin counters.
pub const MANNEQUIN: CounterKind = CounterKind::Custom(153);
/// Memory counters.
pub const MEMORY: CounterKind = CounterKind::Custom(154);
/// Midway counters.
pub const MIDWAY: CounterKind = CounterKind::Custom(155);
/// Mine counters.
pub const MINE: CounterKind = CounterKind::Custom(156);
/// Muster counters.
pub const MUSTER: CounterKind = CounterKind::Custom(157);
/// Nest counters.
pub const NEST: CounterKind = CounterKind::Custom(158);
/// Night counters.
pub const NIGHT: CounterKind = CounterKind::Custom(159);
/// Odor counters.
pub const ODOR: CounterKind = CounterKind::Custom(160);
/// Omen counters.
pub const OMEN: CounterKind = CounterKind::Custom(161);
/// Ore counters.
pub const ORE: CounterKind = CounterKind::Custom(162);
/// Palliation counters.
pub const PALLIATION: CounterKind = CounterKind::Custom(163);
/// Peace counters.
pub const PEACE: CounterKind = CounterKind::Custom(164);
/// Petrification counters.
pub const PETRIFICATION: CounterKind = CounterKind::Custom(165);
/// Phylactery counters.
pub const PHYLACTERY: CounterKind = CounterKind::Custom(166);
/// Phyresis counters.
pub const PHYRESIS: CounterKind = CounterKind::Custom(167);
/// Plan counters.
pub const PLAN: CounterKind = CounterKind::Custom(168);
/// Plot counters.
pub const PLOT: CounterKind = CounterKind::Custom(169);
/// Point counters.
pub const POINT: CounterKind = CounterKind::Custom(170);
/// Polyp counters.
pub const POLYP: CounterKind = CounterKind::Custom(171);
/// Possession counters.
pub const POSSESSION: CounterKind = CounterKind::Custom(172);
/// Prey counters.
pub const PREY: CounterKind = CounterKind::Custom(173);
/// Promotion counters.
pub const PROMOTION: CounterKind = CounterKind::Custom(174);
/// Rally counters.
pub const RALLY: CounterKind = CounterKind::Custom(175);
/// Refine counters.
pub const REFINE: CounterKind = CounterKind::Custom(176);
/// Rejection counters.
pub const REJECTION: CounterKind = CounterKind::Custom(177);
/// Release counters.
pub const RELEASE: CounterKind = CounterKind::Custom(178);
/// Rev counters.
pub const REV: CounterKind = CounterKind::Custom(179);
/// Ribbon counters.
pub const RIBBON: CounterKind = CounterKind::Custom(180);
/// Ritual counters.
pub const RITUAL: CounterKind = CounterKind::Custom(181);
/// Rope counters.
pub const ROPE: CounterKind = CounterKind::Custom(182);
/// Saurian counters.
pub const SAURIAN: CounterKind = CounterKind::Custom(183);
/// Scroll counters.
pub const SCROLL: CounterKind = CounterKind::Custom(184);
/// Shoe counters.
pub const SHOE: CounterKind = CounterKind::Custom(185);
/// Shred counters.
pub const SHRED: CounterKind = CounterKind::Custom(186);
/// Shy counters.
pub const SHY: CounterKind = CounterKind::Custom(187);
/// Silver counters.
pub const SILVER: CounterKind = CounterKind::Custom(188);
/// Sin counters.
pub const SIN: CounterKind = CounterKind::Custom(189);
/// Skewer counters.
pub const SKEWER: CounterKind = CounterKind::Custom(190);
/// Slime counters.
pub const SLIME: CounterKind = CounterKind::Custom(191);
/// Slumber counters.
pub const SLUMBER: CounterKind = CounterKind::Custom(192);
/// Spite counters.
pub const SPITE: CounterKind = CounterKind::Custom(193);
/// Stash counters.
pub const STASH: CounterKind = CounterKind::Custom(194);
/// Story counters.
pub const STORY: CounterKind = CounterKind::Custom(195);
/// Strife counters.
pub const STRIFE: CounterKind = CounterKind::Custom(196);
/// Supply counters.
pub const SUPPLY: CounterKind = CounterKind::Custom(197);
/// Takeover counters.
pub const TAKEOVER: CounterKind = CounterKind::Custom(198);
/// Theft counters.
pub const THEFT: CounterKind = CounterKind::Custom(199);
/// Tower counters.
pub const TOWER: CounterKind = CounterKind::Custom(200);
/// Training counters.
pub const TRAINING: CounterKind = CounterKind::Custom(201);
/// Trap counters.
pub const TRAP: CounterKind = CounterKind::Custom(202);
/// Unity counters.
pub const UNITY: CounterKind = CounterKind::Custom(203);
/// Unlock counters.
pub const UNLOCK: CounterKind = CounterKind::Custom(204);
/// Valor counters.
pub const VALOR: CounterKind = CounterKind::Custom(205);
/// Vow counters.
pub const VOW: CounterKind = CounterKind::Custom(206);
/// Voyage counters.
pub const VOYAGE: CounterKind = CounterKind::Custom(207);
/// Winch counters.
pub const WINCH: CounterKind = CounterKind::Custom(208);
/// Wreck counters.
pub const WRECK: CounterKind = CounterKind::Custom(209);
/// Experience counters, which players get (CR 122.1).
pub const EXPERIENCE: CounterKind = CounterKind::Custom(210);
/// Duty counters.
pub const DUTY: CounterKind = CounterKind::Custom(211);
/// Ingenuity counters.
pub const INGENUITY: CounterKind = CounterKind::Custom(212);
/// Necrodermis counters.
pub const NECRODERMIS: CounterKind = CounterKind::Custom(213);
/// Contract counters, which players get (Miss Highwater).
pub const CONTRACT: CounterKind = CounterKind::Custom(214);

/// Every id this module assigns, with the word it stands for.
///
/// It exists so the ids can be checked rather than trusted, which is the
/// whole difference between a registry and a handful of numbers that happen not to
/// clash today.
pub const ASSIGNED: &[(&str, CounterKind)] = &[
    ("quest", QUEST),
    ("depletion", DEPLETION),
    ("mining", MINING),
    ("storage", STORAGE),
    ("wish", WISH),
    ("hatchling", HATCHLING),
    ("dread", DREAD),
    ("landmark", LANDMARK),
    ("void", VOID),
    ("age", AGE),
    ("corpse", CORPSE),
    ("vitality", VITALITY),
    ("mire", MIRE),
    ("matrix", MATRIX),
    ("carrion", CARRION),
    ("oil", OIL),
    ("pressure", PRESSURE),
    ("pupa", PUPA),
    ("sleep", SLEEP),
    ("pin", PIN),
    ("dream", DREAM),
    ("doom", DOOM),
    ("eon", EON),
    ("burden", BURDEN),
    ("intervention", INTERVENTION),
    ("wind", WIND),
    ("glyph", GLYPH),
    ("scream", SCREAM),
    ("soul", SOUL),
    ("luck", LUCK),
    ("ice", ICE),
    ("hunger", HUNGER),
    ("spore", SPORE),
    ("javelin", JAVELIN),
    ("credit", CREDIT),
    ("tide", TIDE),
    ("cube", CUBE),
    ("net", NET),
    ("healing", HEALING),
    ("sleight", SLEIGHT),
    ("paralyzation", PARALYZATION),
    ("music", MUSIC),
    ("arrowhead", ARROWHEAD),
    ("currency", CURRENCY),
    ("infection", INFECTION),
    ("wage", WAGE),
    ("velocity", VELOCITY),
    ("vortex", VORTEX),
    ("growth", GROWTH),
    ("fungus", FUNGUS),
    ("echo", ECHO),
    ("death", DEATH),
    ("rust", RUST),
    ("fuse", FUSE),
    ("shell", SHELL),
    ("bounty", BOUNTY),
    ("elixir", ELIXIR),
    ("treasure", TREASURE),
    ("magnet", MAGNET),
    ("pain", PAIN),
    ("study", STUDY),
    ("page", PAGE),
    ("verse", VERSE),
    ("petal", PETAL),
    ("soot", SOOT),
    ("arrow", ARROW),
    ("fade", FADE),
    ("feather", FEATHER),
    ("fate", FATE),
    ("hit", HIT),
    ("plague", PLAGUE),
    ("fellowship", FELLOWSHIP),
    ("gem", GEM),
    ("hope", HOPE),
    ("fire", FIRE),
    ("task", TASK),
    ("suspect", SUSPECT),
    ("reprieve", REPRIEVE),
    ("hour", HOUR),
    ("divinity", DIVINITY),
    ("revival", REVIVAL),
    ("film", FILM),
    ("crystal", CRYSTAL),
    ("isolation", ISOLATION),
    ("brick", BRICK),
    ("kick", KICK),
    ("acorn", ACORN),
    ("acquiredtaste", ACQUIREDTASTE),
    ("aegis", AEGIS),
    ("aim", AIM),
    ("awakening", AWAKENING),
    ("bait", BAIT),
    ("blaze", BLAZE),
    ("blessing", BLESSING),
    ("blight", BLIGHT),
    ("blood", BLOOD),
    ("bloodline", BLOODLINE),
    ("bloodstain", BLOODSTAIN),
    ("book", BOOK),
    ("brain", BRAIN),
    ("bribery", BRIBERY),
    ("cage", CAGE),
    ("cell", CELL),
    ("chorus", CHORUS),
    ("coin", COIN),
    ("collection", COLLECTION),
    ("component", COMPONENT),
    ("conqueror", CONQUEROR),
    ("contested", CONTESTED),
    ("corruption", CORRUPTION),
    ("croak", CROAK),
    ("delay", DELAY),
    ("descent", DESCENT),
    ("despair", DESPAIR),
    ("devotion", DEVOTION),
    ("discovery", DISCOVERY),
    ("egg", EGG),
    ("ember", EMBER),
    ("enlightened", ENLIGHTENED),
    ("eruption", ERUPTION),
    ("everything", EVERYTHING),
    ("exposure", EXPOSURE),
    ("eyeball", EYEBALL),
    ("eyestalk", EYESTALK),
    ("feeding", FEEDING),
    ("fetch", FETCH),
    ("filibuster", FILIBUSTER),
    ("flame", FLAME),
    ("flood", FLOOD),
    ("foreshadow", FORESHADOW),
    ("funk", FUNK),
    ("fury", FURY),
    ("ghostform", GHOSTFORM),
    ("glass", GLASS),
    ("gold", GOLD),
    ("harmony", HARMONY),
    ("hatching", HATCHING),
    ("hoofprint", HOOFPRINT),
    ("hourglass", HOURGLASS),
    ("husk", HUSK),
    ("impostor", IMPOSTOR),
    ("incarnation", INCARNATION),
    ("incubation", INCUBATION),
    ("influence", INFLUENCE),
    ("intel", INTEL),
    ("invasion", INVASION),
    ("invitation", INVITATION),
    ("judgment", JUDGMENT),
    ("ki", KI),
    ("knowledge", KNOWLEDGE),
    ("loot", LOOT),
    ("manabond", MANABOND),
    ("mannequin", MANNEQUIN),
    ("memory", MEMORY),
    ("midway", MIDWAY),
    ("mine", MINE),
    ("muster", MUSTER),
    ("nest", NEST),
    ("night", NIGHT),
    ("odor", ODOR),
    ("omen", OMEN),
    ("ore", ORE),
    ("palliation", PALLIATION),
    ("peace", PEACE),
    ("petrification", PETRIFICATION),
    ("phylactery", PHYLACTERY),
    ("phyresis", PHYRESIS),
    ("plan", PLAN),
    ("plot", PLOT),
    ("point", POINT),
    ("polyp", POLYP),
    ("possession", POSSESSION),
    ("prey", PREY),
    ("promotion", PROMOTION),
    ("rally", RALLY),
    ("refine", REFINE),
    ("rejection", REJECTION),
    ("release", RELEASE),
    ("rev", REV),
    ("ribbon", RIBBON),
    ("ritual", RITUAL),
    ("rope", ROPE),
    ("saurian", SAURIAN),
    ("scroll", SCROLL),
    ("shoe", SHOE),
    ("shred", SHRED),
    ("shy", SHY),
    ("silver", SILVER),
    ("sin", SIN),
    ("skewer", SKEWER),
    ("slime", SLIME),
    ("slumber", SLUMBER),
    ("spite", SPITE),
    ("stash", STASH),
    ("story", STORY),
    ("strife", STRIFE),
    ("supply", SUPPLY),
    ("takeover", TAKEOVER),
    ("theft", THEFT),
    ("tower", TOWER),
    ("training", TRAINING),
    ("trap", TRAP),
    ("unity", UNITY),
    ("unlock", UNLOCK),
    ("valor", VALOR),
    ("vow", VOW),
    ("voyage", VOYAGE),
    ("winch", WINCH),
    ("wreck", WRECK),
    ("experience", EXPERIENCE),
    ("duty", DUTY),
    ("ingenuity", INGENUITY),
    ("necrodermis", NECRODERMIS),
    ("contract", CONTRACT),
];

#[cfg(test)]
mod tests {
    use super::{ASSIGNED, CounterKind};

    /// Two words sharing an id would be one counter wearing two names: a
    /// permanent carrying both would count each as the other, and nothing
    /// in the engine could tell them apart, because to the engine an id is
    /// all a custom counter is.
    #[test]
    fn no_two_counter_words_share_an_id() {
        for (i, (word, kind)) in ASSIGNED.iter().enumerate() {
            for (other_word, other_kind) in &ASSIGNED[i + 1..] {
                assert_ne!(
                    kind, other_kind,
                    "{word} and {other_word} are the same counter"
                );
            }
        }
    }

    /// The word is what a *reader* matches on, and the constant that holds
    /// the id is that word in capitals — which is only well defined while
    /// every word is lowercase ASCII with nothing in it that shifts case
    /// oddly. `scriptgen::assigned_counter` turns a reference script's
    /// `CounterType$ STORAGE` into `counters::STORAGE` by exactly that
    /// rule, so a word written any other way here would emit a constant
    /// that does not exist.
    #[test]
    fn every_assigned_word_is_lowercase_ascii() {
        for (word, _) in ASSIGNED {
            assert!(
                !word.is_empty()
                    && word
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                "{word} is not a lowercase ASCII word"
            );
        }
    }

    /// And every one of them is a `Custom` id, which is what says this
    /// module is about the counters the rules have nothing to say about.
    /// A word that earns a rule earns a variant instead, and moving it
    /// would fail here.
    #[test]
    fn every_assigned_counter_is_a_custom_id() {
        for (word, kind) in ASSIGNED {
            assert!(
                matches!(kind, CounterKind::Custom(_)),
                "{word} is a named kind and does not belong in this table"
            );
        }
    }
}
