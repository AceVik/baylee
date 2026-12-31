# Adventure

[Documentation](../README.md) › Ways to play

**What this is.** A guide to the shared world, its encounters and the
services that run it. **For** players, world authors and operators.

**In short.** Sign in to a gateway and choose [Adventure](../client-lobby.md#adventure)
under Play on desktop. Keep up to five characters on your roster and
bring one into the realm at a time.
Adventure decks and progress stay separate from ordinary games, ranked play
and the Tower.

## Walk through Sonnenhain

1. From the repository root run `cargo dev stack up --world`. This starts
   the local PostgreSQL 18 instance, gateway, game services, coordinator,
   two workers and the interactive desktop client. Wait for `STACK_READY`.
   Use `cargo dev stack client` for another player. Pick distinct guests.
2. Open **Adventure**. Choose a Human, Catfolk, Elf, Dwarf, Foxfolk,
   Riverfolk or Vampire. The left panel introduces your homeland, its
   story and your starting attributes. Adjust the face, build, gender,
   hair, beard, colours and eyes on the right. Randomising or resetting
   your appearance keeps your ancestry, gender, name and starter deck.
   Choose one of three decks. Enter a name of 2–20 characters below
   the preview for each new hero. Names must be unique within your roster.
   Drag horizontally on the preview to turn the model in both creation
   and selection. Zoom cycles through the whole outfit, upper body and
   face. Each ancestry has its own landscape and gestures. The model
   holds still while you sculpt the face. The rotation and zoom buttons
   also work by keyboard. Each gender
   has ten haircuts. Masculine humans, elves and dwarves can also change
   their facial hair. The default retains each ancestry's original look.
   Return to the lobby and reopen Adventure to switch or add a hero. A new
   traveller has 12 gold and starts beside the town fountain.
3. Use **WASD** or click the ground to walk, hold to steer and scroll to zoom. Talk to
   Mira, visit Fen and Sol before the bridge, and equip a purchase in the
   inventory. Cross the bridge to Juna, turn in the first quest, accept
   the hunt and take the gate to Whisperwood. Walk through to the far edge
   of a marked path to transfer on foot. An NPC must be within three
   metres and reachable without crossing a barrier. A speaker pauses
   their patrol while you talk. Close the dialogue or walk away to let
   them continue.
4. Invite a player in the same area through the party panel. Invitations
   expire after a minute. Two available heroes in the area can exchange
   an unequipped item each and add a gold payment in either direction.
   You can also offer just gold, including as a gift. Check the recipient
   and what each side gives before sending or accepting an offer.
   Neither inventory changes until both sides agree. A party can split
   across zones but must gather around the same enemy to fight together.
5. Hover over an enemy to see its details in the lower right. A yellow
   enemy waits for a challenge. Click once to approach and start the duel.
   A red enemy pursues you on sight and forces a duel at close range. Try
   the western side of Whisperwood to meet the Moss runner. Any member
   can start a fight. Nearby free allies have 12 seconds to join the Duel
   Seal. Declining or ignoring the invitation leaves the fight to those who
   joined. The initiator fights alone if nobody joins. Returning
   from the table gives you 12 seconds to get clear of pursuing enemies.
   After a victory, [collect your drops](#collecting-loot) at the site
   of the fight. Return to town after Juna's hunt and speak to Mira for
   gold and a signature card. The trail north through Whisperwood leads
   to the Echo Vault. Follow the braziers through four halls to find the
   Bellkeeper. The dungeon is shared with the other players in this realm.
6. Close the clients and run `cargo dev stack down`. The development stack
   discards its temporary databases. Use a dedicated persistent realm
   database for a lasting development world.

Read [local commands](../dev/commands.md#running) for backend-only runs,
non-default ports, a custom state directory and Central integration.

Six optional challengers wait in the side areas of the Echo Vault.
Their levels range from 20 to 50. Marit the Sunwarden and the Eclipse
Keeper can leave their rings if you win.

### The road to Starhaven

Follow the road east from the fountain in Sonnenhain, through the
Amberfields and into High Town. Walk around the brass armillary and take
the southern avenue for the docks. No quest, character level, fee or
unlock is needed. The main road stays clear of aggressive patrols.
An opponent off the road may still pursue you if you approach its camp.

Each road works both ways. Start at Sonnenhain and follow the connections,
which show [where you can travel](../../crates/baylee-world-protocol/src/routes.rs)
regardless of compass direction.

```mermaid
flowchart TD
    accDescr: From Sonnenhain take Whisperwood to Echo Vault or Amberfields to High Town and the Docks. Reedfen joins the two routes. Embercrest and Stormcrown connect High Town to the highlands.
    T(Sonnenhain) --- F(Whisperwood)
    T --- M(Amberfields)
    F --- D(Echo Vault)
    F --- R(Reedfen)
    M --- R
    M --- H(High Town)
    R --- E(Embercrest)
    H --- E
    H --- P(Docks)
    H --- S(Stormcrown)
    E --- W(Frostwood)
    E --- B(Moonbloom)
    S --- B
    W --- G(Sunrift)
    B --- G
```

| Region | Levels | Places to look for |
| --- | --- | --- |
| Amberfields | 1–3 | The mill, apple orchard, harvest fields and haystacks |
| Reedfen | 4–6 | Willow ponds, fishing stands and raised paths |
| Embercrest | 7–10 | The copper mine, basalt shelves, lava beds and the shaft guard |
| Starhaven · High Town | Safe | The armillary, armourer, arcades and upper market |
| Starhaven · Docks | Safe | The lighthouse, cranes, ships and three walkable piers |

For the longer route, turn north at the mill road, then east at the
reed beds and south on the crest. Return via the city or take the western
spur through Whisperwood. Follow the signposts across each boundary.
The map uses the roads in the active package. It shows the full range of
opponent levels, even while the strongest challenger is waiting to respawn.

The three wilderness regions offer combat XP through level 10 and
the first deck expansion. Look beyond the old gates for additional
opponents and patrols around the mill, flooded ruins and copper hoist.
Starhaven's two districts offer the same rest, retraining and Auction House
services as Sonnenhain. The town portal still leads to the original
fountain, including from either district. It remembers your departure point.

### Through the highlands to level 30

Take the northern road from Embercrest. Keep to the main paths for
travel, then head into the side valleys for encounters. The eastern
exit from High Town reaches Stormcrown directly. It is also possible
to cross from Embercrest to Moonbloom without visiting Sunrift.
The level ranges on the atlas describe opponents, not entry requirements.

| Region | Levels | Landmark | Next road |
| --- | --- | --- | --- |
| Frostwood · Frosthain | 11–15 | Observatory above the frozen lake | East |
| Sunrift · Sonnenklamm | 16–20 | Palm oases under sandstone arches | South |
| Moonbloom · Mondblütenhain | 21–25 | Flowering grove and moonlit pools | South |
| Stormcrown · Sturmkrone | 26–30 | Ruined citadel and lightning spires | West to High Town |

Version 4 doubles each side of the four original outdoor regions and
adds four more. Each wilderness square spans 96 × 96 metres. The three
settlements and Echo Vault retain their 48 × 48 metre footprints.
The original entrances are now signposts. Follow the road beyond them
to the new region edge. Selecting the road in the atlas walks the same
route. The twelve regions have individual instrumental themes in the
recorded soundtrack. Change **Music** independently from **Atmosphere**
in the sound settings. The new areas add no quests or spoken lines.

### Finding your way

Walking uses the gameplay frame limit. Movement keeps the scene active
even on a long route without fresh input. An idle hero can return to the
configured rest rate. The deck builder follows normal menu pacing. While
zooming, nameplates use the same camera projection as the scene. When a
hunt allows several targets, the minimap keeps the current patrol marked
until another is at least half a metre closer or the target disappears.

Click an NPC directly or press **E** to interact with the closest available
target in reach. Select the quest title below the greeting to inspect its
details and rewards before accepting or handing it in. After a hand-in,
the next quest opens automatically. Drag a window by its title bar to
reposition it. Use the **×** in the header or **Esc** to dismiss it.
The minimap follows the player. Open the region map with **M** to check
the current quest destination. A gold marker identifies the objective.
Use the bug icon to the left of the minimap or the **Report a problem**
shortcut (default **F8**) to open the [feedback form](../feedback.md).
The world stays online while you write. Your chat draft stays in the chat.
Select an illustrated region with an arrow to follow the road there.
The waypoint list also reaches previously visited, distant regions.
Use **J** for the journal, **I** for your character and
equipment, and **P** for your party. Collapse the objective below the
minimap by clicking its heading. Scroll within it for longer objectives.
The bottom strip tracks level progress and local standing, with citizens
in town and wardens elsewhere. Hover the icons for actions and shortcuts.
The healing slot uses the first supply in bag order when wounded. Gold
appears below the bag slots in the inventory and shop. The painted action
atlas and the original wing reference are OpenAI ImageGen artwork made for Baylee on
16 December 2026 from text prompts for sixteen fantasy items and an
antique gold feather ornament with a teal cabochon. The matching
hammered-steel plaque and portrait setting were generated with the same
tool using that wing as a style reference. The bar uses only the centre
texture of the plaque, with rounded ends and no wing ornaments.

New heroes start with one eight-slot pouch at the far right. The belt
has room for six pouches. Existing 32-slot inventories keep all four
pouches and their slot order. Click a fitted pouch for the inventory. Drag to
move, merge or swap items. Hold **Shift** while dragging to split a stack.
Materials stack up to 99. Gear takes one slot
per piece. Right-click a piece to put it on or take it off, or drag it to
the matching slot. Switching gear puts the previous piece in the vacated
bag slot even with a full bag. Other players see the change.

Fen in Sonnenhain and Kuno in Whisperwood sell Beeswax Salve, Moon Blossom
Tonic and Firebird Feather Elixir. They restore one, two or four world life
respectively, up to your maximum. Outside encounters, right-click a supply
in your bag, or select its slot and choose **Use**. Each use spends one
supply. At full life the supply stays in your bag.

#### Exploring and returning

Follow the roads into a new region on foot. Each visit unlocks one
waypoint for that hero, including when you arrive by party rally.
Your companions keep their own discoveries. The map separates roads
from fast travel. Use the roads to explore beyond your known stops.

Click the region's blue portal or press **E** beside it to open the map.
Choose any unlocked destination in the current world. In Sonnenhain
and both Starhaven districts you can do this from anywhere with **M**.
Elsewhere your hero first walks to the portal. Steering cancels that walk.
Arrival places you at the other region's waypoint.

Outside Sonnenhain, press **T** to recall to its fountain. The same
portal turns gold and remembers your exact departure point. Take the
golden route on the map or press **T** beside the portal in Sonnenhain.
Only your hero can use that return. Leaving town consumes the return
but keeps the region unlocked.

Older saves start with Sonnenhain, the hero's current region and a
valid private return destination. Earlier visits that the save never
recorded need a new visit.

Head, shoulders, neck, ring and feet each accept one item. Gear can
increase maximum life, improve attributes and grant extra gold on victory.
The combined bonus to maximum life starts at one and rises by one every
ten levels, up to five. Raising your maximum leaves current life unchanged.
Hover for details. White, blue, gold, orange and violet indicate normal,
magic, rare, legendary and mythic quality. Gender and build are cosmetic.

Visit a merchant to buy gear and materials, or visit Sol for selected
cards. Merchants also pay for unworn items and extra cards. A card goes
straight into the collection. Starter and progression copies stay with
the hero. A sale must leave enough copies for each of the three saved
lists. The same copies may be used in several lists.

Use **1**, **2** or **3** to switch [Expedition decks](#expedition-commander).
**B** opens Baylee's existing deck builder for the active slot.

In Sonnenhain or Starhaven, press **H** or open the **Auction House** from your inventory.
**Listings** shows other characters’ fixed-price offers. Choose an offer
and confirm the price to buy. **Sell** lists a single item from a bag slot
or a spare card that your saved decks can do without. Set a price of
1–9,999 gold using the step buttons. Confirming places the copy in the
Auction House until it sells or you withdraw it from **My listings**.
Each character can offer up to five copies at once. Sales work while you
are offline. Use **Refresh** to see new offers and **Collect gold** to
transfer your proceeds to your purse. Keep space to receive your purchase
or reclaim an unsold item.

Click another hero or right-click their profile entry or chat name to
open player actions. Follow ends when you take over movement or lose
the target. A practice duel requires acceptance within 30 seconds and
changes neither campaign progress nor rewards. Press **F** to see your
character's private list of up to 100 friends. Adding someone does not
add you to their list or change their whisper permissions.

Open **Party** with **P**. Select any member of a party to send its leader
a request. A solo player joins the existing party on approval. Two leaders
can combine two pairs into one party of four. The inviting leader keeps
the lead. A roster change invalidates pending requests.

The party portraits show location and combat status. Right-click a
portrait to watch a teammate even in another region. Click a nearby
Duel Seal to watch its public table. Spectators cannot see private hands
or make decisions. From a settlement, rally to an available teammate in
the wilderness once per minute. Rally consumes your return portal and requires
a safe landing spot. Dungeons still require their own entrance.

If you attack or are ambushed, available teammates within 12 metres
and a clear route may join. The realm moves consenting allies to safe
places near the initiator at launch. Both sides can have one to four
combatants. For example, the Bellkeeper calls the Glass Caller if free.
Other enemies can draw available defenders from within 11 metres to
match the party size. Defeated defenders share the primary enemy's
respawn timer. The primary target sets rewards and quest credit.

Open **Guild** with **G**. Choose a unique name of 3–20 characters
starting with a letter. As keeper, invite heroes in your region from this
sheet. An invitation lasts one minute. Each hero can belong to one guild
of up to 24 heroes. The sheet shows members even when they are offline.
Leaving takes two presses. The longest-serving remaining member becomes
keeper. When the last member leaves, the name becomes available again.

The same sheet shows your standing with Sonnenhain and the Rangers.
Sonnenhain counts completed quests and the Rangers count victories. Each
faction awards a rank at 2, 5 and 10. Every rank saves 3% at NPC merchants,
up to 18% in total. Charisma and certain talents give a personal
discount on top of that. Some talents also increase the price merchants
pay for your items or spare cards. Prices round to whole gold, and the
purchase price covers the highest possible merchant resale price.
You keep your reputation when you change guilds.

Write a card or item name between square brackets, for example
`[Forest]` or `[Tauring]`. In the inventory, shop, trade or market, press
**Enter** and right-click a card or item to insert its name without using
it. Hover a recognized reference in the transcript to inspect it. These
links describe a catalogue entry and do not show ownership or stack size.

Choose **Whisper** on a profile to address one online hero, or select
**Zone**, **Party** or **Guild** in chat. Press **Enter** to write
and again to send. **Escape** dismisses the input and keeps the draft.
Scroll with the wheel or **Page Up** and **Page Down**. Use **Latest** to
follow new messages. Zone chat reaches
travellers in your region. Party and guild chat cross the gate. The **Log** tab
tracks personal events such as purchases, equipment changes and quest
rewards. Drag the top left grip to move chat and the upper right grip
to resize it. Placement, chat and log history last only for this visit.

### Expedition Commander

Each quick slot starts with 39 library cards and one fixed commander.
The green slot uses Thrun, the Last Troll, the white slot Loran of the
Third Path and the blue slot Vendilion Clique. The command zone, recast
tax, colour identity and commander damage apply. Each character uses
their own world life. Players with different deck sizes can travel and
fight together. Each house opponent matches the corresponding hero's size.

Open **C** to preview an upgrade for the current slot. Confirming adds
cards to that list and keeps all previous choices. Each step adds 12
spells and eight basic lands. Upgrades are optional and permanent per
slot. **B** lets you replace cards within the selected size. Each slot
can access its own campaign cards at these thresholds.

| Minimum level | Total including commander | Library | Campaign cards per colour |
| --- | ---: | ---: | ---: |
| 1 | 40 | 39 | 24 |
| 10 | 60 | 59 | 36 |
| 25 | 80 | 79 | 48 |
| 40 | 100 | 99 | 60 |

Basic lands are freely available. Other cards normally appear once.
At level 10 in a deck of at least 60 cards, Echo allows one additional
copy. Wearing Sun Seal or Eclipse allows another. At level 25 with 80+
cards and both effects, spend the two allowances on two different pairs
or a single triple. Each copy must be owned. Remove excess copies before
unequipping the ring or refunding a required talent. Inactive lists stay
saved and require the corresponding bonuses before activation.

For the trial, Heroic Intervention is banned. Questing Beast, Swords to
Plowshares, Counterspell and the commander stay singleton. Restrictions
apply to Adventure only. The 180 new campaign cards are personal unlocks.
The original 35 collection keys keep their existing shop and trade rules.
The realm and gateway both check legality. The [format module](../../crates/baylee-world-protocol/src/decks/expedition.rs)
owns the thresholds, card indices, bans, restrictions and copy allowances.

The first entry after upgrading archives the old constructed lists on
the hero and installs three playable Expedition starters. Archived decks
retain their copy reservations. There is no in-game archive browser yet.
An unresolved older battle settles against its original reservation first.

### Building your character

Open **Talents** with **C**. Your ancestry sets eight initial attributes
and their growth each level. The first four govern life, recovery, card
selection and resistance to defeat. The other four affect discovery,
personal loot, merchant prices and movement. A hero earns one talent point
per level gained and one freely assignable attribute point at every fifth
level. Level two costs 100 XP. Each next level costs 10 more, up to 50.

#### The talent tree

The six branches share a budget of 49 points at level 50. You can spend
one point per rank. Select any of the 74 nodes to trace its path through
the tree, then choose **Learn** or **Upgrade** to commit a point. Use the
wheel to zoom about the pointer, drag to pan and press the compass to
return to the full tree. Each school shortcut selects its root. The
inspector links directly to the prerequisites. The eye zooms to the
selection. **Attributes** and **Traditions** have separate tabs.

Learn a first rank in every connected prerequisite to open the next
node. Character level determines the point budget. Every node,
including masteries and sockets, opens by path alone. Hover to check
the current rank, the next effect and the cost of missing prerequisites.
Use **Learnable**, **Learned**, **Focus** or **Runes** to narrow the
selection. **Build** shows spending per school, combined effects after
caps and the current deck's opening choices.

Use **Plan a build** to try a level 50 character with the same gear, deck
lists and learned ranks. In this preview, the path button learns all
missing prerequisites and the selected talent together. Its number is
the total point cost. It never partly buys a path that does not fit.
Compare the rune and focus setups across decks, or reset the preview to
try a different route. The planner uses a private copy and issues no
realm requests. Closing it discards the plan.

* Each of the six bridges needs one rank in each of two neighbouring
  paths. A bridge does not replace either prerequisite.
* The outer mastery of a school requires both of its arms.
  Choose at most two masteries per hero. Each one adds a passive benefit
  and reduces the cost of one opening effect by one focus, in every deck.
  Eligible card lists still apply.
* Each school offers a rune socket after its root. Learning
  the socket costs one point. The seven reusable runes are available to
  every hero. They are deck choices with no inventory or gold cost.
  Each deck can use up to three runes in learned sockets.
  A rune can appear only once on that deck. Select an occupied socket
  to replace or remove its rune. A match with its school grants resonance.

| School | Mastery | Discounted effect | Rune | Base → matching socket |
| --- | --- | --- | --- | --- |
| Mysticism | Archmage | Signature spell | Prism | +3% → +5% extra card chance |
| Survival | Immortality | Second chance | Heart | +0.2 → +0.4 life per victory |
| Summoning | Beast lord | Soul bond | Fang | +4% → +7% victory gold |
| Fate | Destiny | Expanded mind | Star | +4% → +7% experience |
| Trade | Guildmaster | Treasure keeper | Crown | +3% → +5% sale value |
| Exploration | Trailblazer | Loyal companion | Feather | +2% → +3% speed |

Ember adds 3% loot quality and 3% surplus healing in any socket. These
contributions precede caps. For example, a hero already at the movement
cap gains no additional speed from Feather.

For a reliable opener, combine Archmage and Immortality.
Signature spell and Second chance then fit together in five focus.
For a different deck on the same hero, assign Heart in Survival
and Star in Fate to recover wounds while earning more experience.
Alternatively, Beast lord lets a hero combine Soul bond and
Provisions within six focus.

Learn passive bonuses once for the whole hero. Opening advantages such as
a free mulligan, a guaranteed card or a permanent already in play require
focus on the selected deck. Each deck has six focus.
Use the numbered deck buttons to edit each loadout.
Selected cards must be eligible copies in that deck. Removing a required
copy in the deck builder clears the affected selection.

In town you can refund one rank at a time. First remove any dependent
talents or runes and check that all three focus budgets still fit.
Resetting talents also clears all three decks' focus and rune choices.
Changing a build never restores life. At level 15 you can adopt another playable
ancestry's tradition in town. Only one is active at a time. Your original
growth curve remains the same.

The world editor compares the seven ancestries at a chosen level and
shows each talent's requirements, mastery discounts and rune effects.
In an enemy's loot settings, you can override
its level, base XP, risk, initial life and opening advantage. Clear a field
to restore its default.
For changes to the common rules see
[`baylee-world-protocol::rpg`](../../crates/baylee-world-protocol/src/rpg/).
Keep save indices stable when adding attributes or talents.

### Life between encounters

Each hero starts at full life, usually around five points. Your current
life carries over to the next table. In town, use **Rest** under **Talents**
to restore all life for free. You can use the town portal to rest and
return to your exact departure point.

* **Victory.** Keep your ending life up to your entry value, with a minimum
  of one even if your team won after you were eliminated. Recover one point
  plus a tenth per point of Constitution. Surplus life above entry adds
  20% of that surplus to recovery, up to one more point. Talents and
  amulets can improve conversion. The mythic amulet raises the limit to two.
  Fractions carry over in tenths until you reach full life. A narrow win
  always leaves you at least as healthy as a defeat would have.
* **Defeat.** Lose the displayed risk from your entry life, even if you
  conceded or lost with life remaining. You gain no regeneration. At zero,
  return to the current region's spawn point at full life. Lose 5% of
  carried gold, rounded down, and clear the return portal.
* **Draw.** Keep the ending amount between one and your entry life.
  Technical interruptions preserve your original life. Neither grants
  recovery.

### Experience from battles and quests

Hover over an enemy to see its level, the XP you can earn by surviving a
victory and the life you risk on defeat.
These values include your bonuses,
protection and remaining XP capacity. The defaults depend on difficulty.

| Difficulty | Level | Base XP | Base risk |
| --- | ---: | ---: | ---: |
| Novice | 1 | 45 | 1 life |
| Sharp | 5 | 80 | 2 life |
| Expert | 10 | 150 | 3 life |

The realm compares each hero's level at entry with the enemy's level,
including in dungeons. Each level below the enemy adds 10% XP up to a
50% bonus. Each level above the enemy removes one eighth of the award.
At eight or more levels above the enemy you earn zero combat XP.

If you are eliminated but your party wins, you earn 20% of your own award.
This includes losses with life remaining. The engine records elimination
separately because some cards let you stay in play at zero life. The realm
applies all multipliers before rounding once to the nearest whole XP,
with a minimum of one for a positive award and a ceiling of level 50.
Defeats, draws and interrupted battles grant no XP.

Each completed quest grants 50 base XP regardless of level difference.
The first turn-in also grants half your innate Charisma in gold, rounded
down. Combat gold bonuses round to the nearest whole unit.

### Collecting loot

Gold goes straight to each winner, including the bonus from any gear
they wore into battle. Look for glowing rings near the defeated enemy.
Only your hero sees these rewards. Hover over a floating item or card to
inspect it. Click once to approach and pick it up. Gear and materials go
into the bag. Cards join your Adventure collection and can be used in any
of your three deck slots. The **Log** shows what you collected.

Each enemy can leave its listed equipment if you have no copy on you or
waiting on the ground. A separate roll can add more gear or a material
to sell. Stronger opponents have better odds of rare finds. Luck can
improve the quality of that bonus drop. Intelligence and some talents can
give a chance to find an extra card. Every card comes
from the deck of the opponent seated against you. The realm skips basic
lands and favours cards you have fewer than four copies of. Once you
have a full playset of each eligible card, you can still find spare copies
to sell. These pickups are independent of signature upgrades and the
rewards for your first three victories.

A full bag leaves the item where you found it. Return after making space,
even if you have left the area or signed out. A hero can have **24 unclaimed
drops across all regions**. At that limit, new equipment and materials pay
their base resale value immediately and new cards stop dropping until you
collect something. Existing drops stay yours when the enemy returns.

## Who owns what

```mermaid
flowchart TD
    accDescr: The desktop client, zone workers and realm coordinator all connect to the gateway. The coordinator stores progress in PostgreSQL. A game engine connects for a duel.
    C(Client) --> G(Gateway)
    W(Zone workers) --> G
    R(Coordinator) --> G
    R --> P[(PostgreSQL)]
    G -.->|Via agent| E{{Duel engine}}
```

The duel engine connects back to the gateway. All three world connections originate at their endpoints and terminate at
the gateway. The coordinator and workers need no inbound public port or
fixed public IP. Only the gateway needs a reachable address and TLS.
See the [versioned routes](../protocol/adventure.md#adventure-relay) and
[environment](../dev/environment.md#adventure-coordinator-and-workers).

* **Gateway.** Authenticates each role, binds commands to a live session
  and forwards bounded messages. Maps the identity to a realm pseudonym.
  It launches ordinary games with private seats and returns the recorded
  result. It never simulates movement, awards gold or decides a winner.
* **Coordinator.** One writer serializes membership, transfer, inventory,
  party and quest decisions. A public actor carries a character ID and
  appearance. Only the owner sees their inventory and progress. Workers
  see just simulation inputs. A reconnect replaces the previous session.
* **Workers.** Run the deterministic 10 Hz movement and patrol logic in
  `baylee-world-engine`. The coordinator assigns whole zones by available
  capacity. A second host can take the forest, additional hosts can wait
  on standby. Each zone accepts frames from one connection and assignment
  generation. Heartbeats renew an eight-second lease every two seconds.
* **Client.** The [desktop integration](../client.md) owns input, movement
  interpolation, the world view, sound and the existing duel UI.
  The server supplies a curated snapshot and movement deltas. Only local
  asset identifiers are resolved. See the [art register](../../art/baylee/world/README.md).
* **Content.** Cargo combines the [original and eastern regions](../../crates/baylee-world-engine/content/)
  into a version 4 binary `.bayworld` package. The package
  holds twelve regions, 255 inhabitants, 157 patrols, 27 merchants, modular
  props, enemy drops, bilingual dialogue and the existing 15 ordered quests.
  The original `sonnenhain.json` remains a stand-alone version 2 package.
  Use the embedded starter or export the whole world from the editor for
  all twelve regions. Existing v1–3 files retain their regions and bounds.
  Each character remembers the people they have met. The closing chapter
  adds a [personal three-step story](adventure-stories.md). Read
  the [authoring guide](../../crates/baylee-world-engine/README.md) to add
  encounters or quest steps. Keep the same pack digest on all hosts.

## Authoring worlds

The [world editor](../../web/world-editor/README.md) runs separately from
the game. Run `cargo run -p baylee-world-editor` and open
[the local editor](http://127.0.0.1:28796/). The default workspace saves
to `target/world-editor/sonnenhain.bayworld`. Keep an exported copy outside
the build directory. Use `--file` for a named project. Its validator uses
the same content loader as the workers and coordinator.

Open **Garderobe** to outfit a resident or select **Charakter bearbeiten**
on an NPC to start with body proportions. Height and fullness use the
same appearance fields as the hero creator. Both adjust the equipped
model and are neutral for existing characters. Choose a figure on the left,
try a full style and adjust individual pieces. Rotate the model or use a
head or chest close-up to check horns, armour and wings. The editor asks
the local Rust process for the same posed mesh used in the desktop
client. Each of the 27 choices has a different landscape. Expand
**Heimat** for a local story idea. This leaves the NPC's written history
unchanged. Switch between homeland and studio lighting, hide the helmet
for a better view of the face or try a different pose. These controls
affect only the preview. Compare with the original, then apply the changes
and save the project. Players can choose humans, catfolk, elves, dwarves, kitsune,
merfolk or vampires. NPCs also have earth elementals, plus
19 body plans and a separate wardrobe. Angels, demons, satyrs and dryads
share the extended face and hair catalogues. Other special heads keep
their own four variants. Cosmetic pieces do not add items
to the merchant, the loot table or a player's inventory.

**Gesicht** in the wardrobe and **Gesicht anpassen** during player creation
adjust twelve landmarks relative to the selected preset. The three groups
cover contour, eyes and brows, and nose and mouth. Adjustments stay with
the character when the hairstyle changes. Use the head view and rotate the
model to check its profile. The native editor restores its preceding zoom
when leaving the controls. The NPC editor also offers per-slider reset
and undo. Apparent age (18–80, default 30) controls facial contours,
wrinkles and greying. Whiskers, fangs and beards follow facial offsets.

Use `cargo run -p baylee-world-editor -- --check --file <project.bayworld>`
before deploying a pack. Set `BAYLEE_WORLD_CONTENT` to its absolute path
for all world services at startup. Saving a project leaves the current
realm alone. A running player can never edit its terrain or payouts.

The client, workers, gateway and coordinator must run world protocol 16
together. All three Adventure sockets use CBOR. Persistent characters,
claims and listings use versioned binary records. Legacy JSON records
remain readable and new writes use binary. Back up the realm before
upgrading. Older services cannot read the new records. Use the same exact
package on all hosts as JSON and binary encodings have different hashes.

## Transactions and failure modes

The [realm store](../../crates/baylee-realm-store/README.md) saves character
revisions in its own PostgreSQL database. The coordinator schedules movement
checkpoints every five seconds, with a bounded batch per tick. Position is
also saved with edits, on normal departure and before a reservation. Hard
failure can roll movement back to the last durable checkpoint. Party offers,
uncompleted walks, parties and invitations are transient. Auction House
listings and unclaimed proceeds survive a restart.

A trade binds a fresh offer ID to two sessions and the exact items and gold
for 60 seconds. Only the recipient can accept. An old answer cannot apply
to a new offer. The coordinator checks consent and availability, then the
store locks both rows in owner order and compares exact checkpoints. Only
loose copies can be given. A recipient can accept additional materials or
new gear. A reserved character, insufficient gold, a balance overflow or
insufficient bag space cancels the entire exchange. The store writes both
revisions in one transaction.

A challenge freezes one to four exact character snapshots and the enemy's
reward settings under a new encounter ID. The gateway correlates that ID
with one game with private seats. The realm sends
each hero's current life and active deck effects. Opponents default to
Novice with 5 life, Sharp with 8 or Expert with 13 according to tier.
The world pack can override enemy life and opening effects. Expert is the
strongest [house profile](../house-ai.md) that respects hidden information. The arena
reflects the region and each opponent carries its own NPC name.

The coordinator matches recorded ending life and eliminations to the
reserved seat order. The reservation freezes the enemy level and rewards.
It resolves [life and recovery](#life-between-encounters) before applying
experience, so a level gained during settlement cannot improve that fight's
recovery. Victory saves XP, gold, signature upgrades and
[ground drops](#collecting-loot) with the same revision.
The enemy disappears until its database-clock deadline. The Bellkeeper
awards 25 gold, unlocks the signature upgrade, leaves a crown for a hero
who needs one and returns after two minutes. Turn-in rewards are separate.
Defeat, draw and technical abort pay nothing. A client cannot submit a result.

After a lost acknowledgement the coordinator reads pending reservations
and asks the gateway about the same encounter. Settlement writes the whole
team and a receipt together, including for disconnected players. A missing
seat can be reclaimed through the normal lobby. An interrupted table with
no recoverable result after a gateway restart is void. An uncertain database
write tears down the coordinator link so recovery reads committed state
before accepting further commands.

Older characters without an RPG record load at level one and full life.
Existing gear, quests, cards and gold remain intact. The binary and legacy
JSON encoders omit default progression so historical receipt hashes still
match. An archived result without recorded seat life preserves each hero's
current life. Older results without elimination evidence retain the full
victory share. The coordinator rejects partial lists of seat values.

## Diagnose and exercise

* For local Central play, use a single `cargo dev stack up --central
  ../baylee-central --world` and the client it opens. The message
  `Adventure character selection confirmed through the Central session`
  verifies that the local administrator reached the creator or roster through
  the selected gateway. Use the account file printed by this running stack.
  Stopping the development stack removes its disposable account and database.
  A later full start creates a fresh account with a new password.
* No Adventure entry? Compare the address in the lobby's connection menu
  with the port of the stack you started. For a Central session, use
  **Switch gateway** and choose the matching **Adventure** address.
  Add it first if it is missing. Check `cargo dev stack status` with the
  same `--state-dir` as at startup, then the gateway's
  `/health` world readiness and connected worker count. Discovery needs
  an authenticated account and all loaded regions assigned. Check for a second
  coordinator, a missing role credential or a content digest mismatch.
* Enable `BAYLEE_REALM_LOG=debug` and `BAYLEE_WORLD_LOG=debug` before
  starting the stack. Compare lease generations and encounter IDs in the
  service logs under the chosen state directory. Keep session, seat and
  role credentials out of logs. For a separate host use the
  [worker runbook](../../crates/baylee-world-server/README.md).
* Against a disposable local guest stack, run
  `cargo run -p baylee-world-smoke -- --port 28766 --wait-for-failover`.
  Use the actual gateway port. At the prompt run
  `cargo dev stack fail-worker --slot 1` in another terminal. The test
  uses two guest accounts and checks private friends across reconnects,
  presence, movement, party state,
  shopping, private seats and a game result. It checks each seat's opening
  life, compares the table's ending life with world recovery, and verifies
  XP and gold after reconnect. A win lets the leader learn a talent that
  raises the life cap, then rest to fill it.
  Use `--players 3` for a solo request through a nonleader and `--players 4`
  for a merger of two pairs. With at least three players, `--duel` also
  checks the third guest's public spectator stream.
  Add `--market` for cancellation, an offline seller, buyouts and proceeds.
  Add `--ambush` to enter the Moss runner's sight as a group, verify a
  voluntary invitation, opt out as the allies, concede as the ambushed
  hero and regroup after resting. This requires a table and cannot be
  combined with `--exploration-only`.
  Add `--duel` to reject a stale invitation, decline the first challenge,
  accept a second one and verify that both characters return unchanged
  after a concession. Use `--duel --exploration-only` to skip the boss.
  Add `--guild` for invitations, reconnects and succession. Both work with
  two guests. Combine them with `--players 4 --trade --chat --dungeon` to
  check a gear swap, chat across the gate, the dungeon route and the
  actual asymmetric seat assignments. Use `--concede` to exercise a defeat,
  reject an attempt to rest in the forest and recover via the town portal.
  Use `--exploration-only` to skip the table.
  The [desktop check](../dev/e2e.md#a-guests-first-adventure) separately drives
  the actual client and takes screenshots.

## On the production server

The owner had Adventure set up on the official gateway with 0.4.0-beta.o1
(15.12.2026), so it can be seen before it is finished. One host runs it
all, beside the gateway:

* PostgreSQL holds the realm in its own database `baylee_realm`, owned by
  the role `baylee_realm`, reachable only over TLS (`hostssl`, the same
  rules as Tower's). The gateway's database stays separate.
* `/etc/baylee/gateway.env` sets `BAYLEE_REALM_TOKEN` and
  `BAYLEE_WORLD_TOKEN`, two independent random values; the same values
  stand in `/etc/baylee-world/realm.env` and `/etc/baylee-world/worker.env`
  (root `0600`), beside the loopback gateway origin and the realm's
  `DATABASE_URL`.
* `scripts/server/baylee-realm.service` runs the coordinator and
  `scripts/server/baylee-world@.service` the workers `@1` and `@2`, each
  under a dynamic user and with no inbound port. Their binaries
  (`baylee-realm`, `baylee-world-server`, `baylee-realm-erase`) live in
  `/opt/baylee-world/bin`. A `baylee-deploy` of 0.4.2 or later (so from the
  deploy of 0.4.3, the deployer being one deploy late, or earlier where it is
  installed by hand) brings them with every release where the `baylee-realm`
  unit is installed (built with the rest or from the release's server
  package), installs them right after the gateway switched and restarts the coordinator and the
  workers (`docs/release/deploy-hooks.md` §"Release packages"); the rebuild
  by hand is gone. A world that did not switch says why in the deploy's log
  and never stops the deploy.

Erasure is still the manual procedure in the
[realm store runbook](../../crates/baylee-realm-store/README.md#manual-erasure-for-opt-in-development):
a deleted account's characters stay in the realm until an operator runs it.

## Current limits

This is a trusted development installation. Workers share a role secret
and can influence movement. Admit only known operators. A host with room
for all twelve regions can take over a failed worker's zones at the last accepted
positions. If capacity runs out, that zone pauses. The coordinator,
gateway and database are still single points of availability. The
protocol caps each zone at 64 players. Capacity under load is unmeasured.
There is no federation between independent gateways or subdivision of
one crowded zone.

The map uses twelve fixed region identities with explicit handoffs. Terrain
themes and the original settlement are built into the renderer. The editor
can add modular props and geometry. New mesh types, arbitrary new regions,
instanced dungeons and direct card swaps require further development.
Use the Auction House for player-to-player card sales.
World text and recorded dialogue currently use German and English.
Account and guest erasure still need a separate
[operator procedure](../privacy.md#adventure-development-realm). Keep this
mode off on public deployments pending reliable deletion propagation,
operator provisioning and load testing.
