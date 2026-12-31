# What a view says about a card

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** fields for individual mechanics.
**For** anyone presenting a card or answering its question.

**In short.** Look up the mechanic here and the [view layout](views.md)
for how the field reaches a seat. A missing field can mean the seat
has no right to see the card.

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

A table that plays [Planechase](../play/planechase.md) tells two lines more, both public:
`LogEvent::PlanarDieRolled` names the player and the face (blank, chaos or
planeswalk; a planar roll has no number, CR 901.9d), and `LogEvent::Planeswalked`
the plane that is up now, with `first` for the one a game starts on, where
nobody planeswalked (CR 901.5). A seat that may roll finds the roll among its
offers, `GrantedActionKind::RollPlanarDie`, with its price as that offer's cost.

The plane is an object of type Plane in the planar controller's `command`
list, for seats and watchers alike. From view 121, `Planeswalked.remaining`
gives the public count of face-down planes. A late watcher and a replay
seek read the last such entry. The deck's order stays with the engine.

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

### Chosen creature type (view 38)

`PublicObject.chosen_subtype` carries the creature type named for a permanent,
for example Reflections of Littjara or Cavern of Souls. The choice is public
and is shown to every seat. A missing field decodes as `None`. Clients keep
permanents with different named types in separate groups and label the choice
on the battlefield using their own language.

In protocol 7, target-changing kicker spells offer `CastModeKind::Kicked`
with the complete base-plus-kicker mana cost before choosing targets.
The client plans the whole cost and preserves the chosen mode while
floating mana. The gateway treats seat frames as opaque.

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
stop. As with `Arrange`, introducing this pair left the outer protocol
number unchanged. See [the question encoding](views.md).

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
