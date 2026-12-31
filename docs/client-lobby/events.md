# Adventure and the Advent calendar

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Entering the world and opening seasonal gifts. **Normative.** **For** players and lobby developers.

**In short.** Choose Adventure to visit the world or open the calendar for a day’s gift. Keep each reward tied to the account that earned it.

## Adventure

On desktop, Play offers [Adventure](../play/adventure.md) after a gateway
confirms an online realm and a compatible protocol in `GET /world/status`.
Guests and account holders use their current session. Offline play, a pending
table seat and a ranked search keep the entry out of the way. A late
discovery reply belongs only to its original gateway and login. Where Play
carries the Daily and Weekly tasks, the Adventure tile stands below them;
`orders::PLAY` follows.

The Adventure button and its gateway shortcut carry a **Pre-alpha** badge.
When the realm is available, the caption describes the early prototype
and its party size. Connection checks and retries retain their own messages.

When launched by a local `--world` stack, the desktop debug client's
gateway picker offers the matching loopback address above the list.
Adding it uses the usual probe, and entering it is a separate choice.
On that gateway, Play shows when the world check is in progress. A
failed check offers a retry. Checks start at least two seconds apart,
and only a compatible online reply enables entry.
At a different gateway without confirmed Adventure support, a Central
player can use the illustrated **Switch gateway** shortcut to reopen the
picker. It cannot start a world session.

The client uses the gateway's bearer header for both discovery and
`/world/ws`. It keeps the world connection during a duel or while watching.
`NetworkHost` takes a private seat when playing. To watch, it uses the
current login to buy a single-use ticket for the read-only gallery. Stop
watching or closing a finished table returns to the latest world projection.
If the hero receives a seat while watching, the gallery closes and their own
table opens. The realm sends any changes to the character after playing.

On interruption the client discards queued actions and waits for a new
projection before accepting further input. Retries start after one second
and back off to sixteen seconds. If an encounter was assigned but its seat
never arrived, returning to the lobby asks the gateway for resumable seats.
Signing out or changing gateway drops the connection and clears the visit.

The connection screen distinguishes a rejected session, denied access,
incompatible versions, too many connections and an unavailable world.
For registered Central players an HTTP 401 on the socket upgrade requests
an early bearer renewal at most once every fifteen seconds. Guests keep
the normal retry schedule. Server error bodies are never shown.

Adventure chat follows the [world
protocol](../protocol/adventure.md#adventure-relay). The gateway enforces
local blocks. For Central, the client waits for the contact list and checks
public tags against blocks and ignores. Guest sessions can chat on a gateway
with social features enabled. The personal log is derived from snapshots and
notices, without a separate chat socket.

For diagnosis, the desktop log records local connection failure categories
and retry delays. A development client with `dev-control` also exposes its
current phase and visible interaction targets under `/state.adventure`.

## The Advent calendar

Signed-in players enter the calendar from the Play tab. Central selects the
campaign and supplies its clock. Its 24 doors stay in the same positions on
the tavern illustration. Every day opens another puzzle. Released doors
stay playable through 6 January. The button glows while a released door
still needs attention. Reduced motion keeps the light still. Each available
door has a keyboard stop and an accessible label with its number and state.
The button stands in the lobby from the first frame and never redraws a
frame late (no flicker, no jump): the client keeps the
season Central last named (two Unix times in the cache's `advent-season`)
and, while it runs, shows the button on that until Central answers; a
click in that moment opens the calendar as soon as the answer is in. An
ended season or Central's "no calendar" forgets it.

A door opens its puzzle on the festive 3D table (`advent_duel.rs`): a real
engine match from the door's preset in `baylee-advent` (the catalogue as
data; the renderer never links the game host for it), played on the local
host so a restart takes under a second. The player can reveal two hints and
restart. At victory the client takes the player's accepted inputs from
the completed local record for the exact puzzle preset. This leaves out
refused clicks and the house's answers. It keeps priority holds and ability
yields because these can make the engine pass for the seat. A host without
a complete record uses the in-memory event trace. The client never credits
a door itself. A win sends
that trace to the selected gateway (`POST /v1/advent/complete`), which
replays it on the same engine; only the official gateway then has Central
record the door and write its reward to the account inventory in one
transaction. The finish sheet says which link answered: the reward; already
collected; "only the official gateway credits doors" (no gateway session, a
third-party host, 403/404); "couldn't credit it just now" (network, 401,
429, 5xx), with a Send again button that sends the kept trace once more;
"this door isn't open" (Central's 409); or no win in the replay (400 or
`verified: false`). The puzzles' boards and hints ship with the client; no
solution does (the witnesses live in the crate's tests). Earned artwork
stays in the collection after the event closes. The client fetches the
campaign illustration and earned designs through authorized Central
requests and keeps decoded images in memory only.

On native clients, signed-in accounts reuse the encoded artwork of earned
sleeves and playmats and the event designs visible at their tables. The
[cosmetics cache](../../crates/baylee-client/src/lobby/advent_table/way/cache.rs)
seals these bytes per account under `cosmetics/` in the user's cache. The
files survive restarts and client upgrades without an expiry date. Guests,
a page and the seasonal campaign illustration use memory only.

On a new load the image worker checks the file's authentication, length,
SHA-256 digest and image dimensions. Central still checks the requested
inventory item or ranked match slot. At an ordinary table the home gateway
checks the current seat and equipped slot. Each home gateway has its own
cache namespace. A confirmed digest saves the image transfer. An absent
or damaged entry triggers a normal authorized download, and a denied or
failed check reveals no image. A failed disk write leaves the current
preview usable. Leaving a table still releases its textures.

A sleeve or playmat may carry one AVIF (`BAV1`) or HEVC (`BHVC`) loop
after its static WebP picture. The same authorization and digest cover
the complete file. [The download choice](../client/media.md#animated-event-sleeves-and-playmats)
uses a local hardware test before requesting any image data. A second
format stays on Central. On desktop, deck banners, gallery thumbnails,
reward sheets, shader previews, card backs and playmats share one animated
texture for identical verified artwork. All six tiles on the open collection
page request their own authorized images and hold them across redraws.
Leaving the collection restores the ordinary four-item inventory cache.
The calendar backdrop supports the same loop in its own seasonal scope.
The [player](../../crates/baylee-client/src/lobby/advent/assets/motion.rs)
prioritizes the largest visible previews and equipped table surfaces.
Up to sixteen streams share a budget of 17 million source pixels, 5.2 million
uploaded pixels per render and 64 MiB for retained encoded files. The first
upload slot rotates each frame. When the visible
designs exceed that budget, one priority slot rotates every two seconds
so small previews also get a turn. Each stream has
one frame ready ahead of the display. The client never decodes an entire
loop into memory or makes a second request for the animation.

The [desktop helper](../../crates/baylee-client/src/cosmetic_frames.rs)
isolates media decoding in a child process. An invalid sequence or a failed
helper leaves the poster on screen. The poster also stands when the
window is hidden, the application suspends, the image leaves view,
or the player chooses reduced motion. Automatic quality settings and low
ambient effects leave these loops running. Mobile uses the poster.

The collection and calendar use the same reward sheet. A
`reward::ShowReward` event names an inventory item and works independently
of a season. The sheet reserves space while the preview loads. Applying
a sleeve or playmat opens the shared deck picker and asks for confirmation
on the selected private deck. Browsing the collection changes no deck.

Baylee's paw appears in relief beside the reward title. The metal and
stone reflect the item's recorded finish, which the sheet also names in
text. The `reward::crest::Crest` component draws into a square of its own.
Copies of the same item share one turn and glint even if the sheet is
rebuilt as artwork arrives. Once the crest settles, its material stays
unchanged.

The Advent result keeps its own reward sheet. At ordinary tables a
personal or team win reveals a crown, a loss a split shield. A brief
light rises or falls behind the verdict and fades away. Spectators,
draws and interrupted games skip this cue. Both the crest and the result
follow the player's animation speed. Reduced motion or low effects show
the finished ornament immediately and omit the moving light.

### Personal gifts

A sleeve or playmat Central grants one account (`Source::Personal`) opens by
itself in the reward viewer after sign-in, one gift at a time
(`lobby/advent/personal.rs`), and is labelled as a personal gift wherever its
origin is shown. Like the whole collection it exists in the native client
only. Access comes from the session's inventory alone, and the picture is
fetched through that account like any owned item.

The picture is fetched first, and the viewer opens on it once the lobby is
idle: a hub screen (Play, Decks, Replays) with no sheet, menu, caret in a
field, chat, report form, sign-in flight or cover. This reads the shell's own
stack (`shortcuts::write_stack`), so whatever holds the shell's keys also holds
a gift back. The next gift waits until the viewer is closed. A picture that
cannot be fetched never opens an empty viewer; it is asked for again when a
newer media catalog arrives and at the next sign-in.

A gift counts as shown once it stood in the viewer with its picture, also when
the player opened it from the collection. This device then keeps one line for
the pair of account and gift in `seen-gifts.json` beside the settings
(`settings::store`): a SHA-256 digest that names neither of them and grants
nothing. Another account on the same device sees its own gifts, even one with
the same artwork. A record that cannot be read or written shows a gift again
rather than hiding it.
