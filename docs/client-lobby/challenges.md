# Tower runs and challenges

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Where a run starts and how progress appears. **Normative.** **For** players and lobby developers.

**In short.** Choose a run or a Daily or Weekly task. The page shows progress from the service. Opening a result cannot award it again.

## Tower Echoes run client

`baylee-client-core::echoes` is the new renderer-free state machine for the
separate global Tower service. It permits one account-worker operation at a time,
keeps an ambiguous mutation's exact request identity and applies no optimistic
gold, offers or progression. Read/navigation never opens a game. Only explicit
Reserve/Play/Retry can request a seat. A confirmed reservation whose subsequent
gateway admission fails resumes without another opponent reservation.

Historical retry receipts resolve uncertainty without replacing a newer displayed
revision. A read alone cannot identify which uncertain mutation committed. Old
worker responses are ignored; the native adapter must additionally discard the
account-scoped mailbox and connection on sign-out. Quarantine cannot become a
defeat or open the shop. The account SDK provides the confirmed gateway handover.
The selected run's immutable catalog can be read separately after enrollment
closes; fetching that catalog does not make the cohort available for a new run.
The native `lobby::echoes` adapter uses the existing serial account worker and a
private cached Tower connection, renewed before its five-minute expiry. Account
changes discard both the mailbox and the connection. A committed reservation's
response remains acknowledged even if seat admission subsequently fails. Only
the separate approved gateway handover reaches the table; opening a panel or
refreshing never reserves an opponent. Returning from a Tower duel rereads the
run and waits for the verifier; it never invents an outcome or awards gold.
The ordinary authenticated seat-recovery route also carries a separate `tower`
expedition marker. The client restores it after its gateway epoch check, so a
restarted client does not offer a multiplayer rematch or return to a Central task.
If technical recovery has replaced the game identity, the old game's seat cannot
be reclaimed; the saved expedition's explicit Resume follows its fresh authority
location instead.

After gateway selection, the authenticated Lobby of panels places Ranked, Tower, Daily
and Weekly beside the table list as two rows of two equal tiles (Ranked beside
the Tower, the Daily beside the Weekly; one column on a phone), the Tower
only where the account's Central delegates one: the client asks once per
account, on the account worker, for a Tower grant (`echoes::native::reach`),
and a Central without a Tower answers `Unavailable` (Tower
Echoes is not live for the open beta; a tile that opened onto an error must not
stand). Until it is known there is no tile, no Tower collection in the account
menu and Ranked takes its row alone; a yes keeps its connection for the first
visit. The lane reads the same for a guest and an account, who only has more in
it: finding or opening a table first, then a season's plaque, Ranked (beside it
the Tower), the Daily and the Weekly, the Adventure, and last Booster draft as
a small entry (`play/activities/tests.rs`). [Planechase](../play/planechase.md) has no
entry: it is a mode of a table. In a window too narrow for the tables beside the lane they stand over it, and the
row that finds and opens a table is the head of their list. Tab walks the page
as it is read in either case (`orders::PLAY`, `orders::PLAY_TABLES_FIRST`,
`lobby/tests/play_lane.rs`). Offline the start of a game takes the first
place. The Daily and
the Weekly counting down what is left of their task under its name. There is no
Tasks navigation tab. Each new Echoes run chooses one of five 39+1 Commander
starters and enters its own shop. The current shop displays six equipment
slots, private supplies, a duplicate-capable icon shelf and paginated reserves.
A purchase automatically combines three identical items across equipment and
reserves, preserving the first equipped slot. The shelf can be frozen across
rerolls and round transitions; purchased positions refill. Run-owned card
claims precede each return to the shop.

Purchases, equipment changes, rerolls and ordinary automatic fusion execute
their explicit control directly; enrollment, Mythic upgrades, retirement and
echo withdrawal retain confirmation. Confirmation is bound to the displayed run
revision; the pure domain validators determine which choices are available. Deck edits
stay local until saved, and an unsaved deck cannot enter a duel. A read of the
same revision retains that draft; a different confirmed revision invalidates old
choices. German/English phrases, icons, UTC creation timestamps and semantic
keyboard focus accompany these controls. Catalogs and owned inventory are bounded
and validated before the renderer receives them.
The retained header follows the visible body's keyboard order: Play for the
activity tiles, Challenges for Daily/Weekly, Echoes for Tower. Tower opens with
Back focused; its confirmations start on Cancel and trap Tab until dismissed.
The brand remains the last stop in the Tower page rather than selecting a second
competing page order.

The duel drawer reuses the shop's item art, rarity frames and localized rules.
Shift+I opens its modal keyboard focus order. It shows both players' public
equipment but only the local player's potion stock. Activating an item opens the
ordinary ability chooser; auxiliary run sources anchor that chooser without
pretending to be battlefield cards. Account-scoped permanent medals are read
directly from Central, independently of Tower service availability. Only confirmed
counts establish earned tiers; unavailable counts stay unknown, and refresh
failures preserve the last confirmed projection. A departed session loses its
collection and mailbox. Three original medal motifs share the bounded procedural
cache and offer explicitly labelled previews of all five tiers.

The overview's Leaderboard opens the exact selected run/publication cohort,
with separate all-player-echo and house-opponent tabs. It presents a bounded
top 25, shared ranks, and the owner's best even outside that podium. Personal
bests default to private. Publishing requires an explicit explanation and
confirmation; hiding is immediate after the authority acknowledges it. The
client retains the same privacy revision across ambiguous retries and never
predicts scores, rank or publication success. Cohort/lane switches reset scroll
and have distinct keyboard stops. Display names are confirmed Central public
identities, not names supplied by the player client. See the operator guide for
retention and cross-service deletion limits.

Native rendered passes and real shop/duel/reward interactions are recorded in
`docs/history/2026-12-30-proposals/tower-run-redesign.md`; headless tests
alone do not establish visual acceptance or gameplay balance.

## Global Daily and Weekly challenges

The native Lobby is the home directly after Central sign-in. After gateway
selection, equal Daily/Weekly tiles lead to task details, with the permanent
collection and archive accessible within that view. Both read the
shared calendar, archive, task rules, personal
progress, three independent rankings and permanent badges from the account's
existing worker. No gateway owns this state. Public leaderboard listing defaults
to off; revealing either hint requires confirmation before Central permanently
marks the task assisted. Abandonment also requires confirmation. Escape cancels
the confirmation. All controls use the shell kit and English/German Fluent words.
Its registered Tab order reaches task/ranking composites with arrow keys and
activates controls with Enter/Space. Confirmation traps Tab on Cancel/Confirm.

Both pages stand on the shell kit's panels (`challenges/draw/layout.rs`: a
section is `surfaces::panel`, a block inside it an inset on the control ground,
a group has a small-capitals caption, body copy is body size, a number stands
in a stat cell). The calendar reads, in order: the page's head with Refresh; an
attempt left open on a task that is no current card; the Daily and the Weekly
as two equal cards (landscape, kind, name, tactician goal, closing time and
what is left of it, one primary, gold when an attempt of it is open); the two
expeditions as two equal cards behind them (secondary, gold only for a run
begun); the permanent badges; the archive as one list. A narrow window stacks
each pair. State lines (first read, failure, pending result, no task) stand on
mist plates, never bare on the painting, and a minute's re-read shows none.

A task's page leads with Back. Its card reads as a player decides: landscape,
kind and state, name, instructions, what it asks as three equal tiles (the
tactician's turn, the active minutes, and what is left of its time, rewritten
once a minute and never by a rebuild) over the opening and closing times,
"Your progress" as three stat cells, each behind its glyph, with the
completion under them, then Play (or gold Resume) with Hint beside it and
Abandon at the row's far end, the confirmation or a seen hint directly under
them, the listing as one line with its switch and the consent under it, and
the supplied deck and the scoring rules as two equal folds at the foot. The
rankings stand beside it, each half the width (under it below the Wide frame),
as one table: the three boards as one segmented control, then rank (the first
three behind gold, silver and bronze medals, as on the ranked ladder), player,
turns, failures, active time, the numbers right-aligned under their column's
name, a long name cut at its cell, the player's own row tinted. Beside the
card the table scrolls in a room of its own (`List::Standings`: seven rows at
the least, as tall as the card beside it) with a slim bar, and its foot always
holds the pager: Previous on the left, "Places 1–30" in the middle, Next on
the right. Thirty rows, nine or none therefore leave the page as tall. With no
score yet the shell kit's empty state stands in its middle. The Tab order
follows that reading order. Choosing a badge shows its five tiers, exact
requirements and earned status. Five
original procedural motifs gain bezels, laurels, gems and crowns through Bronze
→ Obsidian. Together with three retained Tower motifs and three current Echoes
motifs, sixty-six shared material slots bound the cache. Motion reads the GPU
clock, respects reduced motion and ambient-effects settings, and does not
rebuild the UI or upload uniforms on idle frames. Motion reduction remains
adjustable before gateway admission, stored locally by the existing preferences
store. Opaque reading surfaces and scrolling over both controls and empty space
support the minimum desktop and enlarged text.

## Keeping a task in place

The pages hold still (no flicker, no jump), and each of
these is a rule for a change to them:

- **The page keeps its width and its place.** The scrolling body holds the
  bar's room on both sides (`band_stable`, the same gutter as padding on the
  left), so the page is centred and as wide whether it runs over or not, and
  it starts at the top instead of in the window's middle. `Scrolled::bar`
  remembers per list whether the bar stood (`scrollbars::remember_bars`), and
  the bar of the tree a rebuild draws starts that way (`BarWasUp`): started
  hidden, it went out at every press and came back a frame later.
- **A task's page stands at once.** `State::select` takes the task from the
  calendar's copy, so its page is drawn whole on the press; while the answer
  is out the three progress cells hold a dash (`State::awaiting_personal`),
  the status line holds its height and the rankings show a skeleton. The
  answer fills in and moves nothing. Only a task the calendar never listed (a
  link) waits for Central behind the loading line.
- **Another board or page keeps the rows that stand** (`State::stale`), dimmed
  under the tab already chosen, until its own arrive; an answer that never
  comes leaves the table empty instead of under another board's scores.
- **A wait refuses the press and leaves the look.** While a blocking request
  is out every control of the page carries `controls::Disabled` and is drawn
  as it was (`draw::Held::Quietly`); only after `native::SLOW_SECS` (0.6 s,
  `State::slow`) are they drawn off with the reason as their tooltip. Greyed
  at once, every button went out and came back at every press.
- **The listing switch answers its press at once** and returns when Central
  never confirmed it (`Work::listing`). It slides for a press only: another
  task's page and the answer that first says how a task is listed stand at
  their place (`challenges::stand_the_switch`).
- **The minute's re-read of a standing task page is taken in unseen**
  (`native::tick` through `bypass_change_detection`), and the page is drawn
  again only if what it shows has changed (`State::sight`).

Before gateway selection, Connection opens the picker. Once connected, the
header shows the gateway's name, players online, waiting tables and running
games. Narrow screens retain the player count. The live listing and the
signed-in stats fallback update the numbers in place. A dash means no answer
yet. The popover begins with the gateway's small card
(`accounts.md` §"The choice of the gateway") and separates those gateway totals
from public seats, open tables and games the player can watch on the current
list page. It also shows the gateway address and both version numbers (the
whole builds are their tooltip), and the account's other gateways as small
cards. A disconnected gateway offers Retry; while the open popover says so, no
toast repeats it. The native client keeps the feed alive across lobby screens,
including the deck editor. Without an initial snapshot it requests statistics
after two seconds, then at ten-second intervals while the feed is unavailable.
A live snapshot supersedes outstanding HTTP requests. Losing the connection or
returning from a duel invalidates the old totals. On native builds a silent
socket is dropped after 45 seconds. The browser does not expose ping frames.
After a quiet period the gateway sends the first change immediately and
coalesces further changes for at most a second before transmission. Network
latency and detection of a dropped connection still affect what is shown.
Multiplayer leads to the existing table browser and asks for gateway selection
when one is needed.

Play reserves with a retained UUIDv7, then re-reads the owned attempt and admits
the player at the official host Central names. An ambiguous reply retries that
identity; a known active attempt resumes without another reservation. The game
uses the ordinary network seat and existing choice interface. Its end screen
returns to Challenges and offers no unaccounted rematch. While the durable result
is pending, the view explains that progress is awaiting confirmation.
Ordinary authenticated seat grants also carry an optional public task identity.
The native client accepts it only with the current gateway response epoch and
binds it to that exact game, so update restarts and normal seat recovery retain
the challenge end screen and result refresh. Unmarked ordinary grants clear the
old context; old gateways may omit the field. It confers no scoring authority.

The catalogue refreshes on a visit and every minute while shown, or every ten
seconds with an active attempt. Responses are scoped to the exact Central worker:
sign-out or another account discards private state and the old response mailbox.
Idle frames retain the UI tree. A `baylee://challenge/<32 lowercase UUIDv7 hex>`
link opens details only; it never begins a game or reveals a hint.
Links wait while a challenge request or confirmation is outstanding.

For a look at the pages without a Central, the passive rendering harness's
fixture session (`BAYLEE_E2E_RANKED_FIXTURE=1`, `POST /shell
{"ranked_lobby":true}`) also answers these pages' own requests
(`challenges/visual_fixture.rs`: a calendar with an archive, rankings of
forty-two, nine and no rows, the account's progress, its badges, a hint and
the listing switch) after `BAYLEE_E2E_CHALLENGES_LATENCY_MS` (150 ms unless
set): what a page does between a press and its answer is what it is for. It
seats nobody. `POST /shell {"hosted_room":true}` after it does: the
fixture's account then hosts a waiting room with one guest and two open
chairs (`ranked/visual_fixture.rs`, `host_room`), which is the room page and
a chair's sheet (`Room(OpenChair(0, 2))`) with no gateway behind them.
`{"hosted_room":"eight"}` instead gives eight long names, long deck titles
and two teams. `{"hosted_room":"filling"}` is a Two-Headed Giant table with
Planechase and five lands, three of its four chairs taken. Without a local Central endpoint these rooms show synthetic
public ranks to exercise the avatar frames, podium and division art.

The isolated native check is `cargo dev central client --monitor 1 --challenges`.
Build the dev-control client and the `challenge` publisher first. It runs the real
publisher twice against its owned PostgreSQL/Central fixture, checking that retry
publishes nothing twice. `--hold-seconds 3600` keeps that signed-in client available
for blind play; the printed `finish` marker ends the hold early. The Rust owner
always stops its client and backend and verifies the listeners closed. Private
proof files remain in the run's restricted evidence directory and must not be
read during a blind difficulty check. Monitor selection follows the current
workstation's dedicated-display requirement.
