# Rules revisions 7–9

[Documentation](../README.md) › [Protocol](../protocol.md) › [Rules revision](rules-revision.md)

**What this is.** The **normative** differences from earlier games.
**For** anyone checking an engine hash or changing a card.

**In short.** Each change applies from the named revision onward. Read
[the compatibility rule](rules-revision.md#rules-revision) before adding one.

## Revision 7

Revision 7 plays eight cards as printed. Aggressive Sabotage targets any player,
its caster too, and the Treasures of Covetous Elegy enter tapped. Below it only
an opponent could be targeted, and the Treasures entered untapped. Where each
player chooses what they keep of their own and the rest is sacrificed or
destroyed, that happens at once after the last choice (CR 101.4): Covetous Elegy,
Divine Reckoning, Keldon Firebombers, Limited Resources, Planetary Annihilation,
Razia's Purification and Single Combat. Below it one player's rest went before the
next player was asked. All eight keep their old definitions in
`crates/cards/src/legacy`, and no question is new.

An offer to cast a spell checks each face separately.
From revision 7 this applies to every offer to cast "a spell" out of a hand,
a graveyard or exile: a side with mana value 2 can be cast with Kari Zev's
Expertise whichever side of the card it is, and the other side cannot. Where the
words are about the card ("if it's a creature card …, you may cast it":
Descendants' Path, Chaos Wand, Dazzling Sphinx, Gríma, Saruman's Footman and
Reversal of Fortune), the front still answers for the card.
From revision 7 a life gain that became draws which ask something is settled,
with every gain waiting behind it, before anybody looks for losses or goes on to
the next instruction (CR 704.3). Below it a player at 0 or less life lost while
their own gain still waited.
From revision 7 a ward whose spell or ability has left the stack asks nobody for
its price and counters nothing (CR 701.6a); below it the second of two wards
asked about a spell the first had countered, and a refusal "countered" the card
in the graveyard once more.
From revision 7 the lands Will Riker, First in the Field finds are sacrificed by
one delayed trigger; below it each land had a trigger of its own.
From revision 7 an ability that would ask a player who has left ten thousand
times and more is carried through (CR 608.2c); below it the rest was lost.
From revision 7 the rest of an effect finds what the effect returned to the
battlefield (CR 400.7j) also where several cards enter together or the card
asks something as it enters; below it a counter, haste or a later sacrifice
missed those cards.
## Revision 8

Revision 8 lets a player choose anybody's permanent where the card does not say
whose (CR 115.1): A Good Day to Die, Clavileño, First of the Blessed, Dueling
Coach, Epic Fight (the creature it doubles), Firefright Mage, Invasion of Segovia
(its back face), Kenku Artificer, Konstrari Charm (its counters), Nori, Teller of
Tales, Spirit Bonds and Szarel, Genesis Shepherd. Below it only the player's own
were offered. All eleven keep their old definitions in `crates/cards/src/legacy`.
No question is new, only longer: `ChooseTargets` offers more.

Revision 8 also asks about what leaves the battlefield as it was right before
(CR 603.10a). An ability that an effect gave it triggers at its departure though
that effect ends with it: one given for good (Clavileño's Demon, Flame-Wreathed
Phoenix, Terminal Velocity) or perpetually, by a permanent that left with it,
under a condition its departure ended (Relic Vial and the last Cleric), or by
soulbond (Doom Weaver). Below it these abilities did not trigger. No question and
no view field is new.

The Traitor gets one action after the Baron falls while the Traitor is
hidden. Passing the first priority forfeits it.

## Revision 9

Revision 9 keeps the card put under the library by Fire Prophecy, Manhole
Missile or Volcanic Spite private. A chosen player still reveals the card
for Vendilion Clique, even when the controller targets themselves.
Rebellious Captives puts two counters on itself and two on the land.
Charred Graverobber costs {3}{B}{B} to escape. Avenging Arrow, Executioner's
Swing, Red Guardian, Super-Soldier, Restore the Peace and Treacherous Greed
check which creature dealt damage this turn. Below revision 9 these five
checked who received damage instead.

Torment of Scarabs takes life from the player making the choice. Only the
targeted opponent gets Questing Phelddagrif's Hippo. Incremental Blight
and Incremental Growth need three distinct targets. Codie, Vociferous
Codex permits instants and sorceries. Into the Fire also damages battles.
The Lady of Otaria and Torsten, Founder of Benalia reveal the whole group.

At revision 9 Dragonsoul Knight, Evolved Sleeper and Ichthyomorphosis
replace just the creature types. One with the Stars keeps enchantment
subtypes. The second chapter of The Curse of Fenric replaces the other
card types (CR 205.1a). Quirion Druid replaces the land's colours with
green (CR 105.3). The six earlier definitions remain in `legacy`.

Dimir Cutpurse and Psychic Symbiont make the opponent discard before
their controller draws. Mindculling draws first. Goblin Tinkerer destroys
the artifact before the artifact deals its damage (CR 608.2c).

Frenzied Gorespawn and Sylvan Primordial require one target for each
opponent who has a legal one. If a player leaves between picks, the
controller chooses again from the surviving opponents' permanents.
Black Sun's Twilight and Speak Secrets require the return when possible.
Strongbox Raider exiles and chooses before its permission to play.

Daredevil Dragster and Myriad Construct draw or make tokens even if
the sacrifice fails. Ouphe Vandals destroys the source even if the
ability cannot be countered (CR 609.3). Heart-Shaped Herb returns the
creature under its owner's control. Promise of Tomorrow and Purgatory
return cards under the ability controller's control (CR 110.2a).

Archivist of Gondor and Nullstone Gargoyle check their conditions only
when they trigger. Barrowin of Clan Undurr checks for a completed dungeon
on resolution (CR 603.4). Rescue Retriever also prevents noncombat damage.
Polukranos, Unchained and Ugin's Conjurant prevent the whole hit even
when they have fewer counters than damage to prevent.

Stubborn Denial, Chandra's Defeat and Take Out the Trash check the
condition before offering payment. Dungeoneer's Pack can be activated
only as a sorcery. Scarwood Bandits offers the price to each opponent
in turn order until one pays. A departed player is skipped and the
offer ends if the artifact leaves with its owner.

Jodah, the Unifier compares against the triggering spell's mana value
and puts an uncast legend back with the other exiled cards. Vaan, Street
Thief and Yennett, Cryptic Sovereign also make the Treasure or draw the
card when the library was empty.

Simian Sling and Tormentor's Helm let the blocked creature deal the
damage. Mordant Dragon repeats the damage dealt even if its power has
changed. Ian the Reckless hits both its controller and the chosen target.
Greatsword of Tyr and Strategic Intervention improve the attacker even
when another creature is targeted to tap. Power equal to the number
of Islands suffices to block Kraken of the Straits. Reverend Mother
Jessica can target only creatures with strictly less power.

Memoricide permits a choice of any number in the graveyard and hand.
Cranial Extraction takes all matches from the graveyard but can fail
to find cards in the hidden hand (CR 701.23b).

### Revision 9 · Checks during resolution

Force Away checks for a creature with power 4 or greater after the
return, before offering the draw and discard together. Clear the Stage
offers the return only for a chosen graveyard card. Vessel of Nascency
can put all four cards into the graveyard.

Catastrophe stops destroyed creatures from regenerating even in land
mode, but a land that is not a creature can regenerate. Blinding Beam
keeps every creature from untapping during the chosen player's next
untap step, whoever controls it.

Flesh counts the exiled creature card's power and Ruinous Intrusion
the exiled permanent's mana value. Revelation of Power checks the target
itself for a counter. Fire Servant doubles only red spell damage.
Cemetery Prowler can exile from any graveyard and counts the exiled
card's types towards the cost reduction. A player who accepts Sidisi,
Undead Vizier's search must find a card if able.

Crush of Tentacles checks that its surge cost was paid. Blood Tribute's
kicker counts the life actually lost. Kozilek, the Great Distortion
can target only a spell whose mana value matches a card in hand and
requires a matching discard. If the spell leaves with its owner during
payment the player keeps the card. Sepulchral Primordial lets its
controller return any subset of the targets still legal at resolution.

Kellan counts attachments on himself for each other creature. Beluna
discounts only permanent spells. Boarded Window counts damage. Commander
Mustard grants a damage trigger and Desert Were-Worm untaps all attackers.
Mishra's copy is an artifact creature even if the original's artifact
type was temporary. Monstrosity of the Lake puts a stun counter on
creatures that were already tapped too.

Thief of Blood drains counters as it enters. Valkmira prevents one
damage per recipient from each source. Surrak, Elusive Hunter sees a
creature spell targeted on the stack as well as a creature in play.

Ride the Avalanche gives flash to the next spell only. Storm King's
Thunder remembers X when the spell is cast. Mana-Charged Dragon counts
all the mana paid. Krang & Shredder link the cards exiled from each
opponent's library. Forth Eorlingas! triggers once even when several
players take combat damage together.

Goblin Flectomancer lets its controller decline the change. To make
the change every target must move. Weight of Conscience compares the
creature types of the two creatures tapped for the cost. Moxite
Refinery removes all the counters for one activation from one permanent.

On Raven's Run the third target must differ from both earlier ones.
The Fantastic Four spend the same modes on entry and on casting a spell.
Jenson checks the spell as it was on the stack. You Find Some Prisoners
lets the caster choose the exiled card. Dementia Sliver asks for a name
before the reveal. Dwarven Armorer's controller chooses the counter on
resolution. Tiana offers the return at the next end step.

Head of the Hunt and Nemata, Primeval Warden create their tokens in a
trigger after the exile. New Way Forward deals damage and draws cards
in a trigger after prevention. Teferi, Who Slows the Sunset's emblem
draws during each opponent's draw step before priority. Ms. Marvel,
Kamala Khan gains a static ability that can be removed.

After choosing two or more cards from hand for the top or bottom of
the library, the player orders them in one private `Arrange` pile
(Brainstorm, Sylvan Library, Valakut Awakening). The first card of a
top pile is drawn first. The last of a bottom pile goes underneath
everything else. Earlier games take the order directly from the picks.

For Aetherspouts each owner orders two piles, top and bottom, in one
`Arrange` answer. Both piles read from the top down. The commander
replacement precedes the question and all the attacking permanents
stay in play until the last owner has answered.
At every revision the host reports moves into a library in a stable
order independent of the private arrangement or random permutation
(CR 401.4). The engine journal and replay hashes are unchanged.

A creature type by itself includes a noncreature permanent or card
of that type. “Goblin” can include a kindred artifact. “Goblin
creature” still requires both types. The distinction applies to
targets, counts, triggers, searches and effects on the battlefield.

Sludge Titan and Yuna's Decision wait for the land choice before
moving the creature card. A card with both types can move only once.
Cleansing Meditation, Deep Space 9, Living Death, Living End, Random
Encounter, Scrap Mastery, Tezzeret, Master of the Bridge and Thwart
the Grave put the cards back together. An entering Clone cannot copy
another card returning alongside it (CR 614.12). Sword of Hearth and
Home keeps the creature in exile through the search, then puts it
and the land onto the battlefield before the shuffle.

### Revision 9 · Destruction and replacement

At revision 9 a destruction naming two objects or a whole pile uses
the replacements present before any of them leaves. A single creation
of multiple tokens, including a copy of each of several objects, applies
Peregrin Took once. Mulch reveals all four cards before moving any.
Clear the Land puts all players' lands onto the battlefield together.
Void Stalker shuffles once per owner, after both creatures move.

Each player creating copies uses the replacements in effect before
any copy enters. This includes attacking copies and copies that leave
at the end of combat or at the next end step. A pair of cards returning
to hand stays in the graveyard through the commander choices. Sphere
of Annihilation identifies the permanents and graveyard cards first,
then exiles them together with the Sphere.
Illusionary Terrain offers four remaining land types after the first
choice. Earlier games offered all five twice.

Lord of Tresserhorn and Lotus Field take two sacrifices together.
Each player chooses in turn before any sacrifice for Bellowing Mauler,
Braids, Arisen Nightmare, Fandaniel, Telophoroi Ascian, Plaguecrafter
and Skull Storm. Only players who made no sacrifice take the second
instruction. Riches waits for all the choices before changing control.
The appended `ChosenAction::ChangeControl` in view 122 identifies
these public choices in the view and journal (CR 101.4b).

Players choose discards before any hand changes for Borderland
Explorer, Creeping Dread, Entropic Battlecruiser, Mog, Moogle Warrior,
Possessed Portal and The Long Reach of Night. A held discard has no
card identity in the view (CR 101.4d). For the last two cards a player
who declines chooses a sacrifice before the next player is asked.
Both discards and sacrifices wait for the last answer.
For Rottenmouth Viper, Torment of Hailfire and Zoyowa Lava-Tongue,
the players choose between discarding, sacrificing and declining
before anyone pays. A repeated process gathers a fresh set of
answers each time.

Academy Rector, Arena Rector, Cavalier of Thorns, Greenwarden of Murasa,
Iname as One and Rooting Kavu must still be there to exile when their
death triggers resolve.

Emeria, the Sky Ruin, Hagra Diabolist, Mortuary Mire, Mystic Sanctuary,
Restoration Angel, Soulherder and Tuktuk Scrapper require a target when
the trigger goes on the stack. Their controller can decline the effect
on resolution, after responses (CR 603.3d, 603.5). Earlier games keep
the old choices and reveals. The choice uses the existing yes-or-no question.

Witch's Cottage checks whether it entered untapped only at entry. Nesting
Grounds needs two different permanents. Kezzerdrix deals damage only if
none of its controller's opponents control a creature. Growth Cycle and
Compound Fracture count only copies in the caster's graveyard. Felidar
Guardian and Photon, Lady of Light return a borrowed permanent to its
owner. Rulik Mons, Warren Chief puts the chosen land into play tapped.

Survival uses the creature's last tapped state if it leaves in response
(CR 603.4, 608.2h). Earlier games required the creature to remain on the
battlefield. Salt Vampire lets its controller see the targeted opponent's
whole hand in private before choosing a nonland. Adventure Awaits draws
a card when the player takes no creature, even after putting the five
cards on the bottom.

Sorrow's Path needs two blockers controlled by the same opponent. Arena
and Preacher ask an opponent with a legal creature to choose one of their
own. Changing that target and checking it on resolution both respect the
chosen opponent (CR 115.7, 608.2b). Earlier games offered every opponent's
creatures to the chooser. Padeem checks for a leading artifact both as the
upkeep begins and when the ability resolves. Thran Lens leaves spells on
the stack their printed colors. The legacy table holds the 45 previous
definitions for games below this revision.

### Revision 9 · Attackers and later effects

Revision 9 asks each attacker's controller whether to exert it during
declaration (CR 508.1g, 701.43d). `YesNoPrompt::Exert { attacker }` names
the public permanent. Declining leaves no attack trigger. Accepting pays
only when the declaration succeeds. The reflexive ability then stacks
with other waiting triggers and its controller chooses targets as usual.
Below revision 9 the same definitions ask on resolution. The new prompt
is appended in view 120. Protocol 70 and the frozen layout stay as they
were, since a revision 0 game cannot ask it.

This covers Ahn-Crop Champion, Ahn-Crop Crasher, Anep, Vizier of Hazoret,
Battlefield Scavenger, Bitterblade Warrior, Champion of Rhonas, Clockwork
Droid, Devoted Crop-Mate, Emberhorn Minotaur, Glory-Bound Initiate,
Glorybringer, Gust Walker, Hooded Brawler, Khenra Scrapper, Nef-Crop
Entangler, Oketra's Avenger, Resolute Survivors, Rhet-Crop Spearmaster,
Rhonas's Stalwart, Rohirrim Chargers, Sandstorm Crasher, Tah-Crop Elite,
Themberchaud, Trueheart Twins, Vizier of the True and Watchful Naga.

Revision 9 also changes three readings of existing definitions.

- Partner with and Turtle Tracks ask each targeted player whether to
  search, before any inspection or shuffle. View 120 appends
  `YesNoPrompt::SearchAndShuffle` for this choice. A player can accept
  and fail to find a card (CR 701.23b). Below 9 the search always began.
- A restriction on blocking for all creatures, your creatures or opposing
  creatures includes later arrivals (CR 611.2c). This covers Concussive
  Bolt, Cosmotronic Wave, Hazardous Blast, Jace, Arcane Strategist, Keeper
  of Keys, Reverse the Polarity, Tezzeret's Gatebreaker and Veiling Oddity.
  Suspend now records the last time counter removed at upkeep. Below 9
  that removal was silent and blocking restrictions fixed their set.
- A source that left in response still answers a question about its last
  state on the battlefield (CR 608.2h), even after returning. That includes
  its attachments. Below 9 the battlefield guard asked about the live card.
  This covers Angelic Sell-Sword, Erebos's Emissary, Everflame Eidolon,
  Genesis Chamber, Howling Mine, Krond the Dawn-Clad, Nim Abomination,
  Reservoir Kraken, Targ Wrangler, Tetsuo, Imperial Champion and Whiplash,
  Vengeful Engineer.

Deadly Brew and Rise of the Witch-king gather sacrifices before moving
any creature. Mind Swords, Mindleech Ghoul and Nicol Bolas, God-Pharaoh
keep every hand choice private until the last player chooses. These use
the same card selections in active player order (CR 101.4). Below
revision 9 each card moved as soon as its owner chose it.

Revision 9 treats each investigation as a separate token creation
(CR 701.16a). Below 9 repeated investigations made a single batch.
This applies to Armed with Proof, Carnage Interpreter, Confirm Suspicions,
Constable Odo, Detective's Satchel, Disorder in the Court, Ethereal
Investigator, Ezrim, Agency Chief, Follow Him, Lonis, Genetics Expert,
Piper Wright, Publick Reporter, Resonance Technician, Secrets of the Key,
Sophina, Spearsage Deserter, Tivit, Seller of Secrets and Wavesifter.

Ogre Savant, Revenant Patriarch and Steamcore Weird check the mana spent
as they enter, before asking for targets (CR 603.4). Below revision 9
these triggers checked only as they resolved.

Tracker, Karplusan Yeti and Gargantuan Gorilla use the departed source's
last power when it deals damage (CR 608.2h). A returned card cannot take
the damage back. Below revision 9 these effects required a live dealer.

Revision 9 carries four choices across the instructions that use them.

- Oko, Shadowmoor Scion's emblem keeps the creature type chosen as it
  was created. Below 9 the emblem had no chosen type.
- Aurora Shifter's reflexive copy retains the beginning-of-combat
  ability that made the trigger (CR 707.9a). Below 9 the copy lost it.
- Dan Lewis grants equip and the power bonus to the artifacts his effect
  made Equipment in layer 4 (CR 613.6). Below 9 both grants missed them.
- Aid from the Cowl lets its controller put a revealed nonpermanent on
  the bottom. Below 9 that card was forgotten when nothing could enter.

Revision 9 reads two counts of the source as questions about its last
battlefield state (Archmage's Newt and Replicating Ring, CR 608.2h).
Below 9 the count fell to zero on departure. Three event conditions are
checked again on resolution (Obscura Ascendancy, Phyrexian Totem and
Senu, Keen-Eyed Protector). Park Heights Pegasus checks only as it draws.
Below 9 the first three checked only on triggering and the Pegasus checked
at both times (CR 603.4).

Thirteen definitions change in revision 9, with their former text in
`legacy`. Everybody Lives! stops direct wins. Jasmine Dragon Tea Shop
can pay to activate an Ally. Machine God's Effigy copies a land creature
as an artifact alone. Scarecrow's protection lasts even if it leaves in
response. Tireless Provisioner chooses Food or Treasure on resolution.
Provoke and Watchdog require one block even if the blocker can take
a second attacker. Commander's Insight counts the targeted player's
commander casts. Svogthos, the Restless Tomb keeps counting as the
number of creature cards in the graveyard changes. Axgard Armory finds
at most one Aura and one Equipment. Heroism prevents combat damage
and leaves damage that cannot be prevented intact. Inspirit, Flagship
Vessel names a target before its controller chooses the counters on
resolution. Whippoorwill lets the creature die and exiles its card
from the graveyard when the delayed trigger resolves.

In revision 9 a trigger puts counters on “that creature”, or doubles
its counters, only if it is still the same object (CR 400.7). Below 9
a creature that left and returned got the old trigger's counters too.

Skyclave Apparition counts only cards still in exile with that
incarnation's linked ability when the leave trigger resolves. Each
distinct owner creates one Illusion. X is the sum of the mana values
across all owners (CR 607.2a, 607.3). Below 9 only the first card linked
by the source's arena id counted, even across a blink.
