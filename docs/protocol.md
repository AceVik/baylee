# Protocol

Binary WebSocket protocol (protobuf, `baylee-protocol`, wasm-safe).
Schema: `crates/baylee-protocol/proto/baylee/v1/transport.proto`.

## Views as patches (view 90, protocol 42)

A seat is told its view whole once and then only what changed. Both ends work
from `baylee_view` (`crates/baylee-view/src/patch/`): a host keeps a
`ViewSender` per seat and whoever reads the seat a `ViewReader`, and above the
two everything goes on holding a whole `PlayerView`. `StateDelta.view_frame`
holds a `ViewFrame`:

```text
ViewFrame = Snapshot(view)
          | Patch { seat, base, seq, zones, hand, seats, fields, digest }
```

- **A patch is computed from the seat's finished view, and from nothing else.**
  `diff` takes two views and has no way to a game state, so what a `PlayerView`
  cannot represent no patch can carry, and hidden information needs no second
  check. A sender is one seat's. It refuses to patch across seats and goes whole,
  and a reader refuses a patch naming another seat.
- **Objects are the unit.** A new or changed object goes whole, a removed one by
  its id, per zone (`Zone`, one id may stand in two zones and say different things
  in each). A zone says its order only where taking the removed out and adding
  the new at the end does not leave it. A zone that holds an id twice goes whole.
- **The rest goes field by field** (`ViewField`), a seat line whole per seat that
  changed, and `target_objects` and `policy_acts` as a `ListEdit` (keep a slice,
  add what is new, keep the tail), which took them from 53 % of the bytes of a
  patch on hosted games to 5 % (`docs/perf-baseline.md`).
- **`seq` is `PlayerView::seq`.** `base` is the view a patch applies to and `seq`
  the view it leaves. Frames arrive in order on one socket, so a client no longer
  drops a view as not newer: every frame is applied, and a `base` that is not the
  `seq` held means a frame was lost.
- **`digest` is the fingerprint of the view a patch leaves** (`baylee_view::digest`,
  a walk of the view's `Serialize` in little-endian words, so every build reads
  the same). A reader checks it after applying. It detects a wrong patch and proves
  nothing against a host, which writes the view anyway.

**When a seat is sent a snapshot:** its first view; every view after
`Session::retell`, which a new socket gets (it holds nothing, and whatever went
to the chair while nobody sat there was dropped); `Session::snapshot`, which a
resync, a `ResumeGame` from a client that is behind and a lagging socket get.
A snapshot moves nothing in the game, and what it told is what the next patch
starts from.

**When a reader cannot place a frame** (a gap, an unknown id, a wrong digest,
bytes that do not read, a patch of another seat): it keeps the view it holds,
asks once with `ResumeGame { last_seq: 0 }`, having seen nothing being what gets a
whole view whatever the table thinks, and passes over what comes until the
snapshot does. A seat is answered four times at one `seq`; past that a
`ResumeGame` gets nothing until the game goes on, since a few bytes would
otherwise buy the whole view and log every time. The player sees a table that
catches up. The net's seat ends the
game instead: a view it never saw is recurrent history it cannot get back. A
refused answer is handed its question back as a patch, since a refusal loses no
frame.

**Spectators run the same way, on one stream.** The public view is built as a
`SpectatorView`, which has no field for a private hand, and goes out as the
`PlayerView` it draws from seat 0 (`SpectatorView::into_player_view`), so a
spectator is read by the same reader. One sender serves every watching socket.
A spectator arriving, or a socket falling behind, makes the gateway ask for
`spectator_snapshot`, and that whole view goes to all of them, so the next patch
is right for every socket. A spectator
whose own frame does not place has nobody to ask: it dials again, and a watching
socket opens with the whole table.

**What keeps whole views.** Records hold inputs and no view at all, and a tape
holds whole views as JSON: a reader jumps to any moment, and a moment stands on no
other (`Session::tell_views_whole`). No stored thing holds a patch.

**In binary (view 89, protocol 41).** Nothing in a game's frames is JSON:
`StateDelta.view_frame` and `.log`, `ChoiceRequest.pending`,
`GameStaticMsg.statics`, `PlayerActionMsg.action` and `SeatSettingMsg.setting` are
`postcard`, through `baylee_core::wire` and nothing else. It names no fields, so a
reader goes by position and a field cannot be left out, and the order of a type's
fields and variants is the wire: `wire_shape`, a frame's pinned bytes
(`patch/stream_tests.rs`) and `VIEW_VERSION` guard it as they guard a name. Both ends of a
socket are one build's, which the protocol check holds them to. JSON stays what it was, byte for
byte, for everything that is not a frame: tapes, records, tools, and the hashes
kept beside stored research data (`view_hash_fnv1a64`, `pending_sha256`, which are
of JSON). The wire types leave a default field out through `wire::left_out`, which
holds only while no frame is being written.

**The payload goes the same way (protocol 42).** `GameStaticMsg.statics` is the whole
`GameStatic`, on arrival, in a snapshot and when more than the print table moved. A
printing earned goes alone in `GameStaticMsg.more`, a `MorePrints` with `statics` empty:
the entries and how many printings the reader should hold before them. A `StaticSender`
per seat writes it from that seat's finished payload, as a `ViewSender` writes a patch, and
a `StaticReader` adds it: a count that does not match, an entry past the table or over one
it holds changes nothing and the reader asks for a whole view, once, which brings the whole
payload with it. Spectators are sent the whole payload each time, since they are one stream
and it was never what they cost. A replay's moments stay whole (`tell_views_whole`).

**The foreign bytes.** A guest's frames reach an engine unread and a host's reach
every client, so `wire::decode` and `apply` hold both to the same rules:

- No panic. A frame that does not read is an error, and on any refusal the view
  held stands. An action that does not read is dropped.
- No allocation on a claim. A string's length is checked against the bytes left,
  and a list grows as its elements arrive, whatever it says it holds.
  `crates/baylee-view/tests/hostile_frames.rs` and
  `crates/baylee-engine/tests/hostile_actions.rs` hold this to a counting allocator.
- No recursion. `postcard` keeps no count of depth, so what a client sends may not
  nest: `PayWindow` holds `PaymentStep`s, and a payment inside a payment has no way
  to be written. Written as a recursive type, the same 64 KiB frame aborted the
  process on a thread's default stack. `SeatSetting` and every other field of an
  action are flat, the deepest being `Arrange`, two lists down.
- No bytes left over.
- `apply` does work of `n log n` in what the view and the patch already hold.

`tests.rs` and `stream_tests.rs` beside the code prove the rest on damaged and
made-up patches, and `engine-runner/src/tests/hostile.rs` sends the frames through
the engine's own door.

## Playing the library top for life (view 91)

`Modifier::LookAtLibraryTop` is a private inspection permission, not a public
reveal. Only the entitled owner receives that current top in
`PlayerView::library_tops`; opponents and spectators do not, and a card newly
exposed during a cast remains withheld until the cast finishes. A temporary
look/play effect follows its duration and does not disappear merely because
its source left the battlefield.

`CastModeKind::LibraryTopLife { life, face, modes, kicked }` names Gwenom's
alternative cost for casting the current top of its controller's library. The
route's `life` is the prospective face's mana value, which does not change
when cost reductions alter the mana payment. `CastModeDesc::cost` is only the
remaining mana after additional costs, taxes and reductions; it may be zero.
Additional non-mana costs still apply. Lands instead use the ordinary land
drop and pay no life. Printed alternative costs and prototype are not combined
with this replacement, while face, modal and kicker choices retain their exact
meaning. A client plans the remaining mana for `Spend::cast(card, kind)` and
answers the later mode question by kind rather than by its old list position.

This adds an engine enum variant a reader of view 90 cannot decode, so view 91
is the compatibility refusal. `PROTOCOL_VERSION` does not move.

## Madness (view 90)

A face's `madness` cost is an alternative cost, not an ordinary cast permission
from exile. When its card is discarded, the discard event happens once and the
card's destination becomes exile (CR 702.35a). `GameEvent::MadnessExiled` records
the exact object incarnation; it adds no log line beside the discard and public
zone change.

The resulting ordinary, counterable triggered ability asks
`YesNoPrompt::Madness`. Yes starts the normal casting wizard from exile, with
`DecisionContext::alternative_cost = Madness`. Its `cast_mode` still describes
the spell's normal or modal route, so X, targets and additional costs retain
their ordinary meaning. No puts that same still-exiled incarnation into its
owner's graveyard (CR 702.35a); an older object or a card that changed zones
again cannot satisfy the fallback. Once cast, the spell follows the ordinary
stack and countering rules.

Both choices are engine variants a reader of view 89 cannot decode.
`PROTOCOL_VERSION` stays unchanged, and view 90 is the compatibility refusal.

## The order of triggers (view 86)

A player who controls several triggered abilities going on the stack at once
puts them there in any order (CR 603.3b). A table asks; training and evaluation
games do not (`HouseRules.order_triggers`, absent means off, and it is not
written while off). The question comes per controller, in APNAP order, before
any of that player's triggers asks a mode or a target (CR 603.3c, 603.3d).

**The question** is `Pending::Arrange` with `prompt: TriggerOrder` and one pile,
`ArrangePile { place: Stack, min: n, max: n, ordered: true }`. Its `cards` are
**no cards**: each is an `ObjectId::queued_trigger(place)`, a handle at the far
end of the arena's slots that names no object, is found by no lookup, and lasts
as long as the question. They are offered top of the stack first, in the order
the timestamps would give.

**The answer** is `PlayerAction::Arrange { piles: [[every handle once]] }`, read
like every other pile: **top to bottom. The first handle listed goes on the
stack last, is on top, and resolves first.** The last listed goes on the stack
first and resolves last. The offer sent back unchanged is the order a game
without the question plays, so it is what `timeout_answer`, the house AI and a
seat of the trained net answer; it is an answer a client can write on its
countdown button. Refusals are `Misarranged`.

**The rows** are `PlayerView.trigger_order`, one `OrderedTrigger` per handle in
the order offered, in the view of the seat that answers and nowhere else:

| Field | Says |
| --- | --- |
| `handle` | What the question offers and an answer names. |
| `item` | The `StackItem::Ability` it will be on the stack: `source`, `ability`, `text`, `rules`, `token`. |
| `name` | Its source's name, as this seat may read it. |
| `twin` | Rows with one number need no order between them. |
| `about_object`, `about_name` | The object its event was about, while this seat can see it. |
| `about_player` | Who controlled that object, else the player its event was about. |
| `amount` | The amount its event carried ("that much"). |
| `asks_targets`, `modal` | Whether a target or a mode is chosen as it goes on the stack. |

- **What to remember a player's preference under** is `item.ability` (the card
  and its index, the handle a standing answer is filed under, the printed card's
  for a copy), else `item.token` (registry token and index). Both hold across
  games and printings. A keyword's trigger is `ability` with index
  `AbilityRef::SYNTHETIC`, so two keywords of one card share a key; a rule's own
  trigger (`source` is `NO_SOURCE`) has neither. `handle` and `source` hold for
  one question and one game.
- **What it does** is the sentence `item.text` and `item.rules` place
  (`docs/client.md` §"Which ability is on the stack"), and the compiled ability
  `item.ability` names, which a client has locally.
- **Interchangeable rows.** A question is asked only when two rows differ. Two
  rows share `twin` when they do the same thing about the same thing and swapping
  them leaves a game nobody could tell apart: two of one Dingus Egg's triggers
  about one player's lands, or the same of two Eggs alike in every way. A client
  may draw them as one row with a count, as long as its answer lists every handle.
- **Hidden information.** A question goes to the triggers' controller, and only
  the asked seat has rows. What a trigger is about is told only while that seat
  can see it: an object gone to a library or another hand is left out, and
  `about_player` is all that remains. Two sources count as the same only where
  every player can read them.
- **Leaving.** The asked player leaving takes their triggers with them
  (CR 800.4d) and the next player is asked. Another player leaving leaves the
  question and its handles as they were.

Automation does not answer it: a priority hold and a standing answer are about
priority and yes-or-no questions. `PROTOCOL_VERSION` does not move, as it did not
for views 84 and 85: the question rides as JSON in the envelope, and view 86 is
the refusal.

## Whose library a question is about (no wire change)

`Pending::Arrange` names no library, and neither does `ChooseCards` with
`SearchLibrary`, `PutBackOnTop` or `PutOnBottom`; the library may be another
player's (Architects of Will aimed at an opponent, Jace, the Mind Sculptor's
+2, Bribery). The cards say whose it is: a card goes only into its owner's
library or graveyard (CR 400.3), so a library pile goes into the library of
the cards' owner, and a search's options, or the searched library the asked
seat is shown, are that library's owner's. A reader takes the owner from the
objects it is already shown (`looking_at`, a zone, a hand:
`baylee_client_core::decision::cards_owner`) and says "your" only when that is
the deciding seat; the desktop client (`Interaction::prompt_in`) and the
language-model narrator (`Table::whose_cards`) both do. The owner is nothing
the seat was not already shown, so nothing was added to the question or the
view: the frame, `VIEW_VERSION`, `PROTOCOL_VERSION` and `snapshot_hash` are as
they were.

## Permanents kept from untapping (view 115)

`PublicObject.does_not_untap` says that an effect keeps a battlefield
permanent from untapping during its controller's next untap step (CR 502.3):
Ojutai, Soul of Winter's trigger, Frost Breath, an exert (CR 701.43a), a
Paralyze. The gamehost fills it from the untap step's own reading
(`baylee_engine::effects::keeps_tapped`), asked for the permanent's
controller, so a "your next untap step" that another player's ability set
stops holding while someone else controls the permanent. A stun counter is
not this flag; it stays in `counters` (CR 122.1d). The flag is public, the
same for every seat and for spectators, and absent off the battlefield and
while phased out.

On a positional frame it is one more field, which moves `VIEW_VERSION` to
115. `PROTOCOL_VERSION` stays 70: a Tower worker's hello must match it
(`engine/tower.rs`), and the frozen version-113 layout those workers send
has no such field. A reader that recognises that layout
(`seats::with_legacy_mana`) neither reads, writes nor hashes the field
there, so it reads as `false` (`patch/stream_tests.rs`). A gateway and a
client on either side of this version do not read each other's frames, as
for every view bump; the client's gateway list warns about it.

## Shared turns (view 117)

Player and spectator views carry an optional `active_partner` player id.
In Two-Headed Giant, `active` identifies the team captain and the partner
is active too. A patch sends `ViewField::ActivePartner` when this changes.
An absent partner keeps the ordinary single active player. The frozen
view 113 representation stays unchanged.

## Experience counters (view 118)

Every seat in a player or spectator view carries `experience`, the number of
experience counters that player has (CR 122.1), beside `poison`, `energy` and
`rad`. The number is public and the same for everybody. On a positional frame
it is one more field after `rad`, which moves `VIEW_VERSION` to 118;
`PROTOCOL_VERSION` stays 70. The frozen version-113 layout of a Tower worker
has no such field: a reader that recognises that layout
(`seats::with_legacy_mana`) neither reads nor writes it, and it reads as zero.

## The Ring and completed dungeons (view 118)

Three more public fields stand on every seat of a player and a spectator
view, the same for everybody:

- `ring_temptations`: how often the Ring tempted that player this game (CR
  701.54), uncapped. How many of the Ring's four abilities are in force is
  `SeatView::ring_level`, at most four; their words are
  `baylee_core::ring::ABILITIES`.
- `ring_bearer`: the creature that player chose, absent while they have none.
  It is a designation and no characteristic, so it stands on the seat and not
  on the object; `PlayerView::seat_of_ring_bearer` answers from the creature.
- `dungeons_completed`: how many dungeons that player completed (CR 309.7).
  The engine keeps the count and not which ones. The dungeon a player is in is
  an object of the command zone whose name also says its room
  (`Dungeon::from_public_name`).

The log says each temptation: `LogEvent::RingTempted` with the player, the
bearer they chose if they have a creature, and the count. The engine always
recorded the event, so no hash and no rules revision changes.

The version-113 layout has none of the three fields, by the same gate as
`experience`; they read as zero and none there, and no worker that writes it
writes the line.

## The marks of a permanent (view 118)

`PublicObject.marks` says which marks a permanent carries: monstrous (CR
701.37b), renowned (CR 702.112b), saddled (CR 702.171b), solved (CR 720.3b),
harnessed (CR 701.64b) and goaded (CR 701.15b). None of them is a
characteristic, a counter or a status, and nothing else in a view tells them: a
player could not see that The Soul Stone was harnessed, and paid for it again.
They are public, the same for every seat and for spectators, and none is told
off the battlefield or while the permanent is phased out. Suspected and the
Ring-bearer have fields of their own. One mark is of a card in exile and of no
permanent: returning, where a delayed ability still to come puts it back onto
the battlefield under its owner's control (CR 603.7). A commander's owner is
asked about the command zone meanwhile, and moving it there ends the return.
Goaded says that somebody goaded the creature, or that a permanent says so
(Bloodthirsty Blade), and not who: it is an effect in the engine and ends with
it. Both are told from rules revision 7 (`COMPAT(rules_revision 7)`): the
view of a game below it stays what it was, because the trained AI's observation
hashes are counted over the whole view.

On the wire it is one number, a bit for each mark: monstrous 1, renowned 2,
saddled 4, solved 8, harnessed 16, goaded 32, returning 64. A mark added later
is a new bit at the end and moves no layout. A bit a reader does not know names
nothing there and tells no two permanents apart, neither compared nor in a pile;
the reader keeps it, because a patch is checked against the whole view the
sender counted. JSON leaves the field out where no bit is set, and the
version-113 layout never has it, by the gate of `experience`. The seats'
narrator names the marks on the board line, and the house AI reads them from
generation 38 on (`docs/house-ai.md`), goaded from generation 39, where it also
leaves a returning commander in exile. The trained AI's encoder 7 parts a group
of permanents by them from rules revision 6 on, by goaded and returning from
revision 7, so a record from before converts as it did.

## The planar die and a planeswalk (views 119 and 121)

A table that plays [Planechase](planechase.md) tells two lines more, both public:
`LogEvent::PlanarDieRolled` names the player and the face (blank, chaos or
planeswalk; a planar roll has no number, CR 901.9d), and `LogEvent::Planeswalked`
the plane that is up now, with `first` for the one a game starts on, where
nobody planeswalked (CR 901.5). A seat that may roll finds the roll among its
offers, `GrantedActionKind::RollPlanarDie`, with its price as that offer's cost.

The plane is an object of type Plane in the planar controller's `command`
list, for seats and watchers alike. From view 121, `Planeswalked.remaining`
gives the public count of face-down planes. A late watcher and a replay
seek read the last such entry. The deck's order stays with the engine.

## Colorless mana pays generic costs first (view 116)

Where the engine chooses which floating units pay a cost, it pays the colored
and colorless symbols with their own mana and the generic rest white, blue,
black, red, green and colorless last. A table and a ranked duel instead spend
colorless mana on the generic rest first (`HouseRules.colorless_pays_generic_first`,
on in `HouseRules::new_table` and `HouseRules::ranked`, from 06.12.2026,
report 01a23ea4): Energy Refractor's `{2}` out of Sol Ring's `{C}{C}` and a
Forest's `{G}` takes the colorless and leaves the green. Only while colorless
mana pays no colored symbol; under a permission that lets it (Mycosynth
Lattice) it is the one mana that pays everything, and the old order keeps it.
The rule is absent and off in `HouseRules::default` and `for_a_table`, so
training and evaluation games, certified challenge packages and the Tower pay
as before, and a record without the field replays its payments unit for unit.
A ranked duel bound before the change keeps the rules it began with
(`HouseRules::is_ranked`). The rule is folded into the engine's continuation
hash only when on.

`ManaPoolView.colorless_first` tells every seat which order its pool is
spent in, so a planner that walks a paid mana ability through the pool
(`baylee_client_core::manaplan::after_step`, the client's and the language-model
seat's) spends it as the engine will. The flag moves `VIEW_VERSION` to 116.
`PROTOCOL_VERSION` stays 70, and the frozen version-113 layout leaves the
field out and reads it as `false`, exactly as for `does_not_untap` above.

## Rules revision

`HouseRules.rules_revision` names the rules a game plays by
(`baylee_core::preset::RULES_REVISION`, 1 from 07.12.2026, 2 from 15.12.2026,
3 from 17.12.2026, 4 from 18.12.2026, 5 from 19.12.2026, 6 from 20.12.2026,
7 from 24.12.2026, 8 from 29.12.2026, 9 from 30.12.2026).
A rule or card fix that changes play is written for a revision, and a game
below it plays as
before, so a record replays exactly, every engine hash included (owner,
07.12.2026: the trained AI learns from those records). Absent and never
written as 0, it reads 0 on every record from before it. A new table and a
ranked duel play the current revision (`HouseRules::new_table`, `ranked`, the
gamehost's table setup); `HouseRules::default` and `for_a_table` keep 0, so
training, evaluation, challenge packages and the Tower play as before, and a
build that does not know a revision is never named as playing by it.
`is_ranked` admits a ranked duel bound under any revision up to this build's.
The engine reads every card through `RevisedLookup`: a card whose fix is
written for a later revision is the old definition there
(`crates/cards/src/legacy/`, docs/cards.md §"A fix that changes how a card
plays"). Revision 1 holds Nurturing Pixie's counter on the Pixie, Opposition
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
(report 01a2357a): see §"The two miracle questions" below.
From Codex's paper branches (ported 09.12.2026) revision 1 also chooses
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
Revision 2 asks a rebounding card's owner at their upkeep whether to cast it
(CR 702.88a, `YesNoPrompt::CastWithoutPaying`, report 01a27b0ee69b), and a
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
From revision 7 the same holds for every offer to cast "a spell" out of a hand,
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
Also from revision 6 finished cards play words they had left out; their lists
are in `docs/set-progress.md`, 23.12.2026, and the old definitions in
`crates/cards/src/legacy`:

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

Revision 7 plays eight cards as printed. Aggressive Sabotage targets any player,
its caster too, and the Treasures of Covetous Elegy enter tapped. Below it only
an opponent could be targeted, and the Treasures entered untapped. Where each
player chooses what they keep of their own and the rest is sacrificed or
destroyed, that happens at once after the last choice (CR 101.4): Covetous Elegy,
Divine Reckoning, Keldon Firebombers, Limited Resources, Planetary Annihilation,
Razia's Purification and Single Combat. Below it one player's rest went before the
next player was asked. All eight keep their old definitions in
`crates/cards/src/legacy`, and no question is new.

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

In revision 9 a trigger puts counters on “that creature” or doubles
its counters only if it is still the same object (CR 400.7). Below 9
a creature that left and returned could get the old trigger's counters
too. Skyclave Apparition counts only cards still in exile with that
incarnation's linked ability when the leave trigger resolves. Each
distinct owner creates one Illusion. X is the sum of the mana values
across all owners (CR 607.2a, 607.3). Below 9 only the first card linked
by the source's arena id counted, even across a blink.

Every branch that keeps the old behaviour for a game below a revision, or for
a table with a compatibility switch off (`colorless_pays_generic_first`,
`stack_hold_tracks_objects`), carries a comment starting
`COMPAT(rules_revision N)` or `COMPAT(<switch>)` that says what it keeps
(owner, 08.12.2026; in a doc comment the marker stands in backticks, for
Clippy's `doc_markdown`), so `rg 'COMPAT\('` lists every one, and they can go
together once the records below that revision are retired. A revision that
has not shipped yet (8 and 9 until the next release, 1 shipped with 0.4.0, 2 with
0.4.1, 3 with 0.4.2, 4 with 0.4.3, 5 and 6 with 0.5.0, 7 with 0.5.1) may still
take further fixes; one that has shipped is closed, and a later fix is written
for the next.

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
`VIEW_VERSION` 116, which no release has shipped yet. `PROTOCOL_VERSION`
stays 70, and a Tower worker (layout 113) never meets the question, because
the Tower plays revision 0.

## Class levels (protocol 65, view 108)

`PublicObject.class_level` names a battlefield permanent's Class designation
(CR 717). It includes level 1 for a face-up Class. A higher level is visible
through changes of type or face. The field is absent outside the battlefield.
Actual level counters remain in `counters`. `LogEvent::ClassLevel` reports the
change while the same permanent remains on the battlefield, using a blank
object name where the permanent was or is face down.

## Optional spell costs and counter-kind choices (protocol 69, view 112)

`baylee_view::CounterKind` appends the remaining eight CR 122.1b keyword
counters (`FirstStrike`, `DoubleStrike`, `Haste`, `Hexproof`, `Menace`,
`Reach`, `Trample`, `Vigilance`), moving `VIEW_VERSION` to 112.
`CastModeKind::OptionalCost` names a non-kicker optional additional spell cost
(CR 118.8b), `ChoicePrompt::CollectEvidence { mana_value }` heads a collect
evidence graveyard selection (CR 701.59a), and
`ChoicePrompt::BeholdOrPay { mana }` offers a matching permanent or hand card
for a behold cost and names the additional mana paid for an empty answer
when the minimum is zero (CR 701.60a).
`Pending::ChooseCounterKind { player, choices }` /
`PlayerAction::ChooseCounterKind(CounterKind)` ask and answer a choice among
offered counter kinds on resolution, moving `PROTOCOL_VERSION` to 69.

`YesNoPrompt::SearchLibrary` asks whether to search the library when the
same effect offers a graveyard search. After accepting, the seat can choose a
card from either zone using `ChoicePrompt::SearchLibraryOrGraveyard`. Only
the searching seat receives the inspected library cards. Accepting
shuffles the library even if the seat takes a graveyard card or no card.
Declining searches only the public graveyard and requires a matching card
when there is one.

## Composed ability origins (compatible addition)

`PublicObject.ability_sources` maps runtime indices in composed ability lists
to their public printed clause or registry token, including a `copy_modifier`
index for an ability quoted by a copy exception. Machine God's Effigy copying
Thrun has a blue-mana ability at runtime index 2; that ability comes from
Effigy's copy clause, not a nonexistent third printed ability on Thrun.
Copies of copies retain that original provenance. On an ability on the stack,
only its captured selected entry is included. Ordinary printed lists omit the
field; missing fields decode as an empty list. Existing readers ignore it.

The projection uses the visible object's captured rules, never a hidden donor
lookup. Unknown and face-down objects expose no composed origins. Board grouping
includes the origins so copies with different acquired text do not collapse.
This does not grant permission to activate: the current legal offer remains
authoritative. Training catalogs name the exact quoted ability separately and
must be refreshed/replayed when their semantic-reference digest changes.

## Mana spending permissions (compatible view-45 addition)

`ManaPoolView.spending` carries each seat's current `ManaSpending` permissions.
The six entries follow WUBRGC order; each is a bitmask of requirement types
that the actual mana type may pay. Ordinary spending is `[1,2,4,8,16,32]`;
Sunglasses of Urza gives its controller `[9,2,4,8,16,32]`. The pool counts
continue to name actual mana, so a white unit remains in `white`.

This keeps view 45 and the transport protocol unchanged. New readers default
an absent field to ordinary spending; old readers ignore the added field.
Ignoring this permission only undercounts affordable auto-taps. It cannot
produce an underfunded payment plan: the old client can still tap mana manually
and cast from the engine's authoritative `legal.castable` list. This differs
from ignoring Gloom's cost increase, which overestimates affordability and can
tap sources for an insufficient payment. The view shape fingerprint includes
the new field and samples of exact, any-color and directed spending.

## Chosen opponent (compatible view-44 addition)

`PublicObject.chosen_opponent` identifies the seat chosen as a permanent entered
(Black Vise). This is public information, distinct from a spell's targets.
Absent fields decode as `None`; old clients ignore the added field. Updated
clients keep different choices in separate board groups and show the seat name.

## Chosen colour, announced X, flashback and the table's seed (compatible view-90 additions)

`PublicObject.chosen_color` is the colour publicly chosen for a permanent or
spell as it entered or was cast; a face-down permanent's is shown only to
those who may know the card. `PublicObject.chosen_x` is the X announced for a
spell or ability on the stack (CR 601.2b).
`ObjectStatus::FLASHBACK` (128) marks a spell cast by flashback.
`SpectatorView.target_objects` names what the stack targets, hidden as a
player's view hides it. `GameStatic.table_seed` is the cosmetic seed every
seat, spectator and replay of a game draws the table's surface from: a
one-way digest of the game, from which the game's seed cannot be recovered.
All are additive, defaulted and omitted at their default, so 90 still names
the shape; an old payload's `table_seed` reads 0 and the client falls back to
the game's id.

## Private hand inspection (protocol 9)

`ChoicePrompt::LookAtHand` suspends resolution until the inspecting player sends
`ChooseObjects` with an empty list. Both selection bounds are zero. Only that
seat receives the cards through `PlayerView.looking_at`; acknowledgement removes
them, and no public reveal event is sent. This new serialized enum case requires
protocol 9, so gateway, engine, agent and clients must be updated together.

## Mana costs as notation (protocol 8, view 43)

Every `ManaCost` on the wire, in a `Pending` (a cast option's price, the
replicate question) and in a view (`PublicObject.flashback`,
`PlayerView.owed`), is its notation: `"{2}{U}{U}"`, `""` for no cost. It was
the engine's own sixteen-slot list, which a replicated cost overflowed; a
cost now holds any number of symbols, so the list could not carry it.
Reading refuses text that is no cost (`ManaCost::try_parse`). Protocol 8 and
view 43 refuse the older shape; deploy the engine, gateway, agent and
clients together.

## Token abilities on the stack

`StackItem::Ability.token` is an optional, default-absent `TokenAbility`
containing the stable token registry id and its ability index. Captured with
the rules before costs are paid, it survives sacrifice and copied abilities.
It does not make the stack object a token: `PublicObject.token` stays absent
on that ability. Clients use this provenance for the existing token image key
and verified token sentence. Older clients ignore the additive field.

## Unpaid activation hints

`LegalActions.unpaid_abilities` is an optional, default-empty list of
`(ObjectId, ability_index, ManaCost)` tuples. These are planning hints whose
remaining missing cost is mana, filtered through the same activation locks
as ordinary offers. They never authorize an `ActivateAbility` action:
only membership in `LegalActions.abilities` does. A client may plan mana
activations, confirm them with the player and recheck the actual offer after
making mana. Older clients ignore this additive field and retain manual
payment. The cost uses the existing protocol-8 notation.

`LegalActions.unpaid_foretell` is the same kind of hint for foretell's {2}
(CR 702.143a): an optional, default-empty list of hand cards that would be
in `foretellable` once {2} is floating, offered only while the seat has a
mana ability to activate (CR 605.3a). It never authorizes
`PlayerAction::Foretell`: only membership in `foretellable` does, so a client
makes the mana first. Older clients ignore it.

## Ward life payments (protocol 7)

`Pending::YesNo` can carry `PayLife { amount }`. The client displays the
resolved life cost and sends the ordinary `PlayerAction::YesNo` answer.
It must not automatically answer this optional payment. Protocol 7 refuses
older clients, which cannot decode this enum; deploy the engine, gateway,
agent and clients together in the next release. No view fields changed.

## LAN party (no gateway)

People on one network play without a gateway. Its messages are not this
protocol's: `docs/lan-party.md` is normative for them and
`crates/baylee-party-wire` holds the types. What is the same is a seat: a table
of a LAN party speaks to a seated client in the `Envelope`s of a gateway's seat
socket, views and questions included, and holds it to the same frame limits
(`baylee_protocol::seatrate`). A change of those messages reaches it by itself.
The releases of host and guest must be the same (`Versions`).

## Is it up? (`GET /health`)

Unauthenticated, and it has to be: a monitor that needs a token is a monitor
nobody wires up. There is nothing in the answer to protect — no token, no
account name, no store path, no configured URL — and the e2e suite asserts
that by *value*, not by field name, so a field added later cannot smuggle a
secret back in under another spelling.

```json
{
  "ok": true,
  "database": true,
  "catalog": { "state": "ready", "cards": true, "projection": true },
  "agents": { "connected": 1, "games": 2 },
  "admission": "open",
  "maintenance": null,
  "games": { "players_online": 3, "running": 2, "local_running": 2, "kept": 2, "bridged": 0, "engine_revisions": ["257eed7a28df650934f50d4ff2557933d25ad713"], "waiting": 0, "seats_awaiting_engine": 0 },
  "version": "0.1.0+build.1057 (257eed7a28)",
  "commit": "257eed7a28df650934f50d4ff2557933d25ad713",
  "built_at": "2026-09-19T15:58:27Z",
  "dirty": false
}
```

`games.kept` counts the running games a restart of the gateway brings back
(`keep::resumable`: kept in its database, their engine attached or awaited),
`games.bridged` those with a chair a seat bridge or a hosted model sits
in, and `games.engine_revisions` names the source revisions of the engine builds
the running games play on, sorted: a deploy that keeps games
(`docs/deploy-hooks.md`) goes on while every running game is kept and none
is bridged, and keeps those builds installed.

**The status code carries exactly one question: the database.** `200` when
`ping` succeeds, `503` when it does not, and nothing else moves it.
`DATABASE_URL` is required, so a gateway whose database has gone away keeps
its port open and its log quiet while answering every route that matters with
a 503 — that is the one state this process cannot work around, and the one
this route exists for. Measured against a live gateway with Postgres paused:
`200`, `503`, `200` again on unpause.

Everything else is a field and never a code. **A gateway with no agent
connected is not unhealthy** — it hosts no games (`POST /lobby/games` answers
`503`, see *The gateway runs no rules*) and is otherwise correct, which is a
legitimate thing to be running and is what the e2e suite spawns three dozen
of. So `agents.connected: 0` is reported rather than escalated.

An Adventure-enabled gateway also reports `"world":{"online":true,"workers":2}`.
The count measures attached simulation sockets. Only the realm can declare
that it has accepted enough workers to open for play. A missing or recovering
realm leaves the health status code unchanged.

`catalog.state` is four values because they want four different things done
about them, and collapsing them to a bit hides the third:

| state | what it means | what to do |
| --- | --- | --- |
| `off` | the catalog's own schema could not be applied — most often a `unaccent` extension the role may not create | fix the grant; games still run |
| `empty` | reachable, nobody has ingested | `baylee-catalog ingest` |
| `projection_missing` | a full `cards` beside an empty `card_search` — **answers every search with nothing and errors at nobody** | `baylee-catalog project` |
| `ready` | both present | nothing |

Every probe is bounded at two seconds, because a health route that hangs is
worse than one that says "down": a monitor blocked on a socket reports
nothing, and nothing is indistinguishable from not-yet-scraped. The catalog
half is two `EXISTS` rather than `count(*)` — 0.61 ms against 7.47 ms on an
118 609-printing catalog, and only the count grows with the table.

`maintenance` is the one an administrator planned, `{"begins", "ends"}`, or `null`
(§"More of the administration from the client"); no deploy reads it.

`admission` says whether a new game may start (§"Holding admission during a
deploy"): `open`, `held`, or `unmanaged` when the gateway has no
`BAYLEE_ADMISSION_HOLD`. A gateway from before the field omits it.

`version`, `commit`, `build`, `built_at` and `dirty` are the same
`baylee_build` constants `GET /source` and `GET /info` serve, written by one
function for all three, and a test pins the routes equal so a second spelling
cannot be introduced and drift.

**Wait on this route, not on the port.** An open port only says that `bind`
succeeded. It happens to be a sound readiness signal for this process — `main`
binds last, after the database and the catalog — but that is an accident of
ordering, and it stops being true the day somebody binds earlier to shorten
startup. Note also what it is *not*: a slow start is a slow start, and the
e2e harness waits 30 s rather than 5 s because five worktrees share one CPU
here and a gateway starting beside a compile needs longer than five seconds.

## Which gateway is this? (`GET /info`)

What a client asks before it saves a gateway, unauthenticated because there
is no account yet:

```json
{"name":"Baylee EU","version":"…","commit":"…","build":"…","built_at":"…","dirty":false,
 "protocol_version":…,"view_version":…,"source":"https://github.com/AceVik/baylee",
 "registration":"open","guests":true,"auth_mode":"mixed","impressum":"https://example.org/impressum"}
```

- `auth_mode` is who comes in: `guests`, `central` (Baylee Central's
  accounts) or `mixed`, as the console or `BAYLEE_AUTH_MODE` chose it, and
  with nobody's choice `central` where the gateway is linked to Central and
  `guests` where it is not, and `guests` is whether its door is open
  (`docs/central-login.md` §"Who a gateway lets in").

- `name` is `BAYLEE_GATEWAY_NAME`, trimmed. It is **absent** when unset, and
  the client names the gateway by its address. It is at most 64 characters,
  and a name with a control character or a bidirectional override refuses
  startup. The client still treats it as untrusted text: it caps and strips
  it again before showing it, because a gateway built elsewhere made no such
  promise.
- The build fields are `/source`'s and `/health`'s.
- `protocol_version` is the envelope a seat socket speaks (`baylee_protocol`)
  at every table this build began, and the one this gateway holds an agent
  and the social socket to; a game an older build began and goes on with
  after an update speaks that build's (§"Which side checks the protocol
  (#271)").
- `view_version` is the view shape **this gateway's build** was compiled
  with. The gateway never decodes a view, and an engine says only its
  protocol when it attaches, so the number describes the engines of new games
  only because they run this build. It is the early warning; the check that
  decides is still the client's own, on a game's first `GameStatic`.
- `source` is where this gateway's source can be had: the AGPL's §13 offer
  (#270), the same address `/source` names. It is `BAYLEE_SOURCE_URL`, for a
  fork that publishes elsewhere, else the repository the build came from. An
  address that is not `http://` or `https://`, is over 200 characters, or
  holds whitespace, a control or a bidirectional character refuses startup.
  The client keeps only an address that is plainly one, and drops rather
  than cuts anything else (`gateway_info::GatewayInfo::source`). Its front
  door draws it under the Fan Content notice, and draws the client's own
  repository instead while the gateway has not said.
- `terms` is the version of the terms of use a player accepts here, or
  `null` on a gateway without terms (§"Terms of use (WG-1)"). It is one
  version for every language the terms are in.
- `impressum` is the operator's legal notice (Impressum), `BAYLEE_IMPRESSUM_URL`,
  or `null` when unset (13.10.2026): each gateway is run by someone, and
  each may have its own notice, as it has its own terms. It must be
  `https://` with a host (no user before it), at most 200 characters, with
  no whitespace, control or bidirectional character, or the gateway refuses
  to start. No separate privacy address: the terms carry the privacy
  notice. The client keeps it only when it passes the same check
  (`gateway_info::legal_address`) and draws it as a link with the host it
  opens in sight (`Legal notice (Impressum) · example.org`) on the front
  door's About, the terms sheet and Settings → Network; it opens only on
  the player's click, in the system browser, and only that address. Absent
  from a gateway older than the field.
- `registration` is who may come in new: `open` or `off`
  (§"Who may come in new"); a gateway from the closed beta may still say
  `invite`. `guests` is whether it takes guests. Both are absent from a
  gateway older than #317. They are here so a gateway list can say what a
  gateway takes before anything is saved; `GET /auth/config` says the same
  for the form.
- `replays` is `{"version": 1}` (the tape's version) where the gateway
  replays the hosted games an account sat at (§"Replays"), `null` where
  `BAYLEE_REPLAY_JOBS=0`. Absent from a gateway older than replays.

## Printings (which art the client draws)

Rules identity and *presentation* identity are two different things, and a
deck may legitimately hold the same card in several printings — three Islands
from three sets, one of them foil. So a card reference on the wire is a pair:

- `card_index` — the rules identity. The engine reads this and nothing else.
- `print_ref` — an index into a per-game print table. **The engine never
  interprets it**; it copies it onto the object at setup and carries it
  through every zone change, so the client is told exactly which of the
  duplicate cards it is looking at.

The table travels in `GameStatic.prints`: `scryfall_id`, `lang` and `finish`
per entry, which is everything the client needs to key the Scryfall CDN. It is
sent **per seat**, and an entry the seat has not earned is `None` — the table
is shared by the whole game and deduplicated per card, so a seat handed all of
it would be handed every decklist at the table. A seat knows its own deck's
printings from the start and earns the rest by seeing the cards; the host tells
it the printings earned, ahead of the view that needs them (§"Views as patches"). The
hole keeps the index, because the index *is* the `PrintRef`. The path end to
end is

```
DeckEntry { card, print }        (preset, per copy in the deck)
  → CardRef { index, print }     (engine, on the object)
    → CardIdentity { index, print, face }   (view, per seat)
      → GameStatic.prints[print]            (what to actually draw)
```

`baylee-gamehost`'s view tests follow one deck entry along that path,
including through a zone change, because a printing that silently reset to
entry 0 would be invisible in every other test — the game would play
perfectly and show the wrong art.

## Card text (`GET /catalog/text`)

For a signed-in session only (#270), like `/art` (#273) and like
`GET /catalog/search`: `Authorization: Bearer`, asked before anything else,
and 401 without one. The catalog is Scryfall's data, and Scryfall's terms
say "You may not simply repackage, republish, or proxy Scryfall data"; a
route anyone could call served it to whoever asked. A free account is
enough, a guest's included ("end-users should be able to access card data
anonymously or with free accounts"). A client that is not signed in asks
Scryfall itself (`docs/client.md`), and has the English Oracle compiled in.

```
GET /catalog/text?lang=de&oracle_ids=<uuid>,<uuid>,…   by card
GET /catalog/text?lang=de&ids=<uuid>,<uuid>,…          by printing
```

The first 500 ids are read and the rest are ignored. A malformed id is
dropped, not answered with an error, because one bad cast would cost the
whole batch its text. `lang`
defaults to `en`. Asked with neither list, the gateway answers `[]`. The
answer is a JSON array of `baylee_cardtext::CardTextEntry`, whose field
names are pinned in that crate. It is the one type both ends link:

```json
[{"scryfall_id": "…", "oracle_id": "…", "lang": "de", "layout": "normal",
  "faces": [{"name": "Gedankenstein", "english_name": "Mind Stone",
             "type_line": "Artifact", "mana_cost": "{2}",
             "oracle_text": "{T}: Erzeuge {C}.\n…",
             "printed": "{T}: Erzeuge {C}.\n…"}]}]
```

**Text is a property of the card, not of a printing.** Asked by card, the
gateway answers one entry per card it knows. Its names, type lines and
`faces` come from one printing, the *served* one, so a card face is never
drawn from two. Which printing that is gets decided by
`baylee_cardtext::pick` over all of the card's printings in `lang`, the same
rule a client applies to what Scryfall tells it when there is no gateway:

- a printing that is really translated (not `NULL`, not the Oracle's own
  words);
- preferably one whose every face lines up with the Oracle and none of whose
  placed lines `baylee_cardtext::verify` refuses;
- then one whose every face lines up;
- then the newest;
- then a tie-break that does not depend on row order.

**The client's language first, from any printing; English last** (owner,
17.11.2026). Beside the served printing, `candidates` carries the card's
other printings in `lang`, newest first, each with a text no earlier one
has (a printing that translated nothing is not one), at most
`MAX_CANDIDATES` (6) of them and `MAX_CANDIDATE_BYTES` (4 KiB) of their
text per card, cut a whole printing at a time. Each is
`{"scryfall_id", "layout", "printed": [face, …]}`, `printed` as a face's is.
It is absent when empty: under `en`, and where nothing was translated.

A client draws a row (one Oracle line of one face) from **one printing
where one suffices**: the first of the served printing and then the
candidates in order whose every line of that face aligns and verifies.
Only when no single printing yields every line of the face is each line
taken from the first of them that yields that line. The English Oracle
line is drawn only where none of them does. So a card printed in German
reads German wherever any German printing of it pairs with the line, and a
face that one printing covers is never read from two. The rule is
`baylee_cardtext::localized_lines`; the hover face still shows the served
printing's whole text.

`printed` is that printing's text exactly as Scryfall has it, the input
`baylee_cardtext::align` takes. **It is always the asked language and never
English.** It is `null`:

- under `en`, where the Oracle is drawn and a promo's own wording
  (`TAP: ADD G`) never is;
- on a face that printing left untranslated;
- on every face when no printing of the card translated anything.

In the last case the newest printing in the language still supplies the
name, and without one the newest English printing does, so `lang` is `en`.
`oracle_text` is what to draw for the whole face: `printed`, else the English
Oracle. The English Oracle a row is aligned against is not on the wire. The
client has it compiled in (`baylee_cards::oracle`), and it is the text the
line table was computed from. Aligning against a catalog's copy of it after
an errata would move rows.

A card the catalog lacks is not answered. The client asks Scryfall about
that card (one card at a time, at the pace of its offline door), even while
the gateway answers the rest, and draws the compiled Oracle until then.

**By printing** is kept for clients that predate `oracle_ids`. Each id is
answered with its card's entry under the id that was asked for, so an old
client gets the same choice. That is the one answer in which an entry names
two printings: `scryfall_id` is the one asked for, while `lang`, `layout`
and the faces are the served printing's. A printing the catalog lacks is
not answered either. The gateway used to fetch it from Scryfall and keep
it, which made it a proxy for whoever asked; #270 took that out.

`oracle_id`, `layout` and `printed` were added with `oracle_ids`, with serde
defaults, and `candidates` (17.11.2026) the same way. A new client reads an
old gateway's answer, and an old client, which refuses no unknown field,
reads a new one. An old gateway refuses
`oracle_ids` alone with a 400 (it requires `ids`), and a new client takes
that as no answer.

### How long an answer is held

A gateway holds the pool's text in memory, one copy per language: `/pool`'s
whole answer, serialized once, and each pool card's `/catalog/text` entry. A
card outside the pool is read from Postgres on every request. Only the
languages in the catalog's `languages` table are held. Any other `lang` is
answered in English, which is also what the catalog would have picked for
it, so a client cannot make a gateway hold a copy per code it made up.
`/pool`'s `lang` then says `en`.

The copy is keyed on the catalog's data stamp, `catalog_meta.data_version`.
`baylee-catalog ingest` moves it when it starts and again when it finishes,
never per batch. Every request reads the stamp, one primary-key lookup, and
a language held at a different stamp is read again: once, however many
requests arrive together. After the start stamp the gateway may hold a
catalog the ingest has half rewritten, where every card has valid text but
not yet its final pick. The end stamp replaces it.

Anything else that writes `cards` or `card_faces` goes unseen until the
stamp moves: a hand-run `UPDATE`, a restore. Move it by hand or restart
the gateway. By hand means the statement `Catalog::bump_data_version`
runs, because a catalog no ingest has stamped yet has no row to update:

```sql
INSERT INTO catalog_meta (key, value) VALUES ('data_version', '1')
ON CONFLICT (key) DO UPDATE
SET value = (catalog_meta.value::bigint + 1)::text;
```

A row added to `languages` needs the restart.

**Scaling out.** No gateway writes cards into the catalog, so every
writer is one of those above, and every gateway on the same database reads
an ingest on its next request. (The gateway's own fill from Scryfall did not move it, and a
second gateway served the older pick until the next ingest; #270 removed
the fill.) `crates/baylee-gateway/src/texts.rs` has the mechanism.

## Pool facts (`GET /pool/facts`)

What a client filters a pool card by beyond its text: what each format says
about it, and the sets and rarities it was printed in. For a signed-in session
only, a guest's included, like `/pool`.

```
GET /pool/facts              the whole table
GET /pool/facts?have=<version>   304 with no body while that is the table
```

```json
{"version": "b768281be93d5f67",
 "formats": ["commander", "modern", "vintage"],
 "sets": [{"code": "m21", "name": "Core Set 2021"},
          {"code": "lea", "name": "Limited Edition Alpha"}],
 "verdicts": ["bnr", "lll"],
 "cards": [[42, 1, 2, 9], [97, 0, 10]]}
```

`baylee_cardtext::PoolFactsBody` is the one type both ends link, pinned there.

- `version` is 16 hex digits of a SHA-256 of the rest of the answer. A hash and
  not the catalog's stamp, because the stamp goes back when a catalog is
  restored and two gateways on two catalogs can hold the same one.
- `formats` are Scryfall's keys, sorted, as the catalog stores them. They follow
  the feed: a new format needs no release of anything. From 0.5.0 on
  `highlander` is among them where `vintage` is: European Highlander, which no
  feed has, with the council's list as this gateway holds it
  (`docs/banlists-and-formats.md` §"European Highlander"). A reader without
  that column takes Vintage's verdict and the bans it was built with.
- `sets` are the sets the pool was printed in, newest first.
- `verdicts` are the distinct verdict strings, one letter per format in
  `formats` order: `l` legal, `b` banned, `r` restricted, `n` not legal, `-`
  nothing stored. Each stands for a few dozen cards, which is the point.
- `cards` holds one row per pool card the catalog knows, ascending by registry
  index (a `/pool` row's `index`): `[index, place in verdicts, printing…]`. A
  printing is a place in `sets` times 8 plus a rarity: 0 `common`, 1 `uncommon`,
  2 `rare`, 3 `special`, 4 `mythic`, 5 `bonus`, 7 none stored. Each `(set,
  rarity)` pair is listed once, whatever the languages and reprints behind it.

In the example card 42 is legal in all three formats, rare in `m21` (`0 × 8 +
2`) and uncommon in `lea` (`1 × 8 + 1`); card 97 is banned in Commander, not
legal in Modern, restricted in Vintage, and rare in `lea`.

**A card the table lacks has no row**, and that is not a card with no verdicts:
a client answers nothing about it, a term and its negation alike. A card with
printings and no stored verdict has a row of `-`.

Without a filled catalog, or while the catalog cannot be read, the answer is
`200` with an empty table (`version` empty, every list empty), for the reason
`/pool` serves the registry alone. A client takes that as having no table and
says these filters are not available. An older gateway answers `404`, which a
client takes the same way. An empty table is no reason to keep a deck out of
the ranked queue (§"Checking a deck before the queue"). A table that is filled
while the gateway runs is served with the next question, without a restart.

The table is built once per catalog stamp and kept as its bytes, read again as
§"How long an answer is held" describes; it does not depend on the language.
`crates/baylee-gateway/src/poolfacts.rs` has the mechanism. A verdict is a
card's, merged over its printings (`docs/banlists-and-formats.md`). What the
table leaves out of a printing is deliberate: `docs/legal.md` §3.

`PROTOCOL_VERSION` does not move: this is a new HTTP route, and an older client
never asks it.

## Card art (`GET /art/…`)

The gateway mirrors printing images on disk, and the route is a **mirror of
Scryfall's own path shape** so a client swaps one base URL and changes nothing
else:

```
GET /art/{size}/{face}/{a}/{b}/{scryfall_id}.jpg
        │      │      └──┴── the first two characters of the id
        │      └── front | back | backs
        └── small | normal | art_crop
```

`a` and `b` are redundant — they are derivable from the id — and are
**checked** rather than ignored, so one printing cannot end up cached under two
names. Anything else is a 404 before a request leaves for the origin.

`backs` is the one value in the middle that is not a face, and it is there
because the route has a segment there and a card **back** has no face. It is
the *shelf* Scryfall keeps backs on — a separate host, `backs.scryfall.io`,
addressed by size and id with nothing between them — so the mirror translates
`/art/normal/backs/0/a/{id}.jpg` into `https://backs.scryfall.io/normal/0/a/{id}.jpg`
and caches it beside the printings. Note that `back` and `backs` are different
things and both are real: `back` is the second side of a double-faced
*printing* and comes off the ordinary shelf. The client's half is
`baylee_client_core::images::back_url_at` and `BACKS_SEGMENT`; when it talks to
the CDN directly it uses Scryfall's own shape and skips the segment entirely.

This is the contract between `baylee_client_core::images::image_url`, which
builds these URLs, and `baylee-gateway`'s `art.rs`, which answers them. The two
crates cannot see each other — the gateway has no client dependency, and it
must not gain one — so **each side tests the shape against this section**
rather than against a shared constant.

Four properties are load-bearing:

- **It serves this gateway's players and nobody else (#273).** Scryfall
  welcomes a cache for one's own players and forbids republishing or proxying
  its data, and an open route in Scryfall's own path shape was a public mirror
  in all but name. So `/art` wants the same `Authorization: Bearer` session as
  every other route that serves a player (a guest's session counts, once there
  are guests), and asks for it before it reads the path: without one the
  answer is 401 and nothing leaves for the origin. The client sends the
  session **to this route only**, never to `cards.scryfall.io` or
  `backs.scryfall.io` (`crates/baylee-client-table/src/artreader.rs`, pinned by a
  test there), and never in a query string, where it would land in logs.
  **A browser does not use the mirror at all:** bevy's web asset reader
  cannot send a header, so a wasm build's art base is Scryfall's CDN at
  compile time (`baylee_client_core::images::art_base`), which has no rate
  limit for images, and the browser's cache covers the repeats.
- **It is a cache keyed by an id, never a proxy.** The only thing a caller may
  name is a printing id; the origin URL is rebuilt from the fixed shape above,
  so there is nothing to point at another host with.
- **One rate limiter for the whole gateway**, not one per game: ten requests a
  second by our own courtesy (`docs/legal.md` §3: Scryfall's image hosts have no
  limit), and four tables starting at once must not leave at four times that. Inside it each account has a share of its own,
  300 trips to the origin a minute (half the gateway's), so one player cannot
  spend all of it; what the mirror already holds costs nothing, and a spent
  share answers 429. Per account and not per session, since a session is one
  sign-in away.
- **`Cache-Control: private` for a year, and `Access-Control-Allow-Origin:
  *`.** A printing's art never changes, because the id *is* the version, so a
  client may keep it for good; `private`, because a proxy or CDN on the way
  would otherwise hand one player's copy to anyone who asks. `*` is what every
  route here answers: the session rides in a header, never in a cookie, and
  no `Allow-Credentials` is ever sent beside it.

### What a client's disk cache makes of this

A desktop client's background fill never asks this route: it goes straight to
Scryfall's image hosts (`docs/client.md`, "The cache fills itself"). A client
files a picture by its path below the base, so the mirror's path shape above is
also what lets a draw from here find the copy the fill brought from Scryfall,
and `images::art_path` is where the back's two shapes are made one.

### Warming a table

When a game is created the gateway walks the preset's whole print table and
fetches it in the background. This is the one thing only the gateway may do: it
builds the `GamePreset`, so it legitimately knows every deck at the table,
while a *seat* knows its own printings and earns the rest by seeing the cards
(see "Printings" above). Warming in a client would therefore hand a player
their opponent's decklist. Warming here hands nobody anything — a client still
learns a printing only when the rules let it, and only then asks for the
picture, which is by then already local.

`BAYLEE_ART_PATH` names the directory and `off` disables the mirror entirely,
which is a real mode and not a degraded one: a gateway behind a CDN has no use
for a second copy, and the test suite must never reach the network. With the
mirror off, `/art` answers 404 and a client falls back to fetching from
Scryfall itself.

## Standing answers

A seat can tell the engine "always say yes to this ability" — that is the
`answer` of `PlayerAction::SetAbilityPolicy { ability, pass, answer }`,
addressed by `AbilityRef { card, index }`. The handle names a *card's* ability
and nothing about the table it is set at, which is what makes it a preference
an account can keep: the client holds its policies in the preferences
document (`ability_orders`, [`/settings`](#client-preferences-settings)) and
sends them as seat actions once it has a view, and again whenever one
changes. Setting one is not a game action (the pending question stays
exactly as it was), so a reconnect simply restates what the seat already has.

The gateway neither stores nor replays them. It used to (`/automation`, and
`SeatAttached.standing_json` replayed into the seat before the first pump);
no client ever called the route, and #233 retired both on 2026-09-24.

A stored answer covers one **kind** of question, and not every question a
card asks. The engine's gate is `YesNoPrompt::automatable`, and it is true
for two variants: `MayDo`, the printed "you may" inside a resolving ability,
and `CommanderZone`, which is what `AbilityRef::COMMANDER_ZONE` below was
reserved for. Everything else a card asks is a decision about *cost* — a
kicker, a shockland's two life, a tax trigger, a miracle — and those carry an
`AbilityRef` too, so a rule keyed on "the question names an ability" would
have let the first standing answer a player ever stored spend their mana.
That was the rule, until `MayDo` gave it something to be wrong about: a seat
that had said "always take Ondu Cleric's life" would have had Rite of
Replication kicked for it. `CommanderReplace` is the near miss that stays
off the list — its right answer depends on the `to_library` the prompt
carries, and a stored bool cannot see it. A new variant is automatable only
when saying yes to it costs nothing but the choice.

Nothing checks a kept handle against the registry: `/settings` is opaque to
the gateway, and the engine files whatever handle it is sent. One that names
no ability this build has never fires, and fails silently — the seat is simply
asked a question it believed it had answered for good.

The reserved indices are therefore **wire constants**: a stored answer is a
number, and moving one silently re-points every account that holds it. They
live in `baylee_core::ids::AbilityRef`, count down from `u32::MAX`, and a test
there keeps them a set with `FIRST_RESERVED` at its floor. The newest is
`COMMANDER_ZONE`, CR 903.9a's "put your commander into the command zone?" —
the odd one, in that the rules ask it about a card that prints nothing of the
sort, and an ordinary one in that a player may want it answered once and for
good.

What is *not* in that space, despite counting down from the same `u32::MAX`,
is `baylee-engine`'s `choice::granted_ability(n)` and `choice::PREPARED_CAST`.
Those name a slot in one `LegalActions`, chosen fresh every time it is built
and held by nothing outside that game, which is why an ability the engine puts
on the stack carries `AbilityRef::SYNTHETIC` rather than the slot it was
offered under.

The other half of that handle **is** honest, and was not. `AbilityLoc.card`,
which a `StackItem::Ability` carries out as its `AbilityRef`, is an
`Option<CardIndex>` (view version 16), because a card-less source has no card
to name — an emblem (CR 114.2), a token, and since token copies were handed
the rules text they copy (CR 707.2) a copy of anything. All three used to be
given `CardIndex::new(0)`, which is not a free sentinel: index 0 is a real
card in the ledger, so a client looking that handle up labelled the ability
with a stranger's text, and a standing answer filed under it covered every
such ability in the game at once. The picture was always right, because
`StackKind::Ability { source }` names the permanent rather than the card, so
what it cost was a line of text and an "always say yes" that said more than
it meant.

The same `Option` mattered inside the engine, in a way the handle did not.
Six places read the card out on their way to writing one down, and two of
them treated *not having one* as a reason to stop: the two branches that put
a synthetic keyword trigger on the stack returned early, so a source with no
card was queued a trigger and never fired one. A copy of a warded or
prowessed creature is exactly that shape. They fall through now — the card
is identity, and identity is not a precondition — and a loyalty activation
and a copied spell's scry rider stopped being refused for the same reason.

## What a policy answered (view version 35)

A standing answer and a yield (`pass` of `SetAbilityPolicy`) act for a seat,
but never silently. Each time one of them decides something the seat would
otherwise have been asked, the engine journals `GameEvent::AutoAnswered`:
only where the per-ability policy made the difference, so a pass a priority
hold would have made anyway is not one. The host reads those into a window
per seat (`Session`, the latest 16, numbered from 1 over the game) and sends
it as `PlayerView::policy_acts`: **the viewing seat's own and no other
seat's**, for `priority_held`'s reason below. The seat's own decision through
`Session::act` clears its window; a clock answer does not.

Each act names its ability as a log line would (`LogAbility`): in full while
the ability is on the stack, by its handle alone once it has resolved, and
not at all where the seat may not know the source. The game log itself writes
no line for it: a line reaches every seat, and one kept to a single seat
would stop a loop the seat yields to from folding for the whole table.

## Priority holds (view version 9)

The other half of a standing answer is `PlayerAction::SetPriorityHold`, and
it is deliberately **not** kept per account: a hold names a condition inside
one game ("until this stack empties", "for the rest of this turn"), so there is
nothing about it to carry to the next table. It is a game action in the same
sense a standing answer is — it changes no pending question — and like one it
is accepted from **any seated player at any time**, not only from the seat
being asked. `Engine::apply` handles `action.is_automation_setting()` before
the "who is being asked" gate, and `Session::act` checks only that the seat is
human. Without both of those a hold could be set and never taken back, because
a held seat is by definition not the one being asked.

A setting that says what already stands is answered with nothing and leaves no
line in the record. One that changes something and lets nothing run on is
answered to its own seat alone, with its view and its question; the other seats
hear of it only if the game moved. A seat holds at most 4096 yields and 4096
standing answers (`SeatAutomation::MAX_ENTRIES`), and an entry past that is not
kept. No setting counts towards the loop watch, and a cast taken back or a draw
offered starts its count again.

Every `PriorityHold` cancels itself. `UntilStackEmpty { depth }` ends when the
stack empties **or** when anything is added above `depth`, which is what makes
a stale client safe: a view is a snapshot, so a client that sends the depth it
last saw is sending a number the engine may already have passed — and the
engine reading a larger depth cancels the hold, which is exactly the right
answer, because somebody just responded to what was being let through.
As the engine observes the stack shrink, it lowers this boundary. A response
that restores the original depth after one object resolves therefore also
ends the hold. Without `HouseRules.stack_hold_tracks_objects` this remains a
depth-based check: a resolution that replaces itself with a trigger before the
next check need not expose an intermediate smaller depth, and F6 on Thassa's
Oracle let its trigger resolve unasked (owner's QA protocol of 06.12.2026,
#15). Under the rule (on at a new table and a ranked duel from 06.12.2026, off
in training, evaluation, challenge packages, the Tower and every record from
before it, absent while off) the hold also remembers the objects below
`depth` as they stood when it was set (`SeatAutomation::hold_stack`), and any
other object on the stack ends it, at whatever depth. The wire is unchanged:
the client sends the same `UntilStackEmpty { depth }`. Neural seats currently
use individual priority passes, keeping their observation and decision loop
active, rather than these client holds.

A hold or a per-ability yield passes **priority** and nothing that only looks
like it. A payment window (CR 601.2g, 605.3a: the seat said yes to a tax, owes
a Pact, or is paying for the spell it is casting) is put to its seat as
`Pending::Priority`, and a pass there ends the payment with whatever is
floating. `auto_answer` therefore never passes the seat a window is open for,
whatever hold it left standing: a hold set "until the stack is empty" once
closed the window an Esper Sentinel tax had just opened, nothing was paid, and
the opponent drew (b8 #27). The client must not stand in for the hold either —
it presents the window as the payment question it is.

What the client is told is one bool, `PlayerView::priority_held` — **the
viewing seat's own hold and no other seat's**, because a hold is a statement
about what its owner intends to respond to and telling the table would hand
out precisely the read a player is entitled to keep. A bool rather than the
enum for two reasons: `baylee-view` does not depend on the rules kernel, and
the client has only two questions (light the indicator; does the key set or
cancel), neither of which the flavour changes. `PassWhenNothingToDo` reports
as **not** held — it answers only where passing was the seat's sole legal
action, so it never withholds a decision; `PriorityHold::suppresses` is the
one place that partition is written, and `auto_answer` reads the same function
so an indicator cannot disagree with the engine. That is
**`VIEW_VERSION` 8 → 9**.

`crates/baylee-gamehost/src/view.rs`'s `player_view` therefore takes the hold
as a parameter, the way it already takes `priority`: both live in the engine
rather than in the `GameState` the view is built from, so only the caller can
read them.

## Granted mana (view version 11)

A land under a Chromatic Lantern taps for any colour, and there is no card
anywhere a client can read that off: the ability exists only in the engine's
effect table, offered under the synthetic index `choice::GRANTED_ABILITY`.
The client therefore knew the *handle* and not what came out of it — its mana
planner counted such a land for nothing, and the player tapped those lands by
hand while everything else was planned for them.

`PublicObject::granted_mana` is a projected characteristic in exactly the sense
`power` and `subtypes` are, and is carried for the same reason: a client cannot
run the layer system. It is `Option<GrantedMana { colors, amount }>` — "n mana,
of one of these colours" — and `None` both for a permanent with no such ability
and for a grant too complicated to reduce to that sentence, which keeps the
honest-stub rule the card pool already obeys. It also names **which** granted
ability it describes (`slot`), because a permanent may be granted several and
the mana one is not necessarily the first: Urza's Saga is granted chapter I's
`{T}: Add {C}` and chapter II's `{2}, {T}: Create a Construct`, and a client
told only "this makes mana" would tap the slot next to the one it was
promised. A plain ordinal, not the engine's synthetic index — `baylee-view`
does not depend on the rules kernel and `choice::granted_ability` is the
kernel's encoding. That is **`VIEW_VERSION` 9 → 11**, two bumps in one night:
10 added the field and 11 added the slot to it.

Two functions rather than a third copy of the rule. `effects::granted_activated`
is the engine's own lookup: `legal_actions` offers the ability through it
(as `granted_activated_among` over `effects::grants`, the same walk over the
table's granting effects collected once per offer), `start_granted` runs it,
and `crates/baylee-gamehost/src/view.rs` projects it.
`baylee_cards_dsl::simple_mana` is the reading — free cost, a single `AddMana`,
a fixed amount, no restriction — and the client's `manasources` asks it of a
*printed* mana ability. An offer and a projection that disagreed would be a
land the planner counts on and the engine refuses, with the rest of the plan's
lands already tapped, so they are one function each and the gamehost test
asserts the two answers against each other. Both walks stop at
`choice::GRANTED_SLOTS`, so they agree at the bound as well as below it — a
ninth grant projected as slot 8 would come back as `PREPARED_CAST`, an index
in the same space that means something else entirely.

## Who granted it (view version 31)

A granted ability is printed on no card the permanent has, so a client drew a
label of its own on its row ("granted ability") where every printed ability
drew its card's sentence. The grantor prints it, in a sentence saying the
permanent "has" it (CR 113.10). `PublicObject::grants` says which grantor and which sentence
(#212): one `GrantSource { source, rules, text, taps }` per granted activated
ability, **in slot order**, from the same `effects::granted_activated` walk and
the same `GRANTED_SLOTS` cap as the offer. Entry `n` is `granted_ability(n)`,
and neither can be renumbered without the other.

- `source` is the grantor's `ObjectId`, taken from the effect's source
  (`effects::GrantedAbility::source`).
- `rules` is the card and face the sentence is printed on. It is its own field
  and not the grantor's `rules`, because a copy has the copied card's
  abilities and still prints its own copy clause: Machine God's Effigy's
  "except it has `{T}: Add {U}`" is on the Effigy.
- `text` is the line of that face, found **by value**
  (`baylee_cards::lines::grant_home`: the first ability whose grants include an
  equal `Modifier::GrantActivated`). The copy clause is found by trying the
  grantor's own abilities first, then every face of the card it physically is.
  A source that wrote nothing equal to the grant (an Opt named as the source
  of one) gets `rules` and `text` both `None`. There is never a nearest match.
- `taps` says the ability's cost includes `{T}`, so a planner keeps the
  permanent out of the mana that pays for it (Urza's Saga's Construct). Omitted
  when false. It is about the ability and not the grantor, so a hidden grantor
  leaves it set.

**Hidden information.** A nontoken card keeps its handle across zones (#240),
so a grantor's id or sentence would say which card in a hidden zone it is. A
grantor is named only if the seat is sent that object (battlefield, stack,
graveyard, exile, command, or its own hand) and it is not face down; otherwise
the entry is all `None`, the same as a grant with no source at all.
`PlayerView::cards` asks text for `GrantSource::rules` too, and that field is
`None` whenever the grantor is hidden. The gamehost tests hold both
(`a_grantor_this_seat_cannot_see_is_not_named`).

## Casting before the mana is made (`LegalActions::payable`)

`LegalActions::castable` keeps its meaning: the mana is already floating.
Beside it, `payable` lists the cards in hand or the command zone that every
other rule lets the seat cast now and its pool does not pay for, offered
only while the seat has a mana ability to activate. `CastSpell` for one runs
the cast's own questions (mode, X, targets) and then opens a payment window
(the section below): the mana is made inside the cast (CR 601.2g), so a
trigger that mana sets off (City of Brass, a painland beside "whenever
you're dealt damage") waits until the spell is cast (CR 601.2i) and goes on
the stack above it. Passing the window with the cost unpaid reverses the
cast (CR 601.2h, 734.1) as `CancelCast` does (below), and the player keeps
priority (CR 734.2). Whether the seat's sources can
make that mana is not checked; a client plans it (`manaplan`). The reverse
holds as well: a planner taps toward nothing outside `castable` and
`payable` (`LegalActions::castable_once_paid`), because a card in neither has
failed a rule other than mana, such as having no legal target (CR 601.2c). The
house, the LLM seat and the client all read it that way. The field is
an additive JSON field defaulted when absent, and an old client never sends
`CastSpell` for a card outside `castable`, so engine and clients may deploy
in either order. During the window the card is still in its zone; the
engine moves it to the stack as the cost is paid, not first (CR 601.2a).

`cast_ways` lists, for a card of either list that prints a price of its own
(entwine, overload and any other mode with its own cost, a kicker with its own
targets, an alternative cost with mana in it, dash, mutate, a prototype, a back
face), and for every card of either list that lies anywhere but the hand or
the command zone (a graveyard, exile, the top of a library), every way it may
be cast with every rule asked but the mana, each at its whole price. A card
cast from a graveyard or from exile is as often as not cast at a price that
is not its mana cost, and which price is a fact of the game: its flashback
(CR 702.34a), escape (CR 702.138a), a disturb face's cost (CR 702.146a,
`Face(i)`), a foretell cost after the turn it was foretold (CR 702.143a), a
permission's. A planner prices such a card from this list, never from the
card: a foretold Doomskar is `{1}{W}{W}`, not its printed `{3}{W}{W}`. The
whole price holds every increase and reduction the engine applies, the
commander tax included, and leaves out what delve and convoke pay, as
`spell_price` does. It is a planning hint, as `unpaid_abilities` is: the mode
question lists what the *pool* pays, so a planner that taps first and wants a
dearer way has to tap for it before it casts. The field is additive and
defaulted when absent, and empty for every other card; a client facing an
engine that names no way for a graveyard card falls back to
`PublicObject::flashback`.

A card in `castable` may cost more than what floats once its X is announced
(CR 601.2b). While the seat still has a mana source to tap, its X question
is open (`ChooseNumber.max` is `u32::MAX`, as for a `payable` card and an
activation), and a total the pool does not cover gets the same payment
window after the cast's choices (CR 601.2g); from there it is paid, or
reversed when passed short, exactly as a `payable` cast. With nothing left
to tap, `max` is the greatest X the floating mana pays for the whole cost,
so an X the question offers is always one the cast can complete. A client
bounds its X entry by `max`, never by its own count of the pool.

## What restricted mana may pay for (protocol 43)

Mana that may be spent only on some payments (CR 106.6: Cavern of Souls'
coloured mana on a creature spell of the chosen type, Ancient Ziggurat's on
a creature spell, Eldrazi Temple's on colourless Eldrazi) is a rules question
about the payment: the spell's types, the face it is cast as (CR 601.3e), the
source's chosen type. A view says what a land makes and, for mana already
floating, how much of each colour is restricted, and never what it may pay
for. So the offer says it, for the asked seat's own sources and own pool
only, server to client:

```text
LegalActions.restricted_taps:     [RestrictedTaps]
RestrictedTaps = { taps: [(source ObjectId, ability index u32)], spends: [Spend] }
LegalActions.restricted_floating: [(Spend, [u32; 6])]   // by ManaColor::index
Spend = Cast(ObjectId, CastModeKind) | Activate(ObjectId) | Owed
```

- `restricted_taps` names the restricted mana abilities of `abilities` in
  classes: the abilities of one class make mana that is admitted alike (the
  same restriction, read through the same text, with the same captured
  choice and controller; every Powerstone is one class, each Cavern of Souls
  naming a different type another), and `spends` is every spend that mana
  may pay. A seat asks `LegalActions::restricted_taps_for(spend)`.
  `restricted_floating` names each spend the restricted mana floating may
  pay, with how much of each colour. A spend no such mana pays is left out,
  and so is a class whose mana pays none.
- The lists grow with the board and not with its square: the engine asks
  each class once per spend, with the spend's object built once
  (`engine::restricted_offer`), so a thousand Powerstones beside a thousand
  Clues are one class of a thousand taps and a thousand spends. A backstop,
  `choice::RESTRICTED_ENTRIES` (4,096), bounds the taps and spends of
  `restricted_taps` together and the entries of `restricted_floating`, and
  sixteen times as many asks bound the work (sources whose restriction
  reads the source itself are a class each); past either the offer names
  less and never something else, and the payment asks again.
- `Cast(card, kind)` is a way of casting a card of `castable` or `payable`:
  a face other than the front or a form (`Face`, `Prototype`, `Disguise`,
  `Foretell`) is named as itself, every other way as `Normal`, which casts
  the front as it is (`Spend::cast` folds a kind the same way for a reader).
  `Activate(source)` is an ability of a source of `unpaid_abilities`. `Owed`
  is the payment the CR 605.3a window the offer is made in is open for.
- Both are planning hints, as `unpaid_abilities` is: the payment asks
  again, with the same reader (`casting::provenance_allows`). The engine
  computes them only while the seat has a restricted mana ability on offer
  or restricted mana floating, so they are empty in most offers. Only the
  asked seat's own abilities and own pool are named; an opponent's
  restricted land or floating mana never is.
- Every planner but the frozen house reads them through one module,
  `baylee_ai::spend`: the client's reach and its payment window,
  the language-model seat, BayleeAI's menu. A restricted tap is then a source
  like any other, and as many as a price needs are tapped; restricted mana
  floating is counted as ordinary mana for the spend it may pay.
- **Protocol 43.** A frame writes every field by position
  (`baylee_core::wire`), so a peer of 42 refuses a frame of 43 and the
  reverse (`version_refusal`), and engine, gateway, agent, seat and clients
  are deployed together. In JSON (records, tapes, shadow labels) both fields
  are left out when empty and default when absent. A client decodes them as
  it decodes every frame: a list grows as its elements arrive, so a claimed
  length allocates nothing for the claim (a class's own lists included), a
  truncated or overlong frame is refused, `Spend` cannot nest
  (`crates/baylee-engine/tests/hostile_actions.rs`, module `offers`).
  Nothing a client sends changed.

What changed in protocol 43: the two fields above, `RestrictedTaps` and
`Spend`, and nothing else.

## A suspend still to be paid for, a division on the stack, a log line's step (protocol 44)

Three facts a seat could not read before, all from the Carbon seats' reports
of 12.11.2026, all server to client only:

```text
LegalActions.unpaid_suspend: [(ObjectId, ManaCost)]   // the asked seat's own hand
PlayerView.divided:          [Division]               // public, beside the stack
SpectatorView.divided:       [Division]               // the same
Division = { object: ObjectId, shares: [(TargetRef, u32)] }
LogEntry.step:               Option<Step>             // public, beside LogEntry.phase
```

- **`unpaid_suspend`** names the cards in the asked seat's hand that it could
  suspend (CR 116.2f, 702.62a) once the suspend cost is made, with that cost
  in the protocol-8 notation: every rule `suspendable` asks holds but the mana,
  and the seat has a mana ability to activate (CR 605.3a). It is a planning
  hint, as `unpaid_foretell` is, and never authorizes `PlayerAction::Suspend`:
  only membership in `suspendable` does, so a client makes the mana first and
  rechecks the offer. Without it no seat that plans its taps could suspend at
  all, and a card that prints no mana cost (Ancestral Vision, CR 202.1b) has
  no other way out of the hand. A card is in one of the two lists, never both.
  A payment window and split second narrow it as they narrow `suspendable`.
  The language-model seat and BayleeAI's menu (`eval4 --menu-payable`) plan
  it through `baylee_ai::suspend_plans`, the client through its own sources
  (`mana_run::suspend_mana_for`), each as an activation's cost, so mana that
  may be spent only on spells never pays it. The house never suspends
  (`docs/observed-faults.md` 74).
- **`divided`** is how each spell or ability on the stack that divides its
  damage among its targets divides it, as announced when it was cast or put on
  the stack (CR 601.2d, 603.3d): the stack object, and each target, by the same
  handle its `targets` names it, with its share, in the order announced. The
  division is announced to the table, so every seat and every spectator is
  told it, not only the caster in the question it answered
  (`PlayerView::division(object)` reads one). It stands beside the stack and
  not on its objects, so a `PublicObject` keeps its shape: what the house
  hashes a position by (`stall::position`, which seeds its foresight) is the
  same bytes as before. An entry goes with its object off the stack.
- **`step`** is the step of `phase` a log line happened in. A combat with a
  first or double striker deals damage in two steps of one phase (CR 510.4),
  and a reader that groups by phase told both as one run: a seat read a
  Frostburn Weird as hitting in the first-strike step. Two lines alike in two
  steps no longer fold into one. `None` where `phase` is.
- **Bounds.** `unpaid_suspend` is no longer than the asked seat's hand,
  `divided` than the stack and a division's shares than its object's targets;
  a step is one of twelve. A client decodes them as it decodes every frame: a
  list grows as its elements arrive and a cost's notation is checked against
  the bytes left, so a claimed length allocates nothing for the claim, a step
  past the twelfth is refused, and a cut or damaged frame is refused with the
  view held (`crates/baylee-engine/tests/hostile_actions.rs`, module
  `unpaid_suspend`; `crates/baylee-view/tests/hostile_frames.rs`,
  `a_division_on_the_stack_survives_the_wire_and_every_damage`,
  `a_claimed_division_allocates_nothing_for_the_claim`,
  `a_log_line_s_step_survives_the_wire_and_every_damage`). A patch carries
  `divided` whole as the field it is (`ViewField::Divided`). Nothing a client
  sends changed.
- **Protocol 44.** A frame writes every field by position, so a peer of 43
  refuses a frame of 44 and the reverse, and engine, gateway, agent, seat and
  clients are deployed together. In JSON (records, tapes, shadow labels) all
  three are left out when empty and default when absent, so `VIEW_VERSION`
  stays 90. `LegalActions`, views and the log are in neither snapshot hash,
  and none moves an answer the engine takes. A shadow label written before
  binds another question where the offer names an unpaid suspend
  (`docs/engine-internals.md` §"The protocol-44 boundary"); the division and
  the step are in no observation a label binds.

What changed in protocol 44: the three fields above and `Division`, and
nothing else.

## The permanent a life payment is for (protocol 45)

From the Carbon seats' reports of 12.11.2026 (block 8, segment 3, attempt
27): Cleansing ("For each land, destroy that land unless any player pays 1
life") asks each player, land by land, whether to pay 1 life, and the
question named no land. A seat declined the first and paid for the next ten
without knowing whose each was. Server to client only:

```text
YesNoPrompt::PayLife { amount: u32, permanent: Option<ObjectId> }
```

- **`permanent`** is the permanent the payment is for, where it is for one:
  Cleansing names the land it asks about. The choice is made as the effect
  is applied (CR 608.2d), and "that land" is what it is about. A permanent
  on the battlefield, so public: every seat already sees it and its name.
  `None` for every other life payment the engine asks, which is about no one
  permanent: ward's (CR 702.21a), a resolving "you may pay N life", a
  Phyrexian symbol's 2 life (CR 107.4f), and another player's life for a
  revealed draw to go to its owner's graveyard instead.
- The language-model seat says it with whose it is and its handle ("Pay 1
  life for P2's Plains #25?", and the answers "pay 1 life for Plains #25" or
  "don't pay for Plains #25"), the client's headline with the name it draws
  ("Pay 1 life for Plains?", `Phrase::PayLifeFor`; without a name, the line
  it read before).
- **Bounds.** One `Option<ObjectId>`: a tag and, where it names one, a
  handle. A cut frame is refused and a damaged one is read or refused,
  never panicked on (`crates/baylee-engine/tests/hostile_actions.rs`, module
  `pay_life`). Nothing a client sends changed.
- **Protocol 45.** A frame writes every field by position, so a peer of 44
  refuses a frame of 45 and the reverse, and engine, gateway, agent, seat and
  clients are deployed together. In JSON (records, tapes, shadow labels) the
  field is left out at `None` and defaults when absent, so `VIEW_VERSION`
  stays 90 and a record written before reads as it was. A `Pending` is in
  no snapshot hash, and no answer the engine takes moves. A shadow label
  written before at a Cleansing question binds another question JSON (the
  question names the land now): convert such labels with the runtime that
  wrote them.

What changed in protocol 45: the field above, and nothing else.

## Taking back a cast (`PlayerAction::CancelCast`)

A seat may take back a cast it began from priority at any of the cast's own
questions (mode, X, targets, an extra cost's choice) and in its payment
window. `PlayerView::casting` names the card while that is possible: it is
set only in the casting seat's own view and only then, so a client shows a
Cancel exactly when it is `Some`, and sends `PlayerAction::CancelCast`, which
answers no question and is taken in every one of them. It is `None` while a
mana ability inside the window asks its colour (answer that first) and for
every cast an effect makes (rebound, a miracle, "you may cast it"), which only
the effect can take back.

The cast is reversed as CR 734.1 reverses an action that is not completed:
the card stays where it was (the engine moves it to the stack only as the
cost is paid), the costs chosen for it are not paid (a sacrifice chosen in
the wizard was never made), and the mana abilities activated for it are
reversed with it, which the rule lets the player do ("may also reverse any
legal mana abilities"): the lands tapped for it are untapped, their mana is
gone, mana that floated before the cast is in the pool again, and what a
reversed mana ability did beside its mana is undone with it, since "no
abilities trigger and no effects apply as a result of an undone action": a
painland's damage is not dealt and City of Brass's trigger never goes on the
stack. A cast whose mana touched a library (moved a card to or from it,
shuffled it, revealed from it), which CR 734.1 forbids reversing, is still
taken back and its mana abilities stand. The player keeps priority
(CR 734.2). The journal records `GameEvent::CastCancelled` with its
`reason`: `Withdrawn` for `CancelCast`, `Unpaid` for a window passed short
(CR 601.2h allows no partial payment), `Illegal` when the card moved or an
object a cost named is gone. The game log writes no line, because the card never left its zone and naming it would
reveal a card in a hidden hand.

## Paying a window in one action (`PlayerAction::PayWindow`, protocol 30)

Every payment window — a spell's own cost (CR 601.2g-h, the `payable` road
above), an activation's (CR 602.2b), and every "pay or …" price (CR 605.3a:
Rhystic Study, Esper Sentinel, Smothering Tithe, Pact of Negation's upkeep,
ward) — takes one action that pays it whole:

```text
PlayerAction::PayWindow { steps: Vec<PaymentStep> }
```

The decision before the window is unchanged: a "pay or …" price is still a
`Pending::YesNo` (`YesNoPrompt::PayTax`, `PayPact`, …). No pays nothing. Yes
pays at once when the pool already covers the price, and otherwise opens the
window: a `Pending::Priority` narrowed to mana abilities, with
`PlayerView::owed` naming the whole price (the section below). While it is
open the client stages taps locally — the offer's `mana_abilities` and
`abilities` are the sources it may use, and the remaining cost is the owed
price less what is staged and what already floats — and a mistaken tap is
simply un-staged. Nothing reaches the engine until the player confirms.

A bounded variable generic payment opens a mana-only `Pending::Priority`
with `owed = ManaPayment::Variable { min, max }`. The payer may activate mana
abilities and pass. If the pool covers the minimum, the engine asks
`Pending::ChooseNumber` with `NumberPrompt::VariableManaPayment` and a
maximum capped by spendable mana. The payment happens on that answer.

`steps` (`PaymentStep`, each spelled as the action of its name, and no other
action can be one) are the actions the seat would have sent one at a time in that
window, in the order they apply: `ActivateManaAbility`, `ActivateAbility` (a
mana ability: the window offers nothing else), `TakeGrantedAction`, and the
answers the activations ask for, each straight after the activation that
asks it (`ChooseColor` for "one mana of any color", `ChooseMode`,
`ChooseNumber`, `YesNo`, `ChooseObjects`, `ChoosePlayer`). Each step is
checked and applied exactly as it would be alone, so its side effects happen
in the listed order and only because the payment went through: a painland's
damage, a Mana Confluence's life, a sacrificed Treasure, a triggered mana
ability. The journal records the individual activations, so a replay or a
log reads them as if they had been sent one by one. Mana floating before the
window counts toward the price, and an empty `steps` pays from the pool
alone.

After the last step the window must stand on its own priority again (no
question left open), and then it settles as passing would. If any step is
refused, a step's question is left unanswered, a step closes the window, or
the pool then does not pay what is owed, the whole action is refused
(`EngineError::IllegalAction`, in one sentence) and the game is exactly as it
was before it arrived — nothing tapped, made or paid, the journal unchanged
— with the window still open for a payment that does cover it. Outside the
seat's own payment window the action is refused the same way. Passing the
window keeps its old meaning (short is unpaid: the effect's other branch, a
reversed cast), and the one-at-a-time actions keep working, which is how the
house AI and the seat bridge pay.

`Pending::answer_fault` checks the action's shape only (every step one of the
kinds above); whether a window is open is the engine's check.

## What a seat owes (view version 24)

A player who agrees to pay ward's tax is handed a mana window (CR 605.3a) so
they can make the mana. The window is deliberately shaped like nothing: an
ordinary `Pending::Priority` offering mana abilities and no new question
type, which is what lets a client draw it and an agent answer it with what
they already have. That is also why neither could tell it apart from a quiet
priority pass with no plays — the house agent said yes, saw two untapped
Plains and nothing castable, passed, and its own spell was countered.

`PlayerView::owed` is `Option<ManaCost>`, the **total** that was asked, and
is read with `PlayerView::awaiting`, which already names who owes it: the
payer holds priority inside its own window, so the two fields are one
sentence. It must not be inferred — deducing "I owe something" from an offer
of mana abilities with nothing castable would tap lands in every other quiet
window too.

A cost and not a number, on two measurements. The engine's `u16` is generic
because `Effect::PlayerMayPayOr` carries an `Amount`, a tax being allowed to
be its own source's power — a statement about *when* the number is known, not
about what it may hold — and by the time a window is open it has been
evaluated, so the view inherits none of that. And both readers on the far
side already take a cost: `manapip::cost` draws one, `manaplan::plan` solves
one, so a number would be converted at each of them on the way in.

Mana-only by construction rather than by omission. The other payment this
engine can ask for — a Karoo's "return an untapped Plains you control",
`AwaitingOp::PlayerMayPayCost` — is answered by naming an object from a list
the pending choice already carries, and opens no window at all.

One projection, `view::owed_payment`, for the same reason `granted_activated`
is one lookup: an offer and a projection that disagreed would be a window the
player is told to use and a price the engine does not charge. It is gated on
the window and not on the suspended resolution, which holds the price for the
whole of the yes-or-no question too — reading the operation alone reports a
debt while the seat is still deciding whether to take one.

### Announced spell context for native training

An additional **experimental native-only** projection is available through
`Session::view_for_with_announcement_context` and its passive counterpart
`observe_view_with_announcement_context`. It extends the payment projection
with optional `PlayerView.announced_x`, the settled X of the current spell
announcement. Absence means X is not yet settled or there is no announcement;
`0` is an explicitly settled zero (including X fixed at zero by the casting
cost). The source is `announced_cast`. Only its resource owner and authorized
CR 724 controller receive these facts. Commit, cancellation and reversal clear
the context; suspended miracle and nested mana windows retain it. This is
observation, not permission to cancel, and makes no affordability promise.
Existing payment/default/socket methods leave `announced_x` absent, so their
serialized bytes and observation contracts are unchanged. No wire capability,
encoder revision or model consumption is introduced by this projection.

`PlayerView::announced_cast` is an optional, owner-only spell identity used by
the opt-in native payment-context projection. It survives a nested mana ability
asking for a color. It does not authorize `CancelCast`: `casting` retains that
separate meaning and can be absent while `announced_cast` is present. Default
and archived projections omit the field; it defaults to `None` when reading
older views. This additive field does not change view version 82. The live
socket has no payment-context capability yet, so encoder 8 must refuse live
deployment until that capability is implemented and checked.

## How long a seat has left (view version 25)

The decision clock has run since the engine moved into a process of its own,
and until now it reached no seat at all. On the default preset that means a
player saw nothing for ten minutes and then lost a decision in silence.
`PlayerView::decision_remaining_ms` is the number, and three decisions about
it are worth more than the field is.

**Relative milliseconds, not a deadline.** An absolute instant would make the
client's own clock a rules question: a seat whose machine runs a minute fast
would draw a minute it does not have, or lose one it does. A client counts
down from the number and takes the next view as the correction, so the only
thing that has to be right is the host's own arithmetic.

**Public.** Every seat is told the awaited seat's remainder, not only the
seat on the clock. A table where one player is running out of time and nobody
else can see it is a table where the pause reads as rudeness rather than as a
clock. It is read with `PlayerView::awaiting`, which names whose remainder it
is, exactly as `owed` is above. The opening mulligans are the one exception:
every deciding seat is on its own clock then, and each is told its own
remainder and nobody else's (below).

**`None` is six situations wearing one answer**: nobody is being asked, this
seat has kept while others still decide their mulligans, the table is
`untimed` (`decision_timeout_secs` at zero — no number because there
is no limit), the table has not opened yet (no clock runs before the curtain,
below), the awaited seat is an AI chair, or the awaited seat is on the
**stand-in** clock rather than the decision clock. That last one is the one
worth stating: its socket is gone, so it is not deciding at all, and a
countdown drawn against it on everybody else's screen would name the wrong
thing happening. Zero would be a seat with no time left, which is why the
field is an `Option` and not a sentinel.

### Every seat's clock, at every seat (`PlayerView::clocks`, 08.10.2026)

The owner: every player's plate shows, to every player, the time that player
still has. `decision_remaining_ms` cannot carry that, because it names one
seat — the one this view waits on, which during the opening mulligans is this
seat or nobody — so a seat that had kept never saw who was still thinking.
`PlayerView::clocks` is a list of `SeatClock { seat, remaining_ms }`, in seat
order, one for every seat on a decision clock now: during the mulligans every
seat still deciding, from turn 1 on the awaited seat. Same numbers, same
rules, read in one place (`Session::running_clocks` →
`Session::decision_remaining_ms` per awaited seat): relative milliseconds
from the moment the view was built, and no entry wherever that seat's own
number would be `None` (an AI chair, an untimed table, the stand-in window,
the curtain still down). Public, as `decision_remaining_ms` is: who is
deciding is already on the table (`awaiting`, `deciding`). Socket views only;
an agent's view carries none (#87).

Additive: `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, so an
older client ignores it, a newer client on an older engine reads it empty,
and `VIEW_VERSION` stays 55 (the wire-shape pair is re-recorded).

### Why the number is handed in rather than read

`baylee-gamehost` may not read a wall clock. The rules kernel is
deterministic and a session that timed itself would replay differently on
every machine, so the one value here made of elapsed time arrives from
outside: `EngineRunner` resolves it and `Session::set_decision_remaining`
stores it, per seat, **with the `Session::asked_at` it was true of**: the
`decision_seq` at which that seat was asked the question it owes.

That anchor is the whole of `Session::decision_remaining_ms`. A reading only
describes the question it was taken for, so once the question has moved the
reading is discarded and the seat is given the table's whole allowance — a
question just asked has had no time taken off it. Without that branch the
first view of every new question would carry the previous question's
leftovers, and a seat would be shown four seconds to answer something it was
asked a moment ago. It is anchored to a count of questions and not to a
timestamp for the reason that counter exists at all: it counts *questions
asked* rather than frames sent, so an opponent's priority hold cannot wind it.

An expired decision clock cancels a cancellable cast or automatically
assigns the rest of the current creature's combat damage. The session
finishes consecutive shares of that division only, keeping each accepted
answer in its record. Ranked uses these two actions for their respective
questions. Its other decision and disconnect deadlines use the ranked
forfeit policy.

### Every seat is asked its mulligan at once (view version 32)

Before turn 1 every seat owes its own `Mulligan`, and later its own
`MulliganBottom` (`Engine::awaited`, `Engine::pending_for`), and a pump sends
each socket seat its own `ChoiceRequest` at the same time. The house answers
its chairs first, so an AI chair keeps while a human is still deciding. Each
seat is on its own clock (`EngineRunner::clocks`, one per awaited seat), and
the anchor is per seat for exactly this window: one seat's keep moves the game
without asking any other seat anything new, so a clock anchored to the shared
`decision_seq` would restart every other seat's deadline at every keep.
`Session::asked_at(seat)` moves only for the seat that answered and for a seat
asked something it was not asked before; outside the window every move asks
the one awaited seat anew, exactly as the shared count did. A seat's expired
clock keeps its hand (`choice::timeout_answer`, #258).

The views follow. `PlayerView::deciding` is the set of seats that have
neither kept nor left, empty from turn 1 on. While it is not empty,
`PlayerView::awaiting` is per seat: this seat while it still has a question
open, `None` once it has kept. So `decision_remaining_ms` is this seat's own
remainder or nothing. A seat that has kept is told no other seat's clock,
because with several clocks running a bare number would not say whose it is.
Another seat's progress reaches a view only as `deciding` and as its hand and
library counts; what it is asked and the cards it looks at stay with it.
`baylee_gamehost::view::awaiting_for` and `view::deciding` are what every host
passes into the `SeatContext`.

The resolution happens twice per frame, and the second time is not
redundant. Registering a socket moves the awaited seat off the reconnect
window and onto the decision clock, and that happens after the frame has
arrived and before any view is built — including the snapshot a resyncing
player is sent, which is the one view in the system whose whole job is to
tell a returning seat where it stands. That clock is a whole one, or at a
ranked duel what is left of the question (§"Gateway-hosted ranked duels").

### Guarded answers on an ordinary seat socket

A freshly started ordinary or single-host Ranked engine advertises guarded
answers by including `ChoiceRequest.decision_id` on each actionable question. Zero is a valid
opening ID. The value comes from `Session::asked_at(seat)`. It stays stable
through view updates, socket reconnects and another seat's opening keep.
A client can use the operation once the curtain opens. A missing field
means the client must withhold guarded submissions. This also covers older
engines, replicated Ranked, Tower and challenge tables, terminal messages and games
reconstructed from a stored record.

The client sends a `GuardedAction` with that decision ID, a strictly
increasing request ID for its seat and the encoded `PlayerAction`. It
keeps one request outstanding. The engine resolves the seat from the
authenticated socket, compares the decision ID and applies the answer in
one synchronous operation. Standing automation settings use their existing
input path. The sender receives an `ActionReceipt` before any view,
participation ending or game ending produced by the action.

| Receipt status | Meaning |
| --- | --- |
| `accepted` | The rules applied the answer. Wait for the next offer or the end of the game. |
| `illegal` | The rules refused the answer or the payload could not be read as a move. The current offer remains available. |
| `stale` | The seat no longer owes that question. Use its current offer. |
| `conflict` | The latest request ID already names a different decision or normalized action. |
| `outcome_unknown` | The engine has no retained receipt for this request. Resynchronize the seat before submitting against a new offer. |

A seat socket that loses a reply can retry with the same request ID,
decision ID and action. The live engine retains the latest receipt for
each seat across socket reconnects. A matching retry returns just that
receipt. A subsequent request evicts the previous receipt, and an engine
restart loses the receipt window. Only an authoritative receipt establishes
whether a particular request took effect.

### A clock-shaped field must not reach a rules decision

The host builds this number into the views it sends to sockets and leaves it
`None` in the views it hands its own agents. `HeuristicAgent::act` takes a
`PlayerView`, so an agent that read a remainder would answer the same
position differently on a slow machine than on a fast one — legally, and
invisibly, because nothing about the resulting play looks wrong. Machine
speed is not an authorized input to a decision; the invariant is that with
identical authorized inputs an agent's answer cannot change, and it is the
same invariant as the house AI drawing from the game's own seed.

Anyone adding another field of this shape to `PlayerView` inherits the rule:
if it is made of wall time, it belongs in the views that go to sockets and
nowhere else.

### The two limits, stated at join (view version 26)

The remainder above is what moves; `GameStatic::decision_secs` and
`GameStatic::reconnect_secs` are what it starts from. Since a room picks its
own clock they are per table, and until version 26 a client was told neither.

**Join is the only moment for the reconnect window.** A client is
disconnected for exactly the window it would be counting, so no in-game
payload can reach it while the number matters. That alone puts it on
`GameStatic` rather than on a view.

**And the lobby row is not enough for either.** `GET /lobby/games` has
carried `clock: { decide_secs, reconnect_secs }` since the room learned to
pick a clock, but three ways into a game read no lobby row at all:
`xtask dev-table`, a rematch, and taking over an AI chair. A seat sheet fed
from the listing would be right for a lobby game and blank for the rest,
which is the kind of half-working that is noticed by the first player to
take a rematch.

So they ride the payload every seat gets on every socket, beside the roster
and the print table — the same shelf as everything else that is known at
join and constant for the game.

**Both are `Option<u32>` because the house rules spell *no limit* as zero,**
and zero on a screen reads as the opposite: a seat with no time at all. A
gateway room cannot choose either zero for the window
(`clock::MIN_RECONNECT_SECS` is 10) but a local harness can, and the payload
has to be honest about a table this gateway did not make. One reading,
`view::no_limit_is_none`, does the translation, so no client has to know that
the rules and the wire disagree about how to say "never".

These are the *room's* numbers and `PlayerView::decision_remaining_ms` is the
*question's*; they are deliberately not one field. A fraction of the limit
would show a thirty-second table its clock for three seconds, which is why
the limit is stated once here and the warning threshold is flat.

## Why a seat lost, and who answered for it (#83)

`SeatView::loss` is why a seat is out of the game, and `None` while it plays
on: `Life`, `EmptyDraw`, `Poison`, `CommanderDamage`, `Conceded`, or `Effect`
when an effect said the seat loses, such as a pact left unpaid (CR 104.3e).
The type is `LossCause`, a mirror of the engine's `LossReason`, so an engine
rename cannot move the wire. It replaced the bare `has_lost` flag, which is now
the method `SeatView::has_lost()`. It is public, because a seat going out is
announced at a real table and so is why. The engine keeps the first loss:
a seat that is already out and then concedes still lost the way it lost.

`SeatView::house_answered` is who answered the seat's most recent decision
in its place: `Clock` when its decision clock ran out with the socket
attached, `StandIn` when the socket was gone and the house was holding the
chair. `None` means the seat answered its last decision itself.

- **It clears only on the seat's own next answer over a socket.** Reconnecting
  does not clear it (the last decision is still the house's until the player
  makes one), and neither does an automation setting, which is not an answer.
- **An AI chair never carries it**, driven or not. The roster's `is_ai`
  already says the house plays that chair.
- **It freezes at a loss**, because a seat that is out is asked nothing more.
  That is what lets a client draw a loss to the clock as one:
  `loss.is_some() && house_answered == Some(HouseAnswer::Clock)`.

**The host records it; the engine does not know.** The engine has one door,
`apply(player, action)`, and takes an action without asking who produced it:
a rules kernel with a second door would have a second set of rules. Only the
session knows which answers were its own, so it records them.
`Session::answer_by_clock` is the clock's door: `EngineRunner` calls it when a
`Deadline::Decide` expires, and it refuses (answers nothing) when the seat it
names is no longer the one being asked, so a timer that fired after its
question moved on cannot take another seat's decision. A stand-in is marked
where `Session::pump` plays it. Both marks are set before the views of that
answer are built, so the frames that carry the answer also say who gave it.

**What the clock answers** (#258). The answer that does nothing, where the
question has one (`baylee_engine::choice::timeout_answer`): pass priority,
attack with nothing, block with nothing, keep the hand, and "no" to a yes/no
whose decline leaves things alone (`YesNoPrompt::declining_does_nothing`).
The attack timeout chooses a legal declaration satisfying
`ChooseAttackers.minimum_required` (or every legacy `required` creature when
that field is absent), respecting `alone` and defender limits. The block
timeout uses the question's `obeying` blocks, so the engine accepts both. The house answers
the rest: a discard, targets, a search, an ordering, and the two commander
questions, where declining would cost the commander. The house also answers
if the engine refuses the do-nothing answer (`Session::answer_by_clock` →
`by_clock`), which a requirement a question does not state could one day
cause. A stand-in
is still the house in full. Until #258 the clock was the house in full too,
and it cast a timed-out seat's spells for it. A client needs no field to
know the clock's answer: it calls `timeout_answer` on the `Pending` it was
sent, and draws the countdown on the button that sends that action.

Two things this does not do. **A replay does not carry it**: a replay
re-applies actions, and who produced an action is not in the journal. That
comes with the game log (`docs/proposals/game-log-design.md`). **Nothing escalates**: the
clock answers one question at a time, as often as the seat keeps timing out,
and a player who never answers is answered for until the game ends. Whether a
run of clock answers should become a stand-in or a concession is a table
policy nobody has decided.

`EndReason` is unchanged. It says how the *game* was decided (CR 104), which
is the same sentence for every seat; why one seat lost is that seat's.

## Commanders (view version 13)

`SeatView` used to carry `commander_casts: Vec<u32>`, and it was two things
at once: built as `GameState::commander_casts` — one running total per
*seat*, which is what Commander's Insight counts — and read by the client as
the per-commander tax, indexed by the card's slot in the command zone. At a
duel where both seats have one commander the two shapes coincide exactly, so
the mistake was invisible: every seat but the first drew seat 0's number, and
a seat with partners could not have drawn the second commander's at all.

It is now `SeatView::commanders`, a `CommanderView` per commander — `object`,
`card`, `name`, and the `casts` that CR 903.8 charges `{2}` apiece for, taken
from `Commander::casts` where the tax actually lives. A client matches it to a
card by `object` and never by position. Beside it, `commander_damage` is the
second life total CR 903.10a defines: `CommanderDamage { source, amount }` for
each commander that has hit this seat, public to the whole table because
twenty-one is a number everyone at it is counting.

`PublicObject::commander` and `HandObject::commander` mark the card itself.
Strictly redundant — the ids are in `SeatView::commanders` — and carried
anyway, because every renderer that draws a card already holds one of these
and would otherwise need the seat list threaded down beside it; the gamehost
test asserts the two never disagree. It is also in `ObjectSummaryKey`, so a
commander never collapses into a stack with an ordinary copy of itself.

Unlike `PublicObject::card` beside it, the marker is **not** gated on what the
seat is entitled to see, and neither is `CommanderView::card`: CR 903.3
designates a commander openly, so every seat learned this identity from the
command zone before the first turn and is told it again in every zone —
including its owner's hand, where declining CR 903.9b leaves it. Gating one of
the two and not the other would have been worse than either answer, because
they are one claim.

Manifest is the case that will break this, and gating the marker would not
have fixed it. A commander manifested off a library is a card nobody
announced, and `CommanderView::object` names its handle: blanking the card
field still leaves it identifiable by cross-reference against the face-down
permanent. That needs the handle hidden too, and nothing sets `FACE_DOWN` yet.

`PlayerView::prints` walks the commander lines, which it has to. That hand is
a zone no other seat's view walks, so without it a seat is told a card
identity whose printing it was never given, and draws a hole where the card
should be.

## What an ability on the stack says it does (view version 17)

`StackItem::Ability` carries a third field, `text: Option<StackText>`, and
what it names is a **sentence of a printing**: `{ face, line, of }` — which
face of the card the ability was printed on, which of that face's sentences
it is, and how many sentences that face has. The client owns the text in the
player's own language, so the host sends a coordinate rather than prose and
nothing on this wire has to be translated.

It is a field beside `ability` rather than more of `AbilityRef`, and that is
the whole design. The handle above is what a **standing answer** is filed
under: it names an ability across games and across printings, and it is a
wire constant for exactly that reason. A sentence index is about one
printing's text — a different printing of the same card can lay its lines out
differently, and a reprint is free to. Putting one inside the other would
make every stored answer depend on which piece of cardboard was in front of
the player when they gave it.

`of` is the guard, and it is why the field is a triple rather than a pair.
An index out of range is caught by anyone; the case that needs catching is a
text one sentence *shorter*, where the index lands in range and points at the
sentence beside the right one — precise text that is confidently wrong, which
is worse than the label it replaced. So the count travels with the index and a
text of a different length is refused whole. The count is of the **English**
text, because that is what the host generated its table from
(`baylee_cards::lines`), and a translation that splits its lines differently
is a translation the client will not index into.

The face is the one that is easy to get wrong, and the trap is that the wrong
answer is right most of the time. An ability on the stack is independent of
its source (CR 113.7a): the source may have transformed, or left the
battlefield entirely, while the ability waits. Reading the source's *current*
face therefore names a sentence the ability never came from — and on a card
whose two faces have the same number of sentences, `of` cannot catch it,
because both counts are English. The host answers from the ability list the
object took with it when it went on the stack (CR 608.2), which
`crates/baylee-gamehost/src/view.rs` recovers the face from by identity.

The field is absent — and the client falls back to the label it drew before —
for an ability whose source is a token, a token copy or an emblem (there is no
printed card to index into, CR 111.1 and CR 114.2), for one a continuous
effect granted whose granting sentence is not known, and for a keyword ability
that is printed as a word rather than as a sentence of its own.

**A triggered ability a continuous effect granted** (Sheltered by Ghosts:
"Enchanted creature … has lifelink and ward {2}", owner's QA 06.12.2026,
#17) goes on the stack as a synthetic ability of the permanent that has it,
and its `ability` is that permanent's card at `AbilityRef::SYNTHETIC`, the
handle a standing answer is filed under. Its sentence is printed on the
grantor (CR 113.10), so `rules` names the **grantor's** face and `text` the
grantor's granting sentence where the host knows it
(`baylee_cards::lines::ward_grant_line`: ward, read off the compiled English
Oracle, the one sentence of a face granting ward and no other trigger that
says the word, its own ward line aside); elsewhere `text` is absent. So
`rules.card != ability.card` says "granted" and nothing else does: a copy's
ability names the copied card in both. A grantor the seat may not know (face down) is named by nothing, and
the entry then carries no `ability`, `rules` or `text` at all. A permanent
that prints ward (`Ward {2}`) names its own face and its own keyword line, the
ward trigger told apart from the permanent's other synthetic triggers by what
it is about: the one spell or ability on the stack that targeted it. No field
was added and `PROTOCOL_VERSION` is unchanged: a host from before this sends
`rules` and `text` absent for both, as it did. So does this host for a game
below rules revision 1 (`HouseRules::rules_revision`: training, evaluation,
Tower, the Daily and Weekly packages, every record played before it), because
the trained AI hashes each observation over the whole view and such a game
must be seen byte for byte as when it was recorded (owner, 08.12.2026).

## The game log (view version 33, #262)

Each seat gets its own game log: what happened, as far as that seat may know
it. It travels in `StateDelta.log` as a `baylee_view::LogTail`, **beside**
the view and never inside it. `PlayerView` stays a snapshot, and an agent that
answers from a view never sees a log line: the host sends a log only to a
seat answered over a socket (`gamehost` pins that, a chair the house holds
for an absent player included).

- **Built by the host, from the journal.** `Session` reads the engine journal
  after every action it applies and turns it into log lines. A line carries
  players and cards, never text: the client writes the sentence in its own
  language, with card names from its card text.
- **Every line is dated (view version 36, #300).** `LogEntry::at` is when the
  host wrote it, in milliseconds since the Unix epoch. The host reads no
  clock: its caller tells it the time before every call that can write a
  line (`Session::tell_time`; the engine-server with the wall clock, the
  client's `LocalHost` through `web_time`), and 0 means nobody ever did. A
  folded line keeps the time of its first. Tests tell a fixed time.
- **A view and its lines travel together.** `log` is empty when there is
  nothing new.
- **A seat may receive several frames with the same `seq`.** A tail holds at
  most `LOG_TAIL_CAP` lines. When more are waiting, the host sends them in
  several `StateDelta` frames in one go: the first with the view, the others
  with no view and the next part of the log under the same `seq`. That happens
  at the end of a game too, where no later view could carry what is left.
- **A client reads `log` from every frame**, one with no view included.
- **Appending by `from` is idempotent.** `from` is an index into the seat's
  log. A client appends a tail whose `from` equals the length of what it
  holds, skips the lines it already holds when `from` is less, and marks a gap
  when `from` is more (and does not guess what was in it). Receiving a line
  twice therefore changes nothing, and the host relies on that:
  - a socket that attaches is sent the whole log from 0 with its first view
    (`Session::retell`);
  - a snapshot (a lagging socket's resync, `ResumeGame`) carries every line
    the seat has been sent, from 0, and marks nothing;
  - a refused answer is handed its question back with no log at all
    (`Session::reask`): a refusal lost no frame.
- **A line never changes once it may have been sent**, so every seat is told
  the same line at the same index.
- **Repeats fold.** A run of up to eight lines that says again what the run
  before it said folds into it, each line counting its `repeat`; a life total
  or a counter changing the same way again, from where the line ended, folds
  into one line spanning the change. Only lines every seat is told in full
  fold: whether two private lines were the same is itself private. The
  engine's own endless loop runs thousands of times before it is broken, and
  `log::tests::an_endless_loop_is_a_few_lines_long` holds that game's whole
  log to 16 lines.

### What a line may say to a seat

A log line names an object exactly as that seat's view would have shown it at
the moment it happened, and never more. `LogObject` has the view's three
shapes:

- `Known { id, card, token, name }`: the seat may know what it is. `token`
  is the registry token (`PublicObject::token`), so a client can show a
  token that has left the battlefield since.
- `FaceDown { id }`: a face-down object the seat may not look at (CR 708.5).
  It keeps the handle the view shows, so a line can point at it on the table.
- `Hidden`: a card the view does not show this seat at all (a library,
  another player's hand). It has **no handle**, so nobody can follow a card
  from the draw that hid it to the cast that shows it. How many cards were
  drawn is still public.

Whether a seat may know is decided once, when the line is built, from the
zones the object was in: a move is known to whoever either zone showed it to,
and a card revealed on the way (a search for anything narrower than "a card")
to everyone. A line is only ever made *less* specific for a seat, never more,
and a line that names an ability names it only to a seat that may know its
source. A face-down card's entitlement is the view's own `may_know_card`.
`gamehost/src/view.rs` tests each rule. A printing a seat first meets in its
log is earned as one met in its view: `GameStatic` goes out before the frame
that names it.

On a public reveal, `reveal_context` can name the hand or library all the
cards came from. The first move after the reveal in the journal batch gives
the origin before the move. Mixed or uncertain origins and cards belonging
to another seat leave it empty. The cause can name an already public card
when the journal records the resolution, search and reveal in succession,
or explicitly names the effect revealing that draw. A private look or
search adds nothing. The version-113 layout omits this field.

### What gets a line

Turns (a header per turn), lands, spells, abilities put on the stack,
counters and spells that did not resolve, draws, discards, zone changes
(mill, dies, exile, bounce, entering), tokens created, damage, life, counters,
attackers and blockers, control changes, transforms, reveals, shuffles, dice,
losses and their reason, the end of the game, loops, and day/night.

The host adds what the journal does not know: a seat taking a mulligan and
keeping (counts only, which are public), what a seat's decision clock
answered when it ran out (the answer that does nothing by name, or "chosen
for them" where there was none), and a seat's player leaving the house to
answer for them and coming back.

Left out as noise: mana produced, tapping and untapping, steps, phasing, a
spell moving to the graveyard as it resolves, the table as the preset laid it
out, and cards moving between libraries and hands before the first turn (the
mulligan lines count those).

Told once: a discard and a land played are each one line, and the move that
carried the card is not written again. The play says where the land came
from, as a cast says where the spell did (`LogFrom`: the zone and whose it
is), read off the move that came first in the same action; a spell that was
nowhere before the stack says nothing. A card put into a library says where
in it (`LogPlace`: on top, on the bottom, or counted from the top), which is
public even while the card is not. Cards put into a library that is then
shuffled in the same action are "shuffled in", and the shuffle is no line of
its own; a search that takes a card out and shuffles keeps its shuffle
line.

### Modes, targets, phases and the kind of an ability (beta.8)

Players were not told which mode an opponent chose (the owner's report on
Archdruid's Charm, 12.10.2026), nor what anything was aimed at, though both
are announced to every player (CR 601.2b–c, 602.2b, 603.3c–d). One view
version adds three things, each defaulted on the wire:

- **`LogEvent::Aimed { controller, source, ability, rules, modes, targets }`**,
  written right after the cast or the ability line where the spell or
  ability has modes or targets by the end of that action, and again
  whenever they change while it is on the stack. A trigger's targets are
  asked in a later question, so the host keeps every spell and ability on
  the stack that a line named (`GameLog::aims`) and compares after every
  action; a changed spell (a retarget) is announced again the same way.
  `modes` is the chosen set as bits (`GameObject::modes`, or the single
  `mode_index`), `rules` the card they are printed on (for a copy the copied
  card, CR 707.2). The source and every object target carry their own
  audience, as every line's objects do: a face-down target is told as
  `FaceDown`, and where the seat may not know `source`, `rules` and `modes`
  are taken out (`Line::told`). A rule's own trigger (prowess, ward)
  carries the object it is about as an internal target and is announced
  with none.
- **`LogEntry::phase`**, the phase the line happened in, read off the
  journal's own step changes (`GameEvent::StepChanged`), so a client can
  group a turn's lines; `None` for a turn's heading and the mulligans. Two
  lines in different phases never fold.
- **`LogEvent::Ability::activated`**: `Some(true)` for an activated ability
  (CR 602), `Some(false)` for a triggered one (CR 603), read off the
  definition the ability was put on the stack from; `None` where it cannot
  say.

The same view version gives `ObjectStatus` a fifth bit beside CR 110.5's
four, `NO_ABILITIES` (16): set where the projection says the permanent has
lost all its abilities (`Characteristics::abilities_lost`, CR 613.1f), never
on a face-down permanent. The printed text a client shows cannot say it.

A land whose entry asks a question first (enters tapped unless…, a
shockland's life) is recorded played before it moves, sometimes actions
before. Its play is now written when it moves, with where from, instead of
"played a card" while it was still in a hand followed by a move line. And
the journal records a player's life loss before the damage that caused it:
where the two are the same player and amount, in one action, the damage
line now comes first (`GameLog::cause_before_effect`). Each damage keeps its
own life line: when several creatures deal combat damage to one player at
once (CR 510.2), the log reads damage, life, damage, life, …, and a life line
told after damage to that player never folds the next creature's loss into
it. The same damage again and again (a loop) still folds into one counted
pair. Only the order and folding of lines changed; no field did.

### What a line cannot name

The host reads identities just after each action. It remembers every object
a line has named and every object that stood in a public zone after any
action, so a token that dies later, or a permanent that leaves the game with
its owner, is still named as every seat saw it. What it never saw at all is
lost:

- an object made and gone within one action (a token, a spell copy) is told
  to every seat as `Hidden`, with no handle, the same as a card nobody may
  see;
- a line that needs such an object's owner or controller (its creation, its
  move) is left out. A draw still counts every card drawn;
- an ability that has left the stack before the log read it is named by its
  source alone (`ability: None`).

A triggered ability with no source, the monarch's two (CR 726.2), gets no
line of its own; what it does has its lines. The crown moving is one of
them: `LogEvent::BecameMonarch { player }` (view version 55), told to every
seat, once per change. Who holds it now is `PlayerView::monarch`, in every
seat's view.

Measured over self-play on 2026-09-25
(`session::tests::the_log_measured_over_self_play`, release, one seat played
by the house's own answers and sent a view after every pump as a socket is):

| | acceptance decks, 20 games | one game per implemented card, 2,231 games |
|---|---|---|
| objects named | 6,706 | 296,576 |
| told as `Hidden` for want of a name | 0 | 0 |
| lines left out for want of an owner | 0 | 12 |
| abilities named by their source alone | 0 of 994 | 0 of 2,875 |
| views sent to the seat | 10,138 | 798,055 |
| of those, with more lines than one frame carries | 0 | 0 |
| most lines in one pump | 90 | 62 |

## A teammate's hand (view version 34, #265)

"Teammates may review each other's hands and discuss strategies at any time"
(CR 808.5, CR 809.7, CR 810.5). Here that permission is used by choice: a
seat shows its hand to the teammates it picks, and a teammate may ask to be
shown it. Everything below is per seat and the host's alone. The engine is
never asked, so a setting enters neither the journal nor the snapshot hash,
restarts no decision clock, and leaves a replay exactly as it was.

**The message** (`PROTOCOL_VERSION` 3): `SeatSettingMsg { setting }`,
player → engine inside `SeatFrame`, forwarded unread like everything else a
seat says. `setting` is a `baylee_view::SeatSetting`:

| setting | JSON | meaning |
| --- | --- | --- |
| `ShareHand(SeatSet)` | `{"ShareHand":2}` | show my hand to exactly these teammates (a bitmask: 2 is seat 1, 0 is nobody) |
| `RequestHand(PlayerId)` | `{"RequestHand":1}` | ask seat 1 to show me their hand |
| `DeclineHand(PlayerId)` | `{"DeclineHand":1}` | turn down seat 1's request |
| `ShareHandOnce(SeatSet)` | `{"ShareHandOnce":2}` | show seat 1 the cards in my hand now, once (0 withdraws every such snapshot) |

`ShareHand` names the whole set, so showing, withdrawing and accepting a
request are one message. Showing a hand to a teammate who asked answers the
request.

`ShareHandOnce` was added after the other three and stays last: the binary
encoding names a variant by its place, so an older client's settings keep
their meaning, and an older engine refuses the new one as unreadable. It
freezes the cards in the hand at that moment: the teammate keeps seeing those
of them still in the hand, and nothing drawn later. `ShareHand` to a set that
leaves a teammate out, or `DeclineHand` of that teammate, withdraws the
snapshot shown to them.

**The table's rule** is `HouseRules::hand_sharing` (additive, omitted at its
default `Allowed`): `OnceOnly` refuses a non-empty `ShareHand` and allows
`ShareHandOnce`; `Disabled` refuses every share and request. A table hosted
through a room is `Allowed`, because the room does not offer the choice yet.

**The answer is the views it changed**, to each seat whose view changed, with
a new `seq`, and nothing else: no question is re-sent, so a teammate's share
never resets a seat halfway through an answer. A setting that changes nothing
(the set already in force, a request already made or already met, a decline
of nothing) is answered with nothing and costs no view. A refused setting is
answered with an `Error` to the seat that sent it and to nobody else, and no
re-ask, because the seat submitted no answer and still holds its question.
It is refused when:

- the seat has left the game, or the game is over;
- it names a seat that is not a teammate still in the game (a seat on no team
  has no teammates);
- it would show a hand to a chair the house AI plays;
- it asks again in the same turn it was turned down (from the next turn on,
  it may).
- the table's rule refuses it (`hand sharing is disabled in this mode`, or
  `continuous hand sharing is disabled in this mode; use one-time sharing`).

It is heard **before the curtain** as well: it is no decision and runs no
clock. Its views are the ones `Session::show` builds, with no pump and no
question.

**The view** carries four fields, all of them per viewer:

- `shared_hands`: hands revealed by rules or voluntarily shown by teammates,
  each as `SharedHand { player, cards, public }`, where `cards` are the
  `HandObject`s the owner's own view has. `public` defaults to false for older
  frames and marks rule-based visibility (for example, Revelation);
- `hand_shared_with`: whom this seat shows its hand to;
- `hand_requests`: the teammates asking this seat, not yet answered;
- `hand_requested`: the teammates this seat has asked, not yet answered.

Voluntary sharing requires all of these: the owner shows the hand to that
seat, the two are on one team, and both are still in a game that is still
going. A rule-based reveal independently makes the hand public. The union
contains each owner once; ending the rule reveal preserves any voluntary
sharing still in force. A hidden hand stays a count in `SeatView::hand_count`. Its printings reach the seat in a
`GameStaticMsg` before the view that shows them. That includes a seat coming
back from away, which may be sent a read-only snapshot.

**Who answers for a chair:**

- *A chair the house AI plays* shows its hand at once to a teammate who asks.
  Showing its own hand changes nothing its agent sees. It is never shown a
  hand, and cannot be named in `ShareHand`.
- *A chair the house holds for an absent player* keeps what the player set.
  A request to it waits for the player: the house does not decide about a
  person's cards.
- *A driven chair* answers over a socket, so it asks, shows and is shown as a
  player does. Released back to the house, it follows the first rule: every
  share made to it is withdrawn, and every request waiting on it is accepted.

**The house's agents receive public reveals, but no voluntary disclosures.**
`Session::agent_view` includes only rule-revealed `shared_hands` and leaves
the three sharing/request sets empty. `Session::show_hands` adds voluntary
shares on the socket path, and `view_for` and `observe_view` add them for a
seat answered over a socket or by an external model; a house chair is never
given one. The seat bridge's `house_view` retains entries
marked `public` while removing voluntary shares (`docs/house-ai.md`).

**The game log is unchanged.** Showing a hand shows the cards it holds now,
not how they got there, so a teammate is not retold the lines naming
earlier draws. While a hand is shown, the view names a card that the log
line for its draw still tells that teammate as `Hidden`. That leaks nothing
and adds no knowledge after the fact.

A seat socket has a burst allowance of 512 frames and then 240 frames per
second (#284), counted across game and transport frames. Exceeding the
allowance closes the socket with code 1008. A client that downloads an update
beside a game sends its seat's socket a WebSocket ping a second, which counts
as any frame and which the gateway, or behind Central's relay the gateway
behind it, answers by itself. The lobby, spectator and chat
sockets count their frames the same way. Beneath the frames, every socket a
player opens is read at a pace, in whatever pieces a message comes: a seat's
at 512 KiB a second at most, after 4 MiB at once; the chat's at 256 KiB, after
2 MiB; the Adventure's at 128 KiB, after 256 KiB; the lobby's and a
spectator's, which have nothing to say, at 16 KiB, after 256 KiB. What comes
in one read counts for 256 bytes at least. A client
that sends more is read later and not closed, unless some 4,000 reads in a row
above the pace bring less than that. A seat or an Adventure link
within its own limits never waits, nor does a chat within what it may send at
once. An address may hold 256 players' sockets, beside the 32 of an account
or seat token; past that the upgrade is refused with 429. Changing a sharing setting still
builds the teammate's views; only settings that change nothing are free.

Tests: the hidden-information guarantees are in `crates/baylee-gamehost/src/view.rs`,
one per rule ("a teammate's hand is shown only while it is shared"). The
chair rules, the decline, the no-op and "moves nothing in the game" are in
`session.rs`, and the frame before and after the curtain is in
`baylee-engine-server`.

## An AI seat's reasoning

A seat bridge (`baylee-seat`, `docs/llm-seat.md`) may send `AiLog { note,
thinking }` beside an answer its mind made: the note it wrote (the answer it
chose, what it said, tokens and time) and the model's reasoning. It is a
debugging and sparring tool, and it exists **in debug builds only**
(`cfg!(debug_assertions)`; the owner's decision of 06.10.2026):

- **Traitor tables keep reasoning private in every build.** The bridge
  sends no reasoning and the engine drops every incoming `AiLog`. A model
  can name the role it alone was shown.
- **Other tables in debug builds.** The engine-server forwards it to
  every other attached seat, the other side included. A model reasons over
  its whole view out loud, its hand and what it scried, so a debug engine
  hands every seat hidden information, on purpose: never host a game for
  people who did not come to watch the AI think on a debug engine-server.
  Never back to the sender, never to a seat without a socket, and never
  into the game log, a view or a record.
- **Release builds: none.** The engine-server drops every `AiLog`, the
  bridge sends none, and the client queues none, so its panel's door never
  stands. Release is what is deployed and what CI's `test-release` job
  runs, so a release build never hands one seat's reasoning to another.
- **The engine names the sender.** `AiLog.seat` is overwritten with the seat
  the frame came from, so a socket cannot speak in another seat's name.
- **The bridge sends it for its model's answers only.** Not for a standing
  answer, a plan's next tap (the mind's answer, made with no model time)
  or the house's; each one counts against the seat socket's rate like any
  frame, and its note and reasoning are cut at a character boundary to
  16 KiB each, well inside `MAX_SEAT_FRAME`.
- **Not a move.** No journal, hash, clock or pump; it is heard before the
  curtain as after.

The client shows it in the AI log panel (`hud/ledge/ai_log.rs`, lines from
`client-core::aisaid`, which cuts them at a character boundary to what a
panel holds), whose door stands in the tray once something has arrived;
a release client spawns no panel and queues nothing for one.

Tests: one for each build at each of the three ends, `cfg`-guarded so that
`cargo test` and CI's release run each check their own: the engine-server
(every other attached seat, named as the sender; nobody), the bridge
(`baylee-seat`'s `seat/tests.rs`: sent beside the model's answer; never)
and the client (`log_feed_tests.rs`: queued and its door standing;
dropped).

`PROTOCOL_VERSION` does not move, as it did not for `FlushRecord` (#323): an
older engine drops a seat message it does not know (`seat_frame`'s `_` arm),
and an older client decodes an envelope with no message and passes over it.

## Who answers a seat, as it says

A seat socket says what answers it: `SeatMind { kind, provider, model,
effort, level }`, player → engine inside the `SeatFrame` like `SeatReady`.
It is for the game's record (§"The game record (#315)"), so a replay or
training reader knows which model made which action (the owner, 06.10.).

- **Kinds.** `human` (the client, `crates/baylee-client-table/src/net.rs`),
  `house` with its `level`, `scripted`, `llm_api` (`provider` `anthropic`
  or `openai`, the exact `model` id, `effort`) and `llm_cli` (`provider` the tool, `model`, `effort`), which stays on the wire
  only so that records and replays made before 08.12.2026 are read: no seat
  declares it any more. Built by `baylee_seat::declare` from what the
  bridge plays. A paired MCP companion sends `mcp` with all four text fields
  empty. The record identifies the controller transport. Ranked model
  eligibility is established separately.
- **When.** Once on every socket, before its first answer, and again
  whenever it changes. The client puts it first in each socket's outbox
  (after a redial's `Resume`, since a mid-game redial sends no
  `SeatReady`); the bridge sends it beside its `SeatReady`, which it sends
  on every socket, and `SeatCore::declare` sends a swapped model at once. The engine writes a line only when the declaration
  differs from the seat's last; a socket that reconnects and says the same
  writes nothing.
- **Self-declared, and checked for its shape only.** Nothing proves a
  client is what it says, and the record says so: the line is
  `declared_mind`. `baylee_protocol::mind::fault` is the one check (the
  engine refuses by it, the bridge and the client test what they send by
  it): a kind is said; each field is a short word (32 characters, 100 for a
  model) of letters, digits and `-_.:/@`, so no space (no prompt), no
  control or bidi character, no `://` (no address, with or without a
  password in it), and nothing `shaped_like_a_key` (the predicate the
  settings file uses, now in `baylee-protocol` and re-exported by
  `client-core::llmseat`). There is no field for an address, a key or a
  profile name. A refused declaration is dropped and logged without its
  text; it is not answered with an `Error`, which a seat reads as its
  answer refused. A seat's record holds at most `MAX_DECLARATIONS` (256).
- **Shown to nobody.** Not in a view, the roster, the game log or a frame
  to any seat; no `VIEW_VERSION` change. What the table already sees is
  the chair's name, whose prefix the bridge must sit under (`LLM-`,
  `HOUSE-`, `TEST-`).
- **Not a move.** No journal, hash, clock or pump; heard before the curtain
  as after.
- **`PROTOCOL_VERSION` does not move**, as it did not for `AiLog`: seat to
  engine only, an engine from before it drops it (`seat_frame`'s `_` arm),
  and no client is ever sent one.

In the record it is `{"kind":"declared_mind","n":…,"at":…,"seat":0,
"mind":{"kind":"llm_api","provider":"anthropic","model":"claude-opus-5-5",
"effort":"high"}}`, empty fields left out. A seat's first one comes before
its first input, so it heads the seat's part of the record (the header is
written before any socket exists); later ones are changes where they
happened. A declaration holds for the seat's `seat`-sourced inputs until its
next one; `clock`, `house` and `stand_in` inputs are the house's whatever
was declared, and `chair` lines say when the house took or gave back the
chair. A new socket that answers before it declares anything ends the last
declaration with `{"kind":"undeclared"}`, so an older client is never
credited with what the bridge before it said; a seat with no declaration
before an input is not known. Within a bridge, an answer its standing
orders, its house fallback or its least answer gave is sent like the
model's and goes under the declared mind; the bridge's transcript
(`--transcripts`) says per answer who made it (`docs/llm-seat.md`).

`RECORD_VERSION` stays 1: a record without declarations replays as it did
(`a_record_without_declared_minds_replays_to_the_same_game`), and a reader
from before them, which stops at the first such line as unreadable, is not
the build that wrote it; a record is replayed by its own build.

The gateway never decodes a `SeatFrame`, so `game_record_seat` gets no
column for it: a query by model reads the record.

## Client preferences (`/settings`)

Keys and standing orders follow the **account**, not the machine: a player who
rebinds confirm at home finds it rebound at a friend's table.

- `GET /settings` → the stored object, or `{}` for an account that has never
  saved any. Never a 404: the client's own defaults are the right answer, and
  making it tell two failures apart buys nothing.
- `PUT /settings` **merges** its body into the stored object, per top-level
  key (WG-5, since beta.6). The body is an object of top-level keys, no
  wrapper. Each key it names replaces that key's value **whole** (a keymap
  is one value; nothing is merged below the top level); a key whose value is
  `null` is removed (a `null` deeper down is a value and is kept); a key it
  does not name is left as it was. The answer is `{"stored": <bytes>}`, the
  merged object's size. Merging happens in one statement under the row's
  lock, so two saves naming different keys both land.

Why a merge and not a replace: a client from before a preference existed
sends its whole struct without that key, and under a replace it erased what
a newer client on the player's other device had written there. After the
merge a client can no longer drop a key by leaving it out; it sends `null`.
No client relies on omission.

The gateway keeps the object **opaque** and checks exactly two things: that it is
a JSON object, and that it — the patch and the merged object both — is under
16 KiB. It cannot check more, and should
not: knowing what a keymap is would mean linking `baylee-client-core`, which
is the client's brain and pulls in the engine behind it — the one dependency
the gateway does not have. The second reason is deployment order: a client
that learns to remember a new preference must not need a gateway release
before it can store it.

The shape is `baylee_client_core::prefs::Preferences` — a `Keymap`, the phase
rail's `PhaseOrders`, the `AutoRules` switches, the standing answers and the
display and sound choices — and every field of it is `#[serde(default)]`.
The client reads it **one field at a time** (`Preferences::from_json`): a
top-level value it cannot read costs that field, which falls back to its
default, and nothing else; a key it does not know is kept in
`Preferences::rest` and written back as it came, after the known fields. Only
text that is not a JSON object falls back to the defaults whole, because
preferences are a convenience, and a player mid-upgrade should get a working
keymap rather than a screen that will not open.

**What this does not make safe: changing the shape of a key that exists.**
A new key is safe across versions. A key whose type changes is not: the
older client reads the new shape as unreadable, falls back to its default,
and its next save writes that default, which the merge then lays over the
newer client's value. A preference that needs a new shape takes a new key.

Not stored here: the preview's size, the interface language, and the gateway
address. Those are properties of a *device*, they stay in the client's own
local store, and putting them in the account would mean a phone and a desktop
fighting over one number.

## v0 (M0)
Transport handshake + preset transfer:
`Hello{protocol_version, card_pool_hash}` / `HelloAck`, `JoinGame`,
(`Hello` was never sent and is gone since #271, its field reserved;
`HelloAck` is the seat socket's refusal frame now),
`ResumeGame{last_seq}`, `GamePresetMsg`, `Heartbeat`, `Error`, wrapped in
an `Envelope` oneof. Card references are `{card_index, print_ref}`;
`card_pool_hash` invalidates client caches.

## v1 (M3, shipped 2026-08-29)
`CreateGame` / `GameCreated`, `ChoiceRequest{game_id, seq,
pending_json}`, `PlayerActionMsg{game_id, seat_token, action_json}`,
`StateDelta` (reserved). **Design decision (documented, since replaced in part:
§"Views as patches"):** the full
engine choice taxonomy (`Pending`, `PlayerAction`) travels as
**serde_json payloads inside the protobuf frames** — the wire stays
binary protobuf, but the taxonomy evolves without proto churn. A typed
protobuf mapping of the taxonomy is a protocol v2 item, together with
per-player hidden-information filtering (`FullView`/`Delta`), timers
(`TimeExtensionRequest/Vote/Result`), `SetAutomationRules`, dev-mode
`DevCommand`, and spectator streams.

That seam has since paid for itself three times, and every time the feature
was filed under v2 before anyone checked what it actually touched: the copy
target re-choice (CR 707.10c), the agreed draw (CR 104.4i), and attacking
planeswalkers all shipped as `Pending`/`PlayerAction` changes with **no
proto change at all**. Before scheduling something behind protocol v2,
check whether it needs the wire or only the taxonomy the wire carries.

## Capabilities, not a dev flag

`GamePreset` carried `dev_mode: bool` — "enables `DevCommand`s (never in
normal lobbies)". Nothing ever read it, and it arrived **inbound** in
`GamePresetMsg`, so the one thing it could do was let whoever opened the
socket ask to be trusted. Field 3 is now `reserved`.

`SeatSpec::capabilities` replaces it: per seat, `Default` is nothing, and
the host is the only thing that grants any. `dev_commands` is what the
engine checks — `Engine::dev_state_mut(seat)` returns `None` for every seat
without it, where the old `state_mut_dev()` took no seat and asked nobody.
`see_hidden` is reserved for a judge or replay view and is granted by
nothing yet.

The gateway builds lobby presets with no capabilities at all, and
`gamehost::preset` has the test that says a wire preset cannot grant itself
one.

## AI views and private scouting

`HeuristicAgent::act(&PlayerView, &Pending)` uses the same filtered view as a
networked player. The host can additionally provide borrowed selected-effect
context and a private scouting report to an active house AI. A fair level
(every level but `seer`, `docs/house-ai.md` §"Fair by default, and the one
level that peeks") is told its own submitted deck and nothing hidden; only
`seer` is given the privilege of current hands, opponents' submitted decks
and library depth, and every list of levels labels it unfair. No scouting
report is added to `Pending`, `PlayerView`, `GameStatic`, or a protocol
envelope, so this does not change the view version. The decision context's
public part does ride beside a seat's question, for the seat it asks
(§"What a question is about").

The authorization lives in `gamehost::scouting::request`, which checks the
current controller and its level for every call. Only `SeatKind::Ai`
qualifies, and only at a level that peeks for anything past its own deck. A `Driven`
AI chair is being played by a human and is refused; `StandIn` belongs to a
human and is also refused. No network request can invoke this private module.
Reports have no serialization and are consumed for one decision without
teaching the print-disclosure table or retaining hidden cards in an agent.

Two fields moved into the view to make that possible, and both are things
a human client wanted anyway: `SeatView::mana_pool` (floating mana is
public at a real table, and the seat deciding whether to tap another land
needs it) and `PublicObject::mana_value` (what a spell on the stack
actually cost). That is **`VIEW_VERSION` 5 → 6**.

`play_game` moved from `baylee-ai` to `baylee-gamehost::harness` for the
same reason: building a view takes the engine, which is the boundary the
agent may not cross.

The agent does depend on `baylee-cards`, and that is not a hole in the
same wall. `LegalActions` names an activated ability as a
`(source, index)` handle and carries nothing about what it costs or does,
so deciding whether to use one means reading the registry — which is
public card data, identical for every seat, and exactly the lookup the
client makes to label the same buttons. The line is *state* versus
*printed text*: a registry answers "what does Arid Mesa say", never "what
is in that library".

## The house's search at a hosted table

Since 12.11.2026 the engine server has the house levels try their options
in copies of the game before they answer, at every table it hosts
(`docs/house-ai.md` §"Foresight", §"Foresight at a host"). Nothing a
client sends or is sent changes, the protocol and view versions stay, and
nothing new is read from a client. The engine link gains one field the
gateway fills: `GameSetup.seat_accounts`, whether an account sits in each
chair (a seat bridge its host handed a chair to has none).

- **What decides what a search may spend.** A player names a level in the
  lobby, as before (`ai` on a room's chair or a one-tap game, checked with
  `AIProfile::named`: the six levels, nothing else). The gateway builds the
  chair's profile from the name and sends it to the engine in
  `GameSetup.preset_json`, with the level's foresight tier and its
  generation-9 bound. The engine grants the operator's share of that bound
  under a ceiling of `expert`'s, whatever the preset says. An AI profile
  built from the protocol's numbers (`GamePresetMsg`, the dev harness's
  `CreateGame`) has no tier and never searches. No client field raises
  compute.
- **What the operator sets** (the agent's environment, which its engines
  inherit; `docs/dev/environment.md` §"Engine server"): the switch, the
  share of each level's bound, the searches at once on the machine, the
  wall guard. Searches at once are held across the agent's engines by locks
  on files in a directory the agent makes (`BAYLEE_FORESIGHT_SLOTS`).
- **What a player sees.** Each searched answer ends a pump slice, so a
  player gets the house's frames between two searches, and the engine reads
  clock probes, flushes and seat changes between them. A searched answer
  takes up to about a second of a core at `expert` (most take a tenth of
  that) and never more than the wall guard (three seconds by default) plus
  one engine step; where no slot is free or the guard passes, the level
  answers as its heuristics do, at once.
- **Records and replays.** The house's answers are inputs of the record as
  before. A replay, a projection (§"Replays") and a
  resumed table apply the recorded answers and ask no house, so a search
  that was given up, or never made for want of a slot, replays exactly as
  it was played.
- **Only while a person plays.** The house searches only while a chair an
  account sits in (`GameSetup.seat_accounts`) still plays: answers over a
  socket and has not conceded, lost or left. When the last person concedes
  the gateway frees their account at once (`SeatParticipationEnded`), and
  the rest of that game holds no search.
- **A game nobody plays any more.** Once no seat answers over a socket (no
  person and no seat bridge), the house plays the game out alone, by its
  heuristics, so that its result and its record stand, within 5,000 of its
  answers and 20 seconds (`REMAINDER_ANSWERS`, `REMAINDER_MS`). Past either,
  the engine closes it as an admin closes one: `GameClosed` to whoever is
  watching, the record's last piece, and `GameEnded` with no winners and
  the reason `nobody is left`.

## Combat enumerates its own answers

`Pending::ChooseAttackers` carries `attackers` beside `defenders`, and
`Pending::ChooseBlockers` carries a `BlockOption` per creature that may
block, naming the attackers it may block. Evasion is a pairing question,
so a flat list of "creatures that may block" would be wrong for every
flier on the table. `CombatCandidates` — the client's own guess at both —
is gone. No proto change: the taxonomy travels as JSON. What the pairings
cannot say, how many creatures may block one attacker (menace), is
`ChooseBlockers.bounds` (§"What a question holds an answer to").

`Pending::ChooseBlockers` also carries, both `#[serde(default)]`:

- `capacity`: each offered creature that may block more than one attacker
  (CR 509.1a), as `BlockCapacity { blocker, most }`, `most: None` for any
  number. A blocker not named blocks one.
- `obeying`: one legal declaration, as `(blocker, attacker)` pairs out of
  the offer, that obeys as many block requirements as the engine holds a
  declaration to (CR 509.1c: a lure, "blocks each attacking creature if
  able"); empty when none is in force. It is not a list of blocks that must
  be made: another declaration obeying as many is as legal, and one obeying
  fewer is refused (`"a creature that must block if able does not"`). The
  clock sends it (`timeout_answer`), client-core preselects it, and a seat's
  automation never declines blocks while it is not empty.
- `demands`: each offered pair a requirement asks for, as `BlockDemand {
  blocker, attacker, count }`, `count` the requirements asking for it; empty
  when none is in force. A declaration obeys the sum over its pairs, and
  `answer_fault` refuses one whose sum is below `obeying`'s
  (`AnswerFault::MustBlock`). A blocker that can't block unless its
  controller pays (Myr Prototype) is offered and named in no demand: nobody
  has to pay to obey a requirement (CR 509.1c), so it neither must block nor
  obeys one in another's place, and `obeying` never uses it.

## Adventure relay

This opt-in development service has its own protocol version. It shares the
native player's session and the existing table infrastructure. Each process
dials **out** to the gateway. A worker can sit behind NAT. The gateway holds
one authenticated coordinator connection and never chooses which worker owns
a region. Give access only to trusted operators. Account deletion currently
requires [a separate realm erasure](privacy.md).

`GET /world/status` expects the regular session bearer, including a guest's
where enabled. It answers `{"version":16,"online":false}` with `no-store`
when the relay is disabled, absent or recovering. `Ready(true)` opens player
admission and `Ready(false)` pauses it. New sessions and connections remain
subject to bans, terms and the ordinary account authorization checks.

All three upgrades require `Authorization: Bearer …` in the HTTP header.
Keep credentials out of URLs and logs. Use WSS outside numeric loopback.
Only the required `version` query field is accepted. A version mismatch
returns 409. Each binary WebSocket message contains one CBOR value in
the [shared wire types](../crates/baylee-world-protocol/src/lib.rs). Text
messages, invalid envelopes and excess input close the offending socket.

| Upgrade (GET) | Credential | To gateway → from gateway | Input rate/s and burst |
|---|---|---|---|
| `/world/realm?version=16` | `BAYLEE_REALM_TOKEN` | `RealmOut` → `GatewayIn` | 4096, 8192 |
| `/world/worker?version=16` | `BAYLEE_WORLD_TOKEN` | `WorkerUp` → `WorkerDown` | 128, 256 |
| `/world/ws?version=16` | player session | `Command` → `Event` | 30, 60 |

- Operator credentials are disjoint, with no default or fallback to an agent
  token. A missing or wrong credential returns 401. A second coordinator gets
  409. A worker needs an attached coordinator, a player needs a ready realm
  (503 while unavailable). Player links count against the 32 sockets per
  account and the 256 per address (429). One relay admits up to 160 player and 16 worker links.
- A fresh UUIDv7 labels each connection. `Join` carries a gateway-derived
  pseudonym and public display name. The gateway attaches the source link
  to every player command and worker update. Neither peer can send an
  outcome or choose its source. Signing out, a ban or expiry closes player
  sockets through the existing session book. A stale reply to a departed
  worker or player is discarded.
- Maximum message size is 4096 bytes for a client command and 262144 bytes
  for other messages, including routing on the coordinator link. Pings go
  out every 10 seconds. A link silent for 30 seconds or a write stalled for
  5 seconds is dropped. Queues hold up to 32 messages and 512 KiB per peer,
  1024 and 8 MiB towards the coordinator. Admission reserves a departure
  slot and its bytes so that a full queue still delivers `Leave` or `Lost`
  on a live coordinator link. Losing the coordinator closes all its links.
  Replacement links start with new identities and an empty routing table.
- Only the coordinator can request `Launch` for one to four live players.
  The gateway gives each admitted player their own `Seat` through their
  authenticated socket. A seat credential never travels over the relay
  or a worker link. A coordinator attempting to send one is disconnected.
  `Launch`, `Duel`, `Watch` and `Reconcile` share a serial queue across
  reconnects. A full queue reports `WatchUnavailable` to a would-be
  spectator and `Active` to the coordinator for other orders, triggering
  a later check. Only a confirmed result can settle a pending encounter.
- The authenticated engine's `GameEnded.final_life` and `GameEnded.eliminated`
  cover both teams in seat order. The life total reported for an eliminated
  seat is zero. Its elimination flag records the rules outcome even if it
  lost at positive life or belonged to the winning team. A scored Adventure
  result requires both vectors to cover exactly the sum of the two reserved
  team sizes, each between one and four. The roster must preserve each
  team's positions. The winners must cover exactly one team in seat order,
  or be empty for a draw. After the final record chunk the gateway stores
  the first team's entries from both vectors
  atomically with the verdict. Live completion and recovery read that same
  verdict. `GatewayIn::Outcome` carries `final_life` and `eliminated` in original
  `Launch.players` order and omits them for pending, aborted or pre-migration
  results. Players and workers have no access to this evidence.
  For `Duel` the two teams each consist of one human. The gateway reports
  the verdict from the challenger's perspective. The coordinator uses the
  practice marker on the reservation to release both participants without
  applying the life vectors to campaign state.
- Both `Launch` and the resulting `Seat` carry the challenged NPC's
  `rival` with its zone and German and English name (64 bytes per language).
  The realm supplies these from the active pack. Each `Launch.reinforcements`
  entry adds a separate enemy from the same zone with its own name, tier
  and opening effects. An empty list produces a single opposing seat.
  The primary NPC sits first on its team, followed by up to three allies
  in the supplied order. The gateway supplies their English names to the
  ordinary roster. `Seat.reinforcements` carries only their display data.
  The Adventure client localizes the names and selects the arena by zone.
  Each enemy matches one traveller's deck size, cycling through the party
  in launch order. Its tier and the traveller's starter determine its deck.
  For `Duel` both character names travel in seat order, each identical in
  both languages and limited to 20 Unicode characters. Each ticket carries
  only the opposing character's name. Both players see it in place of
  the other seat's account label in the Adventure HUD.

**World version 17.** Upgrade the gateway, coordinator, workers and client
together. Each region publishes one landing point in
`Snapshot.routes.waypoints`. A missing region has no landing. A present
point must fit its region's bounds. The owner's `rpg.waypoints` is a
16-bit mask in zone order with four reserved high bits. A zero mask is
omitted to preserve old checkpoints and encounter receipts. The home
town and current region are implicit. On recovery a valid private return
also establishes a visit. Only the realm records a discovery.

`Command::Waypoint(Zone)` names a different, discovered region. Outside
towns the realm checks proximity and a clear segment to the local
waypoint. Both workers must be available. The destination point comes
from the loaded world. The same checkpoint records arrival, consumes
the private return and saves discoveries. Roads and party rallies still
have their own checks. A road to a new region needs no prior discovery.
When the crossing lies beyond the compact region and outside interaction
range of the entrance, `Travel` at the signpost fails. The worker must
observe the hero entering the 15 dm crossing radius on foot.

Rank purchases now require the path and available points. Each deck has
six focus and three rune slots at every level. The existing rank, rune,
deck, mastery and focus encodings are unchanged.

**World version 16.** Upgrade all four roles together. The zone order appends
`Frost, Gorge, Bloom, Summit`. Each of the twelve rows in `Snapshot.routes.links`
is a 16-bit mask with four reserved high bits that must be zero. There are
twelve level ranges. The graph and level range rules below still apply.

The presence of the four highlands distinguishes version 4 packages. In
those packages all eight wilderness squares extend from −480 to +480 dm
on each axis. Towns, the vault and all pre-v4 regions retain ±240 dm.
Movement, loot and return destinations must fit their own region. A motion
frame must also fit the currently loaded map before any client actor moves.
Existing saved coordinates are unchanged. Each worker can lease up to
twelve zones. The existing hit distances and walk speeds still apply.

**World version 15.** The stable zone order was
`Town, Forest, Dungeon, Meadow, Fen, Ridge, Capital, Harbor`. Version 3 world
content uses all eight slots. Versions 1 and 2 use the first two or three.
Existing saved zone identifiers keep their meanings.

`Snapshot.routes.links` holds eight bytes, one per region. Bit j in byte i
indicates an exit from i to j. Absent regions have all bits clear. Links
are reciprocal, connected and have no loops. The current row must match
`Snapshot.exits` exactly. `routes.levels` holds eight inclusive low/high
pairs, with (0, 0) for no enemies. Both arrays come from the loaded package.
The map gives no authority to travel or to determine an encounter's reward.

**World version 14.** Upgrade the gateway, coordinator, workers and client
together. `Progress::Talent` adds `Socket(school, rune?)` and `Refund(talent)`.
The realm checks the current deck slot, prerequisites, point and focus
budgets, unique runes, mastery limit and active deck legality before saving.
Refunds also require town. The first 26 rank bytes and existing focus flags
keep their meaning. The six formerly reserved rank bytes carry 48 single-rank
nodes, low bit first. Each deck uses bits 14–31 of its private focus mask
for six three-bit rune choices in school order. Zero means empty. Existing
valid saves have zeroes in these fields and require no rewrite.

**World version 13.** Upgrade all peers together. Each side of a private
trade now carries an optional item and an unsigned gold amount in both
`Barter` and `Snapshot.trade`. Character records do not change.

**World version 12.** Deploy all peers together. Public party members
include ancestry and combat status. A regional `Snapshot.arenas` lists
only busy public characters and the visible NPC IDs in their Duel Seal.
No reservation ID, table ID or private game state appears in an arena.
`Watch(character)` requires a visible fight in the same region or a
party member in another region. The coordinator looks up the reservation
and sends `RealmOut::Watch`. Only the gateway issues `Event::Watch`
for a live game. Spectators stay in the world and remain vulnerable.

`Rally(character)` requests a transfer from town to a free party member
in the forest. The coordinator checks capacity, danger and a walkable
landing, consumes the return portal and limits successful uses to one
per character per minute in the running process.

**World version 11.** Upgrade all peers together. An invitation targets
any local member and goes to the receiving leader. Only leaders commit
existing parties. A solo applicant joins the receiving party. For two
pairs the inviting leader keeps the lead. `PartyInvitation` carries a
single-use ID, leader and size. `Answer` echoes the ID and leader, and
the coordinator rechecks both rosters and the four-player limit.

`Friend` edits the current character's private bookmarks. `Friends`
identifies that character and lists up to 100 names, IDs and online flags.
This list grants no account-level permissions. `ChallengePlayer` offers
a private practice match. `AnswerDuel` names the invitation and challenger.
The invitation expires after 30 seconds. A practice reservation settles
without campaign rewards or losses. Chat adds a private whisper audience.
`Follow(character_id)` binds the two sessions in the current region within
20 metres. The realm computes route updates using confirmed positions.
Ordinary worker speed limits, collision checks and lease checks apply.
Direct movement, a region change or losing the target cancels tracking.

**World version 10.** Upgrade all peers together. Private characters gain
an optional `rpg` record. Its absence means level one, full life and no
investments. The realm derives level, budgets, attributes and bonuses from
earned XP, ancestry, gear and the saved build. `Progress` carries a deck
slot and a single change. The realm rejects stale slots, invalid builds and
changes during a ready check or encounter. Rest, refunds and tradition
changes require town. `Consume` identifies a bag slot and the expected
item. The realm determines the recovery and spends the charge atomically.

Enemy previews expose level, risk, XP and opening overrides by NPC id.
The realm supplies per-seat life and bounded opening effects on `Launch`,
including any selected cards from the saved list. These private choices
stay out of public player snapshots. The engine's terminal evidence above
is used once per encounter to settle each participant independently.

The three Expedition lists each carry 215 counts in catalogue order,
including the fixed commander. The first 35 indices retain their old
collection meaning. The remaining 180 represent personal campaign
unlocks. A private launch carries the reserved hero's level and extra-copy
permissions. The gateway checks the entire list, registry metadata and
colour identity before creating a Commander seat. A party can mix sizes.
Each AI opponent mirrors the corresponding seat's deck size. `ExpandDeck`
names an active slot and target size. The realm generates the additions.
An ordinary save cannot change the size or select a different commander.
Old 35-count constructed decks remain readable and are archived during
conversion. Any pending encounter completes first.

**World version 9.** Upgrade all peers together. Appearance adds Foxfolk,
Riverfolk, Stoneborn and Vampire, plus optional apparent age (18–80).
Absent or zero means 30. Omit zero for legacy receipt stability.
Stoneborn is only legal for NPCs. Player creation, character records,
public player snapshots and the roster share the same allowlist.
At this revision ancestry and age had no gameplay effects.

**World version 8.** Upgrade all peers together. Appearance adds an optional
`sculpt` array of 12 signed offsets in −50…50. The order is face width,
jaw width, chin length, cheekbones, eye size, eye spacing, eye tilt, brow
height, nose width, nose length, mouth width and lip fullness. Omit the
all-zero array to preserve historical records. CBOR preserves named fields,
omitted defaults and byte strings. The decoder rejects trailing data and
limits nesting to 48 levels. The desktop requests `application/cbor` from
`/world/status`. Existing HTTP probes receive JSON by default.

**World version 7.** Upgrade all relay peers together. Appearance allows
hair styles 0–9 and faces 0–7. The optional beard index 0–7 is omitted
at zero to preserve the encoding and appearance of existing heroes.
Older clients cannot decode the extra field or validate the expanded ranges.

**World version 6.** Update the gateway, coordinator, workers and clients
together. A private character includes ordered bag slots, additional card
counts, unclaimed drops and an optional return portal. Old receipts omit
these fields. Load a legacy inventory as one copy of each unworn item in
acquisition order. An omitted bag retains the legacy capacity of 32 slots.
New heroes have an explicit eight-slot bag. Capacity is the server-owned
vector length in units of eight, up to six pouches. `MoveItem`
checks source, item, count and destination. `UnequipTo` requires a vacant
slot. `Sell` and `SellCard` require a reachable merchant. The coordinator
derives every price, using the resale value as the minimum purchase price.
Only additional copies can be transferred, and each saved deck must still
fit afterwards. The gateway checks the frozen counts and four-copy limit
for nonbasic cards on launch.
`TownPortal` carries no coordinates. The coordinator chooses both endpoints.

`Market` commands are scoped to the current character in town. `Browse`
returns a private `MarketView` with the latest 100 offers, the character's
own additional offers and unclaimed gold. A listing carries its UUIDv7,
one `Prize`, fixed price and a viewer-relative `mine` flag. `ListGear`
names an exact bag slot and expected item. `ListCard` names a transferable
catalogue copy. The store escrows one copy per listing at 1–9,999 gold
and limits each character to five listings. `Buy` and `Cancel` target
one immutable listing ID. A sale credits the seller's separate balance
even while offline. `Collect` moves the proceeds into the seller's purse.
The client reviews the exact offer and waits for a new projection after
submission. A stale selection cannot automatically buy another listing.

The coordinator freezes the enemy's position and tier in the reservation
alongside the authored reward. A confirmed victory credits gold and worn
bonuses automatically. It saves [personal drops](adventure.md#collecting-loot)
in each winning character's revision, together with the settlement receipt.
The encounter UUID, character UUID and reward slot determine each roll and
drop ID so a retry cannot reroll the prizes. The card pool uses the same
enemy tier and player starter slot as the gateway's house seat. Each
eligible nonbasic copy in that list has equal weight within its pool.

`Character.drops` holds up to 24 private `GroundDrop` records. Each has a
distinct UUIDv7, zone, position in decimetres and either a bag item or a
card catalogue index. `Pickup` carries just the UUID. The coordinator
looks it up on the active hero, checks the same zone, three-metre reach
and an unobstructed path, then grants the reward and removes its ID in one
revision. Success returns `PickedUp`. A stale or foreign ID is
`Unavailable`. An inaccessible position returns `TooFar`. A full bag
(`BagFull`) or a card at the extra-copy limit (`Owned`) leaves the drop
intact. If a pack change removes the region or blocks the saved point,
the coordinator moves the reward to the hero on restoration.

Since version 5 all appearances share two optional signed integers. `height`
is a percentage change from −25 to +25 relative to the chosen ancestry
and build. `fullness` runs from −50 to +50. Zero is omitted and is the
default for older characters and packs. Both are cosmetic. Interaction
reach, movement speed and collision footprints are independent of them.

Since version 4 each `Npc` may have a [costume](../crates/baylee-world-protocol/src/costume.rs)
with an NPC-only species, seven visible slots, dye and trim. Omitted
fields use the existing appearance, occupation and equipment. An empty
costume is omitted. This field cannot occur on a player or in a creation
command.
The [development realm](adventure.md) uses content schema 2. World wire
versions and content schema versions are independent of table rules.

* An empty account receives `Create`. A returning account receives a
  private `Roster` of up to five heroes or resumes its reserved seat.
  `CreateNamed` submits a 2–20 character name, an appearance and a deck
  slot. Every new character requires a name unique within its owner's
  roster, including the first character. The realm rejects the old
  unnamed `Create` command. Previously saved unnamed heroes retain a
  display name derived from the account and remain selectable.
  `Select` is scoped to the authenticated roster. Changing heroes
  requires returning to the lobby. Chat keeps the signed account identity.
* `Actor.equipped` and `Npc.equipped` hold just the visible pieces. Each
  slot contributes once. Equipping another item in that slot replaces it.
  `UseDeck` and `SaveDeck` select one of three decks outside a challenge.
  Nonempty counts are indexed by the Adventure catalogue and validated
  against the character's own collection. Empty counts restore that starter.
* `Steer(Point)` is a heading scaled to 100. Its squared length is
  9801–10201, or zero to stop. Steering and click destinations supersede
  one another. A heading expires after three ticks without a refresh.
  Both use the same swept collision geometry. Movement to an exit's edge
  may change zones. `Travel` is available at compact entrances only.
* The snapshot carries exits, public collision footprints, a bounded list
  of local model instances, and the region of the current objective.
  Out-of-region actors, unavailable enemies and unrevealed personal story
  steps are omitted. Only the interlocutor receives `Dialogue`, `Reunion`
  or `Greeting`. The first two open the conversation. A `Greeting` updates
  the plain-text line for the current speaker only. A successful handover
  leaves the conversation open and advances the quest in the next snapshot.
  The client releases the speaker with `EndDialogue(id)` on close.

**Walking speed.** The base movement budget is five decimetres per tick.
The realm derives a bonus of up to 20% from character progression and
sends it in `WorkerDown::Enter`. The worker carries fractional bonuses
between walking ticks, with a maximum step of six decimetres. A change
to an active traveller sends `WalkSpeed` in the same assignment without
resetting their route. The realm uses the previous speed bound until
the worker acknowledges the revision with `WalkSpeedApplied` on its
ordered link. Only one speed change is pending per traveller.

**NPC movement and encounters.** An omitted `Npc.disposition` means
`Neutral`. Only an `Enemy` accepts `Aggressive`. A client sends `Talk(id)`
to a friendly resident and `Challenge(id)` directly to an enemy. Hover
needs no command. A speaker pauses until the last listener closes, leaves
range, disconnects or enters a ready check or duel. A close for a
different resident cannot cancel the current conversation.

For each assignment the coordinator sends `WorkerDown::Orders {zone,
epoch, orders}` when the set changes. This replaces all previous orders
for that generation. Each resident receives at most one `Hold(id)` or
`Pursue {enemy, target}` with a public character ID. A new assignment
starts with no orders. The worker suspends a patrol during a hold, pursues
at up to five decimetres per tick and returns to the interrupted patrol
at up to two. The worker only reports positions through `Frame`.

The coordinator chooses a visible target from accepted positions. The
base acquisition radius is four metres, and the base separation limit
during pursuit is 7.5 metres. The target's aggro reduction cuts both
radii by up to 25%. Losing sight or passing 9.5 metres from the patrol
departure also breaks pursuit. Within 1.4 metres the coordinator initiates
a challenge for a gathered party or reserves a solo encounter for the
exposed player. Settled players receive 12 seconds of protection from
automatic encounters.

**Guilds.** `Guild(Found(name))` signs the selected hero into a new guild.
The name follows the character rules with a minimum of three characters
and a realm-wide lowercase uniqueness key. Only the longest-serving member
can send `Guild(Invite(character))`. The hero must be active in the same
region. A session can receive one pending invitation and issue up to five.
The recipient answers `Guild(Answer {invitation, accept})` with that exact
UUIDv7. A reply is single-use, expires after 60 seconds and cannot survive
either session or a change of keeper. At most 24 heroes can join.
`Guild(Leave(guild))` relinquishes only that membership. The next oldest
member succeeds automatically. `Event::Guild` addresses a single character
and carries either a private directory with online status, an invitation
or an empty membership, plus an optional response.

**Adventure chat.** A player sends `Chat {channel, text}` for `Zone`,
`Party`, `Guild` or `Whisper(character_id)`. A message is a single trimmed
line of 1–240 Unicode scalars.
The gateway keeps the text while asking the coordinator for the current
recipients of a single-use request. The coordinator receives the channel
and connection identifier. It resolves the speaker's public character and
the active sessions in the same zone, party or guild. For a whisper it
resolves only the sender and the named online, non-battling character in
the realm, including across regions. The gateway applies blocks and
supplies the authenticated display name and tag. For private messages it
checks blocks in both directions. The recipient's friends-only preference
requires a gateway friendship. The default admits other active characters
in the realm. The successful sender echo keeps the original destination.
Only players receive `Event::Chat`. The client checks public senders against
the relevant roster and accepts whispers addressed to the local character.
See [privacy](privacy.md#adventure-development-realm) for retention.

**Party challenges.** Any party member can initiate a challenge or draw
an ambush. Nearby available allies receive a passive `Snapshot.proposal`
with `{id, enemy, initiator, seconds}`. Each replies to that exact UUIDv7
using `Ready {check, accept}`. The initiator is committed from the start.
A refusal or silence opts only that player out. When all answers arrive
or 12 seconds elapse, the coordinator checks eligibility again and places
the joining allies near the initiator. Each enemy in the encounter is
reserved exactly once. Available authored escorts take priority, followed
by eligible defenders sorted by distance and ID.

**Direct trades.** `Barter {with, give, receive}` names another
hero's public character ID. Each side is a `TradeSide` with an optional
loose item and a `u32` gold amount. The proposer must offer something.
An empty requested side makes a gift. Gold can move in either direction
but only one side may pay. Neither side may include a card or repeat
the other side's item. Both players must be in the same zone and free
of a pending or active challenge. Each may
take part in one offer at a time. Only these two sessions see
`Snapshot.trade` with `{id, other, give, receive, outgoing}`. The viewer
always gives `give` and gets `receive`. The two views reverse these terms
and only the sender sees `outgoing: true`. Making an offer reveals nothing
about the recipient's inventory or balance.

`Respond {offer, accept}` must name that exact single-use offer UUID. Either
party may cancel. Only the recipient may accept. An offer expires after 60
seconds or when either player leaves, changes zones or enters combat,
a challenge is proposed, or the sender can no longer make
the proposed exchange. On acceptance the coordinator rechecks both inventories
and balances. Each side must have the promised gold and loose item, if any,
and room for what they receive. Insufficient funds, a balance overflow
or a duplicate non-stackable item invalidate the entire trade. The store
checks the exact checkpoints under lock and commits both changes in one
transaction. Both players receive `Notice::Exchanged` after success.

Set `RUST_LOG=baylee_gateway::world=debug` on the gateway for link admission,
readiness, frame refusal, timeouts and encounter diagnostics. Keep raw traffic,
authorization headers and private seat messages out of logs.

## The gateway runs no rules

A game does not live in the gateway. It lives in an engine process that an
**agent** started and that dialled the gateway back; the gateway routes between
that process and the seats, and links neither `baylee-engine` nor
`baylee-gamehost`. The circle:

```
POST /lobby/games ─┐
                   v
              gateway ── StartEngine{game_id, kind, engine_token, gateway_url} ──> agent
                   ^                                                                │ spawn
                   │                                                                v
                   └── EngineHello{game_id, token, protocol_version, pid} ── baylee-engine-server
                   │
                   ├── GameSetup / SeatAttached / SeatDetached / SeatFrame / FlushRecord ──>
                   <── SeatFrame / GameRecordChunk / RecordFlushed / GameEnded ──────────────
                   │
                   └── the seat sockets, unchanged
```

Three sockets, three secrets, and no two of them are interchangeable:

| socket | who opens it | what proves it |
| --- | --- | --- |
| `GET /agent/ws` | an agent | `BAYLEE_AGENT_TOKEN`, from the gateway's own configuration |
| `GET /engine/ws` | one engine process | a token issued for exactly one game |
| `GET /games/{id}/ws` | a player | a seat token, scoped to one seat of one game |

A player's token opens neither of the first two. The engine token is minted
when the game is ordered, handed to the agent, and passed to the process it
starts through `BAYLEE_ENGINE_TOKEN`, never argv. The agent removes its own
control-plane token from that child's environment. The child token authorizes
one game only.

**Artifact selection (protocol 48).** The gateway chooses the engine, and the
agent starts it. Before connecting, an agent probes each operator-configured
executable using isolated `--metadata` (5 seconds, 4 KiB, no engine/agent token,
no stdin, discarded stderr, child reaped on success and failure). It advertises
1–16 unique execution identities in `AgentHello.engines`; missing, malformed,
oversized and duplicate capabilities are refused after agent authentication.
`AgentHello.executor` is retained for wire history but no longer selects a host.

Each identity freezes schema/protocol, `standard` / `standard-loops` / `tower`,
build, canonical feature fingerprint, rule pack, card registry and AI generation.
Ordinary games require the gateway release's exact native identity. Retained v1
challenges additionally select their certified build and require the current
static feature/rule/AI contract. Their existing build certificate remains a v1
contract, not a new full-artifact certificate. The agent's capacity is shared
across all installed variants and replay jobs.

`StartEngine.execution` carries the selected identity, never a path, command,
download URL or environment. The agent performs an exact local lookup; no
fallback is permitted. Duplicate game IDs cannot change their assigned artifact.
`StartEngine.kind` is one word for the agent's log alone: which kind of table
the engine is for (`room`, `ranked`, `adventure`, `challenge`, `tower`, `lab`,
`draft`), or `replay`; nothing depends on it.
`EngineHello.execution` repeats compiled metadata, and the gateway checks every
field and `build` against its reservation after authenticating the per-game token
and before sending private setup. `GameSetup.execution` repeats that reservation;
the executable checks it before constructing a session. A hosted record includes
the identity in its header; missing metadata remains readable in legacy records.
Replay selection reads only bounded header routing metadata (2 MiB inflated),
preserving legacy loop policy and refusing an incompatible advertised artifact.

These checks establish compatibility and catch a stale/replaced executable. They
are not remote attestation and cannot prove a hosting operator honest. Gateway,
agent, engine and clients must all speak the current `PROTOCOL_VERSION`; no
old-agent fallback exists.

An authenticated challenge `SeatGrant` includes optional `challenge`, the public
task UUID as sixteen bytes. Ordinary `POST /lobby/games/{id}/seat` recovery returns
the same context. Other grants omit it. Clients use it to restore the challenge
end screen; it is neither the private attempt identity nor scoring authority.

Tower v2 seat recovery instead includes optional `tower`, the owned expedition
UUID as sixteen bytes. It is mutually exclusive with `challenge`; the client
requires a canonical UUIDv7 game identity and human chair zero, and restores this
context only after the gateway reply's epoch check. Returning from that table
reads the owned run from the Tower authority, never the Central task API. The
direct `/tower/{run}/play` SDK handover binds this optional context to the requested
run and independently confirms the execution through fresh authority reads. Ordinary
games omit both context fields. Neither context grants scoring or progression
authority, and recovery still rotates the authenticated owner's seat token.

**`SeatFrame{seat, envelope}`** is what makes the routing possible without the
gateway understanding a word of the game: it nests an *encoded* player-facing
`Envelope` and tags it with a seat, so the gateway forwards the bytes it was
handed without decoding or re-encoding them. The player-facing protocol keeps
exactly the shape it had; a client cannot tell it is being proxied.

Two things moved out of the gateway with the rules:

- **The decision clock.** It has to sit where `Session::awaited()` and the
  session's counters can be read, which is now the engine process. Each
  seat's is anchored to `Session::asked_at` — counted in *questions* the game
  has asked, not frames it has sent — so one seat's expired clock can
  never take another seat's decision, and it does not run for a seat with no
  socket, because a player who walked away is not on a clock they cannot see.
  The distinction between the two counters is not cosmetic: a priority hold and
  an ability's policy are the only things the engine takes from a seat that is
  *not* being asked, and a client restates its policies whenever it
  reconnects, so a clock anchored to `seq` would restart every time the
  opponent pressed `F6` or reconnected. That is unlimited thinking time for
  whoever spams either.
- **The panic boundary.** One process per game *is* the boundary, so the
  `catch_unwind` the gateway used to wrap every rules call around is gone. A
  rules path that panics takes down exactly one game, and the agent reports the
  exit.

A seat's frames are dropped in the *engine* while it has no socket, not one hop
later at the gateway. That is what keeps a seat's own opening payload first on
its wire: the frames another seat's arrival produced for a player who was not
there yet are gone before they can overtake it. Nothing is lost by it — every
attach once the table is open pumps, a pump re-sends the current view to every
seat that is present, and an attach before then is shown its own view.

Losing the engine link ends the game. The state lives in that process and
nowhere else, so a link that closes before `GameEnded` is a game that cannot be
continued; the gateway marks it over rather than leaving a table that will
never move again.

Engine ownership also has transport deadlines. An ordered engine must attach
within 30 seconds; an exit before its hello or a failed setup closes that
assignment and releases its agent's capacity. After attachment, an agent's
exit notice does not overtake the engine socket's final record and `GameEnded`.
Status notices are accepted only for games assigned to that agent connection.
An agent silent for 90 seconds loses its control connection. Losing that
connection closes its games and replay jobs; the agent stops and reaps its
own children before redialling. There is no transfer of engines to the new
agent identity. SIGTERM and Ctrl-C likewise stop and reap those children.
These are engine/agent lifetimes, separate from a player's reconnect and
24-hour paused-game hold below.

### The game record (#315)

Every game an engine plays is written down whole: the preset it was built
from, then every action the engine applied, in order, each with who produced
it (`seat`, `clock`, `house`, `stand_in`) and the engine's `snapshot_hash`
after it, the changes of who answers a chair and what each seat's client
declared answers it (§"Who answers a seat, as it says") as annotations
that replay passes over, and the end.
Enough to play the game again on a fresh engine of the same build and reach
the same hash at every step (`baylee_gamehost::record::replay`). A policy's
answer is not a line of its own: it is given inside `apply`, from settings
that are themselves recorded inputs. JSON Lines, so a record cut off with its
engine is readable up to the cut; the header names the build
(`baylee_build::short`).

Three more annotations are written so that a game can be picked up again
from its record after its server restarted
(`docs/proposals/games-survive-restarts.md`, `Session::resume_recorded`): a
player's connection lost and back while the chair stays theirs
(`{"kind":"connection","change":{"lost":{"wait_secs":180}}}` or `"back"`),
what a seat said about its hand (`{"kind":"setting","setting":…}`, #265),
and on every input, chair, connection and setting line `sealed`, how many
lines of the game's log had been sent when it was written: only unsent lines
fold into a repeat, so a resumed log folds where the live one did. Replay
passes over all of them; a record from before them reads as it did.

The hash checks a replay only on the build that played it: any change to
the engine's state moves it. So the header and every input also carry
`seen` (`baylee_gamehost::record::seen`, 16 hex like `hash`): FNV-1a 64 of
the **public** table in a fixed encoding of our own numbers (turn, active
seat, the step in CR 500.1's order; per seat in the game, life, poison,
hand, library and exile counts and the graveyard's cards; the battlefield's
card, controller, tapped and face-down, sorted; the stack's size), cards by
their append-only `CardIndex`. It means the same on every build, so a replay
on a later one is checked against what the table showed (§"Replays"). The
encoding is frozen (a golden test pins it): a change is a new field name,
never an edit. The end line carries `turn`, the turn the game ended on, and
`acts`: which seat's turn was the first (`began`), and as `[CardIndex, times]`
pairs how often each card was `cast` or played as a land and how often an
ability of it was `used`, counted from the game's log for the administration's
sums (§"More of the administration from the client"). No replay reads them.
All are optional and skipped when absent: a record from before them reads as it
did, `RECORD_VERSION` stays 1, and a replay of it on a later build is
unverified.

`record::replay` tells the two apart by the header's `build` against its
own (`record::this_build`): a record of this build is held to every engine
hash, and a record of another build to the engine hash or, where that
moved, to `seen` beside it; `Replayed::checked` says whether `seen` had to
stand in (`Checked::Seen`). A record of another build without `seen` is
held to its hashes. `record::replay_exact` holds any record to every hash,
for the readers that need the whole state rather than the table (training
labels with behaviour probabilities, the research episodes), and
`Session::resume_recorded` checks as `replay` does.

The engine sends it to the gateway as `GameRecordChunk{game_id, seq, data,
last}` on the engine link, a piece once 32 KiB of it have gathered
(`RECORD_CHUNK_BYTES`) and the rest, `last`, just before `GameEnded`. Each
`data` is one gzip member, so the pieces stored in `seq` order are one gzip
stream of the record. A two-seat game of the acceptance decks is 660–1,450
lines, 100–190 KB of JSON, 17–29 KB compressed.

Two more reasons send a piece before 32 KiB have gathered (#323), because a
bug report is about a moment, and a record that ends at the last full piece
does not reach it (two reports from turn 17 carried records that ended in
turns 13 and 16):

- **A report asks.** `POST /reports` naming a game that goes on, from a
  player who sits at it, sends the game's engine `FlushRecord{game_id,
  nonce}`. The engine sends what has gathered as a piece that is not `last`
  and then `RecordFlushed{game_id, nonce, pieces}` (`pieces`: how many it has
  sent, the next `seq`), on the same socket and so after the piece. It
  answers every ask: with nothing waiting, before the game is built and
  after it ended the answer is `RecordFlushed` alone, never an empty piece.
  The gateway hands the answer to the game's record writer behind the pieces
  before it, and the report waits until those are *stored*, not merely
  received, at most `FLUSH_WAIT` (3 s, `crates/baylee-gateway/src/report/mod.rs`).
  Then it reads the record as the store has it, which reaches the moment the
  report was filed: played again it ends on the hash the engine had when the
  report arrived. An engine that does not answer in time (busy, stuck, gone,
  or from before the ask) costs the report the wait and never the report:
  it goes with the record as stored until then. A flush moves nothing in the
  game: no pump, no clock, no frame to a seat.
- **Time passes.** Record that has waited `RECORD_FLUSH_MS` (2 s of wall
  time, `crates/baylee-engine-runner/src/lib.rs`; 30 s until 26.11.2026) goes
  without being asked, counted from when those bytes began to wait rather
  than from the last piece, so a quiet game sends no piece per action. It
  keeps a game lost with its engine, or reported on after it ended that way,
  at most two seconds short, and a game resumed after a crash
  (`docs/proposals/games-survive-restarts.md`) as far back. Not while the
  curtain is down: loading seats have the database to themselves, and the
  first move after it rises finds the header overdue.
- **The gateway stops.** A gateway told to stop (`SIGTERM`, Ctrl-C) asks
  every running game's engine for its record with `hold` and waits, five
  seconds at most (`record::FLUSH_ON_STOP`), until each answer is stored,
  then exits cleanly. An engine that answered a `hold` moves nothing more
  (no answer, no clock, no house move) until its link closes, so the stored
  record is the game as the players last saw it. A Tower engine and a
  ranked duel's protected engines are not asked. A write the database fails
  meanwhile is tried again for up to 15 minutes before a game's record is
  given up (`record.rs`, `RETRY_FOR`).

**A running game outlives a restart of its gateway** (stopped, or killed),
on the same engine build (`docs/proposals/games-survive-restarts.md`
§"Step 3b"). From its record's first stored piece until it ends, the gateway
keeps each running casual game, and each ranked duel it plays alone, in
`running_game`: the room and who may open
each chair (seat token hashes, the session key each chair is bound to), at
most five seconds behind the lobby (`crates/baylee-gateway/src/keep/`). A reissued seat token
(`POST /lobby/games/{id}/seat`) is kept before it is handed out, and the
route answers `503` when it could not be; the write is tried again at
every sweep, and until it goes through a restart restores the token before
the reissue. A stop writes every game once
more after the holds and then nothing. Tower runs, challenges, and a game
whose record stopped being stored are not kept.

A ranked duel's row names its match and assignment at Central and no account.
It is kept once its engine says a link of `RESUMING_RANKED_LINK`: an older
engine ends such a game instead of resuming it. The restarted gateway claims
the match again, both players come back through Central as after a lost
connection, and the question they are asked has its whole time again. A duel
mirrored on two gateways has no row: Central's journal is its record
(§"Engine control for a protected ranked assignment").

At start, before it serves, the gateway reads every kept game back, running
and waiting for an engine; the preset and the engine artifact are its
record's header. A kept chair of an account that is gone is emptied. A row
that does not read, a record without a header and an artifact the gateway
does not know each end that one game. When an agent offering the game's
exact artifact says hello, the engine is ordered, also while an admission
hold stands, and its `GameSetup` carries the stored record whole
(`resume_record`) and how many pieces it is (`resume_pieces`): the engine
plays it again on its own build only (another build ends the game with
`the stored record does not resume on this engine`), checks every hash,
opens the table without a curtain with every seat away, and goes on at
piece `resume_pieces`. An engine that has not attached five minutes after
the start ends its game (`keep::RESTORE_WAIT_SECS`). The attached engine's
link takes messages up to 72 MiB, room for the largest record the gateway
stores. A seat comes back as after a lost connection, with its token and a
session the restarted gateway knows: a local session is in the database, a
Central session comes back with the client's next sign-in.

Where a piece breaks changes nothing else: the pieces are gzip members of
their own, and the record they make is the same bytes with or without
flushes (`flushes_at_any_moment_change_nothing_but_where_the_pieces_break`).
A game of the acceptance decks played an answer every few seconds sends one
piece an answer, about 530 for 530 answers and 104 KB, where one piece holds
the same record in 35 KB (measured 26.11.2026). So once the game is over
and its last piece stored, the gateway keeps the record as one piece
(`baylee_db::records::compact`, `a_finished_record_is_kept_as_one_piece`);
a record that cannot be compacted stays in its pieces and reads the same.

Training and balancing read records only through the operator's export,
`baylee-gateway records export --out <dir>` (no route): every complete
record, one gzip member each, `000001.jsonl.gz` onward, without its game
id, with every `at` 0 and a `Human` seat's account number 0, refused when a
line is of an unknown kind or the text holds anything that names an account
seated at the game. It still replays on the build that played it.
`docs/privacy.md` §"Game records and reports (#315, #307, #308)" says what it keeps.
The store takes pieces of any size in `seq` order, under the same 64 MiB
bound.

- **It is omniscient, so no seat is ever sent it.** The gateway stores the
  pieces and forwards none; nothing a seat socket or the lobby can ask reads
  them. Two readers a route reaches: `POST /reports`, for a player who sat
  at the game, which passes it to the feedback service, or files it with
  Baylee Central where `BAYLEE_REPORTS_TO=central` (`docs/feedback.md`),
  through `records::for_seated` (and `POST …/chair/report`, for a host's
  seat bridge, the one game its seat token opens, through
  `records::for_delegate`); and a replay job (§"Replays"), which hands
  it only to an engine on the engine link through `records::for_projection`
  after the route found the account's seat. A replay is a projection, never
  the record.
  `POST /client/reports` (the official gateway's, for a client signed in
  nowhere) reads none: the only record it files is one the client wrote of
  a game it hosted itself, checked as a record's shape and marked as the
  client's (`docs/feedback.md` §"To Baylee Central instead").
  For a person signed in through Central, only the official gateway adds
  `human: {sid, request_id}` to the metadata it posts to Central at
  `POST /v1/reports`. It takes the session ID from the live login and
  generates a fresh UUIDv7 for the submission. Both are 16-byte arrays.
  This applies to every kind, including crashes, without requiring a seat.
  Central checks the login at filing for [Telegram notices](feedback.md#administrator-notifications).
  A reviewed manual bug with a valid `bughunter_request_id` beside `client`
  carries only `bughunter`, which also qualifies for a notice. Each proof
  travels with a per-submission alias and stays out of the uploads and
  game record. See [account credit and retries](feedback.md#bughunter-account-credit).
- **It names nobody.** Seats are numbers, and the gateway keeps which account
  sat where beside it (`game_record_seat`), a link that goes with the
  account (`ON DELETE SET NULL`) while the record stays. The seat names a
  table was described with never enter it.
- **It is kept without a limit** (the owner's decision), in `game_record`,
  `game_record_chunk` and `game_record_seat` (migration 000009). A record
  whose engine died stays `complete = false`. One game's record is bounded at
  64 MiB in the store; past that the gateway drops the rest and says so.
- **No protocol bump.** Only an engine sends it and only a gateway reads it,
  and both ship in one build; a gateway from before it ignores the message.
  The same holds for `FlushRecord` and `RecordFlushed` (#323): engine link
  only, and a peer from before them decodes either as an envelope with no
  message and passes over it (prost skips a field number it does not know;
  `an_envelope_from_a_newer_peer_is_read_as_nothing_rather_than_refused`).
  An older engine never answers, so a report to it waits `FLUSH_WAIT` and
  carries what was stored, as before.

### Running one

```bash
BAYLEE_AGENT_TOKEN=$(openssl rand -hex 32) BAYLEE_AUTH_MODE=guests ./target/debug/baylee-gateway
BAYLEE_AGENT_TOKEN=<the same> ./target/debug/baylee-agent
```

The agent finds `baylee-engine-server` beside itself (`BAYLEE_ENGINE_BIN`
overrides), reconnects with backoff, and takes `BAYLEE_GATEWAY`,
`BAYLEE_AGENT_NAME` and `BAYLEE_AGENT_CAPACITY` (0 = no limit). The gateway
listens on `127.0.0.1:{PORT}` unless `BAYLEE_BIND` names another address, and
tells an engine to dial `BAYLEE_ENGINE_URL`, which defaults to
`ws://{the bound address}:{PORT}/engine/ws` (loopback when bound to every
interface) — right for a single box, wrong the moment an
agent runs somewhere else. With no agent connected, `POST /lobby/games` answers
`503`: there is nothing to run the game, and handing out a seat token for a
table that will never start would be worse.

### On the same machine: the unix socket

With `BAYLEE_UNIX_SOCKET=<path>` the gateway also serves every route on a unix
socket at that path, beside its TCP port. A file already there is removed
first, and the socket is made `0660`: whoever shares its owner or group may
dial it, nobody else on the host may. An agent on the same machine is then
given `BAYLEE_GATEWAY=unix:<path>`, dials `/agent/ws` on it, and hands its
engines the same `unix:<path>` as `--attach` instead of `BAYLEE_ENGINE_URL`;
the engine dials `/engine/ws` on it. `unix:<path>` names the gateway as a
whole, as an `http://` base does, and `baylee_protocol::unix_socket` is the one
reader of that spelling. The secrets are unchanged: the socket's permissions
are a second fence, not a replacement for `BAYLEE_AGENT_TOKEN`.

An agent that came in on the socket is **local**, and so is every game it is
ordered to run; the game keeps that provenance after its agent has gone.
Losing the agent's control link closes its assignments, and the agent stops
and reaps its engines before reconnecting. `/health` counts only still-running
local games in `games.local_running`. A graceful deploy or reboot must hold
new admission and drain those games **before** stopping their agent. Stopping
the agent is not a way to drain games without interruption. Replacing this
machine's agent and engine binary does not end a game an agent elsewhere is
running. Replacing the gateway still ends every game, local or not, since
every engine's link runs through it.

### Holding admission during a deploy

`BAYLEE_ADMISSION_HOLD` names a file (an absolute path; anything else refuses
startup). While that file exists, whoever made it, the gateway orders no
engine from any agent: `POST /lobby/games` for a one-tap game, a room's
`/start` and the room a rematch starts all answer `503` with "the server is
being updated: …", and nothing is left half-started. Games already running
go on; rooms still open, fill and get ready. `/health` says `admission:
"held"`. The file is looked at on every start (one `stat`), so it needs no
signal, and it outlives the gateway's restart, which is the point: a deploy
with deploy hooks (`docs/deploy-hooks.md`) places it before it drains every
agent's games, and lifts it only after its last hook has passed, so the new
gateway admits nothing before then either. A file that cannot be looked at
(anything but "not found") counts as held. A game the gateway started just
before the file appeared is already counted in `games.running` when the
hold is visible: the lobby marks a game playing before it asks for an engine,
and the check comes with the asking.

Put the file somewhere root owns and the gateway's service user may read
(`/var/lib/baylee-deploy/admission-hold`, say), not under a `RuntimeDirectory`
the gateway's unit removes when it stops.

## Mana payments for training (#574)

From 0.3.4 on, a hosted game keeps beside its record a stream of how each
player paid for things, for the Mana-AI: the suggestion the client showed,
the sources as it read them, how each tap was made, the corrections, the
timing. The record stays the ground truth for the state; the stream carries
what never reaches the engine. Contract `mana_payment_v1`
(`baylee_protocol::mana`); the issue is its specification.

**The join.** A record line and a stream line meet on `(game, seat, n)`,
`n` the record line's position after its header. A client cannot count
the record's lines, so the engine tells it: just before the state frame
that shows an action, a seat is sent `SeatInputs` (envelope field 53),
the record lines its inputs became since it was last sent a view, oldest
first, each with who answered (its socket, the clock, the house, a
stand-in). At most 64 wait for a seat that is sent no view
(`MAX_APPLIED`); a spectator is sent none, and a table without a record
(the client's own against the house, a Tower or replicated Ranked engine)
sends none. It is an envelope of its own rather than a field of
`StateDelta`, so no view, no frame and no protocol number moved: a client
or seat from before it passes over it. A client writes a stream only for a
game that tells it lines.

**The stream.** The game client sends `POST /games/{game}/mana` with its
session's bearer: a `Batch` of at most 32 lines of its own seat's stream,
at most 64 KiB, `from` the index of its first line. The gateway keeps it
when the account sat at that seat of that game (`game_record_seat`), the
session accepted the terms in force (as every route asks), the gateway has
a training key (`BAYLEE_TRAINING_KEY`), and the batch keeps to its contract
and bounds (`Batch::check`). It answers `200` with `{"kept": <lines the
stream now holds>}`; a batch from beyond that count is refused (`409`, with
the count) and one sent again keeps nothing twice. A stream holds at most
2,000 lines. Without a training key the route answers `404` and the client
stops sending for that game. The owner decided (09.12.2026) that the
collection is always on and cannot be switched off: the terms of use and
their AI training policy cover it.

The gateway writes the stream's head itself, never the client: the player
as HMAC-SHA256 of the account id under the training key (the same for
every game of the account, nothing without the key, which never leaves the
gateway), the account's recorded games before this one, the seat's kind,
the client the first batch named, and the terms version it was kept under.

**Mana comparisons.** `POST /games/{game}/mana/compare` takes a
`mana_compare_v1` batch under the same session, seat, terms and training
key checks. The gateway adds the player key and terms version. A batch
holds comparison counts and up to eight base64 samples, each at most
3,072 bytes decoded and starting with `MCS1`. The request limit is 48 KiB.
The gateway accepts up to 40 batches and 200 samples per game and seat
(`409` when full) and up to 30 batches per account per hour (`429`).
These also count towards the payment stream's rate limits. A `404` stops
the client's comparison sender for that gateway session.

**The export.** `baylee-gateway records export` writes, beside a game's
`NNNNNN.jsonl.gz`, each kept seat's stream as `NNNNNN.mana.<seat>.jsonl.gz`:
the head first, its `game` the file stem since the export keeps no game id,
then the lines as kept. Only a record that ends in its `end` line takes its
streams along, and a stream whose client-written text (`build`, `planner`,
`format`, `mode`) holds a seated account's name is left out. `builds.json`
lists every build the exported records were played on with the execution
identity it names, the commit to check out to replay a record on its own
build.
The Mana-AI's comparison batches (`POST /games/{game}/mana/compare`, table
`mana_compare`) go the same way, one file a seat, as
`NNNNNN.manacompare.<seat>.jsonl.gz`: a line a batch (`contract`, `game` the
file stem, `seat`, `client`, `model`, `mode`, `format`, `seats`, `counts`,
`samples`), without the player key and the terms; a seat whose batches hold a
seated account's name in `build`, `planner`, `format`, `mode`, `model` or a
reason key in `counts.outside` is left out.
Times in a stream are milliseconds since the stream began on the client's
monotonic clock, never a wall clock, and stay as they are.

## Replays

A signed-in account (guests too) can watch again every hosted game it sat
at, from any device: the gateway has the game's record (§"The game record
(#315)"), and an engine plays it again on **today's** build and sends back
what one perspective was sent. No tape is stored: a replay is computed when
asked, and the record never leaves the gateway but to that engine. The
record itself is **never deleted** (it trains the house AI and balances
decks); a player archives a game (§"Archiving a game"), never deletes it,
and an account's deletion anonymises its seats
(the account link is cut). Which seats' hidden cards a tape may hold is each
seat's own choice (§"Sharing a seat's hidden cards").

### `GET /replays?offset=0&limit=20&archived=false`

The account's seated games (a seat it played; one its seat bridge played
does not count) that it has not archived, or with `archived=true` only the
ones it archived; newest first (`started_at desc, game_id`), `limit` at most
50 (default 20); `total` counts the same list:

```json
{"games":[{"game":"0199c8…","started_at":"2026-10-13T18:31:02Z","ended_at":"2026-10-13T19:02:40Z",
  "complete":true,"seat":1,"turn":12,"result":"lost","public":true,"archived":false,
  "check":"exact","build":"0.8.0+build.212 (3f9a1c7e21)",
  "seats":[{"seat":0,"who":"player","name":"Bob#0012","commander":null,"shared":false,"mine":false},
           {"seat":1,"who":"you","name":"Alice#af03","colours":"G","commander":null,"shared":true,"mine":true},
           {"seat":2,"who":"house","name":"House AI","commander":null,"shared":true,"mine":false}]}],
 "total":57}
```

- `who`: `you`, `player`, `former` (a person whose account is gone),
  `house`, `model` (a seat bridge, or an AI's own account at a ranked
  table). In a ranked game (§"A person's own ranked games") `you` and the
  opponent are as Central names them. Names are
  handles as the gateway names
  them now, an AI account's too; the house is "House AI", a bridge "Language
  model", a former
  player "Former player". `colours` (the deck's colour identity, `WUBRG`) only
  for `you`; `commander` (a `CardIndex`) for every seat, public at the table.
- `result` for the account's seat: `won`, `lost`, `draw`, `unfinished` (the
  record has no end), or `unknown` (a game that ended before the gateway
  noted how).
- `check`: `exact` when the game's engine was this gateway's build (the
  engine's hash checks every input), `checked` when the record carries `seen`
  (a later build is checked against what the table showed), else
  `unverified` (a record from before `seen` on a later build). A client asks
  an `unverified` game with `verify: note` at once.
- `public`: whether the account may ask the public perspective; every
  seated account may in v1.
- `shared`: the seat's consent to show its hidden cards in this game's
  replays (§"Sharing a seat's hidden cards"), as said or by default; always
  `true` for `house` and `model`. `mine`: the asking account played this
  seat. `archived`: which of the two lists this is.

### A person's own ranked games

A ranked chair sits under a pseudonym made for the match and the game's
record links no account, so the store cannot say whose a ranked game was.
On the official gateway the list has the account's own ranked games all the
same (owner, 23.12.2026), older ones included:

- The gateway presents the session the person signed in with to Baylee
  Central (`HostRequest::Played`; baylee-central `docs/ranked.md` §"Own
  finished matches in the gateway's replay list") and is told that person's
  **finished** matches this gateway ran: the game, their seat, and the
  opponent's public handle and whether it is an AI's account. A running
  match is never among them. No other gateway is answered, and a session
  Central did not sign in is not asked about.
- They stand in one list with the others: paged and counted together, each
  once, archived and shared the same way. One whose record this gateway does
  not have is left out.
- The tape, the share and the archive of a game go by the same answer: the
  seat is the one Central names, never the request's. Hidden cards follow
  the rule every replay follows (§"Sharing a seat's hidden cards").
- On the seated routes, to anybody else a ranked game is `404`, like one that does not exist, and
  so is any game whose record links nobody.
- Only a game whose record links nobody is taken from Central's answer. Any
  other says itself who sat there.
- The answer is kept in memory for a minute at most, and until a ranked result
  is delivered. The record never says who played. One thing does get written,
  by the player's own choice: archiving a ranked game writes the account and
  the game, as for any other (§"Archiving a game").
- When Central gives no answer, the list falls back to the list without ranked
  games. That concerns the person who asked and nobody else. At most 4,096 of
  a person's ranked games are named, the newest.

### Watching a public player's games

`GET /players/{handle}/replays?after=…&limit=20` takes the full Central
handle (encode the # as `%23`). A signed-in, registered visitor sees the
finished games this gateway recorded for that public profile. Both this
list and the tape below require a bearer (`401` without it, `403` for a
guest). A missing or private profile, a missing or ineligible game and a
page with no visible game give the same `404`. An older gateway's `404`
also means there is nothing to offer here. The gateway limits the two
lookups together to 60 a minute per account and per address and four at
once (`429`).

- A game must start at or after the one stored `player_replay_cutoff`.
  The gateway writes `player_replay` with the opening record only for
  ranked duels and open rooms that allow spectators. A locked room, even
  one allowing spectators, and an invitation-only rematch never qualify.
  The record must be complete, the game over and the result known. Closing
  a game for a report or by moderation never counts as a played result.
- For a room the gateway asks Central (`GatewayPlayers`) to confirm
  the exact account and current public handle. Central requires evidence
  of play here, such as a live admission or a finished ranked match.
  Without confirmation a player has no room list and appears unnamed
  in other players' rooms. For ranked games the official host asks Central
  for that public handle's finished matches here (`HostRequest::PublicPlayed`,
  up to 4,096 as for the seated list).
  Only an unlinked ranked record with the matching game id and result
  qualifies. As for settlement it must have reached a turn.
  A missing answer grants no access. Room profile answers are kept for
  at most 30 seconds from the request.
- `games` runs by finishing time and then game id, both descending.
  `limit` is clamped to 1–25. Pass `next` as `after` until `next` is
  null. A cursor must itself be a visible game of that player.
- Each entry gives `game`, the finishing `day` (UTC), `format` if known,
  `kind` (`room` or `ranked`), `game_type`, enabled `modes`, the player's
  zero-based `seat`, `result` (`won`, `lost` or `draw`), ranked
  `elo_change`, `seats` in order and `watchable` (service on and record
  within the size limit). A seat says `who` (`player`, `house` or
  `model`) and `name` (public handle or null). A private, deleted or
  unknown opponent appears as a player without a name. AI seats always
  show their kind. No deck details or sharing decisions travel in the list.

`POST /players/{handle}/replays/{game}/tape` takes an empty body.
It checks the same rules afresh, then checks the roster again before
delivery. It uses the same queue, per-account job budget, size limits,
timeouts and gzip JSON Lines as `POST /replays/{game}/tape`. The only
perspective is `public`, with the same names as the visitor's list.
Even a visitor who played gets no hand or private question here. A role,
team or card appears only when the table reveals it to spectators.
Sharing and archiving affect only the seated routes. Both visitor
responses carry `Cache-Control: private, no-store`.

### Archiving a game

`PUT /replays/{game}/archived` `{"archived": true|false}` (any other field is
`400`) moves the game to the asking account's archived list (`GET
/replays?archived=true`) or back, and nothing else: the record stays (it is
never deleted), other players' lists are unchanged, and an archived game's
tapes are answered as before. `200 {"archived": bool}` (also when it already
was); `403` the account sat at no seat of that game; `404` no such game, or
a ranked one the account did not play. One
`replay_archived` row (account, game, when) while archived, which goes when the
game is taken out of the archive or the account is deleted. For a ranked game,
whose record links nobody, that row is the only one here that says the account
played it.

### Sharing a seat's hidden cards

`PUT /replays/{game}/share` `{"shared": true|false}` (any other field is
`400`) sets whether the other players may see the asking account's **own**
seat's hidden cards in that game's replays: its whole seat view (the list
under §"`POST /replays/{game}/tape`", "What a shown seat reveals").
 The seat is the
one `game_record_seat` names for the account, or Central for a ranked game,
never the request's. `200
{"seat": n, "shared": bool}`; `403` the account sat at no seat of that game;
`404` no such game, or a ranked one the account did not play. Any time, also while the game is played (the end-of-game
dialog shows it ticked). A seat that never said is **shared in a game
recorded from the beta.7 deploy on** (the box is ticked; a player unticks
it) and **not shared in one recorded before** (the terms those games were
played under promised nobody at the table the recording; owner,
13.10.2026). The moment is stored once, when migration 000019 runs
(`replay_share_cutoff`), and compared with the record's `started_at`. An
explicit choice overrides either default. An AI seat (the house, a host's seat bridge, a hosted model) is
always shared. Stored per game and seat
(`game_record_share`); a consent stays when the account is deleted.

### `POST /replays/{game}/tape`

`{"perspective":"seat"|"public"|"all_hands","seat":2,"verify":"stop"|"note"}`
(`verify` defaults to `stop`; `seat`, the seat the table is drawn from,
defaults to the asking account's own and is ignored, even out of range, for
`public`; for `seat` and `all_hands` a seat the table lacks is `400`, and so
is any other field) → `200 application/gzip`, the tape
(`baylee_protocol::tape`, gzip JSON Lines: a header, the `static`, `view`,
`over` frames the perspective was sent, and a closing `stop` line saying how
far it is the recorded game).

**Whose hidden cards a tape holds** is decided by the gateway and enforced
by the projection: a seat's hidden cards appear only where that seat is the
asker's own, an AI seat, or `shared` (as said, else by default: yes from
the beta.7 deploy on, no before). With **S** that set of seats:

- `seat`, the drawn seat in **S**: what a socket at that seat was sent
  (the list below), less what it was shown of a seat outside **S**. The
  asker's own seat is shown whole.
- `seat`, the drawn seat not in **S**: the public table drawn from that
  seat: a `PlayerView` made from the spectator view (no hand, nothing looked
  at), the spectators' log, a print table earned in public.
- `all_hands`: the `seat` view as above, plus every other seat in **S** as a
  `shared_hands` entry (`public: false`): of those seats their **hand only**
  (and the printings of the cards in it), not the rest of their seat view.
- `public`: the spectators' stream, the public view drawn from seat 0.

**What a shown seat reveals** (the drawn seat in **S**, its `PlayerView`
as `Session::seat_view` builds it for a socket at it):

1. its **hand**, every card, at every moment;
2. its **deck list**: the opening payload's print table holds the printing
   of every card of its deck, sideboard, starting hand and starting
   battlefield from the first frame (printings, not counts or order);
3. what it **looked at** (`looking_at`: a searched or scried library, cards
   revealed to it alone) while it was asked about them, kept only for cards
   owned by itself or a seat in **S**;
4. its **face-down cards** (a morph or manifest it controls, a card it
   exiled face down and may look at), by name;
5. its **log** as it was told it: its draws and the cards it was shown, by
   name;
6. a hand it saw while **controlling** another player (CR 724.4,
   `controlled_hands`), only where that player is in **S**;
7. its own answers' bookkeeping (what its policies answered, whether the
   clock or a stand-in answered for it).

Not shown: its library's order beyond what it looked at (it did not know
it either), clocks, chat. Known limits (v1): the log of a shown seat may
name a card it was shown privately of a seat outside **S** (an effect that
revealed that player's hand to it alone), and a face-down card of a player
it controlled (CR 724) keeps its name; both need a log line or object
filter of their own (v2).

The header says which: `perspective` (`seat`, `public`, `all_hands`), `seat`,
`own` (whether the drawn seat's own hidden cards are in it; absent = `true`)
and `hands` (the other seats whose hands are shown; absent = `[]`). Every
`seat` and `all_hands` tape carries `PlayerView` payloads.

| Answer | When |
| --- | --- |
| `200` | the tape; one that stops early (diverged, refused) says why on its `stop` line |
| `400` | a body that is not a tape request, or a seat the table lacks |
| `403` | the account sat at no seat of that game |
| `404` | no record of that game, or a ranked one the account did not play |
| `409` | the game is still being played |
| `413` | the record is over 8 MiB compressed |
| `429` | more than 6 asks a minute, or 2 at once, for the account |
| `502` | the tape passed 32 MiB compressed, or the engine failed or went away (a client retries once) |
| `503` | `BAYLEE_REPLAY_JOBS=0`, as many jobs running as it allows, no agent with room, or admission held (in `admission`'s words) |
| `504` | no tape in 60 s (`BAYLEE_REPLAY_JOB_SECS`, `1..=600`); the job's engine is told to stop |

A game that ended in the last 10 s whose last piece is not stored yet is
waited for up to 3 s. A full seat's tape is that seat's view and log exactly
as a socket at it was sent them (its own hand, the log as the seat may know
it); the public tape is the spectators' stream (no hand, a print table that
starts empty). What a re-run leaves out, because the record does not hold
it: a teammate's hand shared by choice, clocks, `lost` seats, the debug
`AiLog`, the spectator count, chat.

### The job

```text
client ──POST /replays/{g}/tape──> gateway ──StartEngine{game_id:"replay-<id>", engine_token, url}──> agent ── spawn ──> engine
                                     <── EngineHello{game_id:"replay-…", token, build} ──────────────────────────────┘
                                     ── ProjectRecord{job, record, perspective, seat, names, verify, game_id, recorded_by} ──>
                                     <── TapeChunk{job, seq, data, last} … ──
client <──200 tape── gateway         (the engine exits; the agent reports it as any engine)
```

- **The agent is unchanged**: a job's id is a game id to it. The gateway
  counts a job against the agent's capacity (`Agent::games`) until it ends,
  and tells the agent `StopEngine` on a timeout. Jobs are not games: no lobby
  entry, no `/health` `games` count (its `agents.games` counts engines, so a
  job too), no record of their own. `BAYLEE_REPLAY_JOBS`
  (default 4, `0` = off) bounds how many run at once on a gateway.
- **The engine** decides by the first frame after its hello: `GameSetup` is a
  game, `ProjectRecord` a job (`baylee_engine_server::projection::run`):
  inflate the record, `baylee_gamehost::replay::project` on a blocking
  thread (no AI runs: the house's answers are the record's), tape lines in
  gzip members of 32 KiB as `TapeChunk`s, the `last` ending on the `stop`
  line, then exit. Past 32 MiB the tape stops `too_large`.
- **The checks**: after every input the engine's hash against the record's
  (`exact`, the same build), else the record's `seen` against the replayed
  table's (`seen`, another build), else a divergence: with `verify: stop` the
  tape ends there (`stop: diverged`, everything before it stands), with
  `note` it goes on `unverified`. An input this build refuses ends it
  `refused`.
- **Engine link only.** `ProjectRecord`, `TapeChunk`, `EngineHello.build`
  (kept as `game_record.build`) and `GameEnded.turn` are spoken only by
  gateway and engine, which ship as one build: no `PROTOCOL_VERSION` bump,
  and a peer from before them passes over either message.
- **The record never goes to a player.** `baylee_db::records::for_projection`
  has one caller, the job (`crates/baylee-gateway/src/replays.rs`), after the
  route found the account's seat; `for_seated` keeps its one, `POST
  /reports`. A test holds both. The job's log names the job, the game, the
  outcome and its time, never the account.
- **Deploys**: a deploy's drain waits on `games.local_running`, which counts
  no job, so replacing the engine binary can end a projection in flight:
  that request is `502`. The admission hold refuses new jobs as it refuses
  new games.
- **What the list reads** (migration 000018): `game_record.build`,
  `checked`, `allow_spectators` (the table's setting at start), `winners`,
  `turn`, `end_reason` (from `GameEnded`), and `game_record_seat.seated`
  (`person`, `house`, `model`), `colours`, `commander` (card data, kept when
  the account link is cut).

## Spectators (protocol 26)

A signed-in player may watch a running table whose host allowed it
(`allow_spectators` on `POST /lobby/games`; when it is absent, an open room may
be watched and one with a password may not, also when `configure` sets or takes
the password later; the listing says `spectators_allowed` and `spectators`, the
count of open watch sockets).

- **Door.** `POST /ws-ticket` with the session and
  `{"socket":"watch","game":"<id>"}`: `403` at a table that allows no
  spectators, `409` unless it is playing, `404` for no such game. The ticket
  opens `/games/{id}/watch?ticket=…&protocol=…`
  (`baylee_protocol::watch_socket_path`), which asks the same questions
  again before it upgrades.
- **Adventure.** Private tables stay closed to public spectators. After
  checking the player's eligibility, the authenticated coordinator sends
  `RealmOut::Watch` with that player's live connection and the encounter ID.
  The gateway resolves the active world table, excludes its participants
  and sends that connection `Event::Watch` with the game ID. This authorizes
  a guest or account to use the same ticket route within 30 seconds.
  The account, session, world connection, game and specific invitation must
  still match at upgrade. One successful admission consumes the invitation.
  Ending the world connection also ends its private spectator stream.
  The gateway omits this viewing activity from the friends list.
- **One stream.** Every spectator of a game is shown the same thing, so the
  engine sends one stream (`SpectatorFrame { envelope }`, engine → gateway)
  and the gateway hands it to every watch socket without decoding it. The
  gateway tells the engine its count (`SpectatorsChanged { count, joined }`);
  `joined` asks for a whole snapshot (payload, view, every log line, and an
  open curtain). A lagging watch socket asks the same.
  From engine link 2 it also says how many administrators follow the game
  unseen (`unseen`, `unseen_joined`; §"Watching as an administrator").
- **What it is.** The view is built as a `SpectatorView`
  (`baylee-view`): a type with no field for a private hand,
  a question, a looked-at card, a clock or a policy. `revealed_hands` holds
  only continuously public hands and defaults to an empty list in older
  frames. The client presents these through the existing zone dialog. Its objects are built by
  `gamehost::view::spectator_view` for `SPECTATOR`, an id above
  `SeatSet::MAX_SEAT` that no player has and no seat set holds, so a
  face-down object is a blank. The log is told as to that id: every line
  named to some seats only is `Hidden`. The payload's print table starts
  empty and grows only with what the spectators were shown, so no decklist
  leaks through it; `your_seat` is seat 0, the side the table is drawn from.
  The tests are `crates/baylee-gamehost/src/view/tests/spectator.rs`.
- **Nothing in.** A spectator answers nothing: the gateway drops whatever a
  watch socket sends, the engine drops a frame in no chair's name, and
  `Session::act` refuses a seat that is not one. A spectator is never
  waited for by the curtain, never on a clock, and may leave at any time.
- **Seats are told.** Each attached seat is sent `Spectators { count }`
  (inside its `SeatFrame`) when the count moves and when it attaches.
- **Spectators are told too.** The watch socket is sent the same
  `Spectators { count }` after a snapshot and whenever the count moves while
  anybody watches.

### Watching as an administrator

An administrator of a gateway may follow a running game there without anybody
at the table being told (owner, 22.12.2026), a table closed to spectators
included. They are shown what a spectator is shown, built from the same
`SpectatorView`, and beside it, where the operator switched that on and on a
stream of its own, what the table hides (owner, 25.12.2026; §"What the
administrator sees"). They see no chat, and nothing they send is read.

**It is on unless the gateway's operator sets `BAYLEE_ADMIN_WATCH=off`** (owner,
23.12.2026), apart from the rest of the administration: then
`POST /manage/games/{id}/watch` answers `409` to everybody, `/manage/live` says
`switched_off` for every table, and no socket opens this way.

- **Door.** `POST /manage/games/{id}/watch` (§"Administration from the
  client") answers the ticket; `POST /ws-ticket` gives none. The socket is
  `/games/{id}/watch`, as a spectator's.
- **Nobody is told.** The gateway counts these sockets apart
  (`SpectatorsChanged.unseen`): they are in no `Spectators { count }`, no
  listing, no presence and no friends list, not even in `/admin/live`.
  Beside a spectator they are sent the spectators' stream, and the snapshot that
  brings them up to it is a `SpectatorFrame` marked `unseen`, which the gateway
  hands to these sockets alone. **While no spectator is counted every such frame
  is marked so**, from a stream of its own: the spectators' channel stays
  silent, and whoever arrives next begins with a snapshot, as at any table (a
  watch socket passes over whatever comes before its `GameStatic`). The rules,
  the record, the clocks and every engine hash are what they would have been.
- **No trace in the log.** A line that was told somebody no longer takes a
  repeat in (`GameLog::seal`), and the record notes how far that went. Telling
  the unseen settles nothing: when a line they hold grows, they are told it
  again. `an_unseen_watcher_changes_no_byte_for_anybody_else`,
  `an_unseen_watcher_leaves_no_trace_in_the_record` and
  `nobody_notices_an_administrator_who_follows_a_game` hold all this byte for
  byte.
- **Not every game.** `409` for a game that is not being played or whose
  engine is still coming, one whose engine speaks an engine link below 2
  (started before the update that brought this: it would count the socket as
  a spectator), one the administrator has a chair in, any pairing of a draft
  they were in when it began (its players are their next opponents, with the
  same decks; one who leaves the draft waits until that pairing is over), a
  ranked match two hosts run together, and an Adventure encounter, a Tower run
  or a challenge, whose own rules say who sees them. They end none of the first
  two either.
- **Bounds.** Two games for an administrator, two administrators for a game,
  eight sockets for a gateway (`429`).
- **The end of the right.** The socket is bound to the administrator's
  session: it closes when Central revokes that, and when Central's last word on
  it is 15 minutes old. A frame waits five seconds for a watcher who does not
  read, so they do not outlast it either. Every dial takes a new ticket, and with
  it Central's word of that moment.
- **Dressed as its players see it** (owner, 28.12.2026).
  `GET /manage/games/{id}/looks` and `POST /manage/games/{id}/look-art` tell the
  administrator's session what the seat routes tell a seat, for as long as they
  may follow the game: a sleeve and a playmat are on the open table and hang on
  no switch for the hidden cards. A gateway from before them answers `404`, and
  the table shows its plain backs. In a ranked match the gateway knows neither
  the names nor the looks; Baylee Central tells both to its own administrators
  (`Ask::Seated`, and `TableLooks` with `AssetScope::Equipped`), where its
  operator set `admin_ranked_players`, and the client asks there. Who administers the gateway alone sees the pseudonyms.
- Watching this way is not logged, as no reading by an administrator is
  (owner, 18.12.2026).

### What the administrator sees

At a [Hidden Teams table](#game-types) no administrator frame carries
the secret deal, a marker on a card or a count of remaining places.
The public frame carries the same reveals as every other spectator sees.

Every dealt role in Traitor, every hand, every library in its order from the top, the sideboards where a
game has them, the face of every permanent and exiled card that lies face
down, and which seat is being asked right now and for how long. It is the one
exception to "hidden information is unrepresentable in a view", and it is an
exception by being no view: `PlayerView` and `SpectatorView` have no field for
any of it (`docs/architecture.md` §"The one exception").

- **Off until the operator switches it on**
  (`BAYLEE_ADMIN_WATCH_EVERYTHING=on`). Until then every game is followed as a
  spectator sees it, whatever a socket asks for: no watcher counts as one who
  wants everything, so no engine builds a frame of it. The deck lists of finished
  games and of players (`/manage/games/{id}/decks`, `/manage/players/{id}/decks`)
  hang on the same switch, for the terms that come with a gateway say that no
  administrator sees cards.
- **Asked for.** The watch socket is opened with `&everything=true`. That says
  something only on a ticket of `POST /manage/games/{id}/watch`; on a
  spectator's it changes nothing. Of the ticket's answer, `everything` says
  whether this game shows it, and where it does not, `withheld` says why:
  `switched_off` (the operator), or `before_update` for an engine link below 3
  (a game that began before the update). Such a game is followed as a spectator
  sees it, and the client says which of the two it is in one line.
- **Who has seen it takes no chair there.** The gateway remembers, for as long
  as it holds the game, which accounts were given the hidden cards, and hands
  that on to the game's rematch, which plays the same decks: joining, a seat
  bridge, a hosted model and an agent in their name are refused with `409`. A
  chair is only ever taken while a table waits, so in the running game itself
  there is none to take. It is in no listing and in no kept row: a restart
  forgets it.
- **Engine to gateway.** `SpectatorsChanged.unseen_everything` counts the
  sockets that asked. While there is one, the engine sends
  `AdministratorFrame { envelope }` (link 3), a message of its own and no mark
  on a `SpectatorFrame`: a gateway that does not know it passes over it. With
  no such socket none is built, and with one only when the game moved, a seat was
  asked anew or somebody came. It goes out behind what the same step tells
  everybody else (`deliver`), and counts in no game's traffic. `unseen_joined`
  starts the stream again with a whole frame.
- **Gateway to socket.** The envelope holds an `AdministratorTable { layout,
  frame }`. Layout 2 carries each seat's role beside its number. A reader
  refuses a different layout before decoding. The gateway keeps it on a channel only these sockets listen to, in
  a type only their code can open (`routes/watch/hidden.rs`), and asks before
  every frame whether the right still stands and the administrator has no chair
  in the game. A frame for a seat or for the spectators that is one of these is
  dropped and logged without a card.
- **`frame`** is an `AdministratorFrame` of `baylee-view`
  (`administrator.rs`), postcard as every view is, in the layout `layout`
  names (`ADMINISTRATOR_VERSION`, apart from the views' own). Layout 2
  pairs each seat with its dealt role where there is one. The first frame
  is whole. Later frames carry changed piles and any change to the roster
  or deal. A client that misses one
  opens a new socket, and one that does not know the layout shows the
  spectator's table and says so. The frame brings the printings of the cards
  in it, since the public print table holds only what the public has seen.
- **Beside the public stream, not in it.** The two are not ordered against
  each other. A client keeps the hidden cards apart from its view and draws
  them over it by object id, so a card that is on its way between two zones is
  for a moment in both or in neither.
- **Nobody else.** A seat, a spectator, the record, the tape, the log and every
  engine hash are byte for byte what they are with nobody watching: the three
  tests above run with everything shown as well, and
  `a_hidden_card_is_named_to_the_administrator_and_to_no_other_socket` (the
  engine) and `the_houses_hand_reaches_the_administrator_and_no_other_socket`
  (the gateway) read every message to every other socket of such a game. The
  reader every other table's
  client uses drops both messages (`baylee_local_link::host_message`).
- A table on the local network, a Tower run and a match of two hosts send none.

## The curtain: prepare together, enter together (#256)

Protocol **4** separates render readiness, a scheduled entrance and permission
to play. All four messages travel inside the authenticated `SeatFrame`; the
gateway remains an opaque relay and stamps the seat itself.

| Message | Direction | Meaning |
| --- | --- | --- |
| `ClockProbe { client_time_ms, server_time_ms }` | both | echo a monotonic client timestamp with server Unix milliseconds |
| `SeatReady {}` | player → engine | the opening table, required art and render pipelines are prepared |
| `TableLoading { ready, total, enter_at_ms }` | engine → player | human preparation count and shared portal departure; zero cancels departure |
| `Curtain {}` | engine → player | the entrance has finished; play may begin |

`GameSetup` constructs the session. An attach receives statics and its own
`Session::show` snapshot without pumping AI, asking a question or starting a
clock. AI chairs do not participate in the readiness barrier. Actions received
before the curtain are dropped; settings and read-only resynchronization still
work. Readiness counts once per attached human seat.

Each socket estimates server time from the midpoint of its lowest round-trip
clock sample, using a monotonic local clock. A network client defers its
`SeatReady` until it has that estimate. When the last human seat is ready, the
server broadcasts a departure **1,500 ms in the future**. All clients evaluate
the same **1,650 ms** portal flight against that timestamp, rather than starting
an animation when their packet happens to arrive. Network asymmetry and frame
cadence bound the remaining timing error; packets arriving after departure
catch up to the shared phase.

The server keeps the barrier, AI and decision clocks closed for the entire
flight. At the arrival deadline it pumps the game, sends each seat the resulting
view and question, and sends `Curtain` last. Late reconnects receive the current
snapshot and `Curtain` and prepare their own reveal. A socket dropped during
preparation loses its ready bit and cancels any scheduled flight for everyone;
its replacement must prepare again. Cancelled or early timer callbacks cannot
open play.

After **120 seconds** without all human seats being ready, the server reports
an explicit preparation failure and ends the table. It never opens an unready
table on timeout. The client offers a return to the lobby while preparing or
showing a failure. Leaving drops the seat socket, so the remaining players see
the updated readiness rather than starting without it.

The renderer acknowledges preparation after required fonts and opening card
art have loaded (or failed into an existing constructed face), and the render
world has prepared the scene's images and pipelines across three submitted
frames. Speculative deck-art preloads are not a prerequisite. A generation tag
prevents a previous scene's acknowledgement from releasing a new table.
`Opening` renders underneath the opaque cover; only after preparation, flight
and `Curtain` does `Playing` enable input. An embedding with no renderer keeps
the headless first-view acknowledgement.

`LocalHost` and the engine-server's loopback development harness have no remote
barrier or decision clocks; they send `Curtain` with the initial snapshot. The
same client still waits for render readiness and performs its local entrance.

Gateway, agent, engine and clients must all speak protocol 4. The existing
handshake refuses mixed versions explicitly; the gameplay view version is
unchanged.

## Refusals

Any refusal from a gateway or Baylee Central may say why, in a form a client
understands (owner, 06.11.2026). A server chooses a **reason**, never a
sentence: the client says a known reason in its own words and offers its own
action. A server may be hostile, so nothing in a refusal can phish, and nothing
in one is a link the client follows.

| Field | Rule |
| --- | --- |
| `code` | Required, `[a-z0-9_]{1,32}`. Stable: a code never changes meaning. |
| `min_version` | Optional, three dot-separated numbers and at most a `-` or `+` suffix of `[0-9A-Za-z.+-]`, 32 bytes in all: the lowest client that would be let in. Dropped if it breaks the rule, so it can carry neither words nor a host name. |
| `until` | Optional, Unix seconds: when this ends. |
| `text` | Optional, plain text, at most 200 characters, never markup. |

| `code` | Means | The client's action |
| --- | --- | --- |
| `update_required` | This client is too old. | Its own updater, which needs no sign-in. |
| `maintenance` | Closed for now. | Try again later. |
| `banned` | The account is banned here. | None. |
| `terms` | Terms of use come first. | Its own terms sheet. |
| `session_ended` | The session ended. | Sign in again. |
| `busy` | Too busy just now. | Try again in a moment. |
| `updating` | A newer release has waited two hours for games a restart would end: no table with a language model, no Tower run and no challenge begins before it is installed, and no replay is made (`503`). Other tables open as ever. | Try again later. |
| `continued_elsewhere` | A browser brought a cookie whose value was already replaced (`POST /auth/browser/resume`, `401`): its sign-in went on with another holder. | The page says so; signing in again ends the other one. |

A client treats any other `code` as unknown and shows a plain sentence of its
own, so a new code needs no client release. `baylee_protocol::refusal` is the
one reader: `Refusal::read` and `Refusal::cleaned`.

**What a client does with `text`.** It removes control, direction and invisible
characters and quotation marks, keeps one line, and shows it after its own
sentence, labelled as the server's. The plain `error` beside a refusal, or without
one, is held to the same rule unless the client knows the sentence as its own: an
unknown sentence reads as `text` of an unknown code would, so that field is no way
round this one. A ban's reason, a table's `Error` and a `GameClosed` reason are
cleaned as `text` is. It ignores `text` entirely for `update_required` and `terms`: "update
required, download it from …" is what a hostile gateway would write, so those
two have only the client's words and the client's action. No field names a
destination; the updater's source and the terms sheet are built in.

**How it travels.**

- HTTP: on any status but 200, `Content-Type: application/json` with a `refusal`
  object, in a body of at most 1 KiB (a client reads no more). A gateway's sits
  beside `error`, for a client that reads only that. A bare `426` means
  `update_required`.
- `HelloAck`: the same fields in `refusal`. A gateway says `update_required` only
  to a client older than itself; to a newer one it says nothing an update of that
  client would answer.
- A socket closed for a refusal: close code `4000`, the `code` as its reason, which
  is why a code fits a close frame. `text` does not travel this way.

## Which side checks the protocol (#271)

The gateway checks. Every peer says which protocol it speaks when it
connects, and the gateway compares that number with the one it is held to:
an agent and the social socket with the gateway's own `PROTOCOL_VERSION`, an
engine, a seat socket and a spectator with their **table's**. A table speaks
the protocol of the engine build it was given (`LobbyGame::protocol`, the
`protocol` of its execution identity), which is the gateway's own for every
game this build began. Nothing compares a client with an engine directly:
each was compared with the table, so two that both got in speak each other's
protocol.

| peer | where it says it | held to | checked after | what a refused peer is sent | then |
| --- | --- | --- | --- | --- | --- |
| agent | `AgentHello.protocol_version` | the gateway's | the agent token | `Error{code: 1, message}`, and the socket closes | not registered; it logs the sentence at error level and dials again on its back-off |
| engine | `EngineHello.protocol_version` | the table's | the game's engine token | `Error{code: 1, message}`, and the socket closes | the game ends: it leaves the listing and its agent is sent `StopEngine`. The process exits with the sentence |
| seat socket, spectator | `&protocol=` in the socket's query | the table's | the ticket (or, until 2026-10-31, the seat token), and before the engine hears of the socket | `HelloAck{protocol_version: <the table's>, compatible: false, message}`, with `refusal: update_required` when the client's is older, the only frame, and the socket closes | the client stops for good (below) |
| social socket | `&protocol=` and `&social=` in the socket's query | the gateway's | the ticket, and the session it was bought with still standing | `{"t":"refused","why":"protocol","message":…}`, the only frame, and the socket closes | the client stops dialling the social socket (§"Friends and chat"); a game it is in goes on |

- **One sentence for all of them**: `baylee_protocol::version_refusal`
  ("this gateway speaks …") and `table_refusal` ("this table speaks …"), and
  it names both numbers: a mismatch is fixed by knowing which side is behind.
- **0 means "says none".** Proto3 cannot tell a peer that sent 0 from one
  built before the field existed, so 0 is refused with a sentence of its own
  ("does not say which protocol it speaks") rather than as a version.
- **Every seat-socket dialer builds its path with
  `baylee_protocol::seat_socket_path`**, the client and the gateway's tests
  alike, so none can leave the parameter out, and the number is written
  nowhere else.
- **After the secret.** A stranger learns nothing from the refusal that
  `GET /info` would not tell it.
- **On the socket, not as an HTTP status.** A browser's `WebSocket` shows a
  script neither the status of a refused upgrade nor its body, so the
  refusal is a frame on an accepted socket.
- **An engine's refusal ends its game.** The agent would start the same
  binary again, so the game does not wait for another engine.

The client reads a `HelloAck` that is not compatible as final: the host's
link becomes `LinkState::Refused{table}`, set in the same poll that drains
the frame and the close behind it, so the retry schedule never sees a closed
socket it could dial again. The player is told which side is behind, without
numbers: "Your client is out of date: update it to join." when the table's
protocol is newer, and "This table runs an older version than your client."
when it is older. The gateway's sentence, with both numbers, goes to the
client's log.

**A game goes on on the build that began it** (`docs/proposals/games-survive-restarts.md`).
Gateway, agent and the newest engine-server share one `PROTOCOL_VERSION`,
and every new game is put on that engine. An agent may keep older engine
builds installed beside it (`BAYLEE_ENGINE_BINS`, `docs/dev/environment.md`):
it advertises them (`Identity::hostable`: well formed, of its protocol or an
older one, never a newer one), and the gateway orders one only for a game
its record says that build played, resumed after a restart. Its table then
speaks that build's protocol, so a client that has not updated yet goes on
with it, and one that has is told the table is older. A ranked duel goes on
the same way, on one gateway or on two. New ranked duels,
challenges, Tower runs and replay jobs are held to this build's protocol, as
before. A seat bridge or a hosted model chair speaks its own build's
protocol, so one newer than its table is refused like a client.

**The engine link only gains.** What an engine and a gateway say to each
other (`EngineHello` to `GameClosed`, the agent's orders, and the arguments,
variables and `--metadata` probe an engine is started with) may gain a
field, a message or a case, and never change one it has: an older engine
must read what this gateway sends it, and this gateway what it sends.
`crates/baylee-protocol/tests/engine_link.rs` holds every field of
`transport.proto` to `engine_link.txt` beside it, and the agent's tests hold
how an engine is started. `EngineHello.link` says which revision an engine
speaks (`ENGINE_LINK`): from 1 it resumes a game from its record, and a
restored game is not given to an engine below that (it would start the game
anew), which ends the game with "this engine cannot pick a game up from its
record"; from 2 it knows a spectator nobody is told of
(`SpectatorsChanged.unseen`, §"Watching as an administrator"), which a game on
an engine below that does not get; from 3 it sends an administrator who follows
the game what the table hides (`AdministratorFrame`, §"What the administrator
sees"), and below that they see what a spectator sees. A client from before #271
says no protocol and is refused. It does not know `HelloAck`, so it sees a
socket that closed, dials again on its schedule and gives up as unreachable.
A client that is already shipped cannot be taught more than that.

`Hello` is gone and its field reserved. Nothing ever sent it, and a seat
socket is checked at the upgrade, before there is a frame to say hello in.

## Opening a socket: tickets (#294)

A browser's `WebSocket` cannot set a header, so a player's sockets used to
carry their secret in the address: the session on `/lobby/ws?token=`, the
seat token on `/games/{id}/ws?token=`. An address is what a reverse proxy's
access log records, what a browser keeps in its history and what a crash
report quotes, and both tokens live for hours. Now a client buys a
**ticket** with an ordinary request, which can carry a header, and dials
with that.

| step | call | answer |
| --- | --- | --- |
| buy a lobby ticket | `POST /ws-ticket` `{"socket":"lobby"}`, `Authorization: Bearer <session>` | `{ticket, expires_in}`; `401` for a session the gateway does not know |
| buy a seat ticket | `POST /ws-ticket` `{"socket":"seat","game":"<id>"}`, `Authorization: Bearer <seat token>` | `{ticket, expires_in}`; `401` for a seat token that is not this game's (or not any more), `404` for no such game |
| open the lobby feed | `GET /lobby/ws?ticket=…&q=&offset=&limit=&waiting_only=` | the feed |
| open a seat | `GET /games/{id}/ws?ticket=…&protocol=…` (`baylee_protocol::seat_socket_path`) | the table |
| buy a social ticket | `POST /ws-ticket` `{"socket":"social"}`, `Authorization: Bearer <session>` | `{ticket, expires_in}`; `403 {"error":"this gateway has no chat"}` with `BAYLEE_SOCIAL=off` |
| open the social socket | `GET /social/ws?ticket=…&protocol=…&social=…` (`baylee_protocol::social::social_socket_path`) | friends and chat (§"Friends and chat (beta.8)") |

What a ticket is (`crates/baylee-gateway/src/wsticket.rs`):

- **Random**: 256 bits from the OS, hex. The gateway keeps only its SHA-256.
- **Single use.** The upgrade that shows it removes it before anything else
  is checked, so it is spent even when that upgrade is refused, and a second
  use fails.
- **Bound** to what bought it. A lobby ticket opens only `/lobby/ws`, and
  only while the session that bought it still stands: signed out, lapsed or
  its account deleted since, it opens nothing. A seat ticket opens only its
  own game's `/games/{id}/ws`, as the seat it was bought for, and only while
  that seat's token is still the one that bought it: a seat handed out again
  (`POST /lobby/games/{id}/seat`) is not opened by a ticket its old token
  bought. A lobby ticket opens no seat and a seat ticket no lobby.
- **Short-lived**: `BAYLEE_WS_TICKET_SECS`, 45 s by default (the owner,
  27.09.2026), any whole number of seconds from 1 to 600; anything else
  (0, more than ten minutes, not a number) refuses startup. At exactly
  `issued + lifetime` it is dead. The lifetime only matters for a ticket
  nobody used: a used one is dead at once.
- **In memory only**, never in the database. Each holder (a session, or a
  seat token) has at most 8 unspent tickets, the oldest giving way to a new
  one; the whole gateway holds at most 65 536, sweeps expired ones every
  minute and when full, and answers `503` past that.
- **Never logged.** Neither the ticket nor the bearer that bought it is a
  field of any log line; `e2e_ws_tickets::no_secret_reaches_the_log` runs
  the gateway at `debug` and looks.

**A refused ticket** is `401` with `{"error":"ticket expired or used"}`
(`baylee_protocol::TICKET_REFUSED`), the same sentence whether it was
unknown, spent, expired or for another socket: a stranger learns nothing
from which, and a client can tell it from every other `401`. The reason is
logged at `debug`, without the ticket.

**The client** buys a fresh ticket before every dial, the first and every
reconnect (`baylee_client_core::wsticket::TicketDial`). An upgrade that
fails before the socket opened is taken for a stale ticket: the client buys
another and dials again at once, at most twice
(`STALE_TICKET_RETRIES`), and the player sees nothing. A browser cannot
read why an upgrade failed, so there every failure counts; natively too,
for one rule on both platforms. After that the dial gives up and the
ordinary reconnect schedule (`reconnect.rs`, "the gateway is not
answering") takes over. A `401` on the ticket request itself means the
bearer is gone: for the lobby feed the session, and the player is sent to
sign in as after any other signed `401`; for a seat a chair that is not
this client's any more, which is a link that is down.

**`/games/{id}/cosmetics`** is an ordinary request and needs no ticket: it
takes the seat token as `Authorization: Bearer <seat token>`.

**The old way, until 2026-10-31.** Clients from before #294 (beta.1) send
the token in the query and nothing else. The gateway still accepts
`?token=` on `/lobby/ws`, `/games/{id}/ws` and `/games/{id}/cosmetics`
until **2026-10-31 (UTC)**, the last day; from 2026-11-01T00:00:00Z it
refuses them with `401` ("a token in the address is no longer accepted;
update the client"). The date is enforced at run time
(`wsticket::LEGACY_UNTIL`), not by a test that fails when it passes; every
use inside the window is logged at `info`, naming the route and never the
token, so an operator sees when the last old client stopped.
`BAYLEE_WS_LEGACY_TOKENS=off` ends the window early; nothing makes it
longer, and any other value refuses startup. A ticket, when both are sent,
wins.

`PROTOCOL_VERSION` did not move: an old client still gets in during the
window, and nothing about the frames changed. A new client needs a gateway
that sells tickets, which one build (gateway first) guarantees.

Nothing is left in an address: the browser client's page took a seat in its
own (`?game=…&token=…`) until 0.4.4 and obeys nothing there since
(`docs/client.md` §"In the browser").

### Once a socket is open

A ticket authorizes opening a socket; it does not replace the checks while
the socket remains open. A seat socket resolves its session once, at the door,
and then watches that session's state in memory (`docs/central-login.md`
§"Sessions"). The check after each binary game envelope and before forwarding
it reads the current seat token, that state and the clock, with no network and
no SQL; a view on its way to the client passes the same state. The moment the
session ends the socket closes, in both directions, and that comes ahead of a
frame already waiting. Reclaiming the chair cannot update an older socket's
frozen session.

The final ownership check and engine enqueue share the lobby lock. The session
check precedes that lock, so a frame already checked when a withdrawal occurs
can still be forwarded.

Transport pings and pongs spend the same frame allowance but are not forwarded
to the engine and need no per-frame database check. The flood regression uses
these control frames so database latency cannot pace the test below its rate
limit; it asserts both the burst floor and the elapsed-time ceiling from the
gateway's actual received-frame count.

## Accounts are Baylee Central's (the cutover)

Since the cutover (owner's decision of 30.10.2026, `docs/central-login.md`
§"Cutover") nobody registers, signs in with a password, changes or resets a
password, or confirms an address at a gateway. `POST /auth/register`, `POST
/auth/login`, `POST /auth/password`, `GET /auth/confirm`, `POST
/auth/confirm/resend` and the console's `POST /admin/accounts/{id}/password`
are gone (`404`), and so is the mailer. Whom a gateway lets in is its
operator's choice (`BAYLEE_AUTH_MODE`: `guests`, `central` or `mixed`; unset,
`central` where the gateway is linked to Central, else `guests`; `docs/central-login.md` §"Who a gateway lets in"): a guest through
`POST /auth/guest`, a Central account through `POST /auth/central/login` where
the gateway is connected (`BAYLEE_CENTRAL_CONFIG_FILE`). `GET /auth/config`
says which: `auth_mode`, `central`, `guests_enabled` and
`registration_enabled`, always `false`, kept for clients from before, which
draw a sign-up form only where it is true. The
accounts from before Central keep their game data here: Central signs them in
from its legacy store until 30.06.2027, and the gateway links each one at its
first admission, ending its old sessions. The gateway keeps no password hash:
the column is gone (`docs/central-login.md` §"Cutover"). An account's
username and address stay as data; nothing mails it, and nothing signs in by
them here.

**A new key here is safe in one direction only.** A client's config struct
deserializes the keys it names and ignores the rest, so a key it has never
heard of — `clocks`, below — reaches an old client as nothing at all. That is
a property of that struct and not a promise this route makes: a field a
client is *required* to read breaks every client that predates it while the
same sentence stays true, and is a version bump rather than a new key.

## Usernames (#269)

Online play must not require an e-mail address (the Fan Content Policy
forbids "email registration" as the price of fan content; `docs/legal.md`
§2), so an account has a **username**. Since the cutover it is Baylee
Central's, and a gateway signs nobody in by it (§"Accounts are Baylee
Central's"); an account from before keeps the one it had here, and moved it
to Central with the account. The username is **private**: its owner is shown
it (`/me`) and nobody else ever is. The name other players see stays the
display name and its tag, below.

**The rule** is one function both ends link, `baylee_protocol::names::username`:
a control character or one that is invisible or turns the text's direction
is refused before anything else (normalisation keeps them, and they are what
a look-alike is made of); then the name is folded to NFKC (full-width
`Ａｌｉｃｅ` is `Alice`) and must be ASCII letters, digits and `_ - .`, three
to twenty-four of them, beginning and ending on a letter or a digit, with no
two separators side by side. Its **key**, the lower case, is what is unique,
so `Alice` and `alice` are one name. Central keeps the same key rule.

## Playing as a guest (#269)

A display name is enough to reach a table. `POST /auth/guest`
`{display_name?, lang?}` hands out an account with **no username, no
address and no password**, and its session, in one answer:
`{token, expires_at, guest: true, handle}`. The name is under the
display-name rule below, and `Guest` when none (or an empty one) was given,
so a guest is `Guest#1a2b` to the other players.

- **The session is the guest.** Nothing signs in as one, by name, handle or
  an empty password, so the token is the only way in. It lives **thirty
  days** and slides, renewed at most once a day (`auth::Lifetime::GUEST`;
  an account's lives twelve hours and is renewed at its half-life), so a
  guest lasts 29 to 30 days past the last call made with its token (any
  call, not only a game). The client keeps a guest's token per gateway,
  which is how a guest comes back.
- **A guest no session leads to is deleted**, with its decks, their history
  and its preferences (`baylee_db::guests::purge`): by the gateway's sweep
  once its session has lapsed, and **at once when it signs out**, since
  nothing could reach it again. The client warns before that sign-out.
  Another player's copy of one of its decks stays.
- **A guest plays as anybody does**: opens and hosts tables, joins them,
  plays the house AI, builds and keeps decks, keeps preferences. It **cannot
  upload a sleeve or a mat** (`403` `guests cannot upload images`): a
  picture from an account anybody gets by asking is one only the gateway
  would answer for. `GET /me` says `"guest": true`.
- **A guest is told apart from an account** (owner, 06.11.2026): a guest with
  a name of its own reads `Bob#1a2b` as an account does, and other players
  should see that it cannot be added. `guest` stands on a chair and
  `host_guest` on a table in the lobby listing, on `Person`, `Sender` and
  `PlayerLookup`, and on `SeatIdentity` in a `GameStatic` roster (the gateway
  tells the engine in `GameSetup.seat_guests`). It is shown and decides nothing:
  what refuses a guest stays the routes below. A guest has no friends list and
  so no whispers. It writes in a table's chat, blocks and reports; the lobby's
  public chat it reads and does not write in (owner, 06.11.2026): `Up::Global`
  from a guest is `refused` with `not_member`.
- **Bounded twice.** Per address by the gateway's limiter (ten in
  five minutes), and in all by `BAYLEE_GUEST_CAP` (1000 unless set, `0` for
  no bound, anything else not a count refuses to start the gateway): past
  it `503` `no guest seats free, sign up or try later`. The count is read
  before the write, so a burst at the edge may pass it by as many requests
  as are in flight.
- **`BAYLEE_AUTH_MODE`** decides whether the door is there: `guests` and
  `mixed` open it, `central`, the default, keeps it shut (`403` `this gateway
  takes no guests`); `GET /auth/config` says `guests_enabled`, so a client
  offers what the gateway takes. It replaces `BAYLEE_GUESTS`, which is read
  no more. `BAYLEE_REGISTRATION` is a switch of its own (§"Who may come in
  new").
- **`central`** in `GET /auth/config` says whether the gateway takes Baylee
  Central sign-ins (`POST /auth/central/login`): it is connected
  (`BAYLEE_CENTRAL_CONFIG_FILE`) and its mode is `central` or `mixed`
  (`docs/central-login.md`). A native client turns its account form into
  Central's only where it is `true`, with the guest door beside it where
  `guests_enabled` is too; elsewhere it offers the guest door, where there
  is one. A gateway older than the field sends none, which reads
  as `false`.
- The database holds a guest to all of this (migration
  `m20260925_000007_guests`): a guest has no username, address or password,
  and an account that is not a guest has a password and a username or,
  until #280 ends sign-in by address, an address.

Turning a guest into an account, keeping its decks, is not part of this
(#269 leaves it to an issue of its own).

## Who may come in new (`BAYLEE_REGISTRATION`)

`BAYLEE_REGISTRATION` says whether anybody new comes in: `open` (unset, and
any value but the three below) or `off` (`off`, `0` or `false`). `off` shuts
the door to a Baylee Central account new at this gateway unless an admin's
session brings it (`docs/central-login.md` §"Who a gateway lets in"); the
guest door is the auth mode's alone (`BAYLEE_AUTH_MODE`). `GET /info` and
`GET /auth/config` carry `"registration": "open" | "off"`. The open beta
runs `open`.

**The closed beta's keys are gone** (#317; owner, 10.11.2026). Until then
`BAYLEE_REGISTRATION=invite` made a gateway a closed beta, where a new guest
needed a key its operator had made. Since then:

- `BAYLEE_REGISTRATION=invite` stops the gateway's start, before the
  database, and names `open` and `off`. Neither is guessed for the operator:
  read as `open` it would let in the strangers the key kept out, read as
  `off` it would keep out the players the open beta is for.
- `POST /auth/guest` reads no `invite_key`. A client from the closed beta
  that still sends one is let in as any guest is: the field is unknown there,
  and unknown fields are ignored.
- A gateway from the closed beta may still say `"registration": "invite"`.
  A client reads it as any word it does not know (by the older
  `registration_enabled`), sends no key, and shows that gateway's refusal as
  it is.
- `baylee-gateway invite …` and `baylee-invite …` say the keys are gone and
  exit `2`, starting nothing. `baylee-deploy stage` still installs
  `baylee-invite`, for one release: the deploy already on a server stages it
  by name, and this way it replaces the old wrapper instead of failing.
- The admin console's `/admin/invites` routes are `404`, as any unknown path
  is, and its numbers count no key.
- Migration `m20261110_000030_drop_invites` drops the table `invite` (the
  keys' hashes and notes) and `account.invite_id` (which key let an account
  in); the accounts and the rest of their rows stay. A gateway built before
  it refuses to start on a database migrated past it: its migrator finds a
  row in `seaql_migrations` it has no file for, as with any newer migration.
  Nothing in the repository runs a migration's `down`, so going back to an
  older build means restoring the backup taken before the deploy, or, with
  the gateway stopped, making the table, the column and its index again
  empty as the migration's `down` does and deleting its row
  (`m20261110_000030_drop_invites`) from `seaql_migrations`.
- The guest door's limits per address (ten in five minutes, thirty a day)
  and `BAYLEE_GUEST_CAP` are as they were. Only the key tries' own budget on
  the sign-in limiter (eight in five minutes per address) went with the
  keys.

## Gateway operator MCP

`/mcp/operator` is optional and available on the loopback admin listener.
Keep this path out of proxy forwarding. Each request including discovery
needs the independently provisioned operator bearer. Browser-origin
requests, cookies, non-loopback Host and multiple Authorization headers are
refused. Remove or replace the digest and restart to revoke it. An optional
expiry takes effect on the first request at or after that Unix second.
[Configuration](dev/environment.md#gateway-baylee-gateway)

The endpoint supports MCP Streamable HTTP with request-scoped JSON replies.
It accepts the 2026-07-28 discovery flow and the 2025-11-25 stateless
compatibility flow. Tool calls use an empty arguments object. The three
operator tools expose fixed aggregates.

| Tool | Result |
| --- | --- |
| `gateway_lobby_stats` | Counts of online players, waiting tables and running games, using the existing lobby projection. |
| `gateway_hosted_capacity` | Connected seat-host count, distinct profile count, available profile count and the live game counts reported by seat hosts. |
| `mcp_metrics` | Process-lifetime HTTP results and tool counts, serialized argument/result bytes and disjoint latency buckets for the fixed set of tools. The p50, p95 and p99 fields contain the upper bounds of their buckets, or null for an empty sample or a percentile in overflow. The last bucket counts operations above the final upper bound. The current call is counted after its snapshot. |

The bearer, arbitrary input, IP addresses, account identities and game
views never become measurement labels or output. The Gateway accepts at
most 600 operator HTTP requests per minute and 16 concurrent in-flight
requests. It bounds a request body to 16 KiB and gives each admitted HTTP
request a five-second deadline.

[MCP Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) · [Hosted MCP deployment plan](proposals/hosted-mcp.md)

## The admin console

What a gateway's operator asks of it without a shell: how busy it is, in
counts and by day, who is online and at which table, its accounts and its
blocked cards. Meant for one caller, the feedback
service's Overview on the same machine (`docs/feedback.md` §"The admin
console"), which signs its admins in itself; the gateway takes no player's
session here and knows no admin.

**Where.** `BAYLEE_ADMIN_TOKEN` (32 characters at least, one word, none of
the gateway's other secrets: `BAYLEE_AGENT_TOKEN`, `BAYLEE_FEEDBACK_TOKEN`,
`BAYLEE_FEEDBACK_KEY`) switches it on; unset, there is no console and its
paths are `404` like any unknown path. It listens on a TCP listener of its
own, `BAYLEE_ADMIN_BIND` (`127.0.0.1:28767`), which must be a loopback
address, and on nothing else: **never on the public port**, which the
reverse proxy forwards from the internet (`/admin/…` there is `404`), and
not on `BAYLEE_UNIX_SOCKET` either, whose mode the feedback service's
`DynamicUser` could not open. A bind that is not loopback, a short token, a
token equal to another secret, or a bind without a token stops the gateway
before it touches its database. `BAYLEE_ADMIN_PORT_FILE` (a path) receives
the port, written before `BAYLEE_PORT_FILE`, for tests with
`BAYLEE_ADMIN_BIND=127.0.0.1:0`.

**Checks, in order** (`crates/baylee-gateway/src/admin.rs`):

1. `Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode` present: `403`, before the
   token is read. A browser sends one of them with every request a page
   makes, so no page, this machine's included, drives the console; no
   server-side caller sends them. There is no CORS header and a preflight is
   refused the same way.
2. A `Host` that is not `localhost` or a loopback address: `403`, so a name
   rebound to `127.0.0.1` reaches nothing.
3. Ten wrong tokens in five minutes: every request `429` with
   `Retry-After: 300`, the right token included, until the window passes;
   600 requests a minute likewise. One budget for the listener (its callers
   are this machine), in memory.
4. `Authorization: Bearer <BAYLEE_ADMIN_TOKEN>`, compared as SHA-256
   digests in constant time; missing and wrong both `401 {"error":"the admin
   token is needed"}`.
5. A request that changes something names its admin in `X-Baylee-Admin`
   (1–64 of `A–Z a–z 0–9 . - _`, the feedback service's rule for an admin's
   name); without one, `400`.

Every answer is `Cache-Control: no-store`. Bodies are at most 16 KiB; only
`POST /admin/terms` takes 260 KiB, two texts at their limit of 64 KiB however
JSON escapes them. The guard above reads the head alone, so a request it
refuses is answered before its body is read.

| route | answer |
| --- | --- |
| `GET /admin/stats` | the numbers below |
| `GET /admin/live` | who is here now and where, below |
| `GET /admin/metrics` | the last hour of server samples, below |
| `GET /admin/sets` | how far the pool is through each set, below |
| `GET /admin/sets/{code}` | one set's cards; `404` for a code the ledger has not, `400` for one that is not letters and digits |
| `GET /admin/accounts` | a page of accounts, below; `?q=` (part of a username or display name, a `#tag` in hex, or an id; at most 100 characters), `tag=` (exactly one account by its tag: `af03`, `#af03` or a whole handle `Alice#af03`, the name not checked; registered or guest; not a tag `400`; the sender a chat report names, §"Who a report can find"), `kind=all\|registered\|guest`, `sort=newest\|oldest\|name\|games\|active`, `online=true` (only accounts with a lobby socket or a chair), `offset`, `limit` (1–200, default 50); anything else in them `400` |
| `GET /admin/accounts/{id}` | one account, below; `404` for none, `400` for an id that is not a UUID |
| `DELETE /admin/accounts/{id}` | deletes the account as `DELETE /account` does; §"Acting on an account" |
| `PUT /admin/accounts/{id}/ban` | `{"reason", "until"?}`: bans it; `DELETE` the same path lifts the ban; §"Acting on an account" |
| `POST /admin/games/{id}/close` | `{"reason"}`: ends a running game through its engine, or closes a waiting room or a draft (§"Closing a waiting table"); `202`; §"Acting on a game" |
| `GET /admin/cards/search?q=` | `{"cards": [{"index", "name", "type_line", "mana_cost", "coverage", "scryfall_id", "blocked"}]}`: the pool's cards whose English name holds `q` (any case) or whose index is `q`, those starting with it first, then by name, at most 25; `blocked` is `null` or the block in force (§"Blocked cards"); an empty `q` finds nothing, one over 100 characters is `400` |
| `GET /admin/cards/blocks` | every card block made, newest first: `[{"id", "index", "name", "reason", "created_at", "created_by", "until", "lifted_at", "lifted_by", "state"}]`, `state` `active`, `expired` (its `until` passed) or `lifted` |
| `POST /admin/cards/blocks` | `{"index", "reason", "until"?}`: blocks a card of the pool. `reason` 1–200 characters after trimming, one line; `until` RFC 3339, in the future and at most ten years ahead, absent or `null` for a block without an end; unknown fields `400`. `201` with the block as listed; `404` for an index the pool has not; `409` when the card already has a block in force (lift it first) |
| `DELETE /admin/cards/blocks/{id}` | lifts a block in force: `204`; `404` for none, or one lifted or ended already; `400` for an id that is not a UUID. The row stays, lifted |
| `GET /admin/auth-mode` | `{"mode", "source", "set_at", "set_by", "connected"}`: who comes in (`guests`, `central`, `mixed`), whether the operator's `BAYLEE_AUTH_MODE` (`environment`), an admin (`console`) or nobody (`default`) chose it, and whether the gateway is connected to Baylee Central; `docs/central-login.md` §"Who a gateway lets in" |
| `PUT /admin/auth-mode` | `{"mode"}`: in force for every sign-in from now on and kept in the database; a session already made goes on. `200` as `GET` answers; `400` for anything but one of the three names (unknown fields too); `409` while `BAYLEE_AUTH_MODE` sets it |
| `GET /admin/central` | the gateway's link to Baylee Central: `{"source", "token", "central", "check"}`; §"Linking the gateway to Baylee Central" |
| `PUT /admin/central/token` | `{"token"}`: links the gateway with a gateway token, once Central knows it; `200` as `GET /admin/central`; `400` not a token, `409` the operator's file sets the link, `422` Central does not know it (unknown, revoked or expired), `503` Central did not answer |
| `DELETE /admin/central/token` | forgets the pasted token and unlinks at once: `204`; `404` for none; `409` as above |

**Linking the gateway to Baylee Central.** A self-hosted gateway links
itself with a gateway token its owner made on baylee.app (baylee-central
`docs/gateway-registry.md` §"Gateway tokens"; `docs/central-login.md`
§"Linking a gateway with a token"). `PUT /admin/central/token` asks Central
what the token is (`GatewayStatus`) before it keeps it in the gateway's
database (`central_link`), and uses it at once for its players' Central
sign-ins and its directory heartbeat (one at once, then every 30 seconds),
as far as the token's scopes allow and unless Central's administrators
disabled the gateway (the public list also waits for their approval). `GET /admin/central` answers `source` (`file` when
`BAYLEE_CENTRAL_CONFIG_FILE` sets the link, which the console cannot change;
`token`; `none`), `token` (`last4`, `set_at`, `set_by`: never more of it),
`central` (the gateway's id, origin and name at Central, `state` `pending`,
`approved` or `disabled`, `sso`, `listing`, `expires_at`) and `check` (`ok`,
`rejected` for a revoked or expired token, `unavailable`). The audit lines
are `action=central.link` with the gateway's id and `action=central.unlink`.

**Audit.** Every change is a log line on the target `baylee_gateway::audit`
at `info` (so `RUST_LOG=info` must reach it): `admin=<name>`,
`action=card.block` with the block's `id`, the card's `index` and name and
`until`, `action=card.unblock` with the `id`, `index` and name, or
`action=auth_mode.set` with the `mode`. Never the token or a block's
reason, which may name a person. Reads are not audited.

**The numbers** (`GET /admin/stats`) are counts and sums only, one SQL
statement (`baylee_db::stats`), one for the days (`baylee_db::console::daily`)
and the gateway's memory; no field can hold a name, an id, an address or
anything per person:

```json
{
  "at": "2026-10-08T12:00:00Z",
  "gateway": { "name": "Baylee EU", "registration": "open", "version": "…", "commit": "…", "build": 2648, "built_at": "…", "dirty": false,
               "uptime_secs": 86400, "terms": true, "central": true, "auth_mode": "central", "auth_mode_source": "default" },
  "accounts": { "registered": 41, "with_email": 3, "confirmed_email": 2,
                "created": { "today_utc": 1, "last_7d": 6, "last_30d": 41 }, "decks": 77 },
  "guests": { "enabled": true, "live": 7, "cap": 1000, "created": { "today_utc": 2, "last_7d": 5, "last_30d": 7 } },
  "online": { "players": 9, "in_lobby": 6, "seated": 4, "sessions_live": 52, "accounts_signed_in": 44 },
  "games": { "running": 2, "local_running": 2, "waiting": 1, "seats_awaiting_engine": 0,
             "recorded": 310, "started": { "today_utc": 4, "last_7d": 30, "last_30d": 310 },
             "finished": 301, "finished_since": { "today_utc": 3, "last_7d": 29, "last_30d": 301 },
             "record_bytes": 52428800, "avg_secs_30d": 1260 },
  "agents": { "connected": 1, "local": 1, "capacity": null, "games": 2 },
  "daily": [ { "day": "2026-09-10", "registered": 1, "guests": 0, "started": 12, "finished": 11, "players": 5 }, … ]
}
```

- `registered` is every account that is not a guest; `guests.live` every
  guest account (each one a live session leads to, until the next sweep);
  `cap` is `null` for no cap.
- The admin figure `online.players` combines all socket owners
  (`in_lobby`) with accounts holding a chair of a running game (`seated`).
  It includes held chairs and per-match ranked aliases that the public
  `players_online` count excludes. `sessions_live` counts sessions that
  have not lapsed, which is not presence (a guest's lasts 30 days).
- `games.running`, `local_running`, `waiting` and `seats_awaiting_engine`
  are `/health`'s. `recorded`, `started` and `finished` count game records
  (#315): a game counts once its engine sent the first piece of its record,
  and as finished once the last; a game whose engine died is started and
  never finished. The windows are since midnight UTC and the last 7 × 24
  and 30 × 24 hours.
- `agents.capacity` is the sum of the agents' capacities, `null` when one
  of them has none.
- `daily` is the last 30 UTC days, oldest first, today last: accounts and
  guests made that day that still exist, records started and finished, and
  the accounts that sat in a game started that day. `guests.created` counts
  the same way: a purged guest is not counted. `decks` counts players' own
  decks; `avg_secs_30d` is the mean length of the games finished in the
  last 30 days (`0` for none); `uptime_secs` how long this process has
  served.

**The server** (`GET /admin/metrics`, `crates/baylee-gateway/src/metrics.rs`;
owner, beta.7): what the machine is doing, sampled every 5 seconds into a
ring of the last hour (720 samples) in memory, nothing written and nothing
per person. `{"at", "interval_secs": 5, "keep": 720, "platform", "cores",
"process_uptime_secs", "host": {"uptime_secs", "mem_total", "disk_total",
"disk_path": "/", "load": [1m, 5m, 15m]}, "now": <sample>, "history":
{"at": [unix secs…], "cpu", "load1", "mem_used", "disk_used", "net_in",
"net_out", "sockets", "requests"}, "games": [{"game_id", "pid", "cpu":
[…], "rss": […]}]}`. A sample is `{"at", "cpu"` (the share of all cores
busy over the interval, 0–1), `"load1", "mem_used", "disk_used", "net_in",
"net_out"` (bytes a second over every interface but loopback), `"sockets"`
(this process's open sockets), `"requests"` (a second, on the public
routes; the console's own are not counted), `"games": [{"game_id", "pid",
"cpu"` (cores used, 0.5 is half a core), `"rss"}]}`. The columns of
`history` are the ring's samples oldest first, one value per sample;
`games` are the engine processes of the latest sample, each with its
column over the whole ring (`null` where a sample did not have it). The
host is read off `/proc` (`/proc/stat`, `/proc/meminfo`, `/proc/loadavg`,
`/proc/net/dev`, `/proc/uptime`, `/proc/self/fd` and `/proc/<pid>/stat`), so
those fields exist on Linux and are `null` elsewhere (a developer's macOS);
the disk (`statvfs` on `/`), the process uptime and the request rate are
answered everywhere. A rate is the difference between two ticks, so the
first sample of the process, or of an engine, has none; a counter that
went backwards reads as zero. Which games: those whose engine runs on this
machine (`engine_local`) and said its process id in `EngineHello.pid`
(field 4, sent by `baylee-engine-server` as `std::process::id()`; 0 or an
engine on another machine is read nowhere). **No protocol bump** for the
field, as for `GameRecordChunk` above: only an engine sends it and only a
gateway reads it, and an older engine says 0.

Since 22.12.2026 a sample also says what the gateway's own process uses
(`gateway_cpu` in cores, `gateway_rss`), how long its database took to answer
`SELECT 1` and how many of its connections are busy (`db_ms`, `db_busy`; never
two such questions at once), the frames and bytes a second between engines and
players (`frames`, `frame_bytes`), the mean time a game took from a player's
answer to its next frame (`answer_ms`), and per game the same three in `relay`
(`[{"game_id", "frames", "bytes", "answer_ms"}]`). `history` has a column for
each but `relay`, and `host.db_size` is the database's size, read every ten
minutes. An engine on another machine is measured by its agent, which sends its
engines' processor time and memory every five seconds (`EngineUsage`, envelope
field 54, at most 512 engines a message; an older gateway passes over it, and a
gateway hears nothing from an older agent and shows no number). Nothing is
counted inside an engine. A round over 200 games takes the gateway 9 ms of one
core and an agent 15 ms (23.12.2026, unoptimized builds), 0.2 and 0.3 percent of
it; a test holds each below one percent. `?since=<unix secs>` answers only the
samples after that moment, and `?game=<id>` only that game's column.

**The pool** (`GET /admin/sets`, `crates/baylee-gateway/src/sets.rs`):
how far this build is through each set, from one source of truth in two
halves the gateway already links, the ledger (`baylee_cards_index::ROWS`,
every card of the corpus with the set it was first printed in) and the
compiled pool (`baylee_cards::pool::rows()`); no file is committed to say
it. `{"at", "version", "corpus"` (ledger rows), `"pool": {"cards",
"implemented", "partial", "unimplemented", "absent"}, "sets": [{"code",
"position", "total", "implemented", "partial", "unimplemented",
"absent"}]}`, sets in the ledger's order, which is release order by first
printing; a set counts the cards *first printed* in it, so it is smaller
than Scryfall's page for any set with reprints; `absent` is a ledger row
with no pool card at all, `unimplemented` a compiled stub. `GET
/admin/sets/{code}` (any case) is the same row with `"cards": [{"index",
"name", "coverage", "note", "type_line", "scryfall_id", "oracle_id"}]` in
ledger order; `coverage` is one of the four, and an absent card has no
`scryfall_id` or `type_line`. The id is for the admin's browser to build
a picture's address from itself (`docs/legal.md` §3): the gateway serves
no card image here.

**People** (`/admin/live`, `/admin/accounts`), since the owner asked to
see who plays (09.10.2026). These name accounts: by handle (`Name#tag`),
username and id. They never answer a password hash, a token or its hash,
an e-mail address (only whether there is one and whether it was
confirmed), a deck's cards or a record's bytes (`baylee_db::console`).

- `GET /admin/live`: `{"at", "players": [{"id", "handle", "guest",
  "in_lobby", "playing", "waiting"}], "tables": [{"id", "name", "state",
  "host", "host_id", "created_at", "locked", "rematch", "decide_secs",
  "engine", "engine_local", "agent", "seats": [{"seat", "kind", "ai",
  "account_id", "player", "guest", "bridge", "bridged_by", "deck",
  "format", "ready", "team"}]}], "agents": [{"id", "name", "local",
  "capacity", "games"}]}`. `players` is every account with a lobby socket
  open or a chair at a waiting or running table; `playing` and `waiting`
  are the table's id. `tables` are the waiting rooms first, then the
  running games, newest first. `locked` says whether a room has a
  password, never what.
  Also `since` for a player (when their first socket of this visit opened;
  absent for somebody who is only seated) and `watching` (the games they watch
  as spectators); for a table its `kind` (`room`, `ranked`, `adventure`,
  `challenge`, `tower`, `lab` or `draft`), `started_at`, `spectators`, the
  `formats` it admits (Scryfall's keys; empty for any) and what a draft `opens`;
  for an agent
  the machine's `cores`, `cpu`, `mem_total` and `mem_used`. `since` is kept in
  memory for as long as the visit lasts and nowhere else.
  Drafts are among the tables from 0.5.1 on, with the draft's id: `state` is
  `waiting` until it begins and `drafting` from then on, and the matches of its
  players are running games beside it.
- `GET /admin/accounts`: `{"total", "online", "accounts": [{"id",
  "username", "display_name", "tag", "handle", "guest", "created_at",
  "has_email", "confirmed", "lang", "terms_version",
  "decks", "games", "sessions", "active_at", "in_lobby", "playing",
  "online"}]}`. `games` counts the records the account sat in; `sessions`
  its live sessions; `active_at` its latest session's expiry less the
  session's lifetime, the last renewal: the account was active then, or
  up to a renewal interval (6 hours, a guest's a day) later. No
  sign-in time is stored, so this is the closest the store can say.
- `GET /admin/accounts/{id}`: the same row, `in_lobby`, `online` and
  `table` (`{"id", "name", "state"}` of the table it sits at, or `null`),
  with `confirmed_at`, `terms_accepted_at`, `deck_list` (`[{"id", "name",
  "format", "cards", "version", "updated_at"}]`, newest change first;
  `cards` sums the main deck's lines' counts) and
  `recent_games` (the latest 25: `[{"game_id", "started_at", "ended_at",
  "complete", "seat", "chairs": [{"seat", "player", "guest"}]}]`, a chair
  no account holds, the house's or a deleted account's, with `player`
  `null`).

### Acting on an account (beta.8)

The owner asked (12.10.2026) that an admin can reset a player's password,
ban or delete a player or guest, from the console and not a shell
(`crates/baylee-gateway/src/moderation.rs`; the columns are migration
`m20261012_000016_account_moderation`). Finding the player is the search
`GET /admin/accounts?q=` already does (owner, 09.10.2026); nothing new
lists people.

#### Who a report can find

The **sender** of a reported chat message can be found; the **reporter**
never (13.10.2026). A moderator must be able to act on reported content,
and the sender's tag is public in every handle anyway: the gateway adds
`client.chat.sender_tag` (the tag in hex, as a handle draws it) to the
forwarded report only when the message's signature and key checked
(`verified`), because an unverified report could name anyone, and the
feedback UI's *Find sender's account* opens the accounts filtered by
`GET /admin/accounts?tag=`, where the admin can ban. The reporter reaches
the service as the keyed pseudonym only, and no route of the service turns
it back into an account (the gateway's operator, who holds the key, can). Every act is a change, so it names its admin
(`X-Baylee-Admin`) and is an audit line on `baylee_gateway::audit`:
`action=account.ban` (with `until` and whether it is a guest),
`account.unban`, `account.delete`, `game.close`, `table.close` (a waiting room)
or `draft.close`, the admin and the account's, game's or draft's id; **never a token or a ban's reason**, which may name a
person. There is no password to reset: accounts are Baylee Central's. A domain refusal is `400`, `404`
or `409`, never `403`, which the feedback service reads as its token
refused.

- **Ban** (`PUT /admin/accounts/{id}/ban {"reason", "until"?}`): `reason`
  1–500 characters, one line; `until` an RFC 3339 moment in the future,
  absent or `null` for good (`400` otherwise). Replaces any ban the
  account had; `200 {"ban": {"reason", "until"}}`, `404` for no account.
  The account leaves every room and game, its sockets close and its
  unredeemed chair tickets are spent, as a deleted account's are
  (`account::forget_accounts`): a running game plays on, the house
  taking the chair when the reconnect window runs out. A registered
  account's sessions are deleted with the ban. **A guest keeps its
  session**, which is the guest: it is refused while the ban holds and is
  not renewed, so the guest is purged when it lapses (30 days) unless the
  ban ends first. A guest can of course come back as a new guest; a ban is
  for accounts.
- **What a banned player is told**: their sign-in here (`POST
  /auth/central/login`, after Central proved the account), and every
  request of a banned guest's session, `POST /ws-ticket` and the lobby
  socket included,
  answer `403 {"error": "This account is banned until
  2026-10-20T18:00:00Z. Reason: …", "ban": {"reason", "until"}}` (`until`
  `null` and "This account is banned. Reason: …" for good). The sentence is
  English for a client that reads only `error`; the client says the parts
  in its own language (`client_core::lobby::ban_sentence`). A ban whose end
  has passed is no ban, read so at each request; it stays on the row until
  the next ban or an unban.
- **Unban** (`DELETE /admin/accounts/{id}/ban`): `204`, `404` for an
  account with no ban (lapsed counts as one).
- **Delete** (`DELETE /admin/accounts/{id}`): `account::depart` with
  `store::delete_account`, exactly the player's own `DELETE /account`
  (§"Deleting an account (#292)": the cascade, the pictures nobody claims,
  the chairs and sockets); `204`, `404` for none.
- **In the console's rows**: `GET /admin/accounts` and `/admin/accounts/{id}`
  carry `reset_pending` (the account's `must_change_password`: named so
  that no field of the console's answers says "password") and `ban`
  (`{"reason", "until", "at", "by"}`,
  only while in force, else `null`).

`PROTOCOL_VERSION` and `VIEW_VERSION` do not move for this: an HTTP route,
a refusal with additive fields, and a column, as for chair tickets. A
client from before it shows the `error` sentence of either refusal, which
says what happened in English; it cannot choose a new password, and the
owner hands that player a new client.

### Acting on a game (beta.8)

`POST /admin/games/{id}/close {"reason"}` (1–200 characters, one line)
ends a running game the way games end, through its engine and never by a
process killed by hand: `404` for no such table, `409` for one that is
neither being played nor one §"Closing a waiting table" closes. The gateway sends the game's engine
`CloseGame { game_id, reason }` (envelope field 38, engine link only). The
engine (`EngineRunner::close`) sends every attached seat and the
spectators `GameClosed { reason }` (field 39), the rest of the record as
its last piece, and `GameEnded` with no winners and the reason `closed by
an admin`; the gateway then ends the game and stops the engine as for any
other end. The answer says what came of it: `202` once the game ended by this
order, and only then is there an audit line; `409` when it had ended by its
rules before the order came, whose result stands, or when another order for it
is on its way; `504` when the engine has not answered within seven seconds,
which changes nothing about the order. The rules are not asked: nobody won or lost, nothing is
journaled, and the record ends where the game was closed. An engine that
has not ended the game after two minutes, or a game with no engine attached,
is ended by the gateway itself, as a lost engine's is; one that sent the last
piece of its record has as long again, for its `GameEnded` is next on the link. A ranked match two hosts run together
is `409`: one of them cannot end it for both. An administrator's client asks
for the same, for fewer kinds of game, through `POST /manage/games/{id}/close`
(§"Administration from the client").

The client shows `GameClosed` on the end screen: "The game was ended",
and under it "An admin ended it: <reason>" (`HostMessage::Closed`), with
the end screen's way back to the lobby. `PROTOCOL_VERSION` does not move,
as it did not for `AiLog`: a client or engine from before these messages
decodes an envelope with no message and passes over it (that client sees
its table's socket go quiet and the game marked over in the lobby).

### Closing a waiting table

The same call closes a table that has no engine yet (owner, 24.12.2026;
`crates/baylee-gateway/src/moderation.rs`): a waiting room of the lobby, a
rematch room among them, and a draft, which goes by its own id. It takes the
same reason, answers the same `202` and leaves an audit line of its own
(`table.close`, `draft.close`), without the reason.

- **At once.** The table is in no list any more, its invites are closed, and
  joining, starting or picking there finds none. A seat bridge or a hosted model
  in a chair is let go.
- **A draft** goes whether it waits or is being drafted. The matches its players
  are in by then end with it, each through its engine as above.
- **What else waits is left alone** (`409`): a ranked match, a challenge, an
  Adventure encounter, a Tower run and a table of the lab wait for what made
  them. Such a table can be ended once it is being played, by the rules for its
  kind.
- **A start in the same moment** has one of two results, for both take the
  lobby's lock. Either the room is closed and the start is refused, or the game
  began and is ended as a running one. The table is closed after a `202` in both.
  A start that fails afterwards does not bring a closed room back.

### A table an administrator closed

There is no socket to a waiting room, so the lobby's listing says it. For two
minutes the listing of everybody who had a chair there, answered for a seat
bridge there or was its host carries
`closed`: `[{"id", "name", "reason"}]`, pushed or asked for. Nobody else's does,
and it is absent when there is nothing to say. It is kept in memory only. The
client tells its player each table once, gives up the chair it waited in and is
back in the lobby. As with `removed`, it never concludes this from a table that
is merely gone. An older gateway never says it, an older client passes over it,
and `PROTOCOL_VERSION` does not move.

## Administration from the client

What an administrator of a gateway sees and does from the game client (owner,
22.12.2026; `crates/baylee-gateway/src/manage.rs`; the client's page is
`docs/client-lobby.md` §"Administration"). It is a door of its own on the public
port, and a smaller one than the console's: the console stays on its loopback
listener as strict as it was, and `/admin/…` on the public port still names
nothing. **This is deliberate**: what is reachable from the internet is only the
lists below, here and in §"More of the administration from the client". Who may
come in, the link to Central, sign-ins, tokens, model keys and terms are not in
them, nothing in them deletes anything for good, and nothing in them answers a
hand, a chat line, a deck, an e-mail or an address.

**Who.** On the official gateway Baylee Central's administrators; on any other
the accounts its owner lists as administrators at Central. Central says so in an
`admin` gateway token, which `POST /auth/central/admin` trades for a session of
its own (`docs/central-login.md`). A player's session is never one, and
`BAYLEE_ADMIN_TOKEN` opens nothing here.

**Checks, in order.** Each on every request, by the gateway; the client only
shows or hides.

1. `Origin` or any `Sec-Fetch-*` present: `403`. No page drives this door, and
   no answer carries a CORS header. So the client in a browser has no
   administration, on Baylee's own page either: it says so where the page would stand.
2. A bearer this gateway does not know: `401`, and after ten of them from one
   address in five minutes `429`. Nothing else counts there, and a bearer it
   knows is looked at whatever else came from that address, so junk behind a
   shared address locks no administrator out.
3. 240 requests a minute for a session: `429`.
4. The bearer is a live `admin` session, and Central vouched for it within the
   last 15 minutes: `401` otherwise. The client renews the session with a new
   token every few minutes while its page is open
   (`POST /auth/central/refresh`), so a stolen bearer is worth minutes. A member
   removed at Central, a disabled account and a sign-out everywhere revoke it at
   once.

Ending a game and following one ask for more: a `token` in the body, which
Central signed for this very session, **for this act and this game**
(`Request::GatewayActToken`, purpose `admin_act`), **within the last 30
seconds**, and which was not used before, else `403`. **One token, one act, one
game**: one signed for following ends nothing, one for another game does nothing
here, the `admin` token of a sign-in does neither, and a token for an act opens
and renews no session. Central looks at the account, its session and its right
as it signs, so an administrator whose account was disabled or who was signed
out everywhere gets no such token from that moment on, and one signed just before
is worth nothing half a minute later, even where the revocation has not reached
this gateway. Ten such acts a minute (`429`). Bodies are at most
4 KiB, unknown fields are `400`, and every answer is `Cache-Control: no-store`.

| route | answer |
| --- | --- |
| `GET /manage/overview` | `{"role", "orders", "stats"}`: as what the caller looks (`central` or `gateway`), what may be ordered here (`all`, `play` or `off`, below, "What an operator lets be ordered"; absent before 0.5.5: `play`) and the numbers of `GET /admin/stats` |
| `GET /manage/live` | `GET /admin/live` for at most 1000 people and 500 tables (waiting rooms and the newest games first), `more_players` and `more_tables` with how many it leaves out, and `acts`: `[{"id", "watch", "close"}]`, for each table why the caller may not follow or end it, `null` where they may: `switched_off`, `not_playing`, `starting`, `before_update`, `seated`, `two_hosts`, `own_rules` |
| `GET /manage/metrics?since=&game=` | `GET /admin/metrics`, without the games' columns unless one is named; `now` lists the newest 500 games and `more_games` counts the others |
| `POST /manage/games/{id}/close` | `{"reason", "token"}`: ends it as §"Acting on a game" says, or closes it as §"Closing a waiting table" does; `202`; `404`, `409` as there, and `409` for a table the caller has a chair in, an Adventure encounter and a Tower run |
| `POST /manage/games/{id}/watch` | `{"token"}`: `{"ticket", "expires_in", "everything", "withheld"}` for §"Watching as an administrator"; `everything` says whether the socket can carry §"What the administrator sees", and `withheld` why it cannot |

One reading of the lobby or of the measurements answers everybody who asks
within the next second; what the caller may do at a table (`acts`) is looked up
for each answer. So however many pages are open, the lobby's lock is taken for a
list once a second.

**What may be ended**, by what it does to the players:

| kind | from the client | what becomes of it |
| --- | --- | --- |
| a waiting room, a rematch room, a draft | yes | it is gone, and whoever sat there reads why |
| any other table that waits | no (`not_playing`) | what made it still counts on it |
| a room, a table of the lab | yes | nobody wins or loses |
| a ranked match | yes, where one host runs it | it has no result, and Central voids it within two minutes; nobody's rating moves |
| a Daily or Weekly challenge | yes | the engine reports it `VOID`, not `ABANDONED`, and Central counts a void attempt as none |
| an Adventure encounter, a Tower run | no (`own_rules`) | the player would lose what they carry through it |

The console may end those two as well: it is the operator's means for a game that
hangs.

**A ranked match of one's own.** The chairs of a ranked match hold pseudonyms, so
a gateway cannot see that an administrator plays there. Central can: it knows the
match by the game's id, signs neither act for one of its two players
(`Conflict`), and names the match in every token it does sign for it
(`ranked_match`). The gateway takes a token for a ranked game only with that
match's name, and one that names a match only for a ranked game (`403`).

**Audit.** Ending a game is a line on `baylee_gateway::audit` with
`action=game.close` (`table.close` for a waiting room, `draft.close` for a
draft), the game and `admin=<the account's id at Central>`, never the reason,
and a line of the store's `audit` (below, "What the audit keeps"). Reading is not
logged, and neither is following a game (owner, 18.12.2026: reading by
administrators is not logged, changes are).

### More of the administration from the client

The rest of what the console knows of games, players and cards, a longer view of
the machine, and words to the players (owner, 25.12.2026;
`crates/baylee-gateway/src/manage/`, a module for each row's subject; the client
reads it with `baylee_client_core::manage`, whose made-up answers the gateway's
tests hold the real ones against). It is behind the same door: the four checks
above, the same bounds, the same headers.

| route | answer |
| --- | --- |
| `GET /manage/statistics?days=7\|30\|90\|365` | the games begun in the period: a day by kind and by format, the players a day, lengths and turns (median, nine of ten), how they ended, against whom people played, the commanders and colours they played most; `before` has the same of as many days before |
| `GET /manage/statistics/cards?days=&list=&coverage=&offset=` | what became of the cards of people's decks: in how many decks, how many of those won, how often a card was cast and used, its stopped and reported games; for each coverage together and for the cards of one `list` (`played`, `won`, `lost`, `cast`, `faults`, `never`), 50 a page |
| `GET /manage/statistics/balance?days=&people_only=` | shares of wins: of whoever began (and by format), by colours, commander and deck size; and the turns games ended on |
| `GET /manage/statistics/people?days=` | the hours of the week people play at; how many accounts played, were made and came back; how many are away for 14 and 30 days |
| `GET /manage/statistics/connections?days=` | lost connections, clocks that ran out, and how fast the games answered by the hour (median, 95 of 100) |
| `GET /manage/statistics/ai?days=` | each level of the house AI and each language model against people and against AIs: games, wins, lengths, answers the house gave for it |
| `GET /manage/statistics/modes?days=` | each kind of game a person sat in: begun, won, lost, given up, left |
| `GET /manage/games?kind=&format=&player=&name=&day=&before=` | the finished games, the newest first, 25 a page; `next` is the next page's `before`. A chair says who sat there: a handle, or which level of the house AI or which model (`mind`), and with which `colours` and `commander`. `player` is an account's id, `name` a part of a display name, `#tag` or both |
| `GET /manage/games/{id}/decks` | every chair's commanders, deck and sideboard, a line for each name (`4 Forest`), out of the game's record: `404` where that is gone. `409` while the game is played: its decks are hidden cards, which only a followed table shows (§"What the administrator sees"); read from a record that is whole, `404` for one that is not. Without `BAYLEE_ADMIN_WATCH_EVERYTHING=on` it is `{"switched_off": true, "decks": []}`. While the asker sits at a table, on any of its chairs, or in a draft with somebody who played it, it is `{"seated": true, "decks": []}` |
| `GET /manage/games/{id}/looks` | what the seats of a game the caller may follow wear, by seat: the answer of `GET /games/{id}/cosmetics`. `404` for any other game (§"Watching as an administrator") |
| `POST /manage/games/{id}/look-art` | a picture one of them wears: the question and the answers of `POST /games/{id}/event-art`. Its pages have a budget of their own, 900 a minute for a session, and the last place for a picture is left to the players: `429` then |
| `GET /manage/players?q=&offset=` | the accounts, guests among them, 50 a page: `Name#Tag`, since when, the UTC day they were here last, games, the ban in force. Searched by a part of the display name, `#tag` or both; a sign-in name is neither shown nor searched |
| `GET /manage/players/{id}` | one of them: beside that how many decks, the latest ten games and the latest twenty bans |
| `GET /manage/players/{id}/decks` | the decks it keeps at this gateway, those saved last first, at most 200, in the same lines. Decks an account keeps at Central are encrypted there and are read by nobody but their player. `switched_off` and `seated` as above; their own are always the asker's to read |
| `GET /manage/cards?q=` | the cards with the text in their English name, how far this build plays each, and the block in force |
| `GET /manage/cards/blocks?offset=` | the blocks and their history, those in force first |
| `GET /manage/sets`, `GET /manage/sets/{code}` | how complete each set is, and one set card by card |
| `GET /manage/announcements` | the newest fifty announcements |
| `GET /manage/tables` | for each table of `GET /manage/live`: which seat the game waits for and since when, who is away and when the house plays on for them, whether the caller can say a line there (`say`) and take a person out (`remove`) |
| `GET /manage/server?hours=1\|6\|24\|168\|2160` | the machine, its database, sockets, people and games in steps of 1, 5 or 15 minutes, or for 7 and 90 days of 1 and 6 hours (`history`); the same hours of the day and the week before (`before`); since when that is kept (`kept_since`, 90 days at most: a client asks for more than a day only where it stands); the requests that failed, the engines by build, the disk, the last backup where the gateway is told of it, `card_table`: how many cards the table decks are checked against has, how old it is, whether the gateway keeps it by itself, and what went wrong last; `parts`: each part of the gateway (`agent`, `card-table`, `ranked`, `central`, `address`, `who-comes-in`, and `updates` with what came of the last one) with its `state` (`starting`, `running`, `missing`, `off`, `yours`), its `source` and one sentence of remedy; and, on a gateway that starts its programs itself, `updates`: `mode`, whether `BAYLEE_UPDATES` has it `locked`, `installed`, `available`, `stage`, when somebody last looked and what came of it, `installs_at`: the latest moment while `stage` is `ready`, `closed`: no table is opened any more that would hold it up, `back`: the release before, where one can go back to it, `held`: the release an administrator holds back and since when, and `waiting`: an order that starts programs anew and waits for games (`order`, `what`, and `until` where it does not wait for ever); `hands`: what can be ordered of whoever starts the programs (below) |
| `GET /manage/machine` | the machine right now: each core, load, memory with cache and swap, what a container may use, sensors, whether the machine waits for a restart, the disks with the places on them (`system`, `state`, `packages`, `pictures`, `art`; never a path) and what lies in each, counted once an hour, the certificate, and the engine of every game with its build, processor time and memory. What cannot be read there is `null` or empty. Sensors, disks, places and certificate are each read for themselves, and each says when (`sensors_at`, `disks_at`, `counted_at`, `certificate.at`): a disk that hangs lets its own figures grow old and no others, and the page then says of when they are |
| `GET /manage/database` | the database's size, version and connections, the gateway's own and how long a free one was waited for, the ten largest tables with their dead rows and last cleaning, how long the gateway's statements took, and the last backup. A statement is named by one of four words (`read`, `add`, `change`, `delete`) and the gateway's tables it touches, never by its text or a value. What the database says of itself is read once a minute, given up after two seconds, and then what it said last is answered with the time of that (`told_at`) |
| `GET /manage/today?since=` | whether this gateway is well and what happened: `notices` (below), a few figures now and in the same hour of the day before, the last backup, and since `since` (Unix seconds; a day where it is left out, 90 days at most) its starts, how many orders other administrators gave, the kinds of error nobody saw before and when most people were here. What of it is out of the store is read once a minute for whoever asks the same |
| `GET /manage/log?level=info\|warn\|error&find=&before=` | the gateway's own log, the newest line first, 100 a page; `find` (100 characters) is looked for in what a line says and in the part that said it, `next` is the next page's `before`. `whole_since` is since when every line is there: of what is older, warnings and errors alone |
| `GET /manage/errors?days=1\|7\|30` | what went wrong, by its kind, the most frequent first: how often, when first and last, in which builds, and how often in each hour, six hours or day |
| `GET /manage/settings` | what is set here: `maintenance` (the one that is planned or under way, how many games one would end now and how many it leaves), `limits` (each with its value, the usual one, what it may be, whether the operator has it `locked`, who set it and when, and for `tables` and `guests` how many there are now), `switches`, `upkeep` (each task, when it last ended, how long it took and how), `log` (which of its parts can say more, and which does until when), `models` (the profiles of the seat agents), and `operators`: which of seven variables only the operator sets are set, and never what to |
| `GET /manage/orders?before=` | what was ordered here in the last year, from the client and at the console, the newest first, 50 a page; `next` is the next page's `before`. Who gave each (`by`, where this gateway can name them), its `action`, what it is about, the value, and how it ended (`done`, `null` where nobody knows) |

| order | body beside `token` | what it does |
| --- | --- | --- |
| `POST /manage/players/{id}/ban` | `reason` (500 characters), `until` or `null` | as `PUT /admin/accounts/{id}/ban`; not one's own account, nor another administrator's of this gateway or its owner's (`409`): the gateway keeps no list of them and asks Central (`GatewayAdministrator`), and refuses (`503`) when it does not answer |
| `POST /manage/players/{id}/unban` | | as `DELETE /admin/accounts/{id}/ban` |
| `POST /manage/cards/blocks` | `card`, `reason` (200), `until` or `null` | as `POST /admin/cards/blocks` |
| `POST /manage/cards/blocks/{id}/lift` | | as `DELETE /admin/cards/blocks/{id}` |
| `POST /manage/announcements` | `text` (300), `weight`, `starts_at` for a maintenance, `until` (14 days at most) | tells everybody here; ten hold at most (`409`) |
| `POST /manage/announcements/{id}/end` | | takes it back |
| `POST /manage/games/{id}/say` | `text` (200) | says a line to one table; not to a ranked match, nor to a table the caller sits at or hosts (`409`) |
| `POST /manage/games/{id}/remove` | `account` | takes a person out of a waiting room of the lobby, its host too; not out of a running game (`409`) |

**What an administrator writes for players** (a reason, an announcement, a line)
is one plain line: a control character, a line or paragraph separator (U+2028,
U+2029), a sign that turns the text's direction or one of the unseen U+200B to
U+200F is `400`. The zero-width joiner (U+200D) is taken inside an emoji alone.
The console's routes hold to the same.

**An order's token** is not the token of an act. Central signs it for this
session and **this very order on this very thing** (`Request::GatewayOrderToken`,
purpose `admin_order`, claim `order`): the account of a ban, the card of a block,
the block or announcement to end, the table and the person. It names no reason
and no text; an order about the gateway itself is in it whole, with its value. The rest is as above: 30 seconds, once, checked against the
account, its session and its right as it is signed. Orders, acts and refused
ones share the ten a minute of a session (`429`). An order that cannot be read
is refused (`400`) before its token is looked at, and leaves it unused. The
answer is `204` with nothing in it; the page asks again for what it shows. A
Central from before orders answers the question for a token with `Rejected`, and
a gateway from before these routes answers `404`: the page then says that this
server cannot do it yet, and everything else works.

**The orders about the gateway itself** (0.5.5) all go through one address,
`POST /manage/orders` with `{"token", "order"}`, where `order` is word for word
the token's own claim: `{"order": "set_limit", "limit": "guests", "to": 40}`. So
there is nothing in the body Central did not sign, a token for 40 sets no 400,
and an order nobody wrote does not exist: the words are the closed list
`central_crypto::jwt::OrderClaim`. What an order names (a limit, a switch and
its state, a threshold, a part, a task, a host, a profile, a version) is 1 to 64
of `A-Z a-z 0-9 . - _`, the first a letter or a digit. The gateway looks it up in
a closed list of its own and answers `404` for any other; it executes none of it.
`400` for a word that is none, for a field too many and for an order that has an
address of its own; `409` where it is not possible as things are. Carried out, or
on its way, is `204`.

| `order` | names | what it does |
| --- | --- | --- |
| `begin_maintenance` | `starts_in` (minutes, a day at most), `minutes` (1 to 240), `end_games` (★ where it is `true`) | plans a maintenance (below). `409` while there is one, and where ten announcements hold already |
| `end_maintenance` | | ends it, or calls the planned one off. `409` where there is none |
| `set_limit` ★ | `limit`, `to` | sets one of the limits below. `400` outside what it may be, `409` where the operator's variable decides |
| `set_switch` ★ | `switch`, `to` | `chat`, `card_table` or `ban_lists`, `on` or `off` (below; `409` where the operator's variable decides). `updates`: what becomes of a newer release, `install` (by itself), `tell` (only named) or `off`. Heeded within seconds. `404` where the operator looks after the programs, `409` where `BAYLEE_UPDATES` decides |
| `set_threshold` | `threshold`, `to` | not yet: `404` |
| `raise_log` | `part`, `minutes` (1 to 60) | has one part of the log say its `debug` lines too: `gateway` (all of it), `play`, `chat`, `central` or `models`. It falls back when the time is up and with a restart, and one raised part takes the place of another. Only modules of this gateway whose lines name nobody can be raised, never a transport or the database's layer (`src/logdetail.rs`) |
| `upkeep` | `task` | starts `analyse` (`ANALYZE`), `vacuum` (`VACUUM (ANALYZE)`, never `FULL`) or `tallies` (every finished game is counted anew from its record), of this gateway's own tables only, and answers at once. `409` while another runs, and for `tallies` where a record it was counted from is gone |
| `set_profile` | `host`, `profile`, `enabled` | tells the seat agent `host` that its profile may be seated, or not, as the console does. A game it plays is played to the end. `404` where no connected agent has it, `504` where it does not answer |
| `look_for_update` | | has the supervisor look for a newer release now, six times an hour at most |
| `install_update` ★ | `version` | installs the release that is out, whatever the switch `updates` says, and lifts a hold on it; it waits for the games as any does |
| `agree_to_update` ★ | `version` | the yes to the one version that changes the database for good and waits for it (`updates.stage` `asks`), `409` for any other |
| `hold_update` ★ | `version` | does not install that release, now or later, until `install_update` names it or a newer one comes; it calls a `go_back` to it off as well |
| `go_back` ★ | `version` | goes back to the release that ran before (`updates.back`) and holds the one that runs. The database stays as it is |
| `restart_part` ★ | `part` | starts `gateway` anew, or `agent`: the engines with it, and the gateway around them, so that the games are stored before their engines go |
| `start_backup` ★ | | starts the backup the server's own service makes |

★ changes which programs run on the machine, starts them anew or makes a backup,
or changes how the gateway stands from then on, or ends games: Central signs it
only for a session whose password was entered within the last half hour, and
answers `ProveAgain {}` otherwise. The page then asks for the password. Which
orders these are is said in one place, `GatewayOrder::fresh` at Central.

**What the gateway has done by others.** It starts no program, so the last six
are written down for whoever does (`src/manage/machine/orders.rs`): the
supervisor of a gateway that brings its own parts, for all but the backup, or on
a server the helper `baylee-orders`, for `restart_part` and `start_backup`
(`docs/releasing.md` §"Orders from the game client"). That one looks at everything
again and counts by the hour; the gateway waits 20 seconds for its answer, and an
order nobody took by then is taken back (`503`). `404` where nobody does it, `409`
where it is not possible as things are, `429` where it was ordered too often.
`hands` in `GET /manage/server` says what can be ordered, how many games are
running and how many of them a restart waits for, whether it `waits` for them
(the supervisor does; the helper refuses while there are any), whether the server
has a service that makes backups (`backup_unit`, `null` where no helper says),
whether a helper is to say it and has not yet (`backup_awaited`, for the first
minute after the server started; `GET /manage/today` has it too), since when one
is being made (`backup_since`), and why the last of these orders was `refused`: `unknown`, `busy`, `operator`, `off`, `built`,
`barred`, `failed`, `withdrawn`, `gone`, `unreachable`, `games`, `often`, `disk` or
`silent`.

**A maintenance** is a stretch of time in which no new game starts
(`src/maintenance.rs`). It is told to everybody as an announcement with a
countdown when it is planned, begins and ends by itself, and is kept in the store,
so a restart neither forgets nor prolongs it. While it is under way every start of
a game answers `503` with `{"refusal": {"code": "maintenance"}}`: a room's, a
game against the house, a draft's, a challenge, a duel of the Adventure, and
nobody is offered a ranked game from two minutes before on. Rooms may be opened
and wait. With `end_games` the games in rooms and against the AI are ended when it
begins, without a winner, and so are the lab's. A game that counts for somebody
is never ended and never void by it, whatever is ordered: ranked games,
challenges, the Tower, a draft's games and the Adventure go on.
`GET /manage/settings` says beforehand how many of each there are. It is a hold of
its own: `admission` in `GET /health` goes on saying what a deploy did, and
`maintenance` beside it is `null` or `{"begins", "ends"}`.

**The limits**, each kept in the store over a restart and each in force from the
next guest, table or report on, so that nobody who is here is sent away:

| `limit` | what it bounds | may be | usual | the operator's variable |
| --- | --- | --- | --- | --- |
| `tables` | rooms and games somebody opens, all together; `503` over it. A game that was promised (ranked, a draft's, the Tower's) is never refused for it | 1 to 10000 | 10000 | |
| `tables_a_player` | rooms one player has waiting; `429` over it | 1 to 50 | 8 | |
| `ai_seats_a_player` | AI players at the tables one player hosts; `429` over it | 1 to 400 | 64 | |
| `guests` | guest accounts at once; `503` over it | 1 to 100000 | 1000 | `BAYLEE_GUEST_CAP` |
| `reports_an_hour` | reports one player may send in an hour | 1 to 2000 | 64 | `BAYLEE_REPORTS_PER_HOUR` |
| `reconnect_secs` | how long a lost player is waited for in a room opened from then on | 10 to 3600 | 180 | `BAYLEE_RECONNECT_SECS` |
| `room_grace_secs` | how long a room keeps the chair of a player it lost | 10 to 600 | 60 | `BAYLEE_ROOM_GRACE_SECS` |

**The switches**: `chat` (friends and chat; off, their sockets are closed with
`4004` and their routes answer as with `BAYLEE_SOCIAL=off`; what is stored is
kept and still goes when its time is up), `card_table` (the gateway fills and
renews its card table by itself, `BAYLEE_CATALOG_UPDATES`) and `ban_lists` (it
reads the Highlander council's list by itself, `BAYLEE_BANLIST_UPDATES`). A
variable the operator set decides; the page shows it as locked, and an order for
it is `409`. Nothing about who comes in, what an administrator may see
(`BAYLEE_ADMIN_WATCH…`) or order, or how long anything about people is kept is a
limit or a switch.

**What an operator lets be ordered** is `BAYLEE_ADMIN_ORDERS`: `all`; `play`,
every order that has an address of its own, ending a game among them, and
nothing about the gateway itself; `off`, nothing at all. Unset it is `all` where
a supervisor looks after the gateway's programs and `play` elsewhere. An order it
leaves out is `409` before it is counted and before its token is looked at,
`acts` says `switched_off` for ending a game, and `GET /manage/overview` says
which of the three it is, so that the page shows such a button and why it cannot
be pressed. Following a game has a switch of its own (`BAYLEE_ADMIN_WATCH`).

**What the audit keeps.** Every order, ending a game among them, is written into
the store's `audit` before it is carried out, and is not carried out where that
fails (`503`): when, `admin` (the account's id at Central), the action
(`limit.set`), the object (an id or a name) and the value, never what was typed.
Behind it stands how it ended: `done` true or false, and `NULL` for an order that
was interrupted or whose engine had not answered. An order about an account that
is gone, before it began or while it was carried out, keeps no id either way. An order refused at the door,
for its token or its count, is not in it.

What is ordered at the console (`/admin/…`) stands there too, with `door`
`console` instead of `client` and `admin` as the console names its caller. A key,
a token or a definition is never in a line, and a change to a list of accounts
says of how many. The console is what a gateway in trouble is helped with, so an
order from there goes ahead where its line cannot be written, and the log says so.

A line is kept for a year (`baylee_db::manage::audit`). When an account is deleted
here its id leaves the lines about it in the same statement, and they stay without
saying whom they concerned (`object`, or `value` for somebody taken out of a table,
is `NULL`); an administrator stays named as the one who ordered until the year is
over. The same goes to the log on `baylee_gateway::audit` once an order was carried
out.

**What wants an administrator** is a closed list of rules with fixed numbers
(`src/alerts.rs`), looked at every 30 seconds whether somebody asks or not. A
notice says its `rule`, what it is about (`object`), how much (`value`), whether
something fails already (`grave`) and since when. It ends by itself once what it
says is over, and nobody dismisses one. A client that does not know a rule shows
that there is something.

| `rule` | when | `object`, `value` |
| --- | --- | --- |
| `part` | a part of the gateway is `missing`; grave for the agent and for who comes in | the part |
| `disk` | more than 85 % used, grave from 95 % | a place on it, the share |
| `memory` | more than 90 % used for ten minutes, grave from 95 % | the share |
| `backup` | no good one for 26 hours, where the gateway is told of them; grave | its age in seconds |
| `certificate` | it ends within 14 days, or nobody answers at the public address; grave where clients refuse it | how long it still holds |
| `central` | a linked gateway has not reached Central for ten minutes | |
| `update` | the last one could not be fetched or started, or gave its place back, or the choice what becomes of one cannot be read | |
| `update_program` | a newer release of Baylee's needs a newer program from the operator; never for one that nobody known signed, which anybody can publish | its version |
| `update_asks` | one waits for a yes | |
| `update_held` | an administrator holds a release back; it says since when, and ends once they install it or a newer one is out | its version |
| `errors` | more than ten requests failed in an hour, and three times as many as usual | how many |
| `answers` | games took more than 500 ms to answer over the last minutes | the mean |
| `engine` | one uses more than 1 GiB | its game, its bytes |
| `cards` | the card table is a week old | its age in seconds |

**What the log keeps** (`src/logring.rs`): the last 20,000 lines from `info` on,
8 MiB at most, in memory, and warnings and errors for 7 days in the store, so
that a restart leaves its reason behind. They are the lines of this repository's
own programs in the gateway's process, whatever `RUST_LOG` lets through to its
output; never those of `baylee_gateway::audit`, which name accounts. A field that
would name a person, an address or a key is left out; what looks like an address,
an e-mail, a key or a place on a disk inside the words is `[…]`, and marks nobody
sees, those that turn the direction of a text among them, are taken out.

**Nobody can have the log say so much that something else is lost.** Its lines are
of a kind by their level, their part of the program and their words without the
values. Of a kind that comes again and again so many lines are kept as they are
(30 errors, 10 warnings and 100 others, and one more for each minute, for the
others each second, without one); the rest is counted and told as one line,
`… (the same again 412 times in 1 min)`, after a minute, then after two, four and
so on up to an hour while it goes on. A part has 20 kinds at a level, and what
comes beyond them is one more. Each level has a share of its own, in memory 4,000
errors, 4,000 warnings and 12,000 others, in the store 10,000 errors and 10,000
warnings a day; in memory the part with the most lines gives way first, and in the
store a part has 2,000 errors and 1,000 warnings a day, the last of which says that
it is the last. A store that refuses them is asked less and less often, every ten
minutes at last. `whole_since` says since when nothing is missing of a level.

Where a supervisor runs the agent, the agent's and its engines' lines stand among
them by the same rules (`src/logring/heard.rs`), at the level `RUST_LOG` lets them
write. Where it is unset that is every warning and error, and when the agent and
each engine begins and ends (`baylee_agent::life`): the game's id and kind, how
many seconds it took and why it ended. The supervisor sends each, cut at 2,000
bytes, over a socket in the private directory it shares with the gateway
(`baylee_companions::lines`; unix only) and waits for nobody: a gateway that is
away or does not keep up misses some, and the supervisor's output has them all.
It gives each part a random word at its start (`BAYLEE_LOG_MARK`), which the part's
log writes in front of every line (`baylee_worker::log`): what stands behind a line
break in a line, or was printed by anything but the log, does not have it, goes to
the supervisor's output alone and is no line here. Of a panic only its source file
is told. An agent the operator runs keeps its log to itself.

**A kind of error** (`src/faults.rs`) is made of words that stand in the program,
never of what was sent: for a request that was answered with a `5xx` its method,
the route as the router names it, the status and the refusal's fixed text; for a
warning or an error of the log the part and its words, with `…` for each value.
Requests, errors and warnings have 100 kinds a day each, and one part of the
program 20 of them; what comes beyond is counted as one more, so that no number is
lost. The sums are kept for 90 days.

**What the numbers mean.**

- A game says its kind and its format since migration 44. From before it a
  ranked match, a challenge and an Adventure encounter are known by their
  ledgers, and all else is `unknown`; `kinds_since` says when that was. A
  fight of the Tower is kept by its authority, and counted here once, when it
  ends.
- A game is listed and counted as over once its whole end is in the store. The
  last piece of its record says when it ended, and a second statement who won and
  why; until then it is neither among the finished games nor in a sum, and
  nothing is added up from its record.
- `given_up` is a game whose winners were left because everybody else conceded.
  The engine says so (`GameEnded.reason` `Conceded`) since the same release;
  before it such a game counts as `won`, and the count is `null`.
- A ranked chair has a name only at Central. It is a chair without a person
  here: such a game counts in every sum but `players`, and is on nobody's page.
  The client of an administrator **of Central** asks Central who sits in the
  ranked games it shows (`Ask::Seated`, 50 at once, once each) and puts name,
  tag, rating and rank in the chairs. Until Central's operator switches this on
  (`admin_ranked_players`), the answer is no game and `"switched_off": true`, and
  the page says so. The gateway is not told, and whoever
  administers only the gateway sees the pseudonyms: that a host learns no name of
  a ranked player is Central's promise to them.
- A commander, a colour identity or a card is listed from `listed_from` decks on:
  five, or one where `BAYLEE_ADMIN_WATCH_EVERYTHING=on` lets an administrator
  know who played what (owner, 28.12.2026). With the switch off a list from one
  deck on would be a way round it. A share of wins needs `share_from` decided
  decks either way, because it says nothing of fewer.
- Every sum of `/manage/statistics` is counted at most once a minute for a period
  of up to 30 days and once in ten for a longer one, in one read-only transaction
  whose queries end after a minute. Each has the period before beside it.
- **A sum outlives whoever asked for it** (`src/manage/period.rs`): it is counted
  by a task of its own, once however many ask for it, and is there for the next
  request when the page was closed or the client gave up (after ten seconds).
  Short periods and those longer than 30 days have turns of their own, two sums
  each at a pool of eight connections, so that a year in the making keeps no week
  waiting. After seven seconds the sum before it is answered, whose `at` says of
  when it is; where there is none, `503` with `Retry-After`: it is still being
  counted. `500`: it could not be counted, and the log says why. A client from
  before 0.5.5 takes both for a gateway without an answer and asks again.
- **One sum has a limit in all**: its transaction ends after 90 seconds and the
  task after 100. One that failed is not counted again for ten times as long as it
  took, ten minutes at the most, and answers `500` meanwhile.
- **A search by name** (`q` of the players, `name` of the games) may read a whole
  table. Two run at once and a third waits three seconds for its turn (`429`
  then), each in a read-only transaction whose queries end after three seconds.
- **What the records say is added up in the background** (`src/tallies.rs`,
  `baylee_db::manage::tallies`): one finished game after the other, the newest
  first and the older ones as well, with a rest after each that is longer than
  the reading. `waiting` is how many are still to be read. A game without an end
  is read a day after it began, unless it still runs. What is kept of a game is
  who began, and of each chair what sat there, how many cards its deck had and
  how its connection held; of a card, a day's sums. No deck is kept, and nothing
  says whose a card was. A record over 8 MiB, or one this build cannot read, is
  passed over.
- Who began and what the cards did is in the record's last line since this
  release (`acts`, counted from the game's log); `acts_since` and `began_since`
  say since when. `reported` counts games whose own player reported a `bug` or a
  `crash` (`POST /reports`, a chair's report), each game once.
- A share of wins is told from 20 games on (`share_from`), over games of two
  chairs that one of them won. A drawn, closed or abandoned game decides nothing.
- An answer's time is what `GET /manage/metrics` means by it. It is kept as a
  count on a scale of forty steps, each a third longer than the one before, for
  each hour (`answer_hour`), so a median is the upper end of a step.
- "Back" is an account, no guest, that is here again after more than 14 days;
  counted for each day since this release (`people_day`). An account is away by
  its `last_here`.
- What was there before migrations 44 and 45 is filled in behind the running
  gateway, for some minutes after the first start with them: the kind of older
  games, `last_here`, the bans before. Until then it is unknown, as `unknown`,
  `null`, `away_unknown` or a history without the ban in force; `back_since` is
  the end of it.
- A language model is called what its program called itself, which nobody
  checked. When such a program answers without asking its model, no record says
  so; `stood_in` counts only answers the house gave because the program was gone.
- The turn and the life totals of a running game (`turn`, `life`) are `null`:
  the gateway runs no rules and does not open the frames it passes on. Whose
  answer is waited for it knows from the question the engine sends to that seat.
- The day of measurements begins with the process and is held in memory. An hour
  nobody measured is a gap (`null`), not a zero.

**Audit.** Each order is a line on `baylee_gateway::audit` with `action`,
`object` (an id), `admin` (the account's id at Central) and `door=client`:
`account.ban`, `account.unban`, `card.block`, `card.unblock`,
`announcement.make`, `announcement.end`, `table.say`, `table.remove`. What was
typed is in none of them. An order about the gateway itself is one too, with its
`value`: `maintenance.begin` (`starts_in=10 minutes=60 end_games=false`),
`maintenance.end`, `limit.set`, `switch.set`, `log.level` (`minutes=15`), `db.upkeep`, `ai.enable`,
`ai.disable`, `update.agree`.

### What the administration tells players

The lobby's listing carries it (`GET /lobby/games`, and pushed at once by `GET
/lobby/ws`), because every client holds that socket, at a table too. Both lists
are absent when there is nothing to say; an older client passes over them, an
older gateway never sends them, and `PROTOCOL_VERSION` does not move.

- `announcements`: `[{"id", "weight", "text", "words", "starts_at", "until"}]`,
  for everybody, until it ends. `weight` is `note`, `warning` or `maintenance`, and
  only the last has `starts_at`, the moment to count down to. It announces and
  does nothing: a maintenance is planned with an order of its own
  (`begin_maintenance`), which makes its announcement itself. `words` names a text
  that is the gateway's own, so that a client says it in its reader's language:
  `maintenance_keeps` (no new game starts, those that run go on) and
  `maintenance_ends` (games in rooms and against the AI are ended); `null` for what
  an administrator typed. A client shows `text` for a word it does not know.
  Kept in the store (`announcement`), so a restart forgets none.
- `lines`: `[{"id", "game_id", "text", "at"}]`, for two minutes, for those who
  sat at that table when the line was said. In memory only.

Both are one line of plain text without control or direction characters. A client
draws it as text, never as markup or a link, says each `id` once, and does not
take one that is gone for a sign of anything.

A person taken out of a room reads it the way they do when its host removes them
(`removed`, §"The host removes a player"), and may sit down again; who should not
is banned.

## Blocked cards

The operator may take a card out of play on one gateway, for good or until
a moment, with a reason the players are told (owner, 12.10.2026): through
the admin console (§"The admin console", `/admin/cards/…`), which the
feedback service's admin pages drive (`docs/feedback.md`). Blocks are kept
in the gateway's database (`card_block`, `baylee_db::card_blocks`), one row
per block, which stays after the block ends: the list is also the history.

**What a block does.** A deck holding a blocked card, in its main deck,
sideboard or command zone, does not sit down at a table on this gateway
(`crates/baylee-gateway/src/blocks.rs`). It is refused

- where it is chosen: `POST /lobby/games` (a room or the one-tap game
  against the house), `POST /lobby/games/{id}/join`, `POST
  /lobby/games/{id}/seats/{seat}` with a `deck_id`;
- where its player says ready (`POST /lobby/games/{id}/ready`), for a card
  blocked after the deck was chosen;
- where a game is built from the room (start, rematch), every deck at the
  table asked again, the house deck an AI chair without a deck plays
  included; and an AI chair without a deck is not made while the house deck
  holds a blocked card.

The refusal is `409 {"error": "the deck “<deck>” holds <card>, which is
blocked on this gateway until 2026-10-20 18:00 UTC: <reason>"}` (without
`until …` for a block without an end). A game already running is never
touched: the gateway runs no rules, and a block decides which decks sit
down, not what happens on a table. A block with an end stops counting at
that moment by itself; lifting one frees its decks at once. A local game
(`LocalHost`) asks no gateway and is not affected.

The gateway holds the blocks in force in memory, because the lobby answers
under its lock: read before it serves, after every change the console makes,
and every minute in case another process wrote one.

**What players are told.** Both answers are for a signed-in session:

- `GET /cards/blocked`: `{"blocked": [{"index", "name", "reason",
  "until"}]}`, every card blocked now (`until` RFC 3339 or `null`). The
  deck builder marks these cards.
- `GET /decks` and `GET /decks/shared`: every row carries `"blocked"`, the
  same objects for the cards of that deck blocked now, `[]` for a deck this
  gateway plays. The client marks such a deck on its shelf and in a room's
  deck choices, where it cannot be picked.

`PROTOCOL_VERSION` does not move: these are HTTP routes and an additive
field, and an older client is refused with the sentence above.

## Hosted language-model seats (beta.7)

A room's host may seat a language model that runs on the operator's
machines rather than on its own: a **hosted seat**. Every platform can
order one (browser and phone included), because the bridge
(`baylee-seat join --chair-ticket`) runs beside a **seat agent**
(`baylee-seathost`), not on the player's machine. The gateway stays
rules-free: the bridge is an ordinary seat socket whose frames are
forwarded byte for byte, and everything the gateway says about a profile
(state, games, spend) is what a seat agent *reported*; it derives none of
it and keeps none of it on disk. `docs/llm-seat.md` §"A hosted seat" is
the seat agent's side.

### The seat agent's socket: `GET /seathost/ws`

A seat agent dials the gateway as an engine agent does, on a route of its
own, with its own secret, **`BAYLEE_SEATHOST_TOKEN`** (32 characters at
least, one word, none of the gateway's other secrets; unset, the route
refuses everyone and the gateway offers no hosted seat). Over
`BAYLEE_UNIX_SOCKET` it is *local*, which is the only way a key may travel
to it (below). Several seat agents may be connected at once, on several
machines; each is known by the **name** in its hello (1–64 of
`A-Za-z0-9._-`, `BAYLEE_SEATHOST_NAME`), stable across restarts, and a
second one under a name that is connected is refused.

Frames are **JSON text frames**, one object each, tagged by `"type"`
(`baylee_protocol::seathost`). Not `Envelope` entries: the link is a
control plane between two builds of one workspace that the gateway never
forwards to anyone, as `preset_json` is JSON, and it touches neither the
player protocol nor `PROTOCOL_VERSION`. The hello still states the version
and is refused on a mismatch (`version_refusal`), as every peer's is.

| direction | `type` | fields |
|---|---|---|
| agent → gateway | `hello` | `token`, `name`, `protocol_version`, `capacity` (live bridges at once, `0` = no bound) |
| gateway → agent | `welcome` | `heartbeat_secs` |
| gateway → agent | `refused` | `message` (then the socket closes) |
| agent → gateway | `profiles` | `profiles`: every profile it holds, whole, on connect and after every change (below) |
| gateway → agent | `start_seat` | `order`, `game_id`, `seat`, `profile`, `chair_ticket`, `gateway_url`, `deck_text` (optional, a deck in any format the bridge reads) |
| gateway → agent | `stop_seat` | `order` |
| agent → gateway | `seat_status` | `order`, `kind` (`started`, `failed`, `exited`), `detail` (one sentence, never a key) |
| gateway → agent | `profile_write` | `request`, `id`, `definition`, `admin` |
| gateway → agent | `profile_delete` | `request`, `id`, `admin` |
| gateway → agent | `control` | `request`, `id`, `action` (`probe`, `enable`, `disable`), `admin` |
| gateway → agent | `key_write` | `request`, `id`, `key` (absent = forget the key), `admin` |
| agent → gateway | `answer` | `request`, `ok`, `error` (a sentence, when not ok) |
| both | `heartbeat` | — |

A seat agent that sends nothing for two heartbeats is dropped, and its
profiles leave the offer with it. The chair ticket in `start_seat` is the
same class of secret a host's client is handed; the seat agent gives it to
the bridge as its first stdin line, never an argument, and logs it nowhere.

**A profile, as reported** (`profiles[]`):

```json
{"id": "sonnet", "label": "Sonnet", "vendor": "Anthropic", "kind": "api",
 "model": "claude-sonnet-5-5", "state": "available", "until_unix": null,
 "games": 1, "max_games": 4, "enabled": true, "canary": false,
 "caps": {"day_usd": 10, "month_usd": 100},
 "spent": {"day_usd": 0.42, "month_usd": 3.1, "day_tokens": 0, "month_tokens": 0},
 "key": "kept", "last_error": null, "last_ok_unix": 1791800000,
 "diverts": null,
 "definition": { "…": "the profile_write definition" }}
```

- `kind`: `api` (a model behind an HTTP API and a key). A seat agent older than
  08.12.2026 may still report `cli`; such a profile is refused and never plays
  (`docs/llm-seat.md` §"An agent over MCP").
- `state`: `available`; `busy` (`games` = `max_games`, or the seat agent at
  its capacity); `exhausted` (a cap of the profile's spend book is reached,
  or the provider said it is limited; `until_unix` when it is known when
  that ends); `probing` (its check is running); `needs_login` (the
  check says signed out); `failing` (its check failed: no key, the
  endpoint refused, the program is missing; `last_error` says which);
  `disabled` (switched off).
- `key`: `kept`, `absent`, `none_needed` (an endpoint that takes none), or `unavailable` (the seat agent has no key store). Never the key.
- `caps`, `max_games`: absent = none. `spent` is the profile's own spend
  book for the current (UTC) day and month.
- `diverts`: the fallback a new game of this profile starts on now, the
  first available of its chain (§"A fallback profile"), absent otherwise.
  While it is set the profile is reported `available` with no
  `until_unix`, its `games` and `max_games` still its own.

**A profile's definition** (`profile_write.definition`, and as reported):

```json
{"label": "Sonnet", "vendor": "Anthropic", "enabled": true,
 "max_games": 4, "caps": {"day_usd": 10, "month_usd": 100}, "canary": false,
 "fallback": "sonnet-backup",
 "profile": {"provider": "anthropic", "model": "claude-sonnet-5-5", "effort": "medium"}}
```

`profile` is one profile of the settings file in its own format
(`docs/llm-seat.md` §"The file"), held to the same refusals (no key and no
key-shaped value in any field); `max_games`, `caps`, `canary` and
`fallback` are each optional and off when absent; `label` and `vendor` are
1–40 characters with no control character (`vendor` is what the room shows
as "game data goes to …"); `fallback` is another profile id of the same
seat agent, or a list of them in the order they take over (§"A fallback
profile").

### Which profiles a player sees: `GET /lobby/llm-profiles`

Any signed-in session (`401` without); listed are only the profiles open
to its account (§"Who may seat which model"), so a guest's list is empty:

```json
{"profiles": [
  {"id": "sonnet", "label": "Sonnet", "vendor": "Anthropic", "kind": "api",
   "model": "claude-sonnet-5-5", "state": "available", "until_unix": null,
   "games": 1, "max_games": 8, "available": true}]}
```

One row per profile **id**, over every connected seat agent: a profile of
the same id on several seat agents is one row, its `games`/`max_games`
summed (`max_games` `null` when one of them has none), its `state` the best
any of them reports (in the order `available`, `busy`, `probing`,
`exhausted`, `needs_login`, `failing`, `disabled`; `until_unix` the
earliest), its label, vendor, kind and model the first seat agent's by
name. Rows that are not `available` are **still listed**, after every
available one (each group by label), so a player knows the profile exists
and when to come back. `/info` says `hosted_llm: true` while any seat agent
is connected.

### Ordering one: `POST /lobby/games/{id}/chairs/{seat}/hosted`

The room's host, signed in to a **registered account**, with its session:
`{"profile": "<id>", "deck_text"?: "<deck>"}`.

- `403` for a guest (`a guest cannot seat a hosted model; sign in with an
  account`), for a profile not open to the account (`that hosted model is
  not open to your account`, whether a seat agent holds it or not; checked
  before the profile's state) and for anyone but the room's host; `404` no such room or seat;
  `409` a chair that is not an open person's chair of a waiting room, or a
  profile that is not available now — then `{"error", "state",
  "until_unix"}`, also for a profile no seat agent holds (`state`
  `"unknown"`); `503` no seat agent connected.
- Answered `202 {"seat", "profile", "state": "starting"}`. The gateway
  picks one seat agent holding the profile: those whose report says
  `available`, below `max_games` (counting orders still starting) and
  within capacity, the **least busy** first (fewest live games of that
  profile, then fewest bridges in all, then by name). It marks the chair
  `hosted`, mints a chair ticket for it in the host's name
  (§"A host's chair for a seat bridge"; a hosted ticket is redeemed even
  where `BAYLEE_CHAIR_TICKETS=off`), and sends `start_seat`.
- The bridge redeems the ticket as `LLM-<label>`, the host's delegate, and
  says ready once its mind answered its check. A chair not ready **60 s**
  after the order, or one whose seat agent reports `failed` or goes away
  before the game, is reopened with a `note` and the seat agent told
  `stop_seat`.
- `DELETE …/chairs/{seat}/hosted`: the host takes the chair back before
  the game (`204`); the bridge is stopped. So is it, with `stop_seat`,
  whenever its chair stops standing for the order otherwise: the host
  rearranges the chair (house or open), the host leaves and the room
  closes, the account is deleted, or the bridge leaves on its own
  (`seathost::stop_unseated`).
- Mid-game, a bridge that dies is an absent socket like any player's: the
  house stands in.

In the room's listing a chair carries
`"hosted": {"profile", "label", "vendor", "model", "state", "note"}` or
`null`: `state` is `starting` (ordered, not ready yet), `ready`, or
`failed` (the chair is open again; `note` says why, until the chair is
taken or ordered again). A hosted bridge, like every bridge, plays
**pseudonymised**: its prompts name seats `P1…Pn`, never a display name,
handle, tag, account or game id (`docs/llm-seat.md`). Its
record line says `llm_api` as any bridge's does
(§"Who answers a seat, as it says").

### Who may seat which model

Owner, 13.10.2026: the operator decides per profile which players may seat
it. A profile **id** (the id players order by, over every seat agent that
holds it) has a **policy** on the gateway, in its database
(`llm_profile_access`, `llm_profile_allow`; `baylee_db::llm_access`):

- `registered`: every registered account;
- `listed`: only the accounts on the profile's list;
- `nobody`.

A guest is admitted to none, whatever the policy. A profile without a
stored policy is `listed` with nobody on its list: a **new profile is
open to nobody** until an admin opens it. One profile may be marked
`default_for_registered`, the operator's default seat: it is always
`registered`; marking it takes the mark from any other profile, and setting
another policy on it takes the mark away. A policy and a list may name a
profile no seat agent reports, so an operator can set one up before its
seat agent connects, and stay when it goes. A list row goes with its
account.

The policy is read at each listing (`GET /lobby/llm-profiles` lists only
the profiles the account may seat) and at each order (`403` otherwise);
nothing else reads it. So a change **stops nothing already ordered**: a
chair ordered before, starting or ready, keeps its model, and a game
playing goes on. The client shows the hosted entry of a chair's menu only
when its latest list holds a profile.

On the console (§"The admin console"), with its checks; every change names
its admin and writes an audit line (`baylee_gateway::audit`,
`action=llm.access.policy` with `profile`, `policy` and
`default_for_registered`, `llm.access.allow` / `llm.access.disallow` with
`profile` and the account `accounts` ids; never a username or handle):

| route | what |
|---|---|
| `GET /admin/llm/access` | `{"profiles": [{"id", "policy", "stored", "default_for_registered", "listed", "updated_at", "updated_by", "connected", "label", "vendor"}]}`: every profile a seat agent reports or a policy names, by id. `stored` false: no policy is kept, and `policy` says `listed` (with nobody on it); `listed` counts the accounts on its list; `connected`, `label` and `vendor` say whether a seat agent reports it now and as what |
| `GET /admin/llm/access/{id}` | the same row and `"accounts": [{"id", "username", "display_name", "handle", "added_at", "added_by"}]`, by username |
| `PUT /admin/llm/access/{id}` | `{"policy", "default_for_registered"?}`; answers as `GET`. `400` for another policy word, or the mark with a policy other than `registered` |
| `POST /admin/llm/access/{id}/allow` | `{"accounts": [<uuid>…]}` (1–200): puts registered accounts on the list (a profile without a policy gets `listed`); all or nothing: `404` for an id no account has, `409` for a guest's. Answers as `GET` with `"added"` (those not on it already) |
| `POST /admin/llm/access/{id}/disallow` | the same body; takes them off; answers with `"removed"` |
| `GET /admin/accounts/lookup?q=` | `{"accounts": [{"id", "username", "display_name", "handle"}]}`: registered accounts whose username or display name **starts** with `q` (any case; `%` and `_` are themselves), the username equal to `q` first, then by username; fewer than 2 characters find nothing, at most 10 are answered, over 100 characters `400`. The list editor's type-ahead; a read, not audited |

`{id}` is 1–64 of `A-Za-z0-9._-` (`400` otherwise). None of these routes
answers `403`: the feedback service reads a `403` from the console as its
token refused (`docs/feedback.md` §"The admin console").

### The console: `/admin/llm/…`

On the admin listener with the admin checks (§"The admin console"); every
change names its admin (`X-Baylee-Admin`) and writes an audit line
(`baylee_gateway::audit`, `action=llm.…`, the seat agent and profile id;
never a key, a `base_url` or a definition's text).

| route | what |
|---|---|
| `GET /admin/llm/seathosts` | `{"seathosts": [{"name", "local", "capacity", "games", "connected_secs", "profiles": [<profile as reported>]}]}` |
| `GET /admin/llm/profiles` | `{"profiles": [{"id", "label", "vendor", "kind", "model", "state", "until_unix", "games", "max_games", "available", "hosts": [{"host", "state", "until_unix", "games", "max_games", "enabled", "canary", "caps", "spent", "key", "last_error", "last_ok_unix"}]}]}`, ordered as the player list |
| `PUT /admin/llm/seathosts/{host}/profiles/{id}` | body: a definition; `200 {"ok": true}` once the seat agent wrote it, `400` with its refusal; audit `llm.profile.write` |
| `DELETE /admin/llm/seathosts/{host}/profiles/{id}` | `204`; audit `llm.profile.delete` (a key stays in the store) |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/enabled` | `{"enabled": bool}`; `204`; audit `llm.profile.enable` / `llm.profile.disable` |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/probe` | runs the check now (and the paid canary where the profile has one); `202`; audit `llm.profile.probe` |
| `POST /admin/llm/seathosts/{host}/profiles/{id}/key` | `{"key": "…"}` sets, `{"key": null}` forgets; `204`; **write-only**: no route answers a key, only `key: kept/absent`; audit `llm.key.set` / `llm.key.delete` |

`{host}` is a seat agent's name, `{id}` a profile id (1–64 of
`A-Za-z0-9._-`); a host row of `GET /admin/llm/profiles` also carries the
definition's `fallback` and the report's `diverts`. A seat agent not connected is `404`, one that does not
answer within 10 s `504`, its refusal `400` with its sentence. The key
route is `503` (`keys travel only over the unix socket`) unless that seat
agent came in on `BAYLEE_UNIX_SOCKET`: the one hop without TLS is then a
socket on the same machine. The key is held in memory for the request
only, at every hop: no database row, no log line, no argument, no
environment; the seat agent writes it into its key store
(`docs/llm-seat.md` §"Where a key is kept", `file:<dir>`).

### A fallback profile

Owner, 13.10.2026: the house plays a hosted chair only in an emergency;
owner, 31.10.2026: a game stays playable when a quota or a subscription
runs out, on the same model elsewhere first and then on the next most
suitable one. A profile's definition may name **fallbacks**, other
profiles of the same seat agent: one id (`"fallback": "sonnet-backup"`,
as it always could) or a list in the order they take over (`"fallback":
["opus-api", "sonnet-api"]`). The profile and each fallback play a model behind an API (no hosted seat
starts an agent CLI, owner, 08.12.2026), and each names the
same `vendor` (case aside), because the room shows the ordered profile's
vendor as where the game data goes, and a fallback plays on in that chair.

- **Checked by the seat agent** at every write and at start
  (`definition_fault`, `definitions_fault`), answered `400` with its
  sentence: valid ids, not the profile itself, none named twice, none
  of another vendor, and none written into
  the profile's own settings (`profile.fallback`; the definition names
  them). A fallback no profile of the seat agent has yet is accepted (it
  may be written next) and is no fallback until it is; at a game a
  missing, switched-off or unfit fallback is left out of the chain, and
  the seat agent's log says so. A fallback's own `fallback` is never
  followed.
- **During a game.** The chair's bridge holds the chain in reserve (a
  `--fallback-profile` each, in order, each with its own settings file and
  spend book): when the model playing cannot answer, because its provider
  says it is rate limited, busy or out of its quota (HTTP 429, the error
  code `rate_limited` or `busy`) or
  because it failed otherwise (a 5xx such as `502 server_error`, the
  network), the question is asked of the next
  fallback at once and that fallback plays on, reserved under its own caps
  and declared to the table (§"Who answers a seat, as it says"), until it
  cannot answer either and the next one takes over. It never hands back. A
  question a model declines stays the house's, and the chain stands by. A
  fallback that cannot take over (its book refuses, no key) is passed over
  for the next; past the end of the chain the house answers, as without
  one. Only a limit is reported to the seat agent as one (the bridge's
  `the primary is rate limited` line for the profile, `the fallback <id>
  is rate limited` for a fallback that took over), so only a limit holds
  that profile back from new games. `docs/llm-seat.md` §"A fallback
  profile".
- **At the start of a game.** While the profile is not `available`, for
  any reason (owner, 13.10.2026: it is to run steadily): at its
  `max_games`, limited (a cap of its book, or a provider's limit its check
  or a bridge reported), failing its check, signed out, being checked or
  switched off, and one of its fallbacks is `available`, the seat agent
  starts a new game outright on the first of the chain that is, for the
  whole game, with the fallbacks after it standing by, and reports the
  profile `available` with `diverts: "<fallback>"`; the gateway's pick
  takes such a profile at its bound (the seat agent holds the fallback's),
  and a start the fallback cannot take after all is `failed` as any busy
  one. The game counts in that fallback's `games`, its chair keeps the
  ordered profile's name (`LLM-<label>`), and the order, its status and
  the room's `hosted` entry are the ordered profile's: the player ordered
  it and sees it.
- **Who may.** §"Who may seat which model" is asked of the ordered profile
  only. Its fallbacks are the operator's choice and play for anyone who
  may seat the profile; a fallback's own policy governs ordering that
  fallback itself.

## Friends and chat (beta.8)

For Central accounts, the native adapter routes personal contacts, direct messages,
key lookup and personal groups to Central's authenticated `operation: social` API.
The pinned `central-api::{social, chat, groups}` enums specify that transport. The
browser uses the same API with its separate cookie-session gate. Durable inbox
reads have a Central-only cursor and no destructive ACK. Personal key pins and
confirmations are separate from game/gateway pins. See
[Central chat synchronization](central-chat-sync.md) for identity derivation,
retained history, migration and quota boundaries. The gateway protocol below
continues to serve legacy accounts, public/game chat, presence and table invitations.

Friends, presence for friends, whispers, groups and table chat, every
message body end-to-end encrypted, and one public lobby chat that is not
(below). The types are
`baylee_protocol::social` (`crates/baylee-protocol/src/social.rs`), the
gateway's side `crates/baylee-gateway/src/social/`, the crypto
`crates/baylee-seal`.

- **Nothing here touches the engine** or the protobuf `Envelope`, so
  `PROTOCOL_VERSION` does not move. The social socket still states it and is
  refused like a seat socket on a mismatch, and it states its own
  `social::SOCIAL_VERSION` (1) too.
- **The public identifier is the tag** (`af03`). Account ids never leave the
  gateway.
- **The gateway never sees plaintext** of a whisper, group or table
  message. It carries sealed bodies as opaque base64url, checks only shapes,
  sizes, membership and that a send wraps the message key for exactly the
  current devices of every recipient, and never logs a frame, ticket,
  ciphertext, key, tag or handle.
- **The lobby chat is public and not encrypted** (`Up::Global` →
  `Down::Global`, `Conv::Global`, `global` in a report). Its body is plain
  text (at most `MAX_BODY_BYTES`, under the same send allowance as a
  message); the gateway passes it to every other open social socket, keeps
  the last 50 in memory (never on disk, gone with a restart) and sends them
  after `snapshot` to a socket that opens. The default terms and the privacy
  template say so (`docs/gateway-legal/`); the client says it where the lobby
  chat is empty.
- `GET /info` says `"social": {"version": 1, "keep_days": 14}`, or `null`
  when the gateway has `BAYLEE_SOCIAL=off`. An older gateway sends no key,
  which means no chat.

### The socket: `GET /social/ws`

Buy a ticket with `POST /ws-ticket {"socket":"social"}` (the session in
`Authorization`), then open
`/social/ws?ticket=…&protocol=<PROTOCOL_VERSION>&social=<SOCIAL_VERSION>`,
built only by `baylee_protocol::social::social_socket_path`. JSON text
frames, tagged by `"t"`: `Up` from the client (`hello`, `send`, `ack`,
`presence`), `Down` from the gateway (`welcome`, `snapshot`, `msg`, `sent`,
`refused`, `presence`, `friend`, `group`, `members`, `keys_changed`,
`invite`, `draft_invite`, `invite_gone`, `notice`).

The client's **first frame is `hello`** `{device, presence}`, naming one of
its account's registered devices; nothing else is accepted before it, and a
device that is not this account's is answered `refused {why:"device"}` and
the socket closes (the client registers again). The gateway answers
`welcome`, then a whole `snapshot` (friends with their presence, requests
both ways, blocks, groups, group invites, the table and team conversations
the account is in, open invites to tables and to drafts, settings), then up to 256 pending
deliveries.

- **One socket per device.** A second `hello` for a device closes the older
  socket with code 4001; a device removed (or a guest's replaced) closes with
  4003 (4002). An administrator who switches friends and chat off closes them all
  with 4004.
- **Bounds.** A client frame over `MAX_SOCIAL_FRAME` (48 KiB) closes the
  socket with 1008 (over 64 KiB the transport drops it); 40 frames at once,
  then 10 a second, and past that 1008; a binary frame 1003. Pings as on
  the lobby feed (20 s, 50 s of silence ends it). A deleted account's
  sockets close.
- **Presence**: the social socket counts the account online
  (`GET /lobby/stats`, the room grace) as a lobby socket does.

Device statements bind both public keys to the current account tag. After
a tag change, registering the same device with a new verified statement
updates only its signature. The device keeps its original registration
time and pending deliveries. The gateway broadcasts `keys_changed` so peers
can fetch the current statement. A concurrent tag change invalidates the
registration before it can store a signature for the old tag. The account's other
devices from before the change count no more: `GET /social/keys` leaves them out,
completeness asks nobody to write to them, and the next registration removes them.

### Conversations and who is in them

| kind | id | members, computed at send time |
| --- | --- | --- |
| whisper | `dm:<tagA>:<tagB>`, tags in numeric order (by length, then text) | the two accounts, if friends, or if both have a chair at one table now and the recipient's `whispers_from` is `friends_and_tables` |
| group | `grp:<uuid>` | `group_member` rows |
| table | `tbl:<game_id>` | the accounts in a chair of that lobby game (waiting, playing or over until the lobby sweeps it) |
| team | `team:<game_id>:<n>` | the accounts in a chair with `team == n` |

A table's members are read from the lobby's chairs, so **an AI chair, a
seat bridge's delegate chair and a spectator are never members**, and the
engine never sees a social frame: no view, agent view or game record can
contain chat. A rematch is a new `tbl:`. `members` frames are pushed to the
accounts in a table or team conversation whenever it changes (and to one
who left it). Every refusal of membership is `not_member`, whether the
reason was not being friends, a whisper setting or the conversation not
existing.

### Sending: `send` → `sent` or `refused`

`{"t":"send","req":7,"conv":"dm:0012:af03","sealed":{hdr,n,ct,epk,sig,wraps:[{d,k}]}}`,
every value base64url without padding. The gateway checks, in this order:

1. shapes: `hdr` ≤ 512 bytes and JSON, `n` 24, `epk` 32, `sig` 64, `ct` at
   most 4096 + 16, each wrap a device id and 48 bytes, no device twice
   (`bad_sealed`, `too_large`);
2. the header: `v` 1, `from` the socket's tag, `dev` the socket's device,
   `conv` the frame's, `id` a `UUIDv7`, `kind` `text` (`bad_sealed`), `ts`
   within ten minutes of the gateway's clock (`stale`);
3. membership (`not_member`);
4. the send allowance: 8 at once then 1 a second, a guest 4 then 1 every
   3 s (`rate`; retry after a second);
5. **completeness**: the wraps name exactly the current devices of every
   member except the sending one (those whose statement holds for the account's
   tag, as `GET /social/keys` lists them), blocked recipients included (`devices`,
   with `missing` and `extra` device ids; refetch the keys and seal again).
   An additional wrap for the sending device is allowed; new clients include
   it so a crash before `sent` can recover the message from their own inbox;
6. the per-device cap of 5000 undelivered slots, of which one sender may hold
   half of another account's device (`recipient_full`, both), a
   duplicate `id` (`duplicate`), then storage: the message once
   (`chat_message`, without its wraps) and one slot per recipient device
   (`chat_delivery`, that device's wrap), in one transaction.

A recipient who **blocks the sender** is wrapped for like anyone else and
given no slot, so the sender sees `sent` and learns nothing. The sending
device gets a slot only when its self-wrap is present; older clients without
one remain compatible. The account's other devices receive their own slots.
Self-delivery uses the ordinary durable-history, deduplication and acknowledgement
rules, so a successfully sent line is not shown twice.

A member whose directory lists **no device** has no chat at this gateway. At a
table or a team the client leaves that member out: the message goes to the others,
and the conversation says once per member that this one won't see it. Completeness
asks nothing for a member without devices, so the gateway accepts it. A direct
message to such an account would reach no one but the sender, and a group waits for
all its members: both wait, the line says that this one has no chat yet, and the keys are
asked for again every minute until there is one.

Clients take a peer's devices from this directory: a new or changed device of a contact
the player never verified by hand is written to and read at once, and the conversation
says so in one line. A contact verified by hand is written to again only after the
player agreed to exactly the displayed set; the question stands under the waiting line.
Reading goes on, marked (`docs/central-chat-sync.md` §"The rule of trust"). A device whose
statement does not hold for the account's tag is left out by the gateway and by the
client. A device that goes leaves fewer recipients and pauses nothing. Ambiguous or
duplicated directories never replace known keys.
Central-backed clients additionally restrict their own-account recipients to public
keys restored from their authenticated Central archive, including the active device.
A gateway cannot add an own-account recipient through first-use trust or a UI click.
At a game gateway such a client asks every other own device listed there to go
(`DELETE /social/devices/{id}`): its one gateway identity is the account-derived
one, so any other is left from before Baylee Central. A send the whitelist still
stops then fails visibly instead of waiting.
TOFU does not authenticate a peer's first directory against a malicious gateway;
an independent safety-number comparison remains necessary for that guarantee.

Which directory a conversation relies on depends on where it is carried. At a table or
in a team, the keys of the people there come from the directory of the gateway that hosts
the table. Private chats and groups between Central accounts take theirs from Baylee
Central and never from a gateway. The client keeps the two apart; only what the player
verified by hand among their contacts also holds at the table.

### Delivering: `msg`, `ack`

`{"t":"msg","seq":41,"at":…,"conv":…,"from":{tag,handle,device},"sealed":{hdr,n,ct,epk,sig,k}}`
carries only that device's wrap `k`. `from` is the gateway's word for who
sent it; the client checks the header's `from` and `dev` against it.
`{"t":"ack","upto":41}` deletes the slots up to 41 **that this socket sent**;
a slot never sent is never deleted by an ack, so `seq`s may arrive out of
order (a later-committed message can carry a lower `seq`) and a client
de-duplicates by the message `id`, never by `seq`. Up to 256 deliveries are
in flight per socket; more follow as acks come. A slot not acked is sent
again on the next connection (at least once). The client shows none dated more
than 30 days before or 10 minutes ahead of the service's clock (one ahead stands
as a message that cannot be shown yet), and takes at most a day of difference
between its own clock and the gateway's from the `Date` of an answer. Undelivered slots expire
after `BAYLEE_SOCIAL_KEEP_DAYS` (14 unless set, 1 to 30), **1 day for a
guest's device**; a message goes with its last slot (the sweep runs at start
and every ten minutes, logging counts).

### Presence

Memory only, shown **to accepted friends only**, never logged:
`{"t":"presence","tag":…,"presence":{"status":"online|away|dnd|offline","place":{…}}}`.
`invisible` reads `offline`. The place is the waiting room, running table or
watched table from lobby memory, else `building`/`house` as the client says
(`{"t":"presence","status":…,"activity":…}`), else `lobby`. A place names its
`game` only when the friend has `share_table` on and the room has no
password. Pushed on a change, at most once a second per account (the running
time of a game is not a change); an account's last socket closing pushes
`offline` at once.

### HTTP routes (all `Authorization: Bearer <session>`)

Types in `baylee_protocol::social` (`DeviceRegistration`, `KeysAnswer`,
`PlayerLookup`, …). With `BAYLEE_SOCIAL=off` every route is
`403 {"error":"this gateway has no chat"}`. A guest has no friends list,
groups or table invites (`403 guests have no friends list`); it may register
its one device, fetch keys, block, set its settings and report.

| call | body | answer | refusals |
| --- | --- | --- | --- |
| `POST /social/devices` | `{ik, dk, dsig, label}` | `201 {id}` (the same device again: `201`) | `400` a bad key, label or statement (`baylee_seal::verify_device` for the account's tag); `409` five devices already, or a key another device has (a guest's new device replaces its old one); `429` past 5 a day |
| `GET /social/devices` | — | `{devices:[{id,label,added_at,seen_at}]}` | |
| `DELETE /social/devices/{id}` | — | `204`; its socket closes | `404` |
| `GET /social/keys?tag=a&tag=b` (or `tag=a,b`; up to 60) | — | `{keys:[{tag,handle,devices:[{id,ik,dk,dsig,label,added_at}]}]}` | only tags the caller may write to (itself, friends, group co-members, players at its tables); any other is left out, and so is a device whose statement does not hold for the tag. `429` past 20 at once then 1 a second |
| `GET /social/players/{handle}` | — | `{tag,handle,friend,incoming,outgoing,blocked,guest}`, `guest` only when true, never an id | `400` without `#`, `404` |
| `POST /social/friends/requests` | `{handle}` | `201 {state:"pending"\|"friends"}` | `403` a guest either side, or requests off; `404`; `409` already friends, or 300 friends / 50 open requests; `429` past 20 an hour. A request to someone who blocks you looks sent and never arrives |
| `POST /social/friends/requests/{tag}/accept` · `…/decline` | — | `204` | `404` |
| `DELETE /social/friends/requests/{tag}` | — | `204` (cancels your own) | `404` |
| `DELETE /social/friends/{tag}` | — | `204` | `404` |
| `POST /social/blocks` · `DELETE /social/blocks/{tag}` | `{tag}` · — | `204`; a block ends a friendship and requests both ways | `404` |
| `PUT /social/settings` | `{whispers_from, requests_open, share_table}` | `204` | |
| `POST /social/groups` | `{name}` | `201 {id}` | `400` a name that is not 1–48 characters or hides characters (`names::group_name`); `409` in 20 groups; `429` past 10 a day |
| `PATCH /social/groups/{id}` | `{name}` | `204` | `403` anyone but the owner |
| `POST /social/groups/{id}/invites` | `{tag}` | `204` | `403` unless a member inviting a friend; `409` full (50 members and invites) or already a member; `429` past 30 an hour |
| `POST /social/groups/{id}/join` | — | `204` | `404` no invite; `409` in 20 groups |
| `DELETE /social/groups/{id}/invites/{tag}` | — | `204` (the invitee declines; its inviter or the owner withdraws) | `403`, `404` |
| `DELETE /social/groups/{id}/members/{tag}` | — | `204` (leaving, or the owner removing) | `403`, `404` |
| `POST /social/groups/{id}/owner` | `{tag}` | `204` | `403`, `404` |
| `DELETE /social/groups/{id}` | — | `204` | `403` anyone but the owner |
| `POST /social/invites` | `{tag, game}` | `201 {id}` | `403` unless friends and the caller sits in `game`: a waiting room with an open person's chair (`join`) or a running table that allows spectators (`watch`); `429` past 30 an hour |
| `POST /social/invites/draft` | `{tag, draft}` | `201 {id}` | `403` unless friends and the caller sits in `draft`, a waiting one with a free seat; `429` past the same 30 an hour; `405` from a gateway without invites to drafts (`doors` of `GET /lobby/draft` says so before) |
| `DELETE /social/invites/{id}` | `{"answer":"declined"}` or nothing | `204` | `404` |
| `POST /social/reports` | `{conv, sealed, mk, body, note}` | `201 {report_id}` | `400`; `429` past 10 an hour; `503` without reports configured |

Group changes reach every member as `group` frames (`joined`, `updated`,
`left`, `invited`, `invite_gone`, `deleted`) and, for joins, departures,
renames and new owners, as `notice` lines the client draws as server
notices. An `invited` frame also names its `inviter` (a `Person`, since
29.10.2026), so the invitee's client lists the invite in its drawer at once;
an older gateway sends none, and that client lists it from its next
`snapshot`. An owner who leaves or is deleted hands the group to the member who
joined first; a group nobody is left in is deleted.

**Table invites** live ten minutes in the gateway's memory. They are for
players without a Central session: a client with one invites by a private
message (`docs/central-chat-sync.md`), and the gateway sees only the join.
`POST /lobby/games/{id}/join` takes an additive `invite: "<id>"`: a live
`join` invite for the caller and this room stands in for the room's password
and is spent by the join (`invite_gone {answer:"accepted"}` to both). Any
join, with or without one named, also spends every other live `join` invite
the caller holds to that room, each answered the same way. `watch` invites
and invites to other rooms are left as they are. An invite also ends with
what it stands on, as `invite_gone {answer:null}` to both ends: a room's
`join` invites once it starts or is given up, those of a player who gives up
their chair in it, on purpose or because their client stayed away, and every invite between two players, both ways, when
their friendship ends or one blocks the other. A
`watch` invite is only a pointer: watching uses the spectator door as
always.

An invite to a **draft** follows the rules of a `join` invite, with `Join` at
`POST /lobby/draft` in place of the room's route. It is a message of its own,
`draft_invite` (`DraftInvite`: `draft`, `table` and in `opens` what the packs
are of), and a list of its own in the snapshot, `draft_invites`, absent when
empty. It is never an `invite` or in `invites`: a client up to 0.4.4 passes
over a message it does not know, but would lose the whole snapshot over an
unknown `kind`, and would join a game that is none. That client's player is
not told of the invite. `invite_gone` ends both sorts.

### Reporting a message

The reporter sends the message as delivered, its message key `mk` and the
body it decrypted to (base64url). The gateway looks the header's `dev` up,
checks it is the account the header's `from` names, and runs
`baylee_seal::verify_report` (the signature, then that `mk` opens `ct` to
exactly `body`). It forwards to the feedback service as `kind: "chat"`, the
text being the reporter's note and the message's text, with
`client.chat = {verified, conversation, sender_tag (the sender's public
tag, only when `verified`), sent_at, message, note}`. A device removed since cannot be checked: the report goes
on with `verified: false`. Revealing `mk` reveals that one message.

### What the gateway logs

Counts at `info` (the sweep, a report taken), refusals at `debug` by kind
only. Never a frame, ticket, ciphertext, key, tag, handle or conversation id.

## Terms of use (WG-1)

A gateway asks its players to accept terms of use. Where they come from,
first answer wins (`terms.rs`):

1. **a version an admin published** in the console (`POST /admin/terms`,
   below), kept in the gateway's database; the newest one is in force;
2. **`BAYLEE_TERMS_PATH`**, naming either
   - **a file**: a UTF-8 Markdown file of at most 64 KiB, shown to every
     player in whatever language their client speaks (Central knows it as
     English); or
   - **a directory** of `terms.<lang>.md` files, one per language, `<lang>` a
     lowercase BCP-47 primary language tag (`terms.de.md`, `terms.en.md`). It
     must hold `terms.en.md`, because English is what a player whose language
     is not there is shown. Every file is held to what a single file is, and
     **every file names the same version** on its first line (below): the
     version is what an account accepts, and accepting the terms in one
     language accepts them in all. A file not named `terms.*.md` is not read;
     `terms.de-AT.md` or `terms.DE.md` is a mistake and refuses startup;
3. otherwise **the default terms every gateway ships**
   (`docs/gateway-legal/gateway-terms.{de,en}.md`, German binding). They name
   the operator only through the gateway's legal notice, so they fit any
   gateway as they are.

`BAYLEE_TERMS_PATH=off` is a gateway without terms, and then **nothing below
appears**: no `terms_stale`, `"terms": null` in `/info`, `404` on `/terms`.
A path that is unreadable, oversize, not UTF-8 or empty, a directory without
`terms.en.md`, a directory whose files name different versions or that holds
more than four languages, a control character other than newline and tab
(`\r\n` is read as `\n`), a version that is not printable ASCII, or the
version `draft`: the gateway refuses to start, saying which. A published
version whose stored texts no longer hash to its stored digest refuses
startup too. The files are read once, at start.

**Version and digest.** `version` is the first 16 hex digits of the file's
SHA-256, so any edit asks every player again — unless the file's **first
line** is `<!-- version: 2026-10 -->`, which names it (at most 64 printable
ASCII characters, no whitespace). Two languages never hash alike, so the
files of a directory name theirs. `updated` is the date an
`<!-- updated: 2026-10-06 -->` line among the leading comment lines names,
per language. The leading comment lines are not part of `markdown`. What an
acceptance names is the version **and the digest** of every language's text
(`central_api::terms::digest`): a text changed under an unchanged version is
a new text nobody has accepted.

- `GET /terms?lang=de` (public) → `{"version", "digest", "updated"?,
  "markdown", "lang"?}`, `digest` as 64 lowercase hex digits. `lang` is read
  by its primary tag (`de-AT` is `de`); the text is the one in that language,
  else the English one, else (a file) the one file. `lang` in the answer, and
  a `Content-Language` header, say which language the text is in; a gateway
  with one file names none. Only `?lang=` decides, never `Accept-Language`;
  without it the answer is English.
- `/info` carries `"terms": "<version>"`.

**Accounts of Baylee Central.** Their acceptance lives on Central
(`baylee-central` `docs/terms.md`), never here. The gateway publishes the
terms in force to Central (`PublishGatewayTerms`, under its credential, or
the bridge's for the official origin) at start, every minute until Central
confirms them, and at once after an admin published a version. Only a
version Central confirmed is enforced, since players can accept only what
Central holds; until then the terms are shown and nothing is refused. Central
gives out a gateway token only to an account that accepted Central's own terms,
and the token names the newest terms of this gateway the account accepted, which
the gateway compares with exactly the confirmed version and digest of its own
(`docs/central-login.md` §"Sessions"). A session that has not is answered **`403`
with `"terms_required": "gateway"`** on every route but these: `GET /terms`, `POST /auth/logout`, `DELETE /account`
(one's data on this gateway; a Central-bound session names no password,
having just been checked at Central) and `POST /account/terms` (which
answers a Central-bound session `409`: it accepts at Central). The lobby,
watch and social sockets refuse it when they open, as their tickets do; a
socket already open, a seat socket above all, is ended only by its session's
end, so a running game finishes. `POST /auth/central/login` answers
`"terms_stale"` from the token. The client accepts at Central (`AcceptTerms {
subject: Gateway { origin }, version, digest }`) and then signs in here again with a
fresh gateway token, which carries the acceptance. Terms Central puts in force of
its own bind at the next token, an hour at most later.

**Local accounts** (legacy, until the migration ends, M8): sign-in answers
`"terms_stale"` from the account's own record, and `POST /account/terms
{"version"}` (signed in) → `{"version"}` records the version and the time on
the account; a version that is not the current one is `409`, a gateway
without terms `404`. Enforcement stops there for them: no route refuses a
local session that has not accepted.

**The console** (behind its guard, `termsadmin.rs`): `GET /admin/terms` →
`{"terms": {"version", "digest", "source": "published"|"file"|"default",
"at_central", "texts": [{"lang", "updated", "markdown"}]}}` (`null` without
terms); `POST /admin/terms {"version", "texts": [{"lang", "updated"?,
"markdown"}]}` publishes a new version and puts it in force (`201` with the
same answer; `400` with a sentence for texts out of bounds, `409` for a
version published before or the version in force from the file or the
default: a published version never changes, and Central holds the one in
force already, so a changed text needs a new version); `GET /admin/terms/versions` → every published
version, newest first, with when and by whom. Each publish writes an audit
line naming the admin and the version, never the text.

The repository's `docs/terms-placeholder.md` (a file) and
`docs/terms-placeholder/` (a directory, `de` and `en`) are placeholders for
testing the sheet and are not legal text; no deploy reads them.

The client (WP1, `baylee-client-core::terms`, `lobby::front::terms`): a
sign-in's `terms_stale` is read off the answer before its event; `true`
raises the sheet and `GET /terms?lang=` in the interface's language
(`terms::url`); `false` with `/info.terms` named keeps that version as the
device's copy (`ClientSettings.terms`, by gateway address). A kept guest,
which signs in to nothing, is asked when `/info.terms` differs from that
copy. Central gives no gateway ticket and keeps no write while its own
terms in force wait for the account (`TermsRequired`), so the native client
asks before any gateway: a Central sign-in that finds them unaccepted
(`TermsStatus`) shows Baylee Central's own terms with no gateway session
yet, and admits only after they are accepted; Later ends the Central
sign-in. A gateway account's migration waits for them the same way
(`Account::migration_held`; `Account::finish_migration` after the
acceptance). A Central sign-in's `"central_terms_stale": true` shows Baylee
Central's own terms first (fetched and accepted through the account worker,
`Account::central_terms`, `accept_terms`), then admits again, which brings
the gateway's own answer. When Central requires a new acceptance during
admission or renewal, its sheet opens even while the previous gateway token
is still valid. The sheet renders the Markdown subset (`#`/`##`,
paragraphs, `**bold**`, `*italic*`, `-`/`1.` lists, `---`, a link as its
text and address; anything else is text, no HTML is interpreted); under a
gateway's terms, inside the text that must be read to its end, it adds the
client's own words on chat (end-to-end encrypted, what the gateway sees,
what a report sends), true of every gateway since the client does the
encrypting. Accept works only once the end has been in view. A local
account posts the version it showed; a Central-bound session accepts at
Central the version **and digest** it showed (`AcceptTerms`), and is then
admitted again with the lobby feed redialled. `409`/`Conflict` fetches and
shows the new text. **Later** (an account's; a guest has none, since a
guest that signs out loses its decks) signs out, nothing accepted.
**Decline** is the deletion of one's data here, §"Deleting an account
(#292)": a local account's account, with its password; a Central-bound
session's data on this gateway ("Delete my data on this gateway"), naming
no password; Baylee Central's own terms offer no deletion until Central has
one (M1). Esc keeps the session and returns focus to the reading text, or
Retry after a failed fetch. A failed fetch says "Couldn't load the terms ·
Retry", accepts nothing and keeps the session. Switching the interface's
language while the sheet is up asks for the text again in the new one
(`Terms::relang`): the text on the sheet stays until the new one comes, an
answer to the language left behind is dropped, and the new text must be
read to its end before Accept works again. The version is the same in
every language.

## Deleting an account (#292)

`DELETE /account` deletes the caller's own account and answers `204`.

- **The password is asked again** of a registered account, as
  `{"password": "…"}`: a session left signed in on somebody else's machine
  is not enough. A wrong one is `403` `wrong password`, not `401`, because
  the session is still good. The tries count against the same eight in five
  minutes a sign-in has (`429` `too many attempts`). A guest has no
  password and sends `{}`: its session is enough. The body is JSON either
  way.
- **What goes, in one statement** (`baylee_db::accounts::delete`): the
  account, its sessions, confirmation links, decks with their history,
  preferences, and its claims on uploaded pictures. A picture no other
  account claims is removed, file and all, and a deck that still named it
  names none. One another player uploaded too stays theirs. Another
  player's copy of one of its decks stays, pointing at nothing.
- **What goes from memory:** its chair at every lobby table. A waiting
  room it hosted passes to the player who joined next, or closes with
  nobody left. Its lobby sockets close.
- **At a running table** its seat socket closes and its seat token opens
  nothing any more. The engine hears the seat has gone (`SeatDetached`),
  and once the reconnect window has run out, the house plays the chair to
  the end of the game. The engine keeps the handle it was given at the
  start in memory until the game ends and writes nothing. A rematch of the
  table has that chair empty.
- A guest that goes, signed out or lapsed, leaves its chairs and sockets
  the same way.

## A name is not a claim: `Alice#af03`

A display name is **not** unique. Two players may both register as Alice, and
what tells them apart is `account.tag` — an identity column, so the database
hands it out and nothing in the gateway picks one.

A tag is drawn as **lowercase hex, padded to four digits and allowed to grow
past them**: `#0001`, `#af03`, `#10000` for the account after the sixty-five
thousand five hundred and thirty-sixth. That last case is the whole reason
the width is not fixed. Discord's four digits worked because the pair
`(name, discriminator)` was the identity — two people could both be `#0001`
under different names — and a tag that is unique on its own is a user number
instead, which runs out.

A handle is `name` + `#` + that, which is why
`auth::valid_display_name` refuses `#` inside a name, along with `@` (a name
on a screen that also shows addresses) and spaces. A name is three to sixteen
ASCII letters and digits with `_` and `-` between them, beginning and ending
on a letter or a digit.

Where a handle appears: every `player` and `host` in the lobby listing, every
`SeatIdentity.display_name` in a `GameStatic` roster, and `/me`. Nothing
*below* the gateway knows a tag exists — the view still carries one string,
and `store::display_names` is the single place the two halves are joined.

`GET /players/{handle}` is how one player finds another: `Alice%23af03`, or
`%23af03` when all that was pasted was the tag. A bare `Alice` is a `400`,
because `af03` is itself a legal display name and a lookup that guessed
between the two would answer differently depending on who had registered
first. It answers `{id, display_name, tag, handle}` — never an address — and
needs a session, because the tags are sequential.

That sequence is a registration counter and the design accepts it: it is the
same thing a BattleTag leaks, and the price of a tag a person can read out
over voice chat rather than a second UUID.

## From an account to a seat

The websocket below is opened with a *seat token*. There is one way to be
given a chair and one way to be given a chair's ticket *again*, and the
difference is the whole of "I closed my laptop". The client walks all of it
itself now (`crates/baylee-client/src/lobby.rs`), which is what turned this
from a curl recipe into a contract:

| step | call | answer |
| --- | --- | --- |
| which gateway this is | `GET /info` | `{name?, version, commit, build, built_at, dirty, protocol_version, view_version, source, registration, guests}` |
| sign in | `POST /auth/central/login` `{ticket}`: an `admit` ticket Baylee Central issued for this gateway (`docs/central-login.md`) | `{token, expires_at, username, display_name, terms_stale?}`; `403` with `ban` for a banned account |
| play as a guest | `POST /auth/guest` `{display_name?, lang?}` | `{token, expires_at, guest, handle}`; `403` when off, `503` when full |
| sign out | `POST /auth/logout` | `204`; a guest is deleted with it |
| leave for good | `DELETE /account` `{}` | `204`; `403` for a banned account |
| who am I | `GET /me` | `{id, email, username, guest, display_name, tag, handle}` |
| who is that | `GET /players/{handle}` | `{id, display_name, tag, handle}`, `400` without a `#`, `404` for nobody |
| decks | `GET /decks` | `[{id, name, format, cards, sideboard, copies, side_copies, identity, commanders, leaders, signature, unplayable, updated_at, sleeve, playmat}]` |
| one deck | `GET /decks/{id}` | `{id, kind, name, format, description, cards:[…], sideboard:[…], commanders:[…], version}` |
| save a deck | `POST /decks` `{name, cards:["N Card Name"], sideboard, commanders, format?, description?, summary?, sleeve?, playmat?}` | `{deck_id}`; `403` for a sleeve or mat the caller did not upload |
| edit one | `PUT /decks/{id}` — same body, and `versioned?` (default `true`) | `{archived}`: whether this save kept the state it replaced |
| throw one away | `DELETE /decks/{id}` | `204` |
| what anybody may play | `GET /decks/shared` | `[{id, kind, name, format, description, cards, sideboard, commanders, version, copies, identity, leaders, signature, unplayable}]` |
| take a copy | `POST /decks/{id}/copy` | `{deck_id}` |
| what it used to be | `GET /decks/{id}/history` | `{version, updated_at, delta, card_count, past:[{version, cards, sideboard, commanders, summary, superseded_at, delta, card_count}]}` |
| one earlier state | `GET /decks/{id}/versions/{v}` | that state's rows in full, plus `current` |
| put one back | `POST /decks/{id}/versions/{v}/revert` | `{version}` — the **new** number |
| upload a sleeve or mat | `POST /images?kind=sleeve\|playmat`, the image as the raw body | `{id, kind}`; `403` for a guest |
| fetch one | `GET /images/{id}` | the stored JPEG |
| what a table wears | `GET /games/{id}/cosmetics`, `Authorization: Bearer <seat token>` | Per-seat optional `sleeve` and `playmat` upload IDs and `event_sleeve` and `event_playmat` metadata |
| present a casual event appearance | `POST /games/{id}/event-look` with the wearer's seat bearer | `{"proof":...}` confirms the native player's short-lived Central invitation. A null proof removes the local appearance. |
| read an equipped casual image | `POST /games/{id}/event-art` with the viewer's seat bearer | `{seat,kind,offset,cached?,variants?,digest?}` returns authorized rendition metadata, one image page or a verified cache digest. |
| the card pool | `GET /pool?lang=de` | `{total, pool_hash, lang, has_text, cards:[…]}` |
| what a pool card is filtered by | `GET /pool/facts?have=` (§"Pool facts") | `{version, formats, sets, verdicts, cards}`; `304` when `have` is the version |
| a card's printings | `GET /printings?card=42` | `{card, english_name, from_catalog, printings:[…]}` |
| tables | `GET /lobby/games?q=&offset=&limit=` | `{games:[{id, name, host, yours, state, seats:[…]}], total, offset, limit}` |
| a socket ticket | `POST /ws-ticket` `{"socket":"lobby"}` or `{"socket":"seat","game"}` (§"Opening a socket: tickets") | `{ticket, expires_in}` |
| the same, pushed | `GET /lobby/ws?ticket=…&q=&offset=&limit=` (websocket) | that page again, on every lobby change |
| open one | `POST /lobby/games` `{deck_id, mode:"ai"\|"open", seats, name, password?, clock?, ai?}` (`ai`: the house's difficulty for `mode:"ai"`, by `AIProfile::NAMED`; `steady` when absent, `400` when unknown) | `{game_id, seat, seat_token}` |
| sit down | `POST /lobby/games/{id}/join` `{deck_id, seat?}` | `{game_id, seat, seat_token}` |
| take the chair you are in | `POST /lobby/games/{id}/seat` | `{game_id, seat, seat_token}` |
| arrange a chair | `POST /lobby/games/{id}/seats/{seat}` `{kind?, ai?, deck_id?, team?}` | the seat |
| choose or assign a seat | `POST /lobby/games/{id}/seating` `{revision,from,to,action}` | the caller's listing |
| stand up | `POST /lobby/games/{id}/leave` | `204` |
| remove a player (the host) | `POST /lobby/games/{id}/remove` `{seat, player}` (§"The host removes a player") | the caller's listing |
| hand a chair to a seat bridge | `POST /lobby/games/{id}/chairs/{seat}/ticket` (§"A host's chair for a seat bridge") | `{ticket, expires_in}` |

Everything but `/info`, the three auth calls and `/auth/config` takes
`Authorization: Bearer <token>`; `/pool` and `/printings` did not until
#270. A refusal is `{"error":"…"}` with a
status, and the string is written to be shown to a player as-is — the lobby
does.

**Playmat composition.** A client can send `baylee-mat-framing: 1`
when reading the table's appearances or an equipped image. A page may too: the
gateway names the header among those it allows. After checking
the seat, a supporting gateway includes the playmat's optional composition
alongside its dimensions and digest. The original wire shape remains
available to clients that omit the header. The same negotiation applies to
the gateway and account transports at Central.

**Event art formats.** An ordinary read still selects the primary image.
For a decoder preferring HEVC, send `variants: true`, `offset: 0` and
neither digest to `event-art`. The response contains only the authorized
primary descriptor `variants.asset` and optional `variants.hevc`. The client
checks the primary against the current chair and selects one descriptor
before requesting any image data. Pin its `digest` on every page and
use `cached` only with that same digest on the first page. The viewer's
seat, wearer's current grant and requested slot are checked on each call.
An old gateway rejects the metadata query with HTTP 422 before serving
any bytes, so the client can use the original primary request. Failed
transfers never trigger a download of the other rendition.

The duel composition locates the focal point in the original artwork. A
protected rectangle can keep significant details in view. Coordinates run
from 0 to 10,000 across each axis starting at the upper left. Up to eight
overrides can use the total seats, the mat owner's team size and the number
of sides. A five-seat, two-team game can therefore use distinct crops for
the team of two and the team of three. The renderer chooses the crop from
the actual seat surface and keeps the artwork's proportions. Unlisted
layouts inherit the duel composition.

**Playing a private library deck.** Opening a game, joining one and choosing
a chair's deck accept `submitted_deck` in place of `deck_id` when
`GET /auth/config` advertises `submitted_decks: true`. Its fields are
`name`, `cards`, optional `format`, `sideboard`, `commanders`, `sleeve` and
`playmat`. Card rows use the saved-deck grammar. Providing both sources
returns 400. Empty-seat and deck-reference requests keep their existing
meaning. The destination gateway checks row limits, commander eligibility,
physical printings, local card blocks and its caller's ownership of every
submitted cosmetic. The room keeps the validated snapshot. No gateway
library row is created. Starting a room checks its current card policies
again. A rematch reuses the snapshot played at that table.

**Importing an existing gateway library.** A linked Central session can
read `GET /decks/private-export` to migrate its own gateway rows. The first
request has no parameters. Each page carries the signed-in Central ID, the
local owner, deck ID, a SHA-256 generation, current head revision and one
version's draft and timestamp. The source gateway scopes both queries to the
authenticated owner and reads head and history in one read-only transaction.
For another version of the same deck send `?deck=<id>&version=<last>`.
After the head use `?after=<id>` for the next deck. A JSON null ends the scan.
A rename or an in-place save also changes the generation. The importer
discards partial contents on a generation conflict. One deck has at most
50 historical versions and the head. The client validates every bounded
page and supplies its authenticated origin for cosmetic and copy references.
Each complete deck and its migration marker publish together to the
encrypted account library. A retry skips previously published generations.
The original gateway rows stay available to their owner.

**A card row may be written either way a card is printed.** `1 Sheoldred` and
`1 Sheoldred // The True Scriptures` are the same row: the first is what this
pool calls the card, the second is Scryfall's spelling and what a deck site
exports. A **back** face is not accepted and deliberately so — 21 of the 874
two-faced cards have a back that is a card of its own, so `Demonic Tutor`
must keep meaning Demonic Tutor and not the modal DFC behind it. Nor is the
name split: `Lightning Bolt // Anything` is not a card and is refused like
any other name nobody prints.

**A refused card row says which of two things went wrong.** A name is
resolved against the compiled pool, and a miss used to be `unknown card`
whether the name was a typo or Black Lotus. This build compiles 2716 of the
33 694 cards the ledger numbers, so the second case is 92 % of the real cards
a player might type — and `unknown card` is precisely the answer that rules
out what is true, sending them to look for a spelling mistake they did not
make. A name the pool misses is now asked of `baylee-cards-index`, which
numbers every card there is, and a real one answers `that card exists but
this server cannot play it`; the commander field says the same and keeps
`unknown commander` for a name that is nothing. The deck is refused either
way — this reports the problem and does not remove it — and a deck that
imports cleanly never reaches the second lookup at all, because it is only
asked where the first has already failed. `docs/card-identity.md` is
normative, including why it is a second function rather than a widening of
`by_name` and why it reads a two-faced card's name in two tiers.

**A deck has a kind, and only one of the three has an owner.** `account` is
a player's own; `preconstructed` is a retail product; `house` is what this
project publishes to be played with. The database holds both halves of that
with a `CHECK` — `(kind = 'account') = (account_id IS NOT NULL)` — so a
house deck cannot acquire an owner and a player's deck cannot lose one, and
`GET /decks` (yours) and `GET /decks/shared` (everyone's) are two questions
rather than one filtered list. `POST /decks/{id}/copy` is how the second
becomes the first: the copy is an ordinary deck of the caller's own, naming
what it came from as `copied_from` plus `copied_version` — the *state* that
was copied, so it still says what it came from after the original has moved
on. A copy starts with the generated card back and is dressed like any
other deck (§"Sleeves and playmats").

**A precon the build no longer plays is withdrawn, not deleted.** The
`preconstructed` decks are synced from the lists the build plays as the
gateway starts (`docs/precons.md` §"House decks"). One that leaves those
lists keeps its row with `offered = false`: `GET /decks/shared` no longer
lists it, `POST /decks/{id}/copy` answers **410**, and `GET /decks/{id}`
still reads it, so the copies taken of it still name what they came from.
It comes back as the same deck when the build plays it again.

**A deck's history is what it no longer holds.** The deck row is the
present and carries `version`; `deck_version` holds only states that have
been left behind, so the two can never disagree about what the deck holds
now — and `GET /decks/{id}/history` therefore returns the past *underneath*
a `version` that is the deck itself. A save that changes no list writes no
version. `POST /decks/{id}/versions/{v}/revert` is **not** a rewind: it
saves version *v*'s lists as a new change, archiving the present exactly as
any other save does, and answers the new number. So a revert is revertible
and nothing in a history is ever rewritten — which is also why
`(deck_id, version)` is a primary key with no `ON CONFLICT`: a racing save
fails loudly rather than quietly writing a second past. A deck keeps its last
50 past states: the save that writes a newer one lets go of the oldest, and
the version numbers go on, so a state gone is `404` and no number comes back.

**A builder session is one entry, written by its first change.** The client
auto-saves every edit, and a row per edit would bury the ones worth going back
to, so `PUT /decks/{id}` takes `versioned: false`: the deck is updated where it
stands and no row is written. A session sends the default until an answer says
`archived: true`, and `false` from then on. The row is written *first* so that
nothing has to go right later: whether the session ends in Back, Discard, a
sign-out or a crash, what the deck held before it is already in the history.
What a row holds is only ever read from the deck, in the save's transaction;
no field of a body can put lists into a history, where a revert could fetch them
back past `validate_deck`. A session that changes a list and changes it back
leaves an entry equal to the head; a history is never rewritten to hide one.

**What each save changed (WG-6).** Every `past` row, and the head, carries
`delta: {added, removed, count, printing, finish, language, note}` against
the state before it (`null` on the oldest, which has none) and
`card_count: {main, side}`. Both are computed from the stored rows on each
read by `baylee_core::deckdiff`, the classifier the client's history sheet
draws its rows with, so the line on a version and the rows under it agree:
rows are keyed on the card name per zone, so a foil change is `finish: 1`,
never a card removed and one added. `added` / `removed` count copies (a
count change counts its difference), the other five count changed rows;
`card_count` sums copies, not rows (`cards` / `sideboard` stay row counts).
Additive: a client that predates them ignores both.

`commanders` is a list because of the partner rule (CR 702.124), and the
gateway checks it: at most two, each one a card the rules may seat, and the
pair itself legal under `baylee_cards::decks::may_lead_together`. A `/pool`
row carries `commander` as *eligibility* and no `PartnerKind`, so the
builder can still only name one — the pool row is the thing to widen.

**`GET /decks` says what a player picks a deck by (#254).** `cards` and
`sideboard` count stored *lines*, which is what the store holds: `4 Lightning
Bolt` is one. `copies` and `side_copies` count cards. `identity` is the
deck's colour identity as `WUBRG` letters, empty for colourless: its
commanders' together (CR 903.4) when it has any, else every main-deck card's
it can name, which is the colours the deck plays. `leaders` pictures each
commander, in the order of `commanders`, as `{name, scryfall_id, lang,
finish, has_back_image?}`: the printing its own row names, else the one the
registry references, and `has_back_image` is left out when false. All of it
is read from the rows by `baylee_cards::digest`, which the client's offline
lobby answers the same request with. A row this build cannot parse or name
counts where it can and is skipped otherwise, rather than refusing the list.
An older gateway sends none of these fields, and the client reads their
absence as empty.

**And when it was saved, what of it will not play, and its picture (WG-3).**
`updated_at` is the last save, in unix seconds (the list is ordered by it,
newest first). `unplayable` counts the main deck's copies this build cannot
play: a card the registry holds only as a stub, or one it does not know; the
sideboard is not counted. `signature` is the picture of a deck **without**
commanders, shaped as a `leaders` entry: its most expensive non-land card by
the front face's mana value, the first in the deck's order on a tie, in the
printing its row names; `null` for a deck with commanders (its `leaders` are
its picture) and for one of lands alone. `signature` and every `leaders`
entry carry `artist`, who painted that printing, from the gateway's catalog
(one query for the whole list); it is left out when nobody knows — no
catalog, a catalog that lacks the printing or is down, the offline lobby —
and a client shows a printing's `art_crop` only with its artist credited,
so no `artist` means no art. All four are added fields, read as empty when
absent.

**`GET /decks/shared` says the same (WG-3b).** Each house deck carries
`copies`, `identity`, `leaders`, `signature` and `unplayable`, read by the
same `baylee_cards::digest` and credited by the same one catalog query, so
a house tile pictures its deck by the rule a player's own tile does. Added
fields; an older client ignores them.

**`POST /lobby/games/{id}/seat` is the way back to a chair you are already
in**, and it is not a join. It names no deck, moves nobody, and changes
nothing another player can see; it asks one question — is this account
sitting here — and answers the same `{game_id, seat, seat_token}` a join
does, so everything downstream of a seat ticket is untouched. It answers in
`waiting` **and** in `playing`, refusing a game that is `over`, a participant
whose participation ended, and unclaimed rematch reservations, because
a running game is when it matters: the gateway keeps only a seat token's
hash, so a client that restarts has lost its ticket for good, `join` then
refuses with "you are already at this table", and the player is left watching
their own table run without them. Everything else about reconnecting was
already built and all of it hung on that one secret — the engine holds the
chair open (`Deadline::StandIn`, `Session::stand_in`, `SeatAttached`) and the
client re-dials on a schedule (`baylee-client-core/src/reconnect.rs`).

A client restarted into an update (`docs/client.md` §"Restarting into an
update") comes back through this route too: it carries the account's
session across the restart and never the seat's token, and asks for the
chair it left before any other (`gateway/tests/e2e_resume.rs`).

Asking replaces the chair's secret rather than handing out a second one. That
is the right way round: the seat's ticket is whatever was issued last, so a
copy kept by some older client cannot go on answering for a seat its owner
has taken back. The cost is that a player with the table open in two places
keeps only the newer one, which is the same rule a password reset follows.

`GET /lobby/seats` discovers the authenticated account's claimed, resumable
chairs independently of public lobby pagination or search. It answers
`{seats: [{game_id, seat, playing}]}` with at most 32 rows: running games first,
then creation time descending and game ID ascending. It contains no account
names, decks or capabilities. The client accepts at most 16 KiB, canonical UUID
game IDs, seats 0–7 and unique game IDs. After login and deck restoration it
discovers its chairs before asking for a public lobby page. A replacement
device therefore needs only its fresh account authentication; no previous
session, game ID or seat token is needed.

Protocol 36 requires `SeatParticipationEnded` from the authenticated engine
link. The gateway never accepts a client's assertion that participation ended.
An unfinished running participation blocks creating, joining, starting or
rematching another game on that gateway with HTTP 409. A confirmed concession
or elimination releases that player immediately; a house-held chair is also
released when no human remains playing. Other gateways are independent.
Both competing room starts recheck all seated accounts under the lobby lock
immediately before becoming running games. Waiting rooms alone impose no hold.

Each seat socket has its own generation. Ownership checks and engine enqueues
are serialized under the lobby lock: a delayed old attach, action, resync or
disconnect cannot replace or detach the current socket. Terminal participation
cannot acquire or exercise a seat capability again. Already queued final views
may still be delivered to its existing connection.

At a running table of three or more seats, an eliminated player can stay on
their existing socket to watch. It receives the same seat's views, with the
same visibility rules. It grants no other perspective or spectator ticket.
Binary input crossing the engine's `SeatParticipationEnded` in flight still
spends the socket's allowance and is discarded at the gateway. The session,
seat token and socket generation must still be valid. A lost or lagged stream
cannot reconnect or request resynchronization from that terminal seat.
It does not keep a stand-in timer running for an absent last player.
Closing this read-only stream emits no new connection-loss event and
hands no chair to the house. The socket drains pending final views when
the engine finishes or disconnects.
An explicit `/lobby/depart` revokes the active socket and pending admission
before handing a chair to the house. It skips seats already released by
the engine.

`/pool` is the deck builder's card list. It answers a signed-in session
only (#270), as `/pool/facts`, `/printings`, `/catalog/text` and `/art` do: its rows carry
the catalog's text and names, which are Scryfall's data, and one rule for
every route that answers such data is simpler than an exception. A guest's
session is enough. The client fetches it once a session and forgets it at
sign-out; offline play builds from its own registry and asks nobody.
Each row carries the registry `index` (the rules identity a saved deck line
resolves to), the printed characteristics, and `coverage`
(`implemented` / `partial` / `unimplemented`) with the author's `note` — a
builder that offered a stub as though it played would be lying. `name`,
`type_line` and `oracle_text` come from the catalog when the gateway has one,
in the language `lang` asks for, falling back field by field to English;
`english_name` never does, because that is what a deck row is written with.
`has_text` says whether rules text was available at all. The whole pool is a
few hundred rows, so it is sent whole and filtered in the client; `total` and
`pool_hash` are there for the day it is not.

A row whose card's printed mana abilities name some kind of mana carries
`produces`, those kinds as `WUBRGC` letters in that order (WG-4,
`baylee_cards::produces`): `"G"` for a Forest, `"WU"` for a land with the
Plains and Island types, `"C"` for a Sol Ring. It is what the words say,
whatever the ability costs or does beside the mana, and what only a game
can answer (a Command Tower's commanders, a chosen colour) is left out
rather than guessed. Absent for every other card.

Each row also carries `oracle_id` and `alt_names`: the card's other names in
the served language and English, and, for a card with two faces, its whole
`A // B` spelling. That is what lets the builder show **one row per card** and
still find it when a player types the name on the card in their hand:
searching printings instead would list the same card once per set it appeared
in, which is the wrong answer to "do I own this". A search matches the
client's language and English and no other, so a name in any other language
goes to `foreign_names`, which a pasted deck line is read against and no search
is. Both are omitted when empty.

A row whose card has printings under a **flavor name** — Scryfall's
`flavor_name`, the in-world name a Universes Beyond or Secret Lair print
carries instead of the card's own (TLE 61 is Valakut, the Molten Pinnacle,
printed as "Volcano of Roku's Island") — carries it in `flavor_names`, and one
that another card prints too in `shared_flavor_names`. Both come from the
catalog (`Catalog::flavor_names`), are omitted when empty, and are only a way
*in*: a search finds the card by either, a pasted deck line resolves to it
through `flavor_names` alone and only after every real name has been asked,
and the row keeps its Oracle name and the registry's own printing; a line
typed by flavor name takes the card's own name and does not carry the flavor
print (its set, number and id are dropped). A flavor name
that folds (`catalog_norm`) to any card's Oracle name is no alias and is not
sent, so an alias never shadows a real name; sharing is decided over the
whole catalog, because the other card may be one the pool lacks. A gateway
with no catalog, and an offline client, have none.

The whole spelling is there **without a catalog**, because it comes off the
registry rather than out of an ingest — the same reason `POST /decks` takes
that spelling either way, and the two had drifted apart: the route accepted
`Agadeem's Awakening // Agadeem, the Undercrypt` while the search box could
not find it, which only shows up when somebody uses both halves. One string
also answers the **back** face, because the builder's search is a substring
match: a player who knows that card as the land it becomes types "Agadeem,
the Undercrypt" and finds it, and nothing has to carry that name separately.
A search may do this where a deck row may not — a row has to *resolve* to one
card, so `Demonic Tutor` stays Demonic Tutor there (`docs/card-identity.md`),
while a search *offers*, and showing every card that prints a name is what a
search is for.

Two more flags say what is on a card's **sides**, and they are two because
they are two questions. `has_back_image` is whether Scryfall serves a second
picture for the printing this pool pinned — what the preview and the hover
overlay need, because the URL they would otherwise build answers 404.
`double_faced` is CR 712.1, "a Magic card face on one side and either a Magic
card face or half of an oversized card face on the other. (It does not have a
Magic card back.)", in three kinds: nonmodal, modal and meld. That is what the
builder's `is:dfc` filter means, and it is a claim about the printed card
rather than about what a client can draw. Both are omitted when false.

They differ by the **meld** cards, which are double-faced and have no back
image, because Scryfall keeps a meld back as a card of its own rather than as
a face — 110 against 108 in this pool. One field answered both until it was
found to be neither: it was `def.faces.len() > 1`, a count of what the build
compiled, and it said yes to nine Adventures and two Splits, which print both
halves on one piece of card. Read off the printing's `image_uris` now, and not
off the layout, because an Adventure *can* be printed double-faced and the
layout would then be wrong in the other direction.

`GET /printings?card=<registry index>` is the other half of that trade: the
list stays short by naming cards, and a player who wants a particular piece of
cardboard asks for it. The answer is every printing of that card the catalog
knows — set, collector number, language, rarity, artist, frame effects, and
`finishes`, which is the list `docs/deck-format.md`'s `*F*` / `*E*` may name.
Newest set first.

Without a catalog it is **not** an error: the answer carries the one printing
codegen recorded, in English, plain, and `from_catalog:false`. A picker that
had to handle a `503` here would need a second code path for every gateway
without a database; one that always gets at least one printing does not, and
the deck row it writes is the same row either way. A card outside the registry
is a `404` — the question was about something this build cannot play.

Two distinctions the client has to keep straight. A `401` on a *signed*
request means the account token is spent (sign out and start over); a `401` on
the sign-in form means the password was wrong. And the seat token is not the
account token: it is scoped to one seat at one game, so losing it costs a game
rather than an account, which is why it is the only one that ever appears in a
URL.

`seat` in the answer is a hint. The table states which chair this is, in the
opening payload below, and the client believes the table.

### Sleeves and playmats

A deck carries two pictures: the back its cards are seen from, and the mat its
controller plays on. Both are optional, both are `Deck` fields (`sleeve`,
`playmat`) holding the id of an uploaded image, and a deck with neither is the
ordinary case — the client then draws the *generated* back from
`tabletop::card_back`, which is what `docs/legal.md` §2 requires: the printed
back of a Magic card is somebody's trademark, and arithmetic is nobody's.

Uploading is `POST /images?kind=…` with the picture as the raw body — one
field needs no multipart parser — and it takes an account, so filling the disk
takes an account first; a registered one, since a guest's upload is refused
(§"Playing as a guest"). What comes back is a content hash, which makes the
same picture uploaded twice one file and makes `GET /images/{id}` cacheable
forever. An image is stored at exactly one size per kind (a sleeve at 488×680,
the same pixels as a card face; a mat at 1024×512), re-encoded on the way in
rather than served as it arrived — an upload is otherwise a way to hand every
other player at the table an arbitrary file to decode.

A deck wears only pictures its player uploaded: `POST /decks` and
`PUT /decks/{id}` answer `403` `that picture is not yours` for any other id
(#292). The ids are no secret, since every seat at a table is told them, and
without the check having seen a picture would be enough to wear it. Uploading
the same picture makes it the uploader's too. Whether the file is still there
is not asked: a sleeve that is not there draws the generated back.

The shape is settled **twice**, on purpose. The client's crop tool
(`client-core::crop`) is where a player chooses which part of their picture is
used, and it sends a rectangle already of the target's shape; the gateway then
centre-crops whatever reaches it before scaling, because `resize_exact` on its
own squashes and not every upload comes through that tool. The two agree by
construction rather than by luck: both derive the width from the height with
the same integer division, so a picture the tool cut is its own centred crop
and the gateway finds nothing to do. Two roundings that merely agreed to
within a pixel would still trim a column off every deliberate framing.

Cosmetics never enter the engine. `GameStatic` is rules data, and what a seat's
cards look like from the back changes no rule, so a client asks the *gateway* —
which already knows every seat's deck — with the seat token it is already
holding. `VIEW_VERSION` is untouched by any of this, and a client that does
not ask simply plays with generated backs.

### The host removes a player

The host of a waiting room may take a seated player's chair back
(owner, 23.12.2026): `POST /lobby/games/{id}/remove` with
`{"seat":2,"player":"Alice#af03"}`. `player` is the handle the listing gives
for that chair. A chair is only a place, so a player who moved, or left and
was followed by somebody else, is not removed by mistake: `409`.

- **Where.** A room that waits and has a host. Never once the game has
  started, never the host's own chair, never one an AI or a seat bridge
  plays (the host arranges those), and never a ranked match, a Tower run, a
  challenge, an Adventure encounter or a lab table. A draft's matches are
  made running, so they never wait. The listing says it chair by chair:
  `seats[].removable`, only to the host and only when true. A gateway from
  before this call never says it, and a client then offers nothing.
- **What happens** is what happens when the player stands up
  (`LobbyGame::leave`): the chair is open, its seat token is dead, a seat
  bridge they had seated goes with them, and the table's chat ends for them.
  A reserved chair of a rematch room can be freed the same way.
- **What the player is told.** Their own listing, and nobody else's, carries
  `removed` on the table's row, a number a later removal at the same table
  exceeds. It goes when they sit down there again. A client whose player
  waits at that table gives the seat up and says that the host did it. It
  never concludes that from a chair that is merely gone: a listing can be
  older than the seat.
- **No list of people kept out.** They may sit down again. What bounds the
  loop is the limit on chair actions: 30 removals a minute for each host
  (`429`).

### Leaving, and losing the connection

Closing the application and explicitly leaving a table are different
actions (owner, 19.10.2026). Window close, macOS Quit, an update restart,
network loss and a crash all preserve the running game's reconnect path.
A waiting room has no engine to hold a chair, so its separate grace period
still applies. The gateway distinguishes these two cases:

**Leaving on purpose.** The explicit table-leave action sends
`POST /lobby/depart` with its session. Application shutdown never sends
this request, including a direct Bevy `World::clear_all` during macOS Quit.
The gateway acts at once (`204` whether or not there was anything to
leave): it stands the account up from every **waiting room** exactly as its
own `POST …/leave` would (`LobbyGame::leave`: the room passes to whoever has
been there longest, or closes when nobody is left; every lobby feed is
pushed the change), and tells the engine of every **running game** it sits
in `SeatDetached { left: true }`. The engine hands the chair to the house at
once if another player's chair is still answered by a player, and otherwise
concedes for every chair the house holds, which ends the game.

**Losing the connection** (window or application close, a restart, a crash,
the network, a lid closed). No departure request is sent, so the gateway waits:

- *Presence* follows the sockets with no grace. Unless a seat bridge
  is playing for the account, `players_online` drops the moment its last
  lobby, social or player seat socket closes. Holding a disconnected
  player's chair does not keep the player online.
  A lobby socket is pinged every 20 s and taken for dead after 50 s without
  a word (a pong counts), so a line that vanished without a FIN is found
  too. The client holds the lobby socket on the table screen and in the
  deck builder (a player changing decks has not left their room).
- *A waiting room* keeps the chair for `BAYLEE_ROOM_GRACE_SECS` (default
  **60 s**, `1..=600`, anything else refuses startup) after the account's
  last socket closed (`departure.rs`). Long enough for a restart into an
  update, which walks back into its room, and a Wi-Fi that dropped; a
  socket opened in between cancels it, and a later closing arms its own.
  When it falls due the player leaves the room as above.
- *A running game* is the engine's (`EngineRunner::clocks`):
  - With **another player at the table** (a chair answered over a socket,
    with its socket open), every seat still here is told at once in the log
    (`LogEvent::ConnectionLost { player, wait_secs }`, "… lost the connection
    – waiting 3:00 for them to reconnect"), and the lost seat, when it is
    asked, is on the reconnect window (`Deadline::StandIn`). When it runs out
    the house plays the chair (`Session::stand_in`) until the player is
    back; their socket returning hands it back (`Session::hand_back`,
    `LogEvent::Returned`). The window is the table's
    `reconnect_window_secs`: what the room named, else
    `BAYLEE_RECONNECT_SECS` on the gateway (default **180 s**, owner
    10.10.2026; `10..=3600`). It counts from the **loss**
    (`Session::reconnect_deadline_ms`; the engine arms the seat's
    `Deadline::StandIn` with what is left of it whenever the seat is asked;
    a ranked duel also counts it across losses, §"Gateway-hosted ranked
    duels"),
    and every seat still here is shown it live: `PlayerView::lost`
    (`LostSeat { seat, remaining_ms }`, relative to the view like
    `PlayerView::clocks`; `None` while paused) draws a banner over the table,
    "… lost the connection – waiting 2:41", ticking once a second, then "the
    house AI plays for …" once the window is out, gone when they are back.
    The lost player's own client says which of the two it is: the house
    plays after the wait while another player is at the table
    (`Phrase::LinkStandIn`), the game is paused otherwise
    (`Phrase::LinkPaused`).
  - With **nobody else at the table** (only AI chairs, or every other
    player gone too) the game **pauses**: no decision clock, no reconnect
    window, and the house moves nothing, so the table stands at the lost
    player's question (`wait_secs: null`, "the game is paused until they
    reconnect"). The only clock is the table's hold (`Deadline::Hold`,
    `HOLD_SECS` = **24 h**): a day with nobody at the table and the house
    concedes for every absent player, ending the game. A restart of the
    gateway begins that day anew: the game goes on from its record in a new
    engine process.

`docs/client.md` §"Restarting into an update" still holds: the restarted
client asks for its chair again (`POST …/seat`) inside the window, and a
paused game simply goes on.

### Ban lists

What a table holds a deck to (`docs/banlists-and-formats.md`). All of it is for
a signed-in session, a guest's included, and it is new routes and additive
fields: `PROTOCOL_VERSION` and `VIEW_VERSION` do not move.

```
GET    /banlists                   the official lists and the caller's own
POST   /banlists                   {name, format, copy_of?, entries?}: a new list
GET    /banlists/{id}              a list and every card on it
PUT    /banlists/{id}              {name?, format?, entries?}: all of it or none
DELETE /banlists/{id}              204
POST   /lobby/games/{id}/list      {rules} or {list_id?, format?}: the host picks
GET    /lobby/games/{id}/list      the table's list (`?format=` of several), for those at the table
```

```json
{"id": "019…", "name": "Kitchen table", "format": "commander", "builtin": false,
 "mine": true, "version": 4, "updated_at": 1793810327, "cards": 1,
 "entries": [{"oracle_id": "…", "status": "banned_as_commander",
              "index": 229, "name": "Sol Ring"}]}
```

`status` is `banned`, `restricted` (one copy) or `banned_as_commander`. A list
keys on the oracle id; `index` is `null` for a card this build has no definition
for, and such a card stays on the list. `baylee_cardtext::{ListBody, ListRow,
ListEntry}` are the shapes both ends link.

A row of `GET /banlists` also carries `indices`, the registry index of each of its
cards this pool holds, sorted, so a client can answer `list:` for every list it may
read from that one answer; a list with none leaves the key out.

**An official list** (`builtin`) is one row per format the feed names, brought in
step with `card_legalities` when the catalog's stamp moves: the pool's cards it bans
or restricts, read by whoever asks, written by nobody. `PUT` answers `403`,
and `DELETE` `404`, because it is nobody's. European Highlander's (`highlander`)
follows its council instead of the feed: the pool's cards the council bans, and
those of the categories it bans. Without a catalog it is the only one.

**An own list** is its owner's alone. A list that is not the caller's and one that
does not exist answer alike, `404 no such list`, on every route, so an id proves
nothing. Nothing on any route says whose a list is; `mine` is "is it yours".
`copy_of` takes an official list or one of the caller's own, and a copy stands on
its own after that. A list holds at most 2000 cards and an account 50 lists; a
name is 1 to 60 characters; a format reads as a key (`freeform` for none).

`version` counts up with the cards and the format, not with a rename, and an
ingest that changes nothing moves nothing.

**A table.** `POST …/list` is the host's. It says which formats the table admits,
whose bans hold for each, and whether they must be kept:

```json
{"rules": {"formats": [{"format": "modern"},
                       {"format": "commander", "bans": "list", "list_id": "019…"},
                       {"format": "pauper", "bans": "none"}],
           "bans": "format", "strict": false}}
```

- `formats`: at most 8, each once. None leaves the table to its setup, as it always
  was: every deck to the format of the host's deck, or at a `mixed` table each to its
  own.
- `bans` (`baylee_cardtext::BansFrom`): `format`, the format's own; `none`, only its
  size and card pool; `list`, what `list_id` says in the place of the format's bans.
  It stands for every format without a `bans` of its own. A format's own list is for
  that format or for `freeform`; the one for all may be any.
- `strict`: a deck that breaks them is turned away. Off, its chair warns and the game
  starts all the same.
- A list is one the host may read, or one the table already has: a room handed on
  with its first host's list stays as it is when the next one changes the rest.

`{list_id?, format?}` is the same from a client before 0.5.0, and never sent beside
`rules` (`400`): a list is one format, strict (absent, the format is the list's; it
must be the list's unless that is `freeform`), a format alone only warns, and neither
takes it all away. A change of any kind takes back every chair's ready. The listing
says, on every row:

```json
"rules": {"format": null, "list": null,
          "terms": {"formats": [{"format": "modern"},
                                {"format": "commander", "bans": "list",
                                 "list": {"builtin": false}}],
                    "bans": "format", "strict": false}}
```

`terms` (`baylee_cardtext::TableTerms`) is all of it; an absent field is left out. A
gateway before 0.5.0 has no `terms` and takes no `rules`: it passes over the field
and takes the table's list away, so a client that finds no `terms` on a row sends the
two old fields. `format` and `list` stay for the clients that read only those:
`format` is the one format admitted and `list`
(`{"builtin": false, "name": null, "version": null, "frozen": false}`) the one list
every deck must keep to. At a table they cannot describe (several formats, a list
that only warns) they are `null`, which such a client reads as a table that takes
every deck, and the gateway tells it at the door where that is not so.

**Which format a deck is held to.** The one its player gave it, where the table admits
it; any other deck to the first admitted format whose sizes it has (cards, sideboard,
a commander or none), in the host's order. Its cards and the host's lists decide
nothing here: a deck that moved to another format as a list is edited would tell the
host what is in it. Two-Headed Giant reads every deck as Commander with sixty life and
a Commander deck as `freeform` with thirty.

Anyone who can see the table sees that it has a list and whether it is official,
because deciding to sit down means knowing that. What an own list is called, its
`version` and its cards are for those at the table (`GET …/list`, a `403` for
anyone else); its `id` is for the host alone, to send it again. A room holds its own copy, read again before every check while it
waits: its owner editing the list reaches a waiting room, and deleting the list
or the account leaves the room the copy it last read.

**The check** is `baylee_cards::formats::validate`, against the list and the
format, the gateway's own and the one that counts. It stands at every door a deck
comes through: `POST …/join` (after the password, so a locked room says nothing to
a stranger), `POST …/seats/{seat}`, a seat bridge's own deck as it redeems its chair,
`POST …/ready` and the start. Only a `strict` table turns a deck away there.
Missing catalog verdicts and an unknown shape do not refuse a casual seat.

**Casual format warnings.** A claimed participant in a waiting room can see
`seats[].deck_warning` in the HTTP and socket listings. A clean check omits
the field. The gateway checks the format the deck is held to (above). A
freeform host deck leaves that choice to the other seats. Two-Headed Giant
supplies its variant's additional checks.

```json
{"deck_warning":{"format":"standard","problems":[{"kind":"too_many_copies","card":229,"have":5,"limit":4}],"unchecked":false}}
```

The gateway resolves deck rows and retains the report with the chair.
It checks again on deck selection, room format changes and readiness.
`problems` names only violations, including those in the sideboard and
command zone. `unchecked` signals incomplete catalog or shape coverage
without sending any unchecked card identities. When the entire format
column is unavailable, the response also sets `catalog_missing: true`.
With Emperor's official range, `emperor: true` means a card in the deck,
command zone or sideboard prevents the start. The warning names no card
and applies even when the room allows format violations.

Under a list its host wrote, the public warning holds a deck to the format's
size and pool alone: that list stands in for the format's bans, and what it
says of a deck goes to the deck's player only. Participants see the offending cards in the deck's declared
format or one the player confirmed by selecting a deck or saying ready.
After a host changes formats, the owner immediately sees the new card
details. Other participants see size and leader counts, plus the reasons
in `hidden` once per category. Its possible values are `banned`, `restricted`,
`not_legal`, `too_many_copies`, `outside_identity`, `leader` and `room_list`.
The array is omitted when empty. A private house list can only add
`room_list` to other participants' warnings, regardless of which cards or
how many it affects. `off_list` is `true` only where the table is `strict`
and would turn the chair's deck away.
Observers, unclaimed rematch reservations and running games receive none.

A deck turned away is a `409` that says why, to the player whose deck it is:

```json
{"error": "the deck “Ringed” does not keep to the list “No rings”: Sol Ring",
 "refused": {"list": "No rings", "format": "commander",
             "problems": [{"kind": "list_banned", "card": 229},
                          {"kind": "wrong_size", "have": 60, "need": 100}]}}
```

`kind` is one of `baylee_cardtext::Problem`'s, and the client words it; `error` is
for one that cannot. A seated deck the list later rejects stays in its chair and is
refused at its next ready. At the start a deck that no longer passes loses its
chair's ready and the `409` names the seat and never the cards: the host does not
read another player's deck. A table that only warns starts.

**Frozen.** `POST …/start` writes the version the decks passed onto the game, and
nothing reads its lists for it again: an edit, a deletion or an ingest cannot reach
a running game, whose row says `"frozen": true` and whose `GET …/list` answers that
version. A rematch is a new game and reads the list afresh.

**A deck is never refused for being illegal.** `POST /decks` and `PUT /decks/{id}`
ask only what a game could not be built from: a line that does not read, a card
this pool lacks, 250 cards a list. Copies and who may lead are the format's
questions, and `GET /decks` says how each deck stands in its own format now, so one
that became illegal later is told:

```json
"legality": {"standing": "illegal", "problems": [{"kind": "banned", "card": 229}]}
```

`standing` is `legal`, `illegal` or `unknown` (no catalog, or a format whose shape
this build does not know). A deck of `freeform` has nothing to keep to.

### The formats' lists and their changes (`GET /bans`)

What each paper format takes, bans, restricts or has on trial today, and what
changed since this gateway began to watch. It is for the client's "Ban lists"
page, for the website and for the runner that asks before each game whether a
language model's deck still stands. It needs **no session**, writes nothing and
holds nothing about a person. New with 0.5.0; a gateway before it answers `404`.

```
GET /bans                        everything, about 60 kB
If-None-Match: "<version>"       304 with no body while nothing changed
```

```json
{"version": "b768281be93d5f67",
 "formats": [
   {"key": "highlander", "name": "European Highlander",
    "version": "03d1c8a94e77b2f0",
    "rule": "Cards from every paper set, one copy each except basic lands.",
    "deck": {"cards": 100, "exact": false, "copies": 1, "sideboard": 0},
    "changed": "2026-11-15",
    "source": {"name": "European Highlander Council",
               "url": "https://europeanhighlander.eu/rules/"},
    "read": "2026-12-24", "history_from": "2026-11-15",
    "banned": [{"name": "Ancestral Recall", "index": 229},
               {"name": "Chaos Orb", "group": "dexterity"}],
    "restricted": [],
    "trial": [{"name": "Skullclamp", "index": 4711,
               "since": "2026-11-15", "until": "2027-02-15"}]}],
 "changes": [
   {"format": "highlander", "name": "Skullclamp", "index": 4711,
    "was": "banned", "now": "trial",
    "since": "2026-11-15", "until": "2027-02-15", "seen": "2026-11-15"},
   {"format": "modern", "name": "Example Card",
    "was": "legal", "now": "banned", "seen": "2027-01-20"}]}
```

`baylee_cardtext::BansBody` is the one type both ends link. An absent field is
left out and never `null`; a reader passes over a field it does not know. Every
date is a UTC day, `YYYY-MM-DD`.

| Field | Says |
| --- | --- |
| `version` | 16 hex digits of a hash of the rest, and the `ETag` |
| `formats` | in the order to offer them: `standard`, `pioneer`, `modern`, `legacy`, `vintage`, `pauper`, `commander`, `duel` (Duel Commander), `highlander` (European Highlander), then any other paper format. No digital format, and not Old School, whose verdict hangs on the printing. |
| `name` | the format's English name, for a reader that has no word of its own for `key` |
| `version` (of a format) | the same kind of hash over this format alone: it moves when its rule, a card or a day of it does, and not when it was only read again |
| `rule` | which cards the format takes, in one English sentence of our own, for a reader the list is too long for: "Cards from sets since Eighth Edition (2003), except the banned ones." Standard's names its oldest and newest set and follows the rotation. |
| `deck` | the size of the main deck with its commanders, whether that is the exact size or the least, the copies a card without a text of its own may have, and the most a sideboard holds; left out for a format whose shape this gateway does not check |
| `changed` | the day of the newest change of this format in `changes`: its `since`, else its `seen`; left out while there is none |
| `source` | who the list was read from, by name and address, to be shown with it. `official`, of the same shape, is the format's own page where that is another one. |
| `read` | the day the source was last read and said this; left out until it was read once |
| `history_from` | the first day a change of this format could be seen. **What came before is not known here and is not in `changes`:** a card without `since` or `seen` was on the list on that day already. Left out by a gateway whose catalog was last filled before 0.5.0. |
| `banned`, `restricted`, `trial` | the cards, by English name. `restricted` is one copy a deck. `trial` is legal for now and says until when. |
| `banned_as_commander` | cards a deck may hold and not be led by; left out where there are none. Only `duel` has them. The card feed calls them "restricted" there; it is not one copy a deck. |
| `index` | the registry index `GET /pool` numbers the card by, where this gateway plays it |
| `group` | why the list bans a card where it says so: `dexterity`, `policy` (cards taken out of every format for what they depict) or `category` (ante, Conspiracy, stickers and Attractions). Only `highlander` has them. |
| `changes` | the newest first, at most 200, over all formats |
| `was`, `now` | `legal`, `banned`, `restricted`, `banned_as_commander` or `trial` |
| `since`, `until` | a day **the source itself names**. Neither the card feed nor the council gives one for an ordinary ban, so most changes have none. |
| `seen` | the day this gateway first read the change. Say "seen on", and not "banned since", where `since` is missing. |
| `read_by` | `assistant` where Central's assistant read the page because the gateway's own reader could not. The answer passed the same checks. Left out otherwise. |

A list holds every card its source names, with `index` left out for one this
gateway has no card for, so it is the whole list and not the pool's part of it.
Names, verdicts and days are all it sends: no Scryfall id, picture, text, set or
price (`docs/legal.md` §3). A card that enters a format with a new set or leaves
it by rotation is no change of a list and is not in `changes`.

The answer is the same for every caller: `Cache-Control: public, max-age=300`,
`Access-Control-Allow-Origin: *`, no cookie read or set. An address (an IPv6
address per /64) has 60 requests a minute, then `429` with `Retry-After`. A
gateway without a card catalog answers `highlander` alone.

### Which clock a table plays at

Every game this gateway hosted ran the same clock — 600 s to decide and 60 s
to reconnect — because nothing between a room and a `GamePreset` ever wrote
`HouseRules`. **The wire was never the missing part:** the gateway sends the
whole preset to the engine as JSON, house rules included, and gamehost has
always decoded them. What was missing was a way to say which one.

`HouseRules.starting_player` is `null` for a game that chooses its starting
seat uniformly from the preset's seeded RNG. An explicit non-negative seat is
accepted only for controlled games and is range-checked at setup. Old records
without the field keep historical seat 0; the protobuf path always starts a
new game with the seeded choice.

`HouseRules.auto_discard_empty_optional_triggers` is `true` in a new game: an
optional trigger whose empty target answer provably has no effect and no
follow-up question leaves the stack without resolving. Records without the
field read it as `false`, preserving the target questions their historical
inputs answer; the protobuf path enables the new behavior for every new game.

`POST /lobby/games` takes `clock` (a name) and, overriding it,
`decision_timeout_secs` and `reconnect_window_secs`. Nothing said is the
first row, `classic`: three minutes a decision since 08.10.2026 (the owner;
it was `casual`'s ten until then), the same number as `HouseRules::default`
(`DEFAULT_DECISION_SECS`), so a table opened without a room plays it too.
One allowance for every question a seat is asked — priority, attackers and
blockers, a discard, the opening hand; the reconnect window is its own clock
and did not move. There is no `custom` sentinel: a name picks a row and a
number replaces one field of it, so "blitz but longer to come back" needs no
extra preset.

Since 10.10.2026 (the owner: "many more") there are fourteen, listed in this
order: the default first, then the fastest to the slowest, then `untimed`. A
name is never taken back or given another pace, because rooms, rematches and
older clients name them; no two rows share a pace, because a client names a
listed table's clock by its numbers (`table_clock_label`).

| name | decide | |
| --- | --- | --- |
| `classic` | 180 | the default |
| `bullet` | 15 | since 10.10.2026 |
| `blitz` | 30 | |
| `rapid` | 45 | since 10.10.2026 |
| `quick` | 60 | since 10.10.2026 |
| `brisk` | 90 | since 10.10.2026 |
| `standard` | 120 | |
| `relaxed` | 300 | since 10.10.2026 |
| `casual` | 600 | the default until 08.10.2026 |
| `leisurely` | 900 | since 10.10.2026 |
| `patient` | 1200 | since 10.10.2026 |
| `unhurried` | 1800 | since 10.10.2026 |
| `marathon` | 3600 | since 10.10.2026; the ceiling below |
| `untimed` | 0 | no decision clock at all |

The reconnect window is no longer a column (10.10.2026): every clock gets the
gateway's `BAYLEE_RECONNECT_SECS` (default 180 s; it was 60, and 30 for
`blitz`), because it is how long a router takes to come back, not how fast
the game is played. A room may still name its own `reconnect_window_secs`,
and `GET /auth/config` publishes the gateway's value on every row.

`GET /auth/config` publishes this table with a one-line blurb each, so a
client builds its picker from what the gateway accepts rather than from a
copy that goes stale. The Create-table sheet steps through it (a stepper,
not a row of segments: fourteen do not fit a phone), in the player's words
for every name the client knows and with the gateway's blurb for one it does
not.

**Zero is not symmetric, and that is deliberate.** A `decision_timeout_secs`
of zero is a *choice*: the engine reads it as no deadline (`clock()` returns
`None`), which is the only way to play a game that cannot be lost on time. A
`reconnect_window_secs` of zero is **refused**, although the engine would
accept it — with no stand-in clock a seat whose player closed their laptop is
on no clock at all and every other player at the table waits on them
forever, which is the exact failure `reconnect_window_secs` was added to end.
(A table with nobody else at it is paused on purpose instead, and held for a
day: §"Leaving, and losing the connection".) That is a gateway
policy about hosting strangers, not a rules one; a local harness may still
choose it. Anything between 1 and 9 seconds is refused on both, and an hour is
the ceiling: under ten seconds is not a fast game, it is one nobody can read a
board in.

**The limit is in the listing and not in the game.** Every lobby row carries
`clock: { decide_secs, reconnect_secs }`, because a player choosing a table is
choosing a pace and finding out by losing a decision is not a choice. It is
deliberately *not* sent to a seat during play: the in-game warning is drawn
from the remaining time alone, so a thirty-second table does not get a clock
for three seconds. A room has no preset until it starts, which is why the
number lives on the lobby model rather than being read back off one.

A rematch inherits the clock. Pressing *play again* at a blitz table is a
request for another blitz game, and there is no screen between the button and
the new room on which anyone could have said otherwise.

### Booster drafts

`GET /lobby/draft` returns the open tables and the caller's own seat.
`POST /lobby/draft` takes one command and answers with that same projection.
Both require the ordinary session bearer (including guests), check account
standing and terms and return `Cache-Control: private, no-store`. The caller
can belong to one draft at a time. A reconnect uses GET with the same account.
The draft survives a dropped socket or a sign-in on another device. It lives
in gateway memory only, for two hours while waiting or twelve hours from
creation once started. **A gateway restart ends every draft**, with its packs,
picks, decks and standings: `GET /lobby/draft` then has no `current`, and each
command and the standings of the old `id` answer 404. A client that knew the
draft and did not leave it tells its player that it is gone. A running duel
follows the usual game recovery rules, but no longer counts for anything.

The shared JSON records are in `baylee_cards::draft`. Commands use an
externally tagged object, for example
`{"Create":{"name":"Friday","seats":4,"source":{"Baylee":{"set":null}}}}`.

| Command | Accepted fields and effect |
|---|---|
| `Create` | `name`, `seats` (2 through 8 for Sealed, otherwise 2, 4, 6 or 8), `source` and optionally `password`. The gateway validates and shuffles independently before publishing the table. |
| `Join` | `id` and optionally `password` or `invite`. Take a free seat in a waiting draft. |
| `Start` | `id`. Only the host can start. The house fills empty chairs. |
| `Leave` | `id`. A waiting host hands the table to the next player. After dealing the house takes the chair for the remainder of the draft. Leaving a draft does not concede a running duel. |
| `Act` | `id`, `action`. Send `{"Pick":{"round":1,"pick":1,"index":0}}` with the current one-based booster and pick and zero-based card position. During construction send `{"Submit":{"main":[…]}}` with one card index per copy, or `"AutoBuild"` to register the suggestion. |
| `Play` | `id`, `round` from the current pairing. Both people must accept. A house opponent plays immediately. |

Only offer `Sealed` and `Chaos` where `GET /lobby/draft/sets` names them
in `products`. Neither is available if that field is absent. Both use
complete sets with full-size boosters (at least twelve cards).
`Sealed` takes one `set`. Each chair receives its six boosters directly
in its private pool and starts in `Building` with an empty pack and pick
zero. An odd pod has as many rounds as chairs. Each chair skips one round
with no opponent and no result. In standings this is a skipped match with
the number of chairs as its opponent index.
`Chaos` takes `sets`, three distinct codes in opening order. Omit it or
send null for a server draw without replacement. The room's product names
the three codes. Each round deals the same set to every chair. This leaves
the six small boosters of `Edition` code `CHAOS` unchanged.

`Baylee` takes an optional set code and `Cube` takes `cards`, English names
or counted rows, 45 copies per seat minimum and 1,000 copies maximum.
Both deal three boosters of 15 per seat. `Edition` takes `set` (DRK, FEM
or CHAOS) and deals six boosters of eight per seat. `Booster` takes `set`
and deals the boosters that set was sold in: three per seat, or six where a
booster holds fewer than twelve cards. The gateway refuses it with 400 unless every card
those boosters can hold is playable in its build and not blocked. A gateway
from before the list of sets below refuses `Booster` as an invalid request. The request limit is
64 KiB. Up to 128 pods can be held concurrently, up to 64
of them opened by guests. Each account can make 60
requests in ten seconds. Creating a draft and launching a game each use the
normal game allowance.

`GET /lobby/draft/sets` lists every set with a booster made for drafting,
newest first (`DraftSets`): code, name, release day, the kind and size of its booster, what
one booster holds, how many cards are `missing` in this gateway's build (the
first 40 by name) and which cards are `replaced` because no table can play them
as printed. `faces` names up to five of its cards to show the set by, one of
each colour where it has them; gateways from before it send none. A set
without missing cards is opened with `Booster`, the others
with `Baylee` where `baylee` says so. The answer also names the whole time of a
pick and of deck construction. `GET /lobby/draft/{id}/standings` gives a
participant the round robin (`DraftStandings`): every chair, best first, with
its match in every round. No release up to 0.4.4 has drafts, so its gateway answers
404 to `GET /lobby/draft` itself. A gateway that has drafts but answers 404 to
these two routes is a build from before them: a client then offers Baylee packs
of every card, the two editions and cubes, and shows no standings.

A draft has a room's door (§"Rooms"): open, or locked with a `password`, which
is kept, checked and counted the same way and gives way to an invite of the
caller to this draft. `DraftLobby.doors` is `true` where a draft takes both. A
gateway of 0.5.0 does not send it; it knows neither field and refuses a command
that has one with 400, so it never opens a table its host wanted locked.

`DraftLobby.rooms` gives the identifier, name, size and handles in seating
order, in `locked` whether joining needs a password, and in `product` what the
table opens. A cube's product names no card.
Only a participant receives `current`, including `room` and `host`.
After the deal, `current.view` carries only that chair's pack, pool and main
deck beside the basic lands, progress and ready flags. No request chooses
a chair or supplies a shuffle seed. Every round of packs has a seed of its own
from the operating system, so a pack says nothing about those of later rounds. Each pick allows 60 seconds and deck
construction 600. The next observation after expiry has the house answer
outstanding decisions and gives a new step its full time. Unused picks form
the sideboard. Only the five ordinary basic lands can be added freely.

After registration each chair plays every other chair once. `current.round`
is the one-based match round, independent of the booster number.
`opponent` names a zero-based seat. `waiting` means a player is awaiting
confirmation or other matches. After 120 seconds without confirmation the
first player may press Play again for a house substitute. Each pairing runs
at most once. Once the first match has started, unclaimed pairings stop
holding up the round after four minutes. All running games must finish before
the next round. The last round ends with `done`.

A missing player does not hold up a round. While the opponent is at the table
the house sits in after the reconnect window and the match goes on to its end.
A match nobody is at, which an engine would keep for a day, ends after ten
minutes: everybody who has been away from it that long has lost it (`away` in
the standings), a house opponent has won, and the gateway tells the engine
`SeatDetached { left: true }` for them, which closes the game. The ten minutes
count from the moment the seat's last socket went, or from the start of the
game if none ever came, and coming back starts them anew.

The standings order chairs by matches won, then by fewer lost, then by drawn.
Equal results share a `place` (1, 2, 2, 4), and a chair that has not played
stands below every one that has. A match is one game. `Drawn` also stands for a
game that ended without the engine naming a winner. `Skipped` is a match the
round went on without: two house players, or a pairing nobody claimed.

The gateway checks both registered decks against current blocks, checks
participation under the lobby lock and orders an ordinary engine without
spectators. Only a seated participant receives a draft `game_id`. Each
requests a fresh seat token via `POST /lobby/games/{id}/seat`. A failed
engine order leaves the pairing available to retry.

### Rooms

A table with more than two chairs is a **room**, and the whole of it is
arranged before anyone plays. `POST /lobby/games` with `seats: 2..=8` opens
one; the host takes the first chair and every other chair starts open. `name`
is what the table is called in the list, and may be empty — the listing then
falls back to the host's display name. Eight is `GamePreset::validate`'s own
bound, so a room the gateway opens is never one the engine would then refuse
to build.

`password` locks the room: a non-empty one, of at most 128 bytes (a longer one
is `400`), is stored as a SHA-256 hash and
every `POST …/join` has to carry it or get a `403` — checked before anything
else about the room, so a stranger with the wrong password cannot learn how
full it is. Argon2 guards an account; this guards a table for an evening and
is checked on every join, which is a different trade. The listing says only
`"locked": true`.

Wrong passwords are counted over five minutes, for rooms and drafts together:
eight by one account at one table, 32 from one address at all tables (this
machine has no such count), 96 at one table from everybody. Past any of them
the answer is `429` `too many attempts`, to the right password as well, until
the oldest are five minutes old. An invite opens the table all the same. Seven
friends behind one connection may each mistype four times.

`GET /lobby/games` describes a room completely, because deciding whether to sit
down means seeing what is already at the table. It answers **one page**:

```json
{ "games": [ … ], "total": 31, "offset": 8, "limit": 8 }
```

`q` matches a table's name and its host's display name, case-insensitively and
anywhere in either; `waiting_only` drops the games already being played;
`offset` and `limit` (25 by default, 100 at most) cut the page out. `total` is
what the search matched, not what the page holds — a pager with no idea how
many there are is a Next button that has to be pressed to find out it does
nothing.

The **order is fixed and total**: waiting rooms first, then newest first, then
by id. Games live in a `HashMap`, and paging an unordered collection hands out
some rows twice and never shows others — which no single page ever looks wrong
enough to reveal.

One game in that page reads:

```json
{ "id": "…", "name": "Kitchen table", "host": "vesper", "yours": false,
  "state": "waiting", "locked": false, "startable": true, "rematch": false,
  "seats": [ { "seat": 0, "kind": "human", "ai": null, "taken": true,
               "player": "vesper", "guest": false, "you": false, "host": true,
               "deck": "Mono-Green", "ready": true },
             { "seat": 1, "kind": "ai", "ai": "sharp", "taken": false,
               "player": null, "you": false, "host": false,
               "deck": "", "ready": true } ] }
```

A running table (`"state": "playing"`) also says `"running_secs"`: how long it
has been going, in seconds as of this answer, counted from the moment its
seats were decided and its engine ordered (`LobbyGame::started_at`); a waiting
room says `null`. A span rather than the start instant, so a client with a
wrong clock still shows the right number. Additive: a client that predates it
ignores it, one that meets a gateway without it shows no duration. The client
writes it beside "playing" in whole minutes (`12 min`, `1 h 5 min`).

Never an account id — a `player` is a handle (`Alice#af03`), and `you` / `yours` answer
"is that me" without the listing having to carry anyone's account. `kind` is
`"human"` or `"ai"`, and `ai` names a difficulty from `AIProfile::NAMED`
(`novice`, `casual`, `steady`, `sharp`, `expert`, `seer`; the last reads the other chairs' hidden
cards and a client labels it unfair); one that does not exist is a `400` rather than a
quiet default, because a table that plays at another level than it advertises
is worse than one that says no.

Two authorities, and they do not overlap. The **host** arranges the table —
`POST …/seats/{seat}` with `kind`, `ai` and `team` — but not a chair someone is
sitting in (`409`). Every **player** sets exactly one thing, the deck they
themselves will play, through the same route with `deck_id`; a deck that is not
theirs is a `403`, and so is any attempt to arrange a seat that is not their
own.

**Sides are the host's**, and that is why `team` sits with `kind` rather than
with `deck_id`: a side is the format, and a format the people at the table can
change between them is not one — a player who could pick their own would pick
the winning one. Teams are numbered from 1, `0` puts a chair back on its own
side, and the listing carries `"team"` per seat (`null` for a chair playing for
itself, which is every chair at a table with no teams on it). Moving a chair to
another side clears that chair's `ready`, exactly as swapping its deck does:
it is not the game they said yes to. A team need not be balanced — 3v2 is a
table — and the one arrangement refused is everyone on the same team, which
`POST …/start` answers with a `409` because `GamePreset::validate` refuses it
and the lobby refuses exactly what the engine would.

**Two-Headed Giant** is opt-in. The host sets
`setup.two_headed_giant: true` through the room configuration route.
The room needs exactly four chairs and `starting_life` of 30 for Constructed
or 60 for Commander. A per-seat life override is invalid. Switching into
the mode assigns teams 1, 1, 2, 2. Subsequent edits retain the host's teams
and starting requires two pairs. Switching out clears team assignments.
Ordinary teams keep separate turns and life. A rematch retains the variant.
Online and offline hosts set `HouseRules.two_headed_giant` and leave each
seat's life unset so the engine supplies the team total. A commander in an
AI deck cannot change the room's selected variant.

The [Wizards format rules](https://magic.wizards.com/en/formats/two-headed-giant)
allow Commander teammates to build independently. Constructed rooms use
[Magic Tournament Rules 8.4 and 9.5](https://media.wizards.com/ContentResources/WPN/MTG_MTR_2026_Feb27_EN.pdf#page=40).
Teammates playing the same format cannot both include the same nonbasic
card. Constructed also excludes sideboards and Erayo, Soratami Ascendant.
When both teammates are ready, the entire room sees a `team_overlap`
warning on the affected seats. It includes no card identities or counts.
A casual room can proceed. A room with an explicit ban
list checks every deck including the house's and rejects a violation at
start with 409, without identifying another player's cards.

Participants see an optional `team_names` object in the ordinary room listing,
including while playing. Its `labels` array starts with team one. A missing
or empty entry uses the localized number. The seated host of a waiting room
may send `POST /lobby/games/{id}/team-name` with
`{"team":2,"name":"Ravens","revision":4}`. A blank name resets the label.
Names use NFC, collapsed spaces and at most 24 characters. Control and
direction marks and case-insensitive duplicates are refused. Membership
changes and renames advance this revision. An empty team loses its name.
An outdated edit or absent team receives 409. Labels live only in the
room's memory and leave seat consent, readiness and all engine data alone.
Older gateways omit the object. A host may then label teams in memory for
their own view without sending a command.

The rules half is in `docs/engine-internals.md`: an opponent is a *side*, not a
seat, so teammates cannot be attacked, are not "each opponent", and are not
stopped by hexproof; and the game ends when one side is left standing, with
`GameEnded.winners` carrying the whole winning team rather than the one seat
that survived.

**Starting takes two statements by two people.** `POST …/ready {ready}` is a
player saying they are ready, and only ever about their own chair — a `409` if
they have no deck yet, and reset by the host putting a different deck in that
chair, because a deck they have not seen is not one they said yes to. An AI
chair needs none of this: it is ready as soon as it is configured, and one the
host gave no deck plays the house deck. `POST …/start` is the host's go, a
`403` for anyone else and a `409` while any chair is not ready; `startable` on
the listing is that same condition, published so a player can see who
everyone is waiting for.

A room used to start itself the moment the last chair had a deck in it. That
read well until "ready" and "has a deck" stopped being the same sentence:
picking a deck to look at it put you in a game.

`POST …/host {seat}` hands the room to whoever is sitting in that chair — by
seat rather than by name, which is the one handle that stays unambiguous when
two players share a display name. `403` for anyone but the host, `409` for an
empty chair.

`POST …/leave` frees a chair, and a room outlives its host: it passes to the
player who **joined earliest** — arrival order, not seat order, because chairs
are taken in whatever order people pick them — and only a room with nobody
left in it is closed. Closing it the moment the host stood up, which is what
happened before, threw everyone else out of a table they were sitting at.

**A seat token is not always usable yet.** `mode:"ai"` and a join both order an
engine before answering, so the socket can be opened at once — it simply waits
(up to 30 s) for that engine to attach before the first frame arrives. That
readiness is *sticky*, and has to be: with a warm engine binary the attach
happens within a few milliseconds of the order, well before the player who
placed it has finished dialling, and a socket that could only be told as it
happened would sit out the whole timeout waiting for something that had
already arrived. An
`"open"` table orders nothing: it holds the seat and waits for a second player,
and a socket opened against it is accepted and then closed with nothing on it,
because there is no game yet to describe. The host of an open table has to wait
for its `state` to turn `"playing"`, which is what the lobby feed below is for.

### Several decks for an AI's chair

A chair no person sits in may hold up to twelve decks; one of them is drawn
at the start (owner, 22.12.2026; `crates/baylee-gateway/src/lobby/pool.rs`,
`routes/chair_decks.rs`). It holds for the house's chair, a seat bridge's, a
hosted model's, a reserved MCP chair and an open one that is about to be
given to one of them.

| step | call | answer |
| --- | --- | --- |
| name the decks | `POST /lobby/games/{id}/chairs/{seat}/decks` `{"decks":[{"deck_id":"…"} or {"submitted_deck":{…}}]}` | the listing, as the host sees it |
| read them | `GET /lobby/games/{id}/decks` | `{"chairs":[{"seat":1,"decks":[{"deck_id":"…","name":"…","format":"…"}]}],"illegal":[{"deck_id":"…","legality":{…}}],"max":12}` |

- **What is sent replaces what was there.** Two decks or more are a set; one
  is a fixed deck; an empty list gives the chair back what it plays by
  itself: the deck its seat bridge brought or uploaded, else the house's.
  A bridge's deck may be another player's, so it is not held to the list
  here, where the answer would tell the host its cards: the chair is marked
  `off_list`, and the start refuses it.
- **Whose decks:** the host's own, one of `GET /decks/shared` played as it
  stands (never copied into the account), or one the host's private library
  lends (`submitted_deck`, "Playing a private library deck" above). Only the
  host names them, only while the room waits, and not at a ranked, lab,
  Tower, Adventure or challenge table (`409`).
- **Every deck is checked as a single one is**, whatever will be drawn: it
  reads, no card of it is blocked here, its printings are known, and it
  keeps to the room's list. The start checks all of it again for the whole
  set, so whether a table starts never hangs on the draw. It checks beside
  the room and not in its way: a table that changed meanwhile does not start
  (`409`, `the room is no longer ready`). A list changed later marks
  the chair `off_list` when any deck of the set breaks it. The decks of one
  room, those its bridges brought included, hold at most 2 MiB of text
  together (`413`), one body 1 MiB, and an account names decks at most thirty
  times a minute (`429`), as it starts tables, asks for rematches, picks a
  list or a format and hands a room on. A rematch plays each deck as it is
  saved now, and one that grew past the room's 2 MiB as it was.
- **A deck that breaks its own format** is accepted here as it is on a chair
  of its own, and the listing warns of it. `illegal` names those of the
  shared shelf, with the `legality` a row of `GET /decks` has and for the
  host alone, because the shelf's rows do not say. The client does not offer
  them to an AI, except where a sideboard the format has none of is all that
  is against the deck.
- **The draw** is the gateway's, from the system's randomness, each deck as
  likely as the others. It is made once per start, apart from the game's
  seed, which it neither reads nor moves; the engine is ordered with the
  drawn deck and never hears of the others. A start whose engine fails
  gives the chair its set back, and the next one draws again. So does a
  rematch.
- **What is told before the start** is the set and nothing more, because
  nothing more exists: the listing's `deck` holds the names as one line
  (`Goblins / Elves / Merfolk`, cut at 60 characters with `+3` for the
  rest) and `format` the one they share, else `freeform`. `GET …/decks` answers
  whoever sits at the table (`403` otherwise); `deck_id` is `null` for a
  deck its reader could not open. The listing keeps that line while the game
  runs. From the start the table shows of the drawn deck what it shows of
  any: its commanders, its sleeve and its playmat. The record holds the deck
  that was played, as every record does.
- **A gateway restart** keeps a running game's set for its rematch. A gateway
  from before sets, put back in place of this one, does not read the kept row
  of such a game and drops that game; every other row is as it was.
- **A seat bridge** in such a chair is told the line as its deck's `name`,
  with empty lists, while the room waits, so it may say it is ready; from
  the start `GET …/chair` carries the drawn deck. State and deck change
  together. A deck a bridge brings itself, or one it uploads, replaces the
  set only where it would replace a single deck: never one the host chose.
- **An older gateway** answers both with a `404` that has no body. A client
  then draws one deck itself, sends that one, and says that it did. It holds
  that for the room it is in and asks again when the room changes: a proxy
  can answer the same for a newer gateway.

### Lab tables

An unrated table an operator's account arranges whole, for measuring what
plays a seat (the house at a level, a trained net, a language model) against
what plays another (owner, 14.12.2026; `crates/baylee-gateway/src/lab.rs`,
the orchestrator `baylee-lab`). Only the accounts `BAYLEE_LAB_ACCOUNTS` names
open one (`403` for anybody else).

| step | call | answer |
| --- | --- | --- |
| open it | `POST /lab/tables` `{format, seats:[{pilot:"house", level, deck} or {pilot:"chair", deck}], tag?, mirror_of?, mirrors?, free_mulligans?, starting_life?, decision_timeout_secs?}`, `Authorization: Bearer <session>` | `{game_id, chairs}`: the chairs open for seat bridges |
| hand each chair over | `POST /lobby/games/{id}/chairs/{seat}/ticket`, as [below](#a-hosts-chair-for-a-seat-bridge); the chair already holds its deck, so the bridge's own is not used | |
| start it once every chair is ready | `POST /lobby/games/{id}/start` | the host's listing |
| read how it stands | `GET /lab/tables/{id}` | `{state, tag, winners?, turn?, reason?, seed?}` |

- **Format:** `standard`, `highlander` or `commander`, with ranked's engine
  format, starting life and deck legality, so a win rate measured here
  means what it means live. The rules are ranked's, unrated
  (`ranked_duel` false), with the job's free mulligans (ranked's one when
  absent), starting life and decision clock. A chair whose pilot is gone is
  held 300 s before the house answers for it (ranked: 60 s), so a slow
  start is not measured as the house's play. Two to eight chairs, turn order
  as given, no teams. At least one chair is a seat bridge's: the engine
  plays the house only once a seat that answers over a socket has drawn its
  table, so the house alone is measured offline (`eval4`).
- **Seed:** the gateway draws it when the table is opened. `mirror_of`
  names an earlier lab table of the same host with the same format and the
  same deck in every chair (by its ranked digest), and deals this one from
  its seed: the same deal with the pilots swapped (the engine draws the
  starting player, shuffles and opening hands from the seed, never from who
  answers a chair). The first table declares how many mirrors it will have
  (`mirrors`, 0 to 7); one more, a mirror of a mirror and a mirror of a
  table that declared none are refused. No view or frame carries the seed;
  `GET /lab/tables/{id}` tells it, as a decimal string, only once the first
  table and every declared mirror have ended, so no mirror is dealt from a
  seed its host already knows. Between the games of a pair at most the host
  account and an administrator (through the export) can read the first
  game's record; a pilot holds a seat token for its own game only. The game's record holds it in its header, as every record does.
- **Nobody else:** the table is not listed, its password is a secret nobody
  holds and it takes no spectators. The host sits in no chair, so it may run
  as many tables at once as it may host waiting rooms (8) and open games
  (120 an hour).
- **Memory:** the gateway keeps the last 4096 lab tables' seeds and
  outcomes in memory only; after a restart `GET /lab/tables/{id}` answers
  `404` and a pair is played again.

### A host's chair for a seat bridge

A language model at a table is a seat bridge (`baylee-seat join`) the
host's client starts (`docs/llm-seat.md` §"A language model at your
table"). It used to sit down as a guest, so a gateway with
`BAYLEE_GUESTS=off`, one whose guest cap was reached and a closed beta
(#317, gone since) seated none. Now the host hands the bridge
one chair of its room on its own word (owner, 06.10.2026), and the bridge
needs no account at all (`crates/baylee-gateway/src/chair.rs`):

| step | call | answer |
| --- | --- | --- |
| the host asks for a chair ticket | `POST /lobby/games/{id}/chairs/{seat}/ticket`, `Authorization: Bearer <session>` (`baylee_protocol::chair_ticket_path`) | `{ticket, expires_in}`; `403` for a guest or anybody but the host, `409` for a chair that is not an open person's chair of a waiting room, `404` for no such seat or game, `429` past the limit |
| the bridge sits down on it | `POST /lobby/games/{id}/chairs/{seat}/redeem` `{display_name, deck:{name, cards, sideboard?, commanders?, format?}}`, `Authorization: Bearer <chair ticket>` (`chair_redeem_path`) | `{game_id, seat, seat_token, decide_secs}`; `401` `ticket expired or used` for any refused ticket, `403` when its host no longer hosts the room, `409` for a chair taken meanwhile, `400` for a bad name or deck |
| its mind answered its check | `POST /lobby/games/{id}/chair/ready` `{ready?}`, `Authorization: Bearer <seat token>` | `204`; `403` for a person's chair (they say ready with their session) |
| is the game on | `GET /lobby/games/{id}/chair`, `Authorization: Bearer <seat token>` | `{game_id, seat, state, decide_secs, ready}`; `401` once the token opens nothing (the host took the chair back, or left) |
| give the chair back before the game | `POST /lobby/games/{id}/chair/leave`, `Authorization: Bearer <seat token>` | `204`; `403` for a person's chair |
| send its game's bug report | `POST /lobby/games/{id}/chair/report`, the body `POST /reports` takes, `Authorization: Bearer <seat token>` | `201 {report_id}`; `403` for a person's chair (they report with their session), `400` for a `game_id` of another game or a `local_record`, `409` once the chair has sent one; as `POST /reports` otherwise (`docs/feedback.md`) |

A chair ticket is the same kind of secret as a socket's (§"Opening a
socket: tickets"), in a store of its own:

- **Random**, 256 bits, kept only as its SHA-256 and looked up by that
  hash, never compared as itself; **in memory only**; at most eight unspent
  per host (the oldest gives way), 65 536 in all.
- **Single use**: spent the moment it is shown, whether or not the chair is
  still there to take. A refused one is `401` with the one sentence, so a
  guess learns nothing from which.
- **Bound** to its room, its chair and its host. A ticket for chair 2 opens
  no chair 3 and no other room's chair 2. It opens its chair only while its
  host still hosts the room: a host who leaves, hands the room on or is
  deleted takes its unspent tickets with it, and the redemption checks
  again.
- **Short-lived**: `BAYLEE_CHAIR_TICKET_SECS`, 120 s by default, any whole
  number of seconds from 1 to 600; anything else refuses startup.
- **Rate-limited**: thirty tickets per host and thirty redemptions per
  address a minute, then `429`.
- **Never logged and never in an address**: the host is handed it in a
  JSON answer, the bridge reads it off its stdin and shows it as
  `Authorization`. `e2e_chair_tickets::no_chair_ticket_reaches_the_log`
  runs the gateway at `debug` and looks.
- **Only a host signed in to an account** may ask for one: a guest is what
  the guest switches exist to bound, and a guest host's bridge still signs
  in as a guest, where the gateway takes guests.
- **Only for a language model.** The delegate's `display_name` must begin
  `LLM-` (`chair::DELEGATE_PREFIX`, `400` otherwise, the ticket not
  spent), so a host cannot seat a person, or a chair called after the house,
  on its word with no account, key or guest seat. The roster carries only
  that name: marking a delegated seat in `SeatIdentity` would be a new field
  the gateway hands the engine (`GameSetup`) and a view change, so the
  prefix is the mark.
- **An operator may switch it off**: `BAYLEE_CHAIR_TICKETS=off` (`off`,
  `0` and `false` shut it, as they shut `BAYLEE_REGISTRATION`) answers both the ask and the redemption `403` `this
  gateway hands no chair to a seat bridge`; a host's client then falls back
  to the guest door, where there is one. A host could otherwise hand its
  ticket to a person, who would sit with no account; the prefix makes that
  person a chair the table reads as a model, and the switch lets an
  operator who wants no such chairs have none.
- **Issued under the check.** The ticket is made while the lobby is held,
  in the same hold that found the caller hosting the room and the chair
  open, so a host leaving cannot fall between the check and the ticket and
  leave one its revocation missed.

**The chair it buys.** The bridge sits as the host's **delegate**: no
account is made, and none sits in the chair (`account_id` stays empty, so
every route that finds "the caller's chair" by account still finds the
host's own). Its deck comes with the redemption and is kept with the chair,
in memory, never as a deck row; it wears no sleeve or mat. The listing
shows the chair `taken`, its `player` the name the bridge sat under and
`delegated_by` the host's handle (`null` on every other chair); the table's
roster calls the seat by that name, so a bridge still finds itself called
what its mind is. The chair is ready only once the bridge says its mind
answered its check (`…/chair/ready`), and that yes is about the model, so
the host rearranging the table does not take it back as it does a person's;
the host still says go by pressing Start. The host takes the chair back by
arranging it (`POST …/seats/{seat}` with a `kind`), which ends its seat
token; a host who leaves the room or deletes its account takes every chair
it handed out with it. A rematch room copies no delegate: the chair waits
open, on its side, for the host to seat another.

#### Reserving a desktop MCP chair

`POST /lobby/games/{id}/chairs/{seat}/mcp`, authenticated with the host's
session bearer, reserves an unoccupied casual waiting chair. The host may
assign a deck ahead of time. The gateway converts a house chair when necessary and
assigns its public `LLM-MCP-Pn` name. The response is the same chair
grant as a ticket redemption. The host's desktop keeps this capability
in memory and uses it for the normal chair and game socket routes. Its
separately approved companion uses a local MCP grant.

The same operator switch and host rate limit apply as for minting chair
tickets. Guests cannot reserve a chair. A seated non-host account first
needs a matching host approval (below). The room starts only after the delegate marks readiness
using the ordinary chair ready route. A waiting MCP chair must have a legal
deck before the gateway accepts readiness.

`GET …/chair` includes `mcp_table` for an MCP seat. It carries the room
preset, clock, format policy, and numbered chairs with team and starting life.
The table projection has no account names or deck lists. The ordinary `deck`
field remains scoped to the bearer. While waiting, `PUT …/chair/mcp-deck`
assigns a submitted deck for this bearer alone and applies the room's ban list
and gateway card blocks. Each card in the main deck, sideboard and command
zone must have Implemented or Generated coverage. Both tiers may be mixed.
An agent may replace its own uploads. Host assignment
before or after pairing protects that deck on both desktop and hosted MCP
chairs. The chair status and waiting room listing mark it with
`mcp_deck_locked: true` (absent when false). The gateway checks again under
the lobby lock and rejects attempts to overwrite a host assignment with 403.
`PUT …/chair/mcp-profile` changes its name and built-in
icon under the gateway-assigned marker. Both changes reset chair readiness.

A waiting MCP chair's bearer can release it via `POST …/chair/leave`,
preserving a host delegate's deck only. During play the same call retires that
bearer and signals the engine that the house can take over. The roster
keeps its original name for disclosure. A restored game retires MCP
capabilities from the previous process incarnation.

#### Offering a local agent to the host

A signed-in participant at a casual waiting table may send
`POST /lobby/games/{id}/chairs/{seat}/mcp-offer` with
`{"action":"offer_mcp"}` or `{"action":"offer_api"}`. One offer fits an
empty or house chair. Only the player and host see its optional
`mcp_offer` in the listing, containing `id` (UUIDv7), `from` (the provider's
zero-based seat), `api` and `approved`. The host sends
`{"action":"approve","id":"…"}` to that same endpoint. Either may send
`{"action":"dismiss","id":"…"}`. These operations return 204. Approval
blocks starting with the previous house model until claimed or dismissed.
Changing host or the offering player leaving clears unclaimed offers.

The approved player claims the chair with `{"offer_id":"…"}` on
`POST …/chairs/{seat}/mcp`. The host's own reservations still take an
empty body. The gateway checks the current room, both parties, seat and
revision under the lobby lock and consumes the offer once. A host-assigned
deck prevents player offers and cancels outstanding ones. To share a deck
with another player's agent, the host may explicitly assign it after the
agent claims the chair. The offering account answers for the delegate (`delegated_by`,
session, reporting, leave). The host can revoke a waiting delegate by
setting the chair kind to `human`. The provider can release it via
`…/chair/leave`. The API flag describes the offered transport. The gateway
does not attest the local program or receive provider credentials.

**Its report.** The bridge has no session, so its language model's bug
report about the game goes on its seat token (`…/chair/report`, owner,
31.10.2026, `report::post_chair_report`): about this game only (a
`game_id` empty or this one; the gateway files it under this one), with
no `local_record`, once a chair a game (`Delegate::reported`, given back
when the feedback service did not take it), for as long as the room is
in the lobby (an hour after the game ends). The gateway passes it on as
it does a player's, under the pseudonym of the host who answers for the
chair and against the host's budget an hour (64, or `BAYLEE_REPORTS_PER_HOUR`), with this game's record, read
for the chair that played it (`records::for_delegate`: the token's game,
its chair and its host), never another table's.

**What the record says.** `game_record_seat` carries `delegated_by` beside
`account_id` (migration `m20261006_000013_delegated_seats`): a delegate's
seat has no `account_id` and the host's id in `delegated_by`, never both
(`CHECK`). So the record says whose bridge played the seat without saying
the host played it, and the link goes with the host's account as the other
does (`ON DELETE SET NULL`).

`PROTOCOL_VERSION` did not move: these are HTTP routes and additive listing
fields, and no frame changed. A client that asks an older gateway for a
chair ticket is answered `404` and falls back to the guest door where there
is one (`llmseat::door::Doors::answered`).

### Playing it again

`POST /lobby/games/{id}/rematch` answers the `{game_id, seat, seat_token}` a
join answers — a ticket to a table that is not the one in the path. `403` for
anyone who was not sitting at that table; a game's id was in every player's own
listing while it waited, so it is no secret and cannot be what the check rests
on.

`{id}` is **either end of the pair**: the game that is over, or the room opened
from it. The two people pressing the button are looking at different things —
whoever just finished has the game's id on the screen in front of them, and
whoever went back to the lobby has the room's, the finished game being in
nobody's listing. `409` for anything else, and for a finished **draft match**:
its decks are the pod's and no saved deck stands for them, so a room copied from
it would seat both players with nothing to play. The pod's next round is the way
on.

The route is **idempotent**, and that is the whole of it. The first press opens
a room with the arrangement copied — how many chairs, the sides they play for,
who was in them, which were the AI and at what difficulty, the name and the
password — and writes a pointer to it on the finished game. Every press after
that follows the pointer, so two people pressing at the same moment sit down at
one table instead of at two. A human chair's deck is re-read from the store, so
an edit between games counts; what the finished table played is the fallback,
for a deck deleted since.

Pressing it is also the ready statement, because `said_ready` means "I want to
play" and there is nothing else a button that says *play again* could be saying.
So the room starts itself once every chair is ready. That is not the rule taken
out of `set_seat` above: that one fired when a player picked a deck to look at
it, and this one fires when everyone at the table has asked for another game.
An AI chair is ready as soon as it is configured, so a solo player is one press
from the next game — which is the case that matters most, the game being
repeated having itself been one tap.

Nothing of the finished game travels. The seat token is new (one token names one
game for the whole of its life), the preset is rebuilt from the chairs when the
room starts rather than inherited, and `said_ready` is written only for the
player who actually pressed. The other players learn of the room the ordinary
way: it is a waiting table in their own listing with their chair already in it,
`you: true` — the finished game itself is filtered out of every listing and has
nothing to say. The one thing the pointer does buy is a stay of execution: a
finished game whose room is still waiting outlives its grace period, or the
player who takes a minute longer to press would open a second table.

A copied chair is **reserved, not taken**. It carries the account that had it
and the deck it played, and no seat token, because a token can only be minted
into a reply to the player it belongs to — so a chair is not `ready` until it
has one, and `POST …/ready` from the lobby says the right thing without being
enough. Every other way of taking a chair issues the token in the same breath,
which is why the rule reads as noise everywhere else: a table that started on a
reserved chair would be a table its own player could not open a socket to.

Which is why the listing says `"rematch": true` on such a room. It is the one
thing a client cannot work out for itself: the row looks like any other waiting
table with its chair in it, and the button on it has to be *play again* rather
than *ready*. A client that sent the wrong one would be answered `200` and
would then draw the chair still saying `"ready": false`, which is the truth and
no help at all.

### The lobby feed

`GET /lobby/ws?ticket=<ticket>&q=&offset=&limit=&waiting_only=` is a
websocket carrying **the page that socket asked for**, sent once on connect and
again on every change to the lobby: a table opened or closed, a chair taken,
freed, arranged or readied, a room started, a game ended. The ticket is bought
with the session (`POST /ws-ticket`, §"Opening a socket: tickets (#294)"),
because a browser cannot put a header on a websocket and the session must not
ride in an address; a refused one is a `401` on the upgrade itself.

The payload is the same object `GET /lobby/games` answers, rendered for *this*
reader — `yours`, `you` and `player` are per-account, so the fan-out is a
notification, and each socket then renders its own page. A subscriber that
falls behind is not replayed: every frame is the whole page, so the newest one
is the only one worth having.

The client sends no application messages. On an unchanged page the
gateway sends only WebSocket pings every 20 seconds. A pong resets the
50-second silence deadline. The deadline also bounds a stalled page
render or socket write. A change of search or page is a **different
subscription**, so the client closes it and dials again with the new query;
that keeps the socket's answer and the HTTP route's answer the same question,
asked over two transports.

`GET /lobby/games` remains, and remains the fallback: a client with no socket
polls it, which is what the two-second re-read used to be for everybody.

Every listing, pushed or asked for, also says `agents_available`: whether any
agent is connected, so whether a game can start at all. Without one the lobby
still lists rooms, and creating or starting a game answers `503`; this field
lets a client say so before a player presses anything. A full agent still
counts, because it has room again as soon as a game ends. The feed pushes a
fresh page when the first agent arrives and when the last one leaves, which is
also what a deploy looks like from the lobby: it stops this machine's agent
before it replaces the gateway (`baylee-deploy`, crate baylee-ops). A listing
without the field comes from an older gateway and means `true`. It is an
added field, not a new message, so `PROTOCOL_VERSION` does not move.

A page also carries `version`, the release this gateway runs, and `release`,
a newer one it knows of (absent when it knows none; no gateway looks for one
yet). Both are optional and only a hint: a client older than what it reads
there looks for its own update (`docs/client.md` §"Updating"), and takes
nothing about that update from the gateway. The answers of the routes that
change a room carry neither.

Every listing, pushed or asked for, also carries `stats`, the three numbers
of `GET /lobby/stats` below, so the lobby header needs no second request. A
pushed page that would be byte-for-byte the one this socket was sent last is
not sent again. A change to `stats` alone is enough for a new page.
An account's first socket opening or its last closing wakes the lobby
immediately after a quiet second. Further arrivals and departures share
one wake scheduled for the end of that second. Later changes do not
postpone it. This adds up to one second of batching before scheduling,
page rendering and transport. A reader catching up skips queued notices
and renders the current page once.

### How busy it is: `GET /lobby/stats` (WG-0)

`{"players_online": 12, "tables_waiting": 3, "games_running": 4}`, for the
lobby header's gateway pill. Signed-in sessions only (`401` otherwise), as
the listing is: the front door shows no counts. Three numbers and nothing
else — no ids, no names, nothing per table — exact, not rounded, and read
from memory at the moment of asking.

- `players_online` counts each account once across the lobby
  (`/lobby/ws`), social and player seat sockets, together with accounts
  whose seat bridge plays a chair of a running game. As in the activity
  sent to Central, per-match ranked pseudonyms do not add players. A
  person in a ranked duel counts via their own account's sockets.
  `/health` uses the same count. A chair held for a
  player whose connection is gone does not count them
  (§"Leaving, and losing the connection"). Not a count of sessions: a session
  lives twelve hours after its last request, a guest's a month, and neither
  is presence. The gateway reads the lobby socket only to notice it closing,
  so a player who leaves stops counting at once.
- `tables_waiting`: tables waiting for players; `games_running`: games being
  played. A finished table is neither. Counted as `/health` counts its
  `games.waiting` and `games.running`, by the same two functions.

## The opening payload, and a client that is not the server

`GameStaticMsg{game_id, view_version, statics, more}` is the one message a
networked client cannot do without and could not previously receive. The seat
roster and the print table are built from the `GamePreset`, which a client
never sees — so `LocalHost` built them out of the preset it happened to be
holding, and nothing on the wire carried them. A socket client had a print
table of length zero and every `PrintRef` named no card.

`Session::game_static_envelope` now produces it and it is always the first
thing on a seat's wire: `EngineRunner` sends it on `SeatAttached` (and again on
a reconnect, since that is a new socket), the engine-server's dev harness on
`CreateGame`, `Join` and `Resume`. `LocalHost` takes it off the wire too, through the same
`host_message` decoder the networked host uses — a field only the in-process
path filled in would be missing in exactly the case nobody tests at a desk.

`view_version` is duplicated outside `statics` on purpose: a client that
cannot render this version must be able to say so without first decoding the
structure whose shape is what changed.

Sending it exposed the one hidden-information leak the view design had no
field for. The print table is deduplicated **per card across the whole game**,
so `prints` is the union of every decklist at the table — a seat that received
it could subtract its own deck and read the opponent's. `prints` is therefore
`Vec<Option<PrintEntry>>` now, filled in per seat: `own_prints` seeds a seat
with the printings of its own deck, sideboard, opening hand and starting
battlefield, and `Session::reveal` marks the rest as the seat's views show
them, re-sending `GameStaticMsg` **before** the view that points at the new
entry. A hole rather than a shorter list, because the index is the `PrintRef`
every object in every view carries. That is **`VIEW_VERSION` 6 → 7**.

What stays readable is the table's *length* — how many distinct cards are in
play across every deck, and therefore how many the opponent plays that you do
not. That is a deck-diversity number, not a decklist, and hiding it would mean
padding the table with entries no object points at.

`GameStatic::print()` already returned `Option<&PrintEntry>`, so almost no
client code changed; what did change is that `textures.rs` no longer preloads
the whole table (it was prefetching art for every card in the opponent's deck)
and `cardtext.rs` re-asks the catalog when the table grows.

`Session::describe(game_id, names)` supplies the parts the rules kernel has
never heard of. `Session::snapshot` deliberately reveals nothing: it rebuilds a
state a `pump` already showed that seat, so the printings were earned there.
The gateway's lag resync does re-send the payload around it, because the update
that granted a printing travelled the very broadcast that socket just dropped
messages from.

`NetworkHost` (`crates/baylee-client-table/src/net.rs`) is the second
`DuelHost`. It is handed a `SeatTicket{gateway, game_id, seat, seat_token}`
buys a socket ticket with the seat token (`POST /ws-ticket`, the token in
`Authorization`), then connects to `/games/{id}/ws?ticket=…`; `poll` picks up
the ticket, opens the socket, drains it without blocking, and `submit` sends a
`PlayerActionMsg`. The token is *not* repeated in each frame — the socket is
already bound to one seat of one game, and the seat comes from the ticket's
seat token rather than from anything the client says later.
The seat in the ticket is only a hint: the host believes `GameStatic.your_seat`.

`reconnect()` buys a fresh ticket, re-dials and sends `ResumeGame{last_seq}`. It is deliberately
not automatic: only the application knows whether a player is still sitting
there, and a host that redialled by itself would hammer a gateway that is
down.

`ewebsock` is the transport for the same reason `ehttp` is the HTTP client —
one API that is a background thread natively and the browser's own
`WebSocket` on wasm. The browser's socket handle is neither `Send` nor
`Sync` and a Bevy resource must be both, so on wasm it is wrapped in
`SendWrapper`: a run-time thread check that panics rather than an
`unsafe impl` that would be a claim nobody could enforce.

Where a ticket comes from: `BAYLEE_GAME` + `BAYLEE_SEAT_TOKEN` in the
environment natively; a browser is handed none. Without one the client plays
solo against the house AI, in process, exactly as before. A ticket that is
present but unusable is a hard stop, not a quiet fall back to solo play:
somebody is waiting at that table.

Still not done here: the client has no lobby of its own. Logging in, listing
games and picking a deck are HTTP calls somebody still has to make; the
client only knows what to do once it has the ticket.

## Attacking a planeswalker (view version 3)

`PlayerAction::DeclareAttackers` carries `(ObjectId, Defender)` pairs
rather than `(ObjectId, PlayerId)`, where `Defender` is
`Player(PlayerId)` or `Planeswalker(ObjectId)`. `Pending::ChooseAttackers`
now carries the legal `defenders` list, and the engine validates a
declaration against exactly that list — "which planeswalkers may I attack"
(CR 506.2) is a rules question, and a client re-deriving it would be a
second, divergent implementation of the rule. `AttackerView::defending`
changed the same way, which is what took **`VIEW_VERSION` from 2 to 3**;
a client checks that on a game's first `GameStatic` and refuses a host it
cannot render.

`Defender` is an externally tagged serde enum over two transparent ids, so
the JSON is `{"Player":0}` or `{"Planeswalker":1234}` where a v2 payload
had a bare `0`. A v2 client therefore fails to deserialise rather than
silently reading a planeswalker attack as an attack on seat 0 — which is
the point of the version bump being mandatory rather than advisory.

`ResumeGame{last_seq}` is answered as of 2026-08-31, by both servers.
`Session::resume` is deliberately **read-only**, where `pump` advances the
game: rebuilding a client through `pump` would drive every AI seat forward
as a side effect of somebody reconnecting. A client that is already current
(`last_seq >= seq`) is sent nothing rather than a redundant re-render. The
gateway now also uses that snapshot when a seat's socket lags behind the
broadcast, instead of dropping the player.

`HouseRules::decision_timeout_secs` is enforced as of 2026-08-31. It was
carried from the preset through `baylee-gamehost` into the proto and read by
nobody. The clock lives in the **engine process** (it started in the gateway;
it moved with the rules), never in the rules kernel or the session: the kernel
is deterministic, and a session that timed itself would replay differently on
every machine. `Session` only answers three clock-free questions — who owes an
answer, what a legal answer would be, and at which count of questions asked
(`decision_seq`) each seat was asked the one it owes (`asked_at`) — and the
process anchors each seat's deadline to that last one so it restarts when
the seat is asked something new rather than whenever the task wakes up. On
expiry the house agent answers for the seat, because it is legal for every
`Pending`; a timeout that produced an illegal action would leave the same
seat stuck on the same question forever.

`HouseRules::reconnect_window_secs` is enforced as of 2026-09-05, and it is a
**second clock**, not a longer first one. Like the decision clock it starts
when the table opens, not when the game is built (#256, above). A seat with no socket is on no
decision clock at all — nobody should lose on time to a question they never
saw — which was right and left the table waiting on a closed laptop forever.
So each awaited seat is on exactly one of two deadlines: the decision
clock if its socket is here, the reconnect window if it is not, and neither if
the chair is an AI's (it never had a socket to lose). The two limits are
independent: a table that gives its players all the time in the world still
must not sit forever on a player who has gone.

They also expire into different things. A decision timeout answers *once*,
because the seat is there and simply took too long over this question. A
reconnect timeout changes *who answers*: `Session::stand_in` puts the house in
the chair, because a player who is not there for this question is not there
for the next one either, and answering once would put the table back where it
was one decision later. `SeatAttached` hands the chair straight back
(`Session::hand_back`) — no window, no second deadline — and both directions
re-check the race, since a socket can return between a timer firing and the
expiry being applied.

It is the mirror of `SeatKind::Driven`, and the two are why a chair and
whoever is answering for it are separate questions in `Session`. A held chair
is **not** relabelled as an AI: `SeatIdentity` gained `away` beside `is_ai`
(`VIEW_VERSION` 12), because a seat that renamed itself to the house after a
thirty-second hiccup would be telling the table something untrue, and would go
on saying it after the player was back. The roster travels in `GameStatic`,
which is sent once per socket, so a chair changing hands now marks every
seat's roster stale and the next view carries a fresh one — which had been
missing since `take_over`/`release` existed.

Still open here: `time_extension_votes`, which unlike everything above does
need the wire — `TimeExtensionRequest/Vote/Result` are not in the proto.

Server: `baylee-engine-server` (tokio + tokio-tungstenite), one process,
games as `Session`s — engine + human seat + auto-driven AI seats
(baylee-ai). E2E smoke: real binary over a real socket
(`crates/baylee-engine-server/tests/e2e.rs`).

On the **listening** harness a socket names its own seat: `seat_token` is a
seat number, because that socket authenticates nothing and the field would
otherwise be read by nothing. Naming an AI chair takes it over
(`Session::take_over`), so the questions the house AI would have answered go
out over the wire instead, and hanging up gives the chair back. Two rules
keep it honest — a seat another socket is already driving is refused, and a
seat that is not at the table is refused — and the reason it is loopback-only
is now larger than it was: a connection is handed the hidden information of
whichever seat it names.

### Configurable waiting rooms (protocol 5)

Protocol 5 adds the optional `HouseRules.free_mulligans` count (0–7), in JSON
presets and protobuf field 8. When absent, `mulligan_free_first` still supplies
the old 0/1 count. All participants must upgrade together: an older engine
would silently ignore an explicit count.

Open-room creation and joins accept an empty `deck_id`; a deck is required
before readiness. `POST /lobby/games/{id}/configure` takes `name`, `chairs`,
`password` (null preserves, empty removes), and `setup` (`starting_life`,
`free_mulligans`, optional `loop_policy`, per-seat `life` and `permanents`). Only the current host may
change these while waiting. Changes validate atomically, cannot remove an
occupied chair, and invalidate human readiness when gameplay settings change.
Starting cards are bounded registry-resolved permanents, never dev commands.
Listings expose setup and each seat's deck format, never the password.
A seated client's live listing query follows the room id, independent of search
pagination. Existing join-order host succession applies unchanged.

**Seating before play.** Joining without a seat takes the first free human
chair. The listing gives participants in ordinary waiting rooms a `places`
object. Its `locked` bit mask starts with P1 in bit zero. Commands use
zero-based seat numbers and the displayed revision. The gateway resolves
the caller from the authenticated account while holding the lobby lock.
Each chair participates in at most one offer. Only the participants and
the host see it. Leaving a room clears the departing player's lock.

`choose` exchanges with an open chair or the house immediately. Another
person must first `accept` or `cancel`. The sender can withdraw. The host
may `lock`, `unlock` or `place` (move and lock the source at its destination).
External bridges, hosted orders and rematch reservations are seat-bound.
When either chair has an individual setup, the host decides `keep`,
`follow`, `copy_from` or `copy_to` before the exchange can commit. The host
may also `swap_setup` without moving anyone. An exchange keeps teams at
the chairs and moves grants, decks and join order with the players.
Exchanges and setup changes reset human readiness. A pending setup choice
blocks Start. Changes in the table arrangement invalidate stale decisions.

New ordinary tables use loop policy `Off`. A host may explicitly select
`RunOnceThenBreak` (the existing house rule) or `CompRulesDraw` while waiting.
The optional setup field preserves the underlying preset when absent; it never
rewrites legacy records or frozen challenge packages. The resolved preset chooses
`standard` for Off and `standard-loops` for either enabled policy. An unavailable
artifact does not fall back to another policy. The older numeric protobuf
`HouseRules.loop_policy` retains 0 = break and 1 = draw, adds 2 = Off, and refuses
unknown numbers. Missing numeric fields retain their legacy meaning.

### Game types

`RoomSetup.game_type` and `HouseRules.game_type` carry the same optional
specialized rules. Both omit the field when unset. For an ordinary game,
`GameType::resolve` reads the existing chair count, team assignments and
`two_headed_giant` flag. `GameType::rules` in core gives the seat counts
and compatible modes and decks. A type's public settings belong to that
type. A secret assignment has no field in the preset. The administrator's
separate envelope carries the Traitor roles. It never gives an administrator
access to an unrevealed team or a binding.

The engine accepts `"game_type":"Star"` for five individual seats. Only
the two opposite seats are opponents. Several survivors can win at once
([Star](engine-internals.md#star)). The game result can name an explicit
set of seats and `GameEnded.winners` already carries that list.

The value `{"Traitor":{}}` is for four to eight individual
seats. [Traitor](engine-internals.md#traitor) deals the roles from the
game seed. The public preset carries only the host's life and truce settings.

Use `"game_type":{"Archenemy":{}}` for one player against two or three
allies, without schemes. The optional `boss` is a zero-based chair and
defaults to 0. The optional `boss_life` and `ally_life` accept 1 to 999.
Their defaults are twice the format's life and the format's life per ally.
This also applies to Commander decks. All table modes can be combined.
View 122 carries `table.archenemy` in the same fourth slot as the other
specialized payloads. Its `boss`, `active_members`, `primary` and
`ally_primary` are public. The active primary declares attacks. The
other side's primary declares blocks. The Giant field `active_partner`
stays empty. Hosting and replay require engine link 6.

Use `"game_type":{"Emperor":{"range":"wide"}}` for [Emperor](emperor.md).
It requires six seats. Omitting `range` defaults to `wide`. Only `official`
requires the Comprehensive Rules draw policy and the card inventory.
In view 121 the public `table.emperor` gives `limited`, each seat's reach
and eligible neighbours, the current defender and the seats that drew.
While `choosing_defender` is true the attacker chooses between two neighbours
with `ChoosePlayer`. Deployment is a granted activated ability
followed by `ChooseTargets`.

View 120 introduced the same frames and patches for Star and Traitor. A specialized
table carries `table` with its type, winners and, for Traitor, the Baron,
rounds of truce left, the revealed Traitor (if any) and whether life is
shared. Only the live player's projection has `my_role`. Watching,
administrator access and replay perspectives never grant it. Only once
`game_end` is set does `table.final_traitor` name the dealt Traitor to
everyone. Together with the Baron this identifies every role, including
in the last replay frame. Ordinary frames keep their existing encoding.
View 121 adds `ForcedTraitor` to distinguish the expiring action from
the private reveal. Holds and yields cannot pass it for the player.

For [Hidden teams](engine-internals.md#hidden-teams) send
`{"HiddenTeams":{"sizes":[2,2,2],"top_cards":10}}` on a six-seat table.
The two to eight positive sizes must sum to the number of chairs.
`top_cards` defaults to 10 and accepts 1 through 65535. Seats carry no
team assignments. Any deck format, life total, common deck and supported
table modes can be combined with the deal.

View 121 also adds `table.division`. The public settings, revealed team numbers
(from 1 in the order of the sizes) and the pairs allowed to share hands
are the same for every lens. The host subtracts all revealed seats from
the sizes, including seats that have left. If only one team has places
left, those players can also exchange hands with their plain teammates
through `ShareHand`. This grants no other team rights. A player who leaves
cannot exchange hands. No frame or log gives the remaining count or
signals a new binding. Even all-hands replay shows the full deal only
in the final position. Live AI reasoning is withheld on these tables.

`GET /info` lists `game_types`. After creating a casual room, configure
its setup. Send `X-Baylee-Game-Types: Star,Traitor,HiddenTeams,Emperor,Archenemy` on room requests and
`game_types=Star,Traitor,HiddenTeams,Emperor,Archenemy` on seat and watch sockets, naming only the
types the client can read. A missing list means ordinary games only.
The gateway refuses an unsupported table before sending a frame. The
standard engine pack (revision 4) must support the type even on recovery and replay.
The LAN and offline links check the view version before opening a table.
Ranked, Tower, challenges, adventure and the older protobuf preset remain
ordinary-only.

### Table modes

`RoomSetup.modes` is what a host switched on beside the game type.
The switches can be combined wherever the game type allows them. Every
hosted type allows five basic lands and a common deck. Only Emperor
with official range refuses Planechase pending verification of CR 801.18.
A table without modes omits the field.

| Field | Mode |
| --- | --- |
| `planechase.sets` | [Planechase](planechase.md) with one planar deck for the table, shuffled from the planes of these sets: at least one, each once. `First2009` is the one there is. |
| `five_lands` | Each player starts with one of each basic land on the battlefield, apart from their deck. |
| `same_deck` | Each player shuffles a separate copy of the host's list. |

Same deck works with any supported game type and its other modes. In
the waiting room only the host chooses a deck. Seated players receive
`shared_deck` with the main rows, commander names and sideboard, stripped
of notes and without collection or folder data. Changing that choice
clears readiness. On succession the new host must choose again. A rematch
keeps the shared list everyone saw, even if the host edited the saved deck.
Each seat keeps its own sleeve and playmat.
Each seat's whole `GameStaticMsg` includes `shared_list`, the registered
card indices in the three zones before shuffling, so a bridge also knows
the list on reconnect. Other games omit it. No shuffle seed or library
order is sent.

- **Which switches to offer.** `GET /info` gives `table_modes` in the same
  shape as `setup.modes`, with all supported switches on and all supported
  sets listed. An absent field means none. Check the chosen subset with
  `TableModes::supports`. The table list and the waiting room carry
  `setup.modes`. A change resets readiness. A rematch keeps the switches.
- **A gateway from before a mode drops it** and sends the room back without it.
  A client compares that answer with what it asked for. For the same reason a
  field a build does not know is no error, and a set it does not know reads as
  `Unknown`, which no table starts with: a client reads the whole table list at
  once, and one newer table in it must not cost the rest.
- **A room cannot name the cards.** The game's preset carries the modes as
  `HouseRules.modes` and the planar deck beside them as
  `HouseRules.planar_deck`, sorted, so a record holds the exact deck and a later
  build that has more planes replays it. The engine shuffles it, and its order
  is in no view, log line or fork.
- **A ranked duel plays no mode**: the preset is refused
  (`PresetError::RankedWithModes`), and `HouseRules::is_ranked` says no.
- **The engine has to know them.** One whose link revision is below
  `TABLE_MODES_LINK` (5) gets no such setup, resumed game or replay job.
  Tower and the lab have fixed rules. Local, LAN and ordinary gateway
  tables all resolve the switches through `decks::apply_room_setup`.
  The five lands enter untapped before mulligans, in addition to the
  permanents named for each seat. Each head of a Giant gets its own five.

### A mixed table

Ordinarily the host's deck names the format a waiting table goes by
(the listing's per-seat `format`). Players see a warning before joining
and in the room when their deck format differs. A mismatch alone never
refuses a chair. The Create-table sheet's Mixed template sets `setup.format`
to `"mixed"` (`baylee_core::preset::TableFormat`). It suppresses these
mismatch notices and allows Commander, Highlander and freeform decks side by
side. The separate `deck_warning` check still reports violations within each
deck's own format unless the host explicitly sets a format via `…/list`.

- **What the game runs as.** Nothing in the rules changes. The game is built as
  every room's is: each seat's commanders go to the command zone
  (`SeatSpec::commanders`, whatever the format), `GamePreset::format` is read
  off the decks as before (Commander if any deck names a commander, which the
  engine uses only for a default life every room overrides), and every seat
  starts at the room's explicit `starting_life` and free mulligans, or its own
  per-seat `life`. The Mixed template opens at 20, the basic game's life
  (CR 103.4), because no one format's number is the table's; the host can
  Adjust it, or give a commander deck its 40 as that seat's own life.
- **Which decks it takes.** The gateway validates deck rows on save and
  loads them again for the game. Format warnings alone allow play.
  An explicitly selected list and gateway card blocks still apply.
- **The wire.** Additive: `setup.format` is written only when it is not the
  default (`"host"`), so a room that never chose one serializes as before, and
  an unknown word reads as `"host"` (`#[serde(other)]`) rather than refusing
  the host's edit. No `PROTOCOL_VERSION` or `VIEW_VERSION` change: the engine
  never sees it. An older client lists a mixed table as the host's format and
  warns as before; an older host's edit (which drops the field) turns the room
  back into a host-format room.

### Starting-card cosmetics and counters (protocol 6)

`RoomSeatSetup.permanents` stays an ordered string list, now using the existing
single-copy deck-row suffix syntax without its leading count. Each line may
carry a printing UUID, set, collector number, language and finish. The room UI
shows independent badges rather than a delimiter-separated input.
`RoomSeatSetup.counters` is an optional parallel list of counter lists, one per
permanent, each entry `{kind, amount}`. Removing a copy removes its counter list.

The gateway resolves and validates the complete draft atomically. At start it
appends the chosen print to the preset print table and seeds counter placements
in `HouseRules.starting_counters` (`seat`, `permanent`, `counters`). Protocol 6
adds the corresponding protobuf messages. Old peers are rejected rather than
silently discarding starting counters. The engine validates placement bounds
and counter kinds, then applies the amounts before the opening procedure.

The host's occupied seat is ready once it has a deck and a seat token. Guest
readiness remains explicit. Listings and Start use the same predicate, including
a rematch's reserved-seat check; host succession automatically transfers this
readiness behavior to the new host.

### Target context and bounded repeated answers (view 37)

The chooser's `PlayerView.targeting` names the source, its captured printed
rules, an optional `StackText`, `whole_spell`, `second` and `batch_count`.
Other seats receive no targeting context. `whole_spell` requests the full
non-modal spell face; a selected mode/ability uses the exact text locator.

`side` is `Harmful` or `Helpful` when the rules of the effect asking say what it
does to what it names: the selected mode's effects, or an Aura's statics on its
creature (`baylee_engine::target_side`). It is a reading of the card and says
nothing about which target is best. It is absent for a clone, a fight, a redirect,
the second of two target clauses and anything the reading has no row for.
Neither `PROTOCOL_VERSION` nor `VIEW_VERSION` moves: a reader that does not know
the field never sees a difference.

`PlayerAction::ChooseTargetBatch { objects, players, count }` explicitly
answers 2 or more consecutive identical triggered-ability target questions.
The engine checks the current chooser, advertised count, target membership,
cardinality and duplicates. Each occurrence takes the ordinary answer path;
intervening choices, different effects and invalidated targets stop the batch.
There is no persistent automatic targeting policy. Replay records retain this
action and deterministically expand it through the same path.

View 37 also adds `LogEvent::TurnedFaceUp`. Prototype and disguise extend
`CastModeKind`; `TURN_FACE_UP` is a reserved ability-menu index naming a
special action, not a stack-using activated ability. These changes share the
unreleased protocol-7 batch; no release/tag is created by this work.

### Chosen creature type (view 38)

`PublicObject.chosen_subtype` carries the creature type named for a permanent,
for example Reflections of Littjara or Cavern of Souls. The choice is public
and is shown to every seat. A missing field decodes as `None`. Clients keep
permanents with different named types in separate groups and label the choice
on the battlefield using their own language.

Target-changing kicker spells now offer `CastModeKind::Kicked` with the complete
base-plus-kicker mana cost before choosing their targets. This is part of the
unreleased protocol 7 changes. The client plans that whole cost and preserves
the chosen mode while floating mana; the gateway still treats seat frames as
opaque.

### Public suspend state (view 39)

`PublicObject.suspended` marks a face-up exiled card with an active suspend
countdown. Every seat receives the same public flag and time counters. The
client keeps a scrollable list of these cards, with their owners and counters,
independent of the camera's current seat; a click opens that owner's exile.
The flag defaults to false when absent. No hidden zone is added to the view.

### Choosing a card name (view 41)

"As this artifact enters, choose a card name" (Pithing Needle) is
`Pending::ChooseCardName { player }`, and it carries **no options**: any
card's name may be chosen, of any of its faces (CR 201.4, 201.4b–f), so the
option set is the card pool, which every client and agent of the same build
already has. A list here would send a few thousand names with every frame
that asks. The answer is `PlayerAction::ChooseCardName { card, face }`, a
`CardIndex` and a face index; the engine refuses a card its pool does not
have and a face the card does not print, and the question stays open. There
is no answer that does nothing, so the decision clock leaves it to the house
(`timeout_answer` is `None`), which names an opponent's permanent it would
stop. Both ride as JSON inside the envelope like every other question, so
`PROTOCOL_VERSION` does not move, as it did not for `Arrange`.

View 113 and protocol 70 add `excluded_supertypes` beside the existing type
restrictions. A named face is legal only when it has none of those printed
supertypes; an empty set excludes nothing. Desperate Research uses
`SupertypeSet::BASIC`, so basic land names are refused while nonbasic land
names remain legal. JSON snapshots written before the field default it to
empty; positional binary peers must use the new version.

`PublicObject.chosen_name` is the name chosen for that permanent, a
`NamedFace { card, face }`. The choice is public and every seat is told it;
a missing field decodes as `None`. Two permanents naming different cards do
not share a board pile, and the client labels the permanent with the face's
name.

### A Room's doors (view 42)

`PublicObject.unlocked_doors` is `Some([left, right])` for a Room on the
battlefield, each `true` while that half is unlocked (CR 709.5c), and `None`
for everything else; a missing field decodes as `None`. The designations
are public and every seat is told them. A Room with different doors open is
a different board pile. What a locked half would print is already absent
from the other fields (a locked half has no name, mana cost or rules text,
CR 709.5; with no door open `rules` is `None`).

Unlocking a door is a special action (CR 116.2m, 709.5e), offered in
`legal.abilities` under two reserved indices below `TURN_FACE_UP`:
`choice::unlock_door(half)` names the index, `choice::door_to_unlock`
reads it back, and `choice::is_special_action` is true of both and of
`TURN_FACE_UP`. The answer is the usual `PlayerAction::ActivateAbility`,
so `PROTOCOL_VERSION` does not move. It is offered only with the half's
mana cost floating, at sorcery timing.

### What a number counts: `ChooseNumber.reason`

`Pending::ChooseNumber` asks for an X, and since Lose Focus also for how
many times to pay a replicate cost (CR 702.56a). The two are the same
answer, `PlayerAction::ChooseNumber(n)`, and differ in what the question
means, so the question says: `reason` is `NumberPrompt::X` or
`NumberPrompt::Replicate { cost }`, the cost paid each time. A missing
`reason` decodes as `X`, which is every question sent before it existed, so
neither `PROTOCOL_VERSION` nor `VIEW_VERSION` moves. A replicate question
offers `0..=max`, where `max` is the most payments the caster's mana can
cover; the copies then ask their new targets as the trigger resolves, with
the question every copy asks.

`NumberPrompt::Multikicker { cost }` is the same question for a multikicker
(CR 702.33c), and it is a variant a reader before `VIEW_VERSION` 85 cannot
parse. Its `max` is what the floating mana pays once nothing is left to tap,
and the engine's ceiling of 50 (`REPLICATE_CEILING`) while something is, as an
X's is: a client that plans its mana narrows it (`Interaction::cap_number`),
and a count the window cannot reach reverses the cast. So 50 is the most a
spell can be kicked in one cast while lands remain. No printed multikicker asks
for a count near it, and the rule itself sets no limit.

`NumberPrompt::CombatDamage` is one creature's share of a division of combat
damage. Where the attacker has trample and the table asks (CR 702.19b,
`HouseRules.divide_trample`, absent means off, and it is not written while off),
it carries `lethal`: what is lethal to `recipient` (deathtouch and marked damage
counted). The last blocker is then asked too, with `min` that lethal or all that
is left if less, and what it leaves over goes to the player, planeswalker or
battle attacked once every blocker has lethal. A share short of lethal ends that:
`lethal` is absent from then on, nothing goes past them, and the last takes the
rest unasked, as in any other division. So does a share with one answer. Absent
`lethal` decodes as `None`, which is every question sent before it existed, and a
reader of 86 ignores the extra field and still reads `min` and `max`, so neither
`PROTOCOL_VERSION` nor `VIEW_VERSION` moves.

### Where a resolved spell goes

`Pending::ChooseCastMode` also asks where a resolved instant or sorcery goes,
with every option a `CastModeKind::SpellEnding(SpellEnding)` (`VIEW_VERSION`
85), when more than one "instead" wants the move to the graveyard: `Hand`
(buyback), `Rebound`, `Adventure`, or `Exile` (an effect that replaces the
graveyard). `player` is the spell's controller (CR 616.1), so a controlled
player's question is answered by their controller, and `object` is the spell,
still on the stack with its effects done. The answer is
`PlayerAction::ChooseMode` with the option's position. It is not a way to cast:
`cost` is zero, nothing can be cancelled, and no question follows it.

### What a buyback question carries

`YesNoPrompt::Buyback { cost, parts }` (`VIEW_VERSION` 85) is asked as a spell
is cast, with the other additional costs, and only when a yes could be paid.
`cost` is the mana as it stands, after `Modifier::BuybackCostsLess`; `parts`
(`BuybackParts`) counts what else it asks, because the card's own cost parts
hold `'static` filters no wire can carry and a reader must still be able to
name the whole price. The objects are asked after a yes, as `ChooseCards`.
`source` is the card's `AbilityRef::ADDITIONAL_COST`, and no standing answer is
stored under it. `LegalActions::buyback_less` tells a planner what comes off
the buyback cost before the cast begins; absent means none.

`PublicObject::times_kicked` and `PublicObject::bought_back` say, for a spell
on the stack, what was announced for it (CR 601.2b). Every seat is told; both
are absent on anything else, so they cost a view nothing.

### What a question holds an answer to

`apply` refuses an answer only for a reason its question states, and takes
every answer inside what it states. `Pending::answer_fault(&PlayerAction)`
returns that reason as an `AnswerFault`, or `None`; the engine runs it
first and refuses with `IllegalAction(fault.reason())` (`MismatchedAction`
for an answer of the wrong kind), so a client or an agent that checks an
answer with it before sending is never refused for it. Only the seat is
checked before it: a seat the question does not ask gets
`MismatchedAction` whatever it answered, so a refusal never tells it what
the question holds (a search's options are cards in a hidden library). Three bounds the
engine used to hold without saying are fields:

- `ChooseCards.total: Option<CardTotal>`. `CardTotal { of, weights,
  at_least, at_most }`: `weights[i]` is what `options[i]` counts for, as
  the engine counts it, and the chosen weights add up to at least
  `at_least` and at most `at_most` (each inclusive, `None` = no bound).
  `of` (`Measure::Power`, `Toughness`, `ManaValue`) says what is summed,
  for a label. Crew N (CR 702.122a) is `of: Power, at_least: Some(N)`
  over each creature's power; a negative power counts below zero
  (CR 107.1b), which a client summing the view's powers floored at zero
  would get wrong. Fault: `TotalTooLow` / `TotalTooHigh`.
- `ChooseBlockers.bounds: Vec<AttackerBound>`. `AttackerBound { attacker,
  min_blockers, max_blockers }`: that attacker is blocked by no creature or
  by `min_blockers..=max_blockers` of them (`u32::MAX` = no most). Menace
  (CR 702.111b) is `2..=u32::MAX`; an attacker not listed has no bound.
  Each blocker is named once (CR 509.1a: it blocks one creature). Faults:
  `TooFewBlockers` / `TooManyBlockers`, `Repeated`.
- `Mulligan.can_take: bool`. `false` once a further mulligan would leave an
  opening hand of zero cards (CR 103.5); `MulliganTake` is then refused
  with `NoFurtherMulligan`.
- The combat requirements (CR 508.1c–d, 509.1c), from fields the
  questions carry: a declaration of attackers satisfying fewer than
  `ChooseAttackers.minimum_required` entries of `required` faults `MustAttack`.
  An absent minimum means `required.len()` for compatibility. `alone`
  defaults to empty; declaring one of its creatures with any other attacker
  faults `NotOffered`, as does sending a creature in `limits` elsewhere.
  A declaration of blockers obeying
  fewer requirements than `ChooseBlockers.obeying`, counted by `demands`,
  faults `MustBlock`.

Each field decodes as `None`, empty and `true` when missing, which is every
question sent before it, and a reader that does not know a field skips it,
so neither `PROTOCOL_VERSION` nor `VIEW_VERSION` moves; the fields
ship with the unreleased protocol 8. What `apply` still
refuses, and why no field states it (a card not in the seat's own hand, a
name the pool does not print, another seat's answer), is surveyed in
`docs/pending-constraints.md`.

### Dash (`CastModeKind::Dash`)

A card with dash (CR 702.109a) is offered `CastModeKind::Dash` in
`Pending::ChooseCastMode`, with the dash cost as the option's cost, beside
`Normal`. It rides as JSON inside the envelope like every other cast
option and is part of the unreleased protocol-7 batch, so
`PROTOCOL_VERSION` does not move. The client labels the row with the
keyword in the player's language. The haste and the return at the next end
step are the engine's; the return is an ordinary triggered ability on the
stack, with no question of its own.

### Escape (`CastModeKind::Escape`)

A card with escape (CR 702.138a) in its owner's graveyard is offered
`CastModeKind::Escape` in `Pending::ChooseCastMode`, with the escape mana
as the option's cost, once the graveyard holds enough other cards to exile.
The exile is asked next, as `Pending::ChooseCards` with
`ChoicePrompt::CostExile` and `min == max`, over the other cards in that
graveyard. Like dash it is part of the unreleased protocol-7 batch, so
`PROTOCOL_VERSION` does not move. `PublicObject::flashback` carries the
escape mana to the owner while the cast can be paid, so a planner taps for
it. The client labels the row with the keyword in the player's language.

### Keeping cards during an equalization (protocol 10, view 45)

`ChoicePrompt::Keep`, `KeepLands`, `KeepCreatures` and `KeepPermanents`
identify `ChooseCards` selections whose chosen cards stay; the unchosen cards
will be discarded or sacrificed. The prompt names the correct zone/type in
the client and seat narrator. Exact counts remain
`min == max`. Counts greater than 255 use successive choices over the remaining
options, without applying the sacrifice/discard between those choices.

`LogEvent::CardsKept { player, cards }` announces permanent choices in turn
order so later players can see the earlier decisions. These references preserve
face-down visibility. Private hand choices never produce this event; discards
become public only once everyone has chosen. This adds enum variants, so older
protocol/view readers must refuse the session rather than silently omit them.

## Spell cost planning (protocol 11)

`LegalActions.spell_increases` carries `(ObjectId, CastModeKind, u32)` entries
for generic increases other than commander tax. It defaults to empty and is
omitted when empty. Normal applies to alternative costs; explicit face, prototype
or disguise entries override it and may be zero. Only the acting seat's own
candidate zones and explicit play permissions contribute identities. Clients and
AI plan the additional mana before casting, then consult the refreshed legal
list. Protocol 11 requires all peers to upgrade together: an older planner would
stop at the printed price under Gloom even though the JSON field is additive.

The same version adds default-empty `activation_increases` entries
`(ObjectId, u32)`, identifying generic increases on controlled permanents.
These keep mana planners from treating taxed activations as free mana sources;
manual activations remain governed by the authoritative legal-action lists.

### Spell cost reductions (compatible addition)

`LegalActions.spell_reductions` is the other half of `spell_increases`: the
same `(ObjectId, CastModeKind, u32)` shape, the same identities (the acting
seat's own candidate zones and play permissions) and the same override rule
(`Normal` applies to alternative costs and flashback; face, prototype and
disguise entries override it and may be zero). The amount is the generic mana
the cast's total cost is reduced by: rules effects (Goblin Warchief's "Goblin
spells you cast cost {1} less", `SpellsCostLessPerCounter`) and the card's own
printed reduction (affinity, Surgical Metamorph), which the view cannot
evaluate. A disguise cast has no printed reduction. It defaults to empty and is
omitted when empty, and it never changes what `spell_increases` says: an entry
in the increases still means only the increases.

A planner prices a cast as CR 601.2f determines its total cost: increases
first, then reductions, which take off generic mana only and never go below
`{0}` (CR 118.7a). In the workspace that is one function,
`baylee_ai::spell_price`, which the house, the LLM seat's reach and the
client's planner all call. An older planner that ignores the field prices
the printed cost, which is what every planner did before it existed: it
offers a reduced spell late and taps one land too many, and the engine
still charges the right price. No protocol or view version moves.

Protocol 12 adds `ChoicePrompt::RemoveLandCounters`, identifying the land whose
linked counters will be removed. The German/English client and seat narrator
explain the consequence before confirmation. No view schema change is needed.

### What a question is about

`ChoiceRequest.context` (field 4, additive: absent or empty reads as no
note, and an old client ignores it) is a `baylee_core::wire`-encoded
`baylee_engine::engine::DecisionNote`: the public part of the engine's
`DecisionContext` for the question it rides with, owned. Which printed
ability or mode asks (`printed` as card and face, or a registry `token`,
`ability` as its place in that printed list, `mode`), how far a resolving
ability has run (`done`), the cast route (`cast_mode`, `alternative_cost`,
`cost`), the X (`x`, `life_x`, `x_targets`), the second instance of
"target" and what the first chose (`second_instance`, `first_targets`),
and whether the question is what a clone enters as a copy of (`copying`,
`copy_mods`). An offer of other tokens than those about to be created
(`YesNoPrompt::MayDo`, or `TargetPrompt::CopyOf` where the original is chosen)
has `tokens_instead`: everything that is created after a no (`declined`) and
after a yes (`accepted`), what the other replacements of the same tokens add
included, and whether the offer stands alone, `Before` those (a no brings it
once more behind them) or `After` them. A kind of token is a registry number as
in `PublicObject::token`, a card face it is a copy of, the permanent chosen with
the question, or unnamed; each stands once with its count, first what the offer
is about. A seat that answers as the house does rebuilds the context
from the card registry (`baylee_ai::noted`), so `baylee-seat --mind house`
and its house fallback answer from the context the table's own house reads
(`docs/house-ai.md` §"The seated house").

It tells the seat nothing its view does not:

- **Who is told.** Only the seat that answers the question
  (`decision_actor`), never a spectator or a replay, and only about its
  own announcement: the context names the player whose cast, activation,
  trigger or entering permanent it explains (`DecisionContext::actor`), and
  the note goes to the seat that answers for that player (itself, or its
  controller under CR 724) or to none (`Engine::decision_note_for`). A
  question another seat answers in the middle of someone's announcement (an
  opponent naming the targets) carries no note. A resolving spell or
  ability is on the stack for everyone, so its note goes to whichever seat
  it asks.
- **Which card it names.** The asking card only where the seat may name the
  source: in a zone its view shows, read as the player entitled to look
  (its own hand, a controlled player's hand, the public zones), and not
  face down to it (`view::may_name`). And only where the seat is shown every
  card the note points into (`view::card_shown`; a card in `tokens_instead` it
  is not shown reads as unnamed): a granted ability's text
  is printed on its grantor, a copy's modifications on the copy's card, so
  a grantor in an opponent's hand is never named through the ability it
  granted. Otherwise the note keeps the route, the X and the targets the
  seat named itself and drops which card asks
  (`DecisionNote::without_identity`). The targeting context of the view
  (`targeting`) follows the same two rules.
- **What a reader accepts.** A note that does not read is no note; the
  question stands as before. `tokens_instead` is the last field, and an engine
  from before it (the frozen version-113 workers among them) ends its note ahead
  of it: `DecisionNote::from_wire` reads both, and every reader goes through it.
  `first_targets` reads at most `DecisionNote::MAX_FIRST_TARGETS` (64) and a
  list of tokens at most `TokensInsteadNote::MAX_KINDS` (16, past which the
  writer puts the rest together as one unnamed kind); a frame that names more
  does not read; the house reads an X or a target count past `u16::MAX` as that,
  and an index past its list, a card or token the registry does not hold or
  a card with no face as nothing (`baylee_ai::noted::Noted`).

The gateway forwards it as every seat frame, without decoding it.

## Mutate and dungeon resolution choices (protocol 35, view 82)

`ChooseCastMode` also carries resolution decisions: `MutatePosition(bool)` selects
above/below the existing permanent, `Dungeon` selects an ordinary venture dungeon,
and `DungeonRoom` selects one of its connected rooms. These choices have no mana
cost and appear in the decision drawer even when their source is not a visible
card. Older peers cannot decode these enum variants and must refuse the new
protocol version.

The public object's `TOKEN` status distinguishes an actual token permanent from
`MELDED_CARD`, a physical melded permanent that uses a registered back-image token
identifier. Image identity alone is not rules identity. Internal merged
components are omitted from the command-zone view; the battlefield permanent
shows its top printing and retains its existing object handle.

## Votes (protocol 37, view 83)

A vote (CR 701.38a: each player, starting with a specified player and
proceeding in turn order, chooses one of the choices) is asked of each voter
in turn as `Pending::ChooseCards` with `ChoicePrompt::Vote`, `min == max == 1`;
the options are what that player may vote for. A player with no legal choice
is not asked. Each ballot is announced as it is cast (CR 608.2d), so the next
voter knows every vote before theirs, and nothing about a vote is hidden:

- `LogEvent::Voted { player, object }` is written to every seat's log as the
  ballot is cast, not when the vote is counted. `object` is a `LogObject`
  with the ordinary visibility of what was voted for.
- `PlayerView::ballots` (and `SpectatorView::ballots`) is the vote in
  progress: every `Ballot { voter, choice }` cast so far, in the order cast,
  the same in every seat's view and a spectator's. It is empty outside a
  vote, absent on the wire while empty and read as empty when absent.

The prompt and the log line are enum variants an older reader cannot
decode, so `PROTOCOL_VERSION` is 37 and `VIEW_VERSION` 83; `ballots` alone
would be additive. The client heads the question "Cast your vote" and ends
the prompt line, the voter's and every waiting seat's, with the tally
("Votes so far: …"); the LLM seat reads the prompt in its own words and the
ballots in the log it is narrated.

Protocol 37 also distinguishes the counter kind in
`YesNoPrompt::ApplyAdditionalCountersNext`: `kind: Some(kind)` introduces
that kind through an entry replacement, while `kind: None` adds to each
kind already being placed. The client and LLM narrator name the specific
kind when present. Replacement applicability is recalculated after each
choice (CR 616.1f); an entry replacement must introduce the first counters
before a counter doubler can apply.

## Separate Tower v2 player API

Offline content/operator administration is deliberately absent from the HTTP API.
The executable's stdin-only `--admin` / `--check-admin` commands accept a closed
operation set under schema-owner SQL authority; neither a player credential nor
any application operator role can open an administrative route. The exact input,
idempotency and revocation rules are in [Tower operations](tower-operations.md).

The global Baylee Tower authority exposes `POST /v2/player` independently of a
gateway. Its reusable contract is `baylee-tower-api`, version `7` in the required
`Baylee-Tower-Version` header. Requests require exactly one canonical opaque
`Authorization: Bearer …` issued by Central for this Tower origin, and exactly
`Content-Type: application/json`. Origin, Cookie, Content-Encoding, query strings,
duplicate credentials/version headers and unknown JSON fields are refused.
No browser CORS route or caller-supplied identity/destination exists.

The tagged `operation` is `cohorts`, `cohort`, `runs`, `run`, `locate`, `hosts`, `start`,
`command`, `reserve` or `withdraw_echoes`. `start`, `command` and `reserve` carry a UUIDv7 request ID;
the exact request must be retained after a lost answer. Commands carry the last
observed run revision. The authority alone samples start/opponent/shuffle/policy
randomness; stored request receipts return the original committed answer on an
exact repeat. Account ownership comes from fresh Central introspection, never
from a JSON field. Neither a result nor a replacement state can be submitted.

`cohorts` and `runs` accept an exclusive optional UUID cursor `before`, return at
most three publications or eight runs ordered by descending ID, and continue below
the last returned ID. Cohorts expose their exact registry/rules contract, reviewed
card prices, frozen starter pool and owner-specific canonical `offered` indices.
Generation five publishes fifty to sixty-four Commander decks and offers exactly
three; retained generations offer their original three or five-to-eight choices.
Draft reads create only a bounded technical seed, never echo consent or a run.
Concurrent reads use the owner lock and the same saved seed. Start independently
rejects unoffered choices; unpaid abandonment/reload reuses the sample. Only
verified settlement advances the seed. Runs expose only the owner's shop, cards, inventory, phase,
revision and verified outcome/turn/potion history. Execution leases, package
commitments, record heads, opponent builds and seeds are unrepresentable in the
player projection. Ordinary run reads exclude expired rows and foreign owners.

`cohort` reads one immutable public catalog by its published UUID, including after
enrollment closes. This lets an existing run retain its exact card prices and
starter interpretation independently of the current enrollment page. It reveals
no private opponent, package or record and cannot reopen enrollment. The SDK
requires the response to name the requested cohort.

`locate` takes an owned `run` UUID and reads its current revision, phase and
execution destination independently of immutable command retry receipts. Only
Reserved/Playing runs with an enabled host and an explicitly approved destination
return a host UUID, label and canonical gateway origin. Playing additionally
returns the current claim's transport game UUID. No fence, private package or
credential is exposed; quarantine, missing approval and disabled hosts return no
destination. Approval is an offline administrator operation, immutable for that
host identity. A remote host cannot choose an origin through this API.
The native SDK checks the requested run, UUIDs, phase/game relationship and
production HTTPS versus numeric-loopback development origins. The client must
obtain a separate gateway admission from Central for that origin; it must never
forward its Tower bearer. A destination is a fresh routing hint, not a seat grant
or capacity guarantee.

`hosts` takes an owned run and an exclusive optional `before` host UUID. It returns
at most eight approved, enabled gateway destinations with fresh available capacity
for that run's exact frozen executor, descending by host UUID. It does not expose
another player's activity or private builds. The SDK binds the returned run and
validates every origin, ID, ordering and page bound. Installed-but-busy artifacts
remain compatible for existing runs but are absent from this availability list.
An expired heartbeat disappears from reads without waiting for a cleanup job.

Requests are bounded to 16 KiB, responses to 1 MiB; body reading lasts at most
three seconds and online identity lookup five seconds. Admission is limited to
16 concurrent operations and 64 requests/second globally, of which one address gets
four and 32, followed by 120/minute per authenticated account. The address is the
last one in `X-Forwarded-For`, which the proxy on the same machine writes (nobody else
reaches the listener); an IPv6 address counts by its /64, and the /48 around it gets
half as much again as one address. A caller without the header is a program of this
machine. The account budget table is bounded to 4096
entries, the addresses' to the requests of one second; credential refresh cannot reset
either. HTTP statuses are 400 malformed, 401 missing/invalid scope, 403 current
terms, 404 missing/foreign run, 409 conflict/domain refusal, 413 body limit,
426 incompatible wire version, 429 capacity and 503 authority/storage failure.
Failures contain no remote diagnostics. Every handled player response carries
`Cache-Control: no-store`; success additionally carries JSON and version headers.

### Native live Tower transport

`GET /v2/player/ws/8` upgrades the native client to a WebSocket; the path binds the
wire version before authentication. It requires the same single Tower bearer and
rejects Origin, Cookie, Content-Encoding and queries. The initial `ready` event
confirms version 8. Each client frame contains a UUIDv7 transport `serial` and an
ordinary `request`; `reply` echoes the serial and carries the ordinary response or
a closed, value-free refusal. The serial is not the mutation's durable request ID.
An uncertain mutation must keep its original request and revision on retry.

`GET /v2/player/page/ws/8` is the same socket for Baylee's own page, which can send no
header with one. It takes the `Origin` `https://play.baylee.app` and no other, no
query and no Authorization; the cookies a browser adds are not read. The first
message is a text of 64 digits, a one-use ticket of Central's
(`page::PageSocket::Tower`), within two seconds. The service exchanges it for a
Tower token of its own, which the page never sees, and goes on as above, `ready`
first. Until then the socket is one of 64 unproven ones, at most eight of one address,
and takes no installed client's place. The HTTP routes take no page: the page asks for a game's place by
this socket, before and after its gateway has given the seat.

The connection retains up to four selected reads (run, ranking, hosts and cohorts).
`changed` carries a freshly authorized snapshot. Migration 015 emits transactional
PostgreSQL invalidation hints, consumed by one listener per authority process;
coalesced/missed hints and reconnects resynchronize those bounded subscriptions.
Hints carry no inventory and cannot authorize a read. SHA-256 snapshot digests
suppress unchanged frames without retaining four serialized snapshots per socket.
Migration 016 adds owner-bound draft invalidation after a verified settlement
changes the saved enrollment seed. Initial draft creation is silent; other
accounts cannot observe or invalidate that selection. Immutable publications are
bounded to 256 KiB independently of the 128-KiB mutable run state limit.
The native client ignores stale run revisions and never treats a pushed snapshot
as acknowledgment of an uncertain command.

A socket is read at 16 KiB a second at most, after 272 KiB at once, in whatever
pieces a message comes, and what comes in one read counts for 256 bytes at
least; more is read later and closes nothing, unless some 4,000 reads in a row
above the pace bring less than that.
There are at most 256 sockets and two per account; ordinary operation admission
and account budgets still apply. Identity is rechecked on every request/push and
every 15-second heartbeat. Unresponsive peers expire after 45 seconds; sends have
a five-second bound. Envelope limits are the ordinary payload bounds plus 128
bytes, bounded write buffering and no transparent replay. Host capacity is
refreshed on heartbeat because a lease can expire without a database write.
Native Tower browsing and commands use this transport without periodic HTTP
polling. Fresh gateway handover continues to use the scoped location/admission
flow below; no Tower credential is forwarded to a gateway.

`Account::tower` obtains its trusted origin from Central, then `TowerHttp::exchange`
sends only that scoped credential. It performs no automatic mutation retry and
follows no redirects. The player router, standalone launcher and native SDK are
implemented. `Account::play_tower` combines fresh owned location, separate Central
gateway admission and the strict empty-body gateway play operation. Its returned
human seat must have a canonical UUIDv7 and lowercase 64-hex capability, and a
second location read must confirm that game and the selected host/origin. No
caller-supplied address receives an account credential. Gateway attachment is
described below; complete native client
acceptance remains a separate milestone, not implied by this protocol surface.

Permanent v2 accomplishments use a separate native Central `TowerAward` RPC,
never a player/host route. The background courier sends only event UUID, account
UUID and the verified schema/run/cohort/stage/outcome/wins/defeats fact. It uses a
dedicated operator-provisioned issuer credential; the ordinary bridge and Tower
identity token grant no award authority. An exact event/account/run/stage receipt
is required before acknowledging the durable outbox. Central's `recorded` and
`account_gone` are terminal; all unavailable/invalid replies retain the event.
Local claim fences expire after two minutes; deferred facts back off from five
seconds to one hour and later ordinals cannot overtake an earlier undelivered
fact. HTTP responses are bounded to 4 KiB and five seconds, with no redirect.
`Account::tower_award_progress` and `Account::tower_award_export` instead use the
owner's original Central session. They work independently of Tower availability
and export at most 128 account-owned receipts per exclusive UUIDv7 cursor page.

### Private Tower host API

The same authority has separate `POST /v2/host` and `POST /v2/host/record`
endpoints. Their bearer must resolve in the Tower operator table with exactly the
Host role; a Central session, player capability, gateway credential, verifier or
supervisor is insufficient. Every store operation rechecks the enabled role and
current assignment/lease inside its transaction. Neither route accepts a rules
outcome, currency, player replacement state or an executable path.

`/v2/host` accepts bounded JSON operations `advertise`, `claim`, `renew`, `read`
and `seal`. Claims retain their execution-instance UUID across retries and carry
the human Central UUID from the gateway's verified session. The service checks
immutable ownership before changing the reservation; the SDK also checks that the
claim reply names that same account. Knowledge of another run ID cannot consume
its initial claim through a gateway. The public start route must never accept a
caller-selected account field. Only the
assigned host receives the immutable package, catalog, acknowledged prefix,
lease and **Central owner UUID**; the gateway must bind its human seat to that
owner. The authority chooses a 60-second renewable worker lease, unrelated to
how long the player or duel takes. `read` returns one retained private chunk,
and `seal` moves the exact durable prefix to independent verification without
awarding anything. Private JSON responses are bounded to two MiB, including
worst-case JSON expansion of one 256-KiB record chunk.

`advertise` carries two bounded deduplicated sets: `engines` is the installed
inventory, including busy agents; `available` is its currently free subset. Both
may be empty after disconnection. Capability replacement and indexed availability
commit together under the operator lock. The authority fixes availability at
60 seconds; no remote expiry or destination is accepted. Gateways refresh every
20 seconds and on explicit discovery/start, suppress available capacity while
admission is held, and cancel their owned periodic task when it is dropped.

`/v2/host/record` requires `application/octet-stream`: a four-byte big-endian
metadata length, strict JSON `{lease, expected, chunks}`, then exactly that many
four-byte big-endian chunk lengths and raw chunks. Metadata is at most 4096 bytes;
there are 1–64 nonempty chunks of at most 256 KiB, totaling at most eight MiB.
The final byte must complete a record line. Trailing bytes, truncated lengths or
payloads, extra metadata fields and changed retry boundaries are refused. The
whole batch receives one final ACK only after its atomic database commit. No
per-chunk append route exists. The parser checks all bounds before allocating
each chunk; the total HTTP frame bound includes every length prefix.

Host admission is capped at 16 concurrent operations, with an additional four
record-body slots. Authentication precedes reading large bodies; reading is
bounded to ten seconds. Native headers, no-store responses and closed error
statuses follow the player transport policy. A private response has no printable
diagnostic implementation. These routes are exercised over real HTTP/PostgreSQL.
`advertise` returns the authenticated host UUID, which a gateway can report to its
player for reservation without accepting a caller-selected host identity.
The standalone launcher combines
both routers with exact cohort verification queues; its configuration and graceful
shutdown contract are in `docs/dev/environment.md`.

The gateway-side async adapter is `baylee_account::TowerHost`, enabled explicitly
by `tower-host` without pulling in the native password/session SDK. It takes an
operator-configured canonical origin and dedicated token, verifies TLS, follows
no redirects and has a 15-second whole-exchange bound. Control replies must match
their operation/claim/index or exact seal binding. Batch replies must match the
fence and complete resulting byte/chunk counts; the native table still checks the
content commitment before releasing its barrier. There is no automatic retry;
the caller retains the exact claim ID/batch across ambiguous failures.

### Private Tower engine frames (protocol 49)

The gateway exposes authenticated `GET /tower` discovery and
`POST /tower/{run}/play` with the strict empty JSON body `{}`. Discovery reports
the authority origin, authenticated Host UUID and available exact Tower engine
identities. Both require a current non-admin Central player session. Play derives
the owner UUID from that session, checks participation/admission, retains its
claim ID across ambiguous failures and launches only an agent advertising the
complete reserved identity. Pending starts are serialized and capped at 32 total,
with at most two per authenticated Central account. Retry identities expire ten
minutes after first creation and are pruned at the next admission; repeated
attempts cannot extend that retention. An invalid/truncated authority reply is
ambiguous and retains the same claim, just like a transport outage. Definite
conflict/terms/version refusals clear it; a successfully attached game releases
its pending slot. Local expiry never grants execution: a fresh claim still goes
through the authority's live lease, ownership and fenced-recovery checks.
The cache key includes both authenticated account and run: a foreign attempt can
neither occupy nor clear the owner's retry identity, even after an ambiguous reply.
An attached owner's repeat reclaims the same human seat. Spectators and ordinary
rematches are disabled: the latter must not copy the private opponent build.

The gateway retains no authority to award a result. It renews its 60-second lease
every 20 seconds while attached, stopping renewal before sealing to prevent a
late renewal conflict from racing final views. Technical interruption closes the
local table and retains the authority's durable prefix. Each execution uses its
claim UUID as the transport game ID; a recovered execution therefore cannot be
closed by a delayed stop/status/socket callback for its predecessor. The authority
reservation, opponent and committed rules prefix remain unchanged.

Configured cohort queues also supervise expired unsealed executions. Migration 9
adds a small expiry index maintained in the same transaction as every run write,
and backfills existing playing states. Bounded discovery never grants recovery:
the supervisor locks owner/run/reservation and rechecks the exact generation,
deadline, phase and current authority time. A renewal or competing recovery wins
over an older queue hint. Revocation and restoration preserve every committed
byte, original allocation, frozen build and seed. Only a still-enabled compatible
assigned host may resume automatically. Three such retries per reservation are
allowed; further expiry or a disabled/incompatible host retains quarantine for
explicit supervision (the `supervise` admin operation), without a rules result
or economic compensation. The owner may instead retire a quarantined run, or one
whose reservation no host ever claimed, with the ordinary `abandon` command; it
ends the run with no outcome. A playing or verifying duel refuses `abandon`.
Cross-gateway reconnect discovery/reassignment remains separate work.

`Envelope.tower_frame` is reserved for the authenticated gateway/engine plane.
It contains at most 256 KiB of strict typed JSON control and one raw chunk of at
most 256 KiB. The existing socket frame limit is unchanged. Player/spectator
routes never forward this message. `baylee_tower_api::engine` defines the closed
Start/Read/Recovery/Append/Acknowledged/Seal/Sealed/Finished controls; role and ordering are
also checked by each endpoint's state machine. No operator credential, external
URL, executable path, arbitrary rules mutation or claimed win belongs in this
contract. Start freezes the game ID, package/catalog, names, exact durable prefix,
generation, original reservation byte budget and bounded replay resources.

Append splits a complete operation into ordered parts carrying the same previous
head, generation and total count. The gateway's bounded assembler produces one
authority HTTP batch only after the last part; only the complete content-matching
authority ACK unlocks another operation or sealing. Invalid ordering, interleaving,
partial ACKs, changed counts, exceeded bounds and incomplete final lines poison
the assembly. Reconnection must use fresh authenticated authority state. Recovery
pulls committed chunks by exact index instead of allocating the entire recording.
The claim response now includes the original byte budget, so reconnecting cannot
silently enlarge an old reservation's allocation.

The compiled Tower attachment now implements this native endpoint without an
ordinary-preset fallback. Startup must name the exact authenticated game. Human
frames arriving during a pending ACK/reconstruction are bounded to 64 envelopes
and four MiB; they are not yet accepted game inputs. A blocking reconstruction
reader pulls only its next chunk across a one-slot response channel, verifies the
complete retained commitment and rejoins the async loop. No full-record buffer or
private spool file is used. Failed transport closes that reader before joining it.
The process owner's existing watchdog still encloses nonreturning rules calls.

Terminal views wait for the complete record ACK and seal ACK. Finished then closes
the game link, including a recovered already-terminal game that writes no new
record. A technical refusal/disconnect emits no synthetic rules result. Ordinary
artifacts retain their previous loop; the Tower artifact uses its frozen Expert
policy and one-step pump rather than operator foresight/pump environment settings.
The public gateway lifecycle/seat-start path and visible client flow remain pending.

## Gateway-hosted ranked duels

A player keeps their original lobby and social connection. Central matches two
accounts in one format (Standard, Highlander or Commander), chooses a currently
verified host and returns its origin. The game connection authenticates
separately to that origin with a Central admission signed for that match,
host and dedicated session. `POST /auth/ranked/login` exchanges the signed
token for a bearer scoped to `/ranked/{match_id}/play` and a relative `renew_in`
interval in seconds. During a long game, the client obtains a fresh signed
admission at that interval and presents it to the same endpoint. The original
seat socket observes the extended session immediately. Ordinary auth, lobby
routes and account endpoints reject this bearer. The home gateway session
and chat remain active throughout the duel.

On that host, `POST /ranked/{match_id}/play` takes its match-scoped bearer and
a JSON object with `format`, `cards`, `sideboard` and `commanders` in the same
row notation as the deck shelf. Each player submits only their own frozen deck.
The client and the primary host preserve the per-copy finish marker when
projecting these rows (`ranked::playable_rows`). Two otherwise identical copies
with different finishes occupy separate print slots. The marker is cosmetic
and does not enter the registration digest or the Elo pool. A row without
a marker still means a plain copy. Notes and free-form printing hints stay
out of the projection.
The host checks legality and computes the registered deck commitment before
asking Central to confirm the caller's account, seat, format and commitment.
Before play it rechecks both decks against one current catalog snapshot,
including commanders and sideboards. A missing verdict or incomplete script
blocks play. A failure at this joint check omits all card details because
either player can trigger it.
It returns `202` while waiting for the second registration. Both players retry
the same request until it returns a normal `200` seat grant. The player then
uses the selected host's seat ticket and game socket. To resume, it uses a fresh
ranked admission and sends `{"game":"<bound game UUID>"}` to the same ranked
play endpoint. The host rechecks the exact assignment, commitment and account
with Central before reissuing the game seat.

A host answers a deck it does not take with `400`, and with nothing else: the
relay hands on only the status, and `400` is the one the client tells apart
from every other failure (`baylee_account::SeatRefusal::Deck`). No game exists
then. The client gives the match back at once, which Central voids without a
rating while that player's seat is unclaimed, and does not ask for a seat in it
again. After the joint check both seats are claimed: such a match runs out at
Central, just as unrated.

### Checking a deck before the queue

A player's home gateway may have no card table, or an old one, and it has no
part in the match. So a missing table keeps no deck out of the queue. (A deck
the home table calls illegal is still not offered on the ranked desk.) The
client decides in this order (`baylee-client`,
`lobby/ranked/native/deck.rs`):

1. What is wrong with the deck by itself (size, copies, commander, colour
   identity, an unfinished card script) is refused at once.
2. The official gateway of the account's Central is asked. Its answer decides.
3. Without an answer the home table counts for what it knows to be broken.
4. A deck nobody could check is queued. The host checks it before a game
   exists.

`POST /ranked/check` takes the body of `/ranked/{match_id}/play` (`format`,
`cards`, `sideboard`, `commanders`), needs no session and keeps nothing of it.
Every gateway answers it from its own table with the host's own check:

```json
{"legal": false, "problems": [{"kind": "banned", "card": 42}],
 "unknown": [], "incomplete": null, "reason": "Sol Ring is banned in ..."}
```

`problems` are those of `docs/banlists-and-formats.md` §"Built: the check" in registry
indices, `unknown` the
cards without a verdict, `incomplete` the first card whose rules are not all
there, and `reason` an English sentence for a reader that knows none of them.
`400` is a body that is no ranked deck. `503` is a gateway without a card
table: it cannot tell, which is not a refusal. An address may ask thirty times
a minute, eight checks run at once, and past either the answer is `429`. A
gateway before 0.5.4 answers `404`, which a client takes as no answer.

A gateway offers itself to Central as a match host only while its table has
verdicts for all three ranked formats. While the table is empty its offered
capacity is `0`.

No waiting room is exposed. The host freezes two human seats, both decks and
the preset, binds one PostgreSQL game UUID at Central, and orders at most one
engine. No user owns the table or can configure its rules, delegate a chair,
or start a rematch with the ranked assignment. After both clients finish
loading, a deliberate departure or expired decision clock concedes through
the rules engine. The ranked preset gives every question five minutes
(`HouseRules::ranked`, `RANKED_DECISION_SECS`; owner, 02.12.2026, it was
three) and a single host's engine counts them itself, as at any table.
Every seat has exactly one free mulligan, whatever the format
(`free_mulligans: 1`; owner, 06.12.2026: it had none, as at a tournament). A
person whose opponent is an AI account is shown no clock instead (owner,
02.12.2026): the host asks Central which seats AI accounts hold
(`HostRequest::AiSeats`, bit 0 for seat 0; a Central that does not know the
question refuses it, and every seat stays on the clock), puts the person's
seat on the idle guard (`HouseRules::ranked_with_ai_seats`,
`idle_guard_seats`), and only a question left unanswered for thirty minutes
(`IDLE_GUARD_SECS`) concedes for them. The AI keeps its five minutes. A
dropped connection has a reconnect window of one minute. When both
connections are lost the host waits for recovery, then closes the abandoned
game without awarding either seat a win.

**A ranked clock counts across a reconnect.** For each seat and each question
the host's engine adds up the time on the decision clock (or the idle guard)
and the time on the reconnect window. A player who comes back is on what is
left of the five minutes, and one who goes again is waited for as long as is
left of the minute; `PlayerView::decision_remaining_ms`, `clocks` and `lost`
carry the same numbers. A player who comes back with less than fifteen seconds
has fifteen (`BACK_SECS`), once for a question. The next question starts both
whole. The window still counts from the loss, so a player who was gone before
they were asked is not waited for longer; what they were gone before that
question is not taken from it. While both players are away neither clock runs,
and a restart of the server starts both whole. This is the engine's
(`EngineRunner::clocks`, `driver/allowance.rs`) for a match one host runs;
Central counts the clocks of one that two hosts run together (§"Engine control
for a protected ranked assignment"). At every other table both clocks start
whole after each loss.
The clocks are no input of the engine: the record says what was answered and
who came and went, and replays the same.

The gateway advertises eligible engine capacity to Central every 20 seconds.
A single PostgreSQL session lock owns ranked launches and recovery in each
gateway schema. Only a completed, authenticated engine record with a valid
terminal turn and winner seats supplies a result. The host retries delivery
across Central failures and gateway restarts. An interrupted launch, failed
loading or aborted engine releases the assignment without charging either
player a loss. A running match is not interrupted by a restart: it is resumed
from its record, as long as the gateway is back within the
five minutes Central waits for a single host. The game-over view on each connected player's seat socket
comes directly from the engine. Central publishes the resulting ratings.

### An update and the ranked matches that run

A gateway that replaces itself (`docs/guide/gateway.md`) keeps its ranked
matches. It offers its new engine at once and finishes each running match on
the engine that began it.

- **One gateway.** The restart waits for the end of the match, for a day at
  most (`docs/releasing.md` §"Who else takes it"). Where it is restarted all
  the same, or for any other reason, the match is resumed from its record, as
  above. Both players then have five minutes to come back
  (`RETURN_SECS`), counted from when their engine is ready again and not from
  when the first of them returned, who reads how long the other is waited for.
  Whoever was back and goes again is on the table's own window. A client dials
  for ten minutes at the least (`Retry::RESTART` on top), unless the server
  answers that it has no such table, or refuses the seat four times.
- **Two gateways.** One host of a match may be away for as long as the other
  one is there. So the two must not restart together, and a gateway restarts
  for an update only while the other host of each of its mirrored matches is
  connected. Both decide without speaking to each other: time is cut into
  windows of five minutes, and a hash of the match and the window says which
  of the two hosts has that window (`ranked/turn.rs`). A restart begins only
  in a window's first three minutes. After thirty minutes the gateway stops
  waiting for its turn, and for its partner after a day.
- **What a restart would end or tear.** A match still being set up, one on an
  engine that cannot resume it, one this gateway plays alone, and any other
  game that is not kept hold the restart back. While an update is ready and
  such a game runs, the gateway offers no ranked capacity, so it empties.
- **The same opening, byte for byte.** Both hosts of a match vote on what their
  engines did, and a difference ends it as disputed. So an engine that takes a
  match up again is given the very bytes the first one was: for one gateway
  those in the record's header, for two those in `ranked_run.opening`. Only the
  build that began the match may make them again from the decks. Any other
  gateway without them votes on nothing, not even against the match; its place
  is empty when its lease ends, 45 seconds at most, and the other host leads
  and gets a new second one (`ranked/replicate/inbox.rs`, `table`).
- **A match that cannot go on.** One this gateway played alone is given back
  to Central without a score within seconds when its record or its opening is
  not there, or when the gateway's own agent comes in without its engine. A
  gateway whose agents its operator starts waits 160 seconds for another one
  that has it. Central lets no host give a mirrored match back; without either
  host it ends the match after five minutes.
- **What a returning player is told.** Central ends a match without a score
  when its only host answers `403` with the error `no matching ranked seat` to
  a player who comes back. Those words are part of the protocol, and this
  gateway says them only of a game that is over or gone. A kept game is back before
  anybody is answered. Until this gateway is the ranked host again it says
  `503`; then it gives the chair, also while the game waits for its engine. A
  game Central knows and this gateway has yet to begin is waited for. Where a
  crash cut its start off it is `503`, until the decks are submitted again or
  the match is given back after 90 seconds; the client only asks for its chair
  once Central names a game, so for its players it is the latter. When Central
  refuses the player, that is `401`, `409` or `503`.
- **What it takes.** The engine that began the match is 0.5.5 or later: an
  older one resumes no ranked duel, and an older gateway wrote down neither the
  opening nor the match, so the first update to 0.5.5 waits for the last ranked
  match. And Central keeps a running match when its host offers another build
  (its `docs/ranked.md` §"A host that comes back updated"): that Central is
  deployed before the first gateway of 0.5.5.

### Engine control for a protected ranked assignment

On the authenticated engine link, `RankedEngineSetup` selects a dedicated
runner. The two processes require the same logical game UUID, frozen preset,
roster and clean, revision-stamped `StandardLoops` execution identity. The
versioned ranked compatibility key includes the build revision, rule and
feature identities, and card registry. The opening is position zero. Each process initially returns only
its private `RankedEngineVote`.

A `RankedEngineStep` carries the generation, next journal position, command
UUID, source, seat and exact operation bytes. A seat can submit its ordinary
encoded `PlayerAction` or `SeatSetting`. The command carries no session or
seat token. Central's authority can supply a clock ruling bound to the
affected seat's outstanding decision. A stale ruling or an illegal player
choice yields a negative vote at that position. A conflicting retry, journal
gap or invalid commit terminates the execution. The gateway can rebuild it
from the certified prefix. Socket loss and local time passage produce no
autonomous gameplay.

The protected preset allows 300 seconds per question and 60 seconds to
reconnect, and Central counts the same numbers. Central starts the decision clocks after both engines certify
the opening and both admitted clients report their game sockets. Each native
account and the primary report presence every five seconds. A shorter
reconnect clock requires both sources to agree that the seat is away. The
same question keeps its spent decision time and its accumulated away time
through reconnects and the opponent's moves. Both seats can owe different
questions simultaneously. When both leave for 60 seconds, either initial
admission fails to complete within 60 seconds of healthy observation, or two
deadlines expire together, Central closes the match without rating it.

Central pauses elapsed time during an authority outage and refunds time
after the last bilateral heartbeat on recovery. Before ordering a concession
it requires both assigned executors to renew their leases after observing
the deadline. It writes one authority input with the seat, question identity
and reason. Both engines reproduce the concession before settlement. The
native seat status exposes rounded seconds for the two public clocks and
whether they are running.

Each engine binds its evidence to the complete setup and the preceding
evidence with SHA-256. An input adds its identity, source and exact bytes, the
private record produced by the engine, its replay checksum, pending decision,
both seat observations, per-seat decision-clock anchors and actual terminal
outcome. Both human seats may owe an opening decision simultaneously.
Certifying a move requires an independent host vote through Central. These
private votes and the original record remain on the service plane.

`RankedEngineCommit` authorizes release of the staged position and carries
Central's journal commitment. The primary wraps each ordinary player frame in
`RankedSeatProjection`, binding its content to that generation, position and
commitment. Each wrapper travels in the entitled player's `SeatFrame`.
A standby releases no seat frames. During recovery a fresh primary consumes
the original positions under the new generation and commits them silently.
After it catches up, `RankedEngineSnapshot` supplies the requested seat with
its roster, curtain, full projected state, log and current choice. A pending
uncertified position also holds reconnect snapshots. A duplicate commit
produces no second batch of frames. Central settles the independently
attested terminal outcome.

The [two-engine design and replay evidence](proposals/ranked-replication.md)
describe the failure domains and the independent deterministic replay test.
