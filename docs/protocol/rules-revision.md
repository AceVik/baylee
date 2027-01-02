# How a record keeps its rules

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** compatibility rule and the changes at
revisions 1–6. **For** engine and card authors.

**In short.** Read the revision from the preset before choosing a rule or
card definition. Continue with [revisions 7–9](revisions-7-9.md)
and [revision 10](revision-10.md).

## Rules revision

A fix that changes play belongs to a rules revision. Every earlier game
must play exactly as before, down to each engine hash. Training uses
those records. Add fixes to an unshipped revision only. Once it ships,
write the next fix for the next revision.

Mark each branch that preserves old play with `COMPAT(rules_revision N)`
or `COMPAT(<switch>)` followed by what it keeps. The switches include
`colorless_pays_generic_first` and `stack_hold_tracks_objects`. In a doc
comment put the marker in backticks for Clippy's `doc_markdown`.
`rg 'COMPAT\('` finds the branches to retire with the old records.

`HouseRules.rules_revision` defaults to zero and omits zero when written.
`HouseRules::default` and `for_a_table` keep that default. `new_table`
and `ranked` select [the current revision](../../crates/baylee-core/src/preset/house.rs).
`is_ranked` accepts the legacy ranked preset at zero and the ranked
settings at revisions 1 through the current one. A revision alone does
not qualify a preset.

The engine reads every card through `RevisedLookup`: a card whose fix is
written for a later revision is the old definition there
(`crates/cards/src/legacy/`, docs/cards/cards.md §"A fix that changes how
a card plays").

### Revision 1

Revision 1 holds Nurturing Pixie's counter on the Pixie, Opposition
Agent's "may search" asked of the searcher, Urza's Saga searching by mana
cost, and Tetsuko Umezawa, Fugitive's "can't be blocked" read as blockers are
declared, against power and toughness after counters. It also takes a trigger
that will be removed for want of a legal target (CR 603.3d) off the queue before
its controller is asked to order their triggers, so that trigger is not offered
for ordering (`Engine::drop_triggers_without_target`), and asks the discard of a
loot, a connive or "each player discards" as `ChoicePrompt::Discard` instead
of `Generic` (the prompt is outside the hash, but the house AI chooses by it).
Thieves' Tools and Stature, Size Shifter read their "can't be blocked" the
way Tetsuko does. Revision 1 also plays miracle as CR 702.94a writes it
(see [the two miracle questions](#the-two-miracle-questions-rules-revision-1-view-116)).
Revision 1 also chooses
the player of "as this enters, choose a player" before the permanent moves,
and none for one entering without its abilities (CR 614.12a); lets the
cards one instruction returns from a graveyard enter together, so an Aura
among them can't enchant another arrival, judges an Aura's host for the
controller it will have, and puts a card found in an opponent's library onto
the battlefield before that library is shuffled (CR 303.4f); asks an
attacker whose defender left combat whether to assign its damage as though
unblocked (CR 506.4c, 510.1c); and prepares, and puts "this" counters on,
only the ability's own incarnation (CR 400.7). Its card fixes, each keeping
its old definition in `crates/cards/src/legacy`: Secret Rendezvous and seven
more cards whose "you and target opponent each draw" is one instruction
(Flumph, Sky Crier and others) draw in turn order (CR 121.2c), Clamavus and Toxrill count each affected creature's
counters, fifteen cards whose token is sacrificed later (Tidal Wave,
Gemini Engine and others) let only the ability's controller sacrifice it
while they control it (CR 701.21a), and Rysorian Badger, Soldevi Heretic,
Undergrowth, Binding Agony, Ebony Charm, Mangara's Blessing, Elephant
Grass, Relentless Assault, Pallimud, Hand to Hand, Haunting Apparition,
Warping Wurm, Rhox, Thorn Elemental and Balduvian Dead play every printed
rule. Mask of the Mimic and Bifurcate, stubs below it, put the card they find
onto the battlefield before the library is shuffled.

### Revisions 2 to 5

Revision 2 asks a rebounding card's owner at their upkeep whether to cast it
(CR 702.88a, `YesNoPrompt::CastWithoutPaying`), and a
suspended card's owner as its last time counter is removed (CR 702.62a); a
no leaves the card in exile. Below it the cast begins at once. The revision is folded into the continuation hash
only when non-zero.
Revision 3 completes Arcane Denial, a stub until then: its stub stays in
`crates/cards/src/legacy` (`fixed_in` 3), so a game and the training
encoding below revision 3 see the card as before. Mindbreak Trap and Inga and
Esika join the pool in the same release, ungated (new cards play the same at
every revision); a card added to the pool shifts the training vocabulary of
every revision (`convert4 --rules-revision`), though every
record replays as before. Mana remembers whether a creature made it
(`ManaProvenance::from_creature`, read by Inga and Esika's "if three or
more mana from creatures was spent") at every revision; the provenance
digest takes the fact in only from revision 3, so every hash of a game below
it is the hash it had.
Revision 4 changes CR 903.9b's question for a commander that a cost or an
effect would return. When one cost or one resolution returns several
commanders (Gush, an overloaded Cyclonic Rift), their owners answer in APNAP
order (CR 101.4, 616.1). Below revision 4 they answered in the order the
permanents were chosen or moved. A commander that an exile
replacement sends to exile (unearth, `Modifier::ExileInsteadOfLeavingBattlefield`)
is not asked: the replacement wins in either order (CR 616.1f, 614.5), so it
is exiled and CR 903.9a's state-based question follows. Below revision 4 a
yes sent it to the command zone past the exile
(`GameState::exile_replaces_departure`). A cast reversed after a player left
the game meanwhile, such as an owner who concedes while asked about their
commander, is still rewound in full and then keeps the leaving (CR 104.3a,
800.4a, 734.1; `Engine::rewind_cast`). Below revision 4 the rewind to the
start of the cast took the leaving back.
No prompt, view or protocol changes: view 116 and protocol 70 stay.
Revision 5 returns Auras with Replenish. Each Aura among the returning
enchantments enters attached to an object or player its controller chooses
for it, before any of them enters; a card entering with it is no choice (CR
303.4f), and an Aura with nothing legal to enchant stays in the graveyard (CR
303.4g). The questions are the ones every Aura put onto the battlefield
without being cast already asks (`ChoicePrompt::NewHost`,
`Pending::ChoosePlayer`, or `Pending::ChooseTargets` where objects and players
are both legal). Below revision 5 Replenish leaves every Aura in the
graveyard. Rowen and Primitive Etchings, stubs below it, reveal the first card
their controller draws each turn from revision 5. All three keep their old
definitions in `crates/cards/src/legacy`. The seven Esika cards (Anzrag, the
Quake-Mole and six more) and sixteen others join the pool in the same release,
ungated, and shift the training vocabulary of every revision
(`convert4 --rules-revision`), though every record replays as before. Ungated
too are the two fixes by which a card found face down in exile can be played
(a linked permission reaches it, and a land is judged by the face its player
may look at): no record from before them reaches either. View 116 and protocol
70 stay.

### Revision 6 · Cards and the journal

Revision 6 enables Final Fortune and Grand Abolisher, both stubs in earlier
games. The journal distinguishes searching another player's library from
searching one's own for Archivist of Oghma and Wan Shi Tong, Librarian.
A general search trigger still matches both. Earlier games keep their original
search event and Wan Shi Tong trigger. All choices use existing questions.
The six new pool admissions have no previous definitions.
From revision 6 a player under a limit on the cards they may draw each turn
(Spirit of the Labyrinth, Leovold, Narset, Parter of Veils) is not offered a
draw past it (CR 121.2b): "you may draw two cards" is not asked once fewer
are left, and "up to three cards" goes as high as the limit leaves. Below it
they were asked, and drew what the limit left. No old definition is kept: the
engine reads the revision.
From revision 6 an ability that ends in "Do this only once each turn" does not
trigger while its source's controller has taken the action this turn (CR
603.2h, `GameState::once_each_turn_taken`): declining, or having the ability
countered, leaves it triggering, and the source's next controller has a go of
their own. Below it the ability triggers every time, asks for its targets and
does nothing once the action was taken.
Revision 6 also follows each chosen mode of a spell on its own (CR 700.2c,
608.2c, `Resolution::begin_mode`): a mode sees its own targets, also
where it has none, and counts "this way" from its own beginning. Below it a
mode with one target could see the target of the mode after it. "Any player
may" pay (`Effect::AnyPlayerMayPayCost`) asks every player from revision 6,
carries out what they chose at once and does what follows one time; below it
the first player who did it ended the asking. Changeling defines a
characteristic, so it applies before every other effect of the type layer (CR
613.3, 702.73a) and an effect that sets or takes creature types is no longer
undone by it. An effect that gives a player control for good is not
registered again while that player has it from the last such effect.
Also from revision 6, Abeyance, Avenging Druid, Bestial Fury, Bone Harvest,
Brine Seer, Broken Visage, Cinder Seer, Coral Fighters, Corrupting Licid,
Dream Cache, Enraging Licid, Ensnare, Ferocity, Fugitive Druid, Gliding Licid,
Haunting Misery, Ivy Seer, Jasmine Seer, Leeching Licid, Mind Maggots,
Nightshade Seer, Nurturing Licid, Prophecy, Rapid Decay, Repopulate,
Reprocess, Rootwater Thief, Sacred Guide, Scalding Salamander, Shadow
Guildmage, Soldevi Sage, Stinging Licid, Tempting Licid, Thwart, Tidal Bore,
Transmogrifying Licid, Hakim, Loreweaver and Mwonvuli Ooze, played in part below
it, play all of their printed text, and Pack Hunt, Corpse Harvester, Hunter
Sliver, Mischievous Quanar and Temporary Insanity, stubs below it, play. Their
old definitions are in `crates/cards/src/legacy`, and all of them ask with
questions that exist.
The same goes from revision 6 for Agonizing Memories, Discordant Dirge, Gaea's
Blessing, Heartwood Dryad, Painful Memories, Recantation, Rumbling Crescendo,
Serra's Liturgy, Volrath's Dungeon and Wall of Diffusion, played in part below
it, and for the stubs Cabal Conditioning, Charmed Griffin, Clear the Land,
Compost, Dark Supplicant, Energy Field, Enslaved Horror, Exhume, Falling
Timber, Hunted Wumpus, Information Dealer, Insidious Dreams, Overburden,
Pedantic Learning, Planar Void, Port Inspector, Reviving Vapors, Reward the
Faithful, Scouting Trek, Serra Avatar, Show and Tell, Soothsaying, Storm
Cauldron, Teferi's Puzzle Box, Tempting Wurm, Vile Requiem and Wheel and Deal.
With the third bundle it goes from revision 6 for Armor of Thorns, Avizoa,
Calming Licid, Convulsing Licid, Eradicate, Grave Servitude, Lightning
Reflexes, Mystic Veil, Parapet, Phantom Wings, Phyrexian Splicer, Pursuit of
Knowledge, Quash, Relic Ward, Reverent Silence, Scour, Serra Bestiary,
Skyshroud Cutter, Soar, Solfatara, Sowing Salt, Spider Climb, Splinter and Ward
of Lights, played in part below it, and for the stubs Abundance, Alloy Golem,
Ancient Ooze, Anurid Scavenger, Anvil of Bogardan, Battlefield Scrounger,
Burning Wish, City of Solitude, Crawlspace, Cunning Wish, Death Wish, Fatigue,
Flame of Anor, Forbidden Crypt, Gilded Light, Golden Wish, Hidden Retreat,
Hired Giant, Indentured Djinn, Ivory Gargoyle, Ivory Mask, Jeska's Will,
Katabatic Winds, Living Wish, Millikin, Moment of Silence, New Frontiers,
Pardic Miner, Path to Redemption, Recycle, Seven of Nine, Solitary Confinement,
Soulless One, Stabilizer, Thought Devourer, Thought Eater, Thought Nibbler,
True Believer, Turf Wound, Upwelling, Volcanic Wind, Warped Devotion and Weird
Harvest.
With the fourth bundle it goes from revision 6 for Grindstone, Mundungu, Temper
and Tornado, played in part below it, and for the stubs Aven Shrine, Cabal
Shrine, Cadaverous Bloom, Cephalid Shrine, Contamination, Cornered Market,
Draco, Dwarven Shrine, Essence Leak, Jilt, Longhorn Firebeast, Lurking Evil,
Meddle, Murderous Betrayal, Nantuko Shrine, Not Dead After All, Pendrell Flux,
Pulse of Llanowar, Quicksilver Dragon and Truce.

### Revision 6 · Delayed effects and casting permissions

From revision 6 a delayed "sacrifice it" is done only by the player who
controls the delayed ability, and only while they control the permanent (CR
701.21a): Angrath, the Flame-Chained, Apprentice Necromancer, Arms Race,
Ashling, the Limitless, Attack-in-the-Box, Brackwater Elemental, Chimeric
Coils, Come Back Wrong, Deathknell Kami, Fatal Frenzy, Footsteps of the Goryo,
Hazoret's Favor, Impromptu Raid, Incandescent Soulstoke, Junkyo Bell, Kami of
Industry, Killer Instinct, Krovikan Elementalist, Krovikan Vampire, Momo's
Heist, Planebound Accomplice, Purphoros, Bronze-Blooded, Skirk Alarmist, Slave
of Bolas, Sneak Attack, Soulshriek and Through the Breach. Below it whoever
controlled the permanent by then sacrificed it. The other way round, the token
that Minion Reflector, Chandra, Flameshaper and Electroduplicate make has
"sacrifice this token" as its own ability from revision 6, so whoever controls
it sacrifices it, and Heat Shimmer's has "exile this token"; a copy of such a
token has the ability too (CR 707.9a). Below it a delayed ability of whoever
made the token did it, and only to that token. Seven more cards follow their
printed words from revision 6: Skyclave Apparition takes no token, Supernatural
Rescue enchants and Totentanz, Swarm Piper strengthens only your own creature,
Carrion Cruiser must return a card if there is one, Sigarda, Champion of Light
puts the rest on the bottom in a random order, Author of Shadows lets you cast
the exiled card and not play its land face, and Chatterfang, Squirrel General
adds as many Squirrels as there are tokens, not one.
From revision 6 the "you may" of a triggered ability is one question (CR 603.5)
on 24 cards that put it twice below it, one question inside the other: Academy
Wall, Cryptoplasm, Powerbalance, Priest of the Wakening Sun, Sage of the Falls,
Sanctum of All, Runeforge Champion and the 17 cards that search the library and
the graveyard for a named card when they enter (Ajani's Aid, Ashiok's
Forerunner, Chandra's Firemaw, Domri's Nodorog, Elspeth's Devotee, Ethereal
Elk, Garruk's Warsteed, Gideon's Resolve, Goldmane Griffin, Niambi, Faithful
Healer, Raven Clan War Axe, Rowan's Stalwarts, Sorin's Guide, Sun-Blessed
Mount, Teferi's Wavecaster, Visage of Bolas, Yanling's Harbinger). Priest of
the Wakening Sun also takes any Dinosaur card, a kindred card too, and not
creature cards only. Redcap Melee costs a land for a nonred token as well, and
Timeless Witness, a stub below it, plays. Astor, Bearer of Blades, Forging the
Anchor and Kamahl's Druidic Vow look at the top cards of the library from
revision 6 and show the table only those the player takes; below it they
revealed every card they looked at. Kalitas, Bloodchief of Ghet makes a token
only of a creature that died, and not of one exiled instead (CR 700.4). All 67
of these cards keep their old definitions in `crates/cards/src/legacy`.
From revision 6 a spell, an activated or a loyalty ability that prints "for
each opponent, … up to one target … that player controls"
(`TargetSpec::ObjectOfEachOpponent`: Mass Mutiny, Tempted by the Oriq, Mega
Flare, Dismantling Wave, Windgrace's Judgment, Bilbo's Burglaring, Elminster's
Simulacrum, The Theorist, Jace Beleren and Venser, Visionary Traveler) asks
opponent by opponent, as a trigger with those words always has (CR 601.2c).
Below it one question ran over the permanents of all opponents and took
several of one opponent's. From revision 6 the target of such a trigger stays
the target chosen for that opponent: it is illegal once another player
controls it (CR 608.2b), and a copy of the trigger that chooses new targets
takes one of the same opponent's (CR 115.7d). Below it any opponent's would
do.
From revision 6 a spell cast "from among cards exiled with" its source is asked
face by face whether it qualifies (CR 601.3e): Jeleva, Nephalia's Scourge,
Boiling Rock Rioter, Summon: Esper Valigarmanda, Kylox's Voltstrider and Kaho,
Minamo Historian. Below it the front of the card answered for every face.

### Revision 6 · Counts and last known information

From revision 6 "that many" of a trigger on counters being put is the number
put (none was known below it), "you may remove a time counter from this card"
is asked for a card in exile (below it the question was skipped), and a
blocking creature that dies is remembered as blocking (CR 603.10a). A view
shows a card as suspended where it has suspend, is in exile and has a time
counter (CR 702.62b), whatever put it there; the views of a game below
revision 6 show only what its own suspend action exiled.
From revision 6 "if this is on the battlefield" inside an ability
(`Condition::SourceInZone` in `Effect::IfCondition`, such as Deep-Cavern Bat) is
no for a permanent that left and came back: that one is a new object (CR 400.7,
610.3b). Below it the new one was taken for the old.
The same words as a trigger's own condition, and a permanent that is put into a
library after them, knew the difference at every revision. Also from revision 6
"until this leaves the battlefield" (`ExileUntil::SourceLeavesBattlefield`,
`Effect::PhaseOutUntilSourceLeaves`) is over for a trigger whose source left
after it triggered and before it was put on the stack, and so is "for as long as
this remains tapped" where it is a pump or doubles power or toughness
(such as `Effect::PumpTarget` and `Effect::DoublePT`). Below it only a source
that left while the ability waited on the stack counted. "For as long as you
control this" (`source_still_yours`) and the other effects that last while the
source is tapped knew such a source at every revision.
From revision 6 an instruction that moves every matching card of a zone
(`MoveSubject::AllInZone`, such as Synod Sanctum, Pyrrhic Revival and Storm of
Souls) or several targets (such as Ever After and Relive the Past, with
`Effect::GraveyardToBattlefield` Return to the Ranks, or with
`Effect::GraveyardToBattlefieldModified` Brought Back) moves them as one event.
What they ask as they enter is asked in APNAP order while all of them still
wait (CR 101.4), and an Aura can't be put on a permanent that enters with it
(CR 303.4f). Below it each card entered on its own, and the Aura could. The
questions are the existing ones. A card that can't enter keeps nothing of what
the instruction says of the permanent it would have become ("It gains
flying"); below revision 6 that waited for whatever the card became next.
Also from revision 6, `ChoicePrompt::EntryOrder` is asked where the order of a
player's arrivals can matter and nowhere else: at least two of them have a
choice, a replacement or another reason to wait, or the timestamps of two of
them decide between their static abilities (CR 613.7m). They decide where both
apply in one layer and one of them does more than add (Humility and Opalescence,
not two creatures that give +1/+1; `entry/timestamps.rs`). Below it one arrival
with a choice was enough, so a tapland beside a plain creature asked for an
order that changed nothing, and two static abilities alone were never asked
about.
From revision 6 a filter that compares with the greatest power or toughness
among creatures reads a negative one as it is (CR 107.1b,
`eval::signed_greatest`): Topple can target a lone Char-Rumbler. Below it the
greatest was never less than 0, so no creature of negative power had it.
A restriction an effect states on a creature ("can't attack or block", "can't
be blocked") applies after every ability is gained or lost (CR 613.11,
`layers::restrictions`), so losing all abilities no longer lifts it; a
creature's own printed restriction still goes with its abilities. Below it both
went. The damage one sentence deals is one event (CR 120.4,
`resolve::damage_together`): adjacent damage instructions of one list, and an
iteration that only deals damage, count every part first and deal them
together. Damage dealt together outside combat, by one instruction or by
several, is also one event to "deals damage" and "is dealt damage"
(CR 603.2c, `trigger::damage_events`), as a step's combat damage was before.
Below it each part was dealt, and seen by triggers and prevention, on its own.
"If its prowl cost was paid" and evoke's sacrifice ask for the card's own
alternative cost (CR 118.9); below it one another card offers (Omniscience,
Fist of Suns) counted as well. An ability that asks about its source after it
left ("if it has a counter on it") and "an equipped or enchanted creature dies"
read the permanent as it left the battlefield (CR 603.10a, 608.2h,
`eval::last_known`); below it they read the card where it went.
From revision 6 these cards use the following rules. The earlier definitions
are in `crates/cards/src/legacy/`.

- A card that says a player "may search" asks `YesNoPrompt::MayDo` of the
  player who would search, before the search. A no is no search: no
  `ChooseCards` follows, no `LibrarySearched` is journalled and the library
  keeps its order. Below it the search began unasked, with a minimum of 0, and
  the library was shuffled whatever was found.
- A haste, an animation or an ability with no printed end stays (CR 611.2a);
  below it, it ended with the turn.
- "Another target", "each other", "you control" and the noun of "Goblin
  creature" keep out of `options` and of the effect what they exclude.
- "Tap any number of untapped creatures you control" taps every one chosen;
  below it all of them counted and only the first was tapped.
- "Sacrifice it" at the next end step is said to the controller of the ability,
  who can't sacrifice what another player controls by then (CR 701.21a).

### Revision 6 · Card definitions and choices

White Plume Adventurer, Tangle Wire, Scroll Rack, Windfall and Intuition play in
full from revision 6 as well (`legacy/r5_*`); below it they are the plain or
partial cards they were. The questions are the existing ones.

Drown in the Loch, Necromancy, Lim-Dûl's Vault and Metalworker play in full from
revision 6 too. From it a mana ability counts what it did "this way" (Metalworker,
Sacellum Godspeaker made no mana before), and a permanent put onto the
battlefield attacking may be a creature only by its own static ability.

A trigger that works in a graveyard looks at the board as it was right before
the event from revision 6 (CR 603.10a), so a card that went to the graveyard
together with the creature does not see it die; and a card that was given
cycling counts as cycled. Neither asks a new question.
MACH-1, Swooping Scoundrel and Moonstone Harbinger name two events in one
sentence that "triggers only once each turn": that is one ability with one
limit (`Trigger::AnyOf`). Below revision 6 each event has an ability and a
limit of its own.
A card that an instruction puts onto the battlefield is "it" in the rest of the
sentence also while its entry waits for an answer or for a counter replacement
(CR 400.7, `resolve::wave3_ops::still_entering`: Vivien's Invocation, Armored
Skyhunter and Aethermage's Touch beside Winding Constrictor). Whose a token was
that is no more is known as it last was (CR 608.2h, `PlayerRel::OwnerOfEvent`:
Dead Man's Chest). Below it the sentence was about the card before it
entered (it joined no attack, and dealt damage without what an anthem gives it),
and found no owner.
A cost that puts a counter on what can't have one cannot be paid (CR 118.3);
below it the cost was paid with nothing. "Sacrifice this" is only the permanent
the ability came from (CR 400.7) and no question; below it one `ChooseCards`
offered it, and the card that had left and come back as well.
Several targets of one instruction are destroyed at once (CR 608.2f), and
several replacements of one destruction, umbra armor among them, are chosen
among by the permanent's controller (CR 616.1): one
`YesNoPrompt::UseDamageClearingReplacement` each, whose `source` names the card
that would do it (no source: the effect that only removes the damage). Below it
the targets went one by one and the order was fixed.
"Destroyed this way" and what an instruction remembers count what it did itself
(`event::JournalEntry::aside`); below it the return of a card a departed
permanent held in exile and the Aura destroyed by umbra armor counted too. Tokens
their maker sacrifices "at the beginning of the next end step" or "at end of
combat" go by one delayed trigger about all of them (CR 603.7,
`state::later_sacrifice`), and an ability about who dealt damage to a creature
that died means that creature though its card came back (CR 400.7); below it the
tokens went as the step began, and nothing had damaged the creature. What
is produced instead of a tap's mana applies to all the ability makes, each
effect once and in the player's order (CR 106.12b, 616.1,
`resolve::tapped_mana`), and no cost is refused for what the sources' own words
say while such an effect applies; below it each type was replaced as it came,
in the order the effects began. The order is asked as a color
(`Pending::ChooseColor`), and only where it decides one.
Where several effects say what unspent mana becomes instead of being lost, its
player chooses (CR 616.1): one `YesNoPrompt::MayDo` each, whose `source` is the
card's `AbilityRef::UNSPENT_MANA` handle; no is the other effect. It is asked at
the end of a step, before the step ends, and of every player an effect empties.
Below revision 6 nobody is asked and the effect that began first applies.
A question the state asks and no spell or ability (these, and the order of
counters) is asked again from the board a leaving player left behind; below
revision 6 one that was another player's stood as it was.
"A copy of that creature" said of a creature that died is a copy of the creature
as it last was on the battlefield (CR 608.2h,
`Effect::CreateTokenCopyOfDeparted`) from revision 6: Chronozoa, Genestealer
Patriarch, Ratadrabik of Urborg, Uugguu, the Omniplasm and Vaultborn Tyrant.
Below it they copied its card in the graveyard, which for a Clone is a Clone.
"Search your library and/or graveyard" with no "may"
is an order and asks no `YesNoPrompt::MayDo` first: Captain Kirk, Boldly Going
and Tale of Momo, which asked below revision 6. Firecat Blitz and Flash of
Insight, stubs below it, play.

### The two miracle questions (rules revision 1, view 116)

From rules revision 1 a miracle card is revealed as it is drawn. The player
whose first draw of the turn it is gets `YesNoPrompt::RevealForMiracle { card }`
before the instruction's next card is drawn, privately: nobody else is told
of the question (CR 702.94a). Yes reveals that card, which stays revealed
until its trigger leaves the stack, and puts the triggered ability ("when you
reveal this card this way, you may cast it by paying its miracle cost") on the
stack like any other: it can be responded to, countered (Stifle) or copied. On
the stack it is a `StackItem::Ability` whose `ability` is the card's
`AbilityRef::MIRACLE` handle. As that trigger resolves, `YesNoPrompt::Miracle
{ card }` asks whether to cast the card for the miracle cost it had when it
was drawn; that is the only chance. A drawn card that is not revealed, or a
second draw of the turn, is never asked again. A draw made while a spell or
ability is being announced (CR 121.8) is asked about at once, and a reveal
said yes to then waits, with its trigger, until the announcement is done.

Below revision 1 neither the reveal question nor the trigger exists:
`YesNoPrompt::Miracle` reveals and casts at once and is asked at the next
priority round that ends on an empty stack, as every record from before the
revision was played. `RevealForMiracle` is appended to `YesNoPrompt`, so
`ChoiceRequest.pending` still encodes every older question as it did; it joins
`VIEW_VERSION` 116. `PROTOCOL_VERSION`
stays 70, and a Tower worker (layout 113) never meets the question, because
the Tower plays revision 0.
