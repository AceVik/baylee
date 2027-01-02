# The chat window

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Conversations, drafts and delivery marks. **Normative.** **For** players and chat developers.

**In short.** Choose a conversation before you type. If a line waits, read the reason under it. A check means the service accepted the message. Only the recipient knows whether they read it.

## Friends and chat

The saved filter list from before the global channel had six positions.
Insert Global after All during loading so that a private tab still selects
whispers (the list keeps its positions, though whispers and groups have tabs
of their own now). A tab that deliberately hides the selected channel offers to
show it without resetting the other filters. A clock marks a pending send,
a single check means server acceptance and makes no claim about the
recipient's connection or whether they read it.

**Nothing waits in silence**. Every own line says where it
is (`Social::line_status`): on its way, sent, waiting with the reason in
words (no connection, no keys yet, the recipient has no chat yet, the server
is busy), or not sent with the reason and **Send again** and **Remove** right
under it. A line that waits survives a restart; only a client up to 0.5.2 run
over the same disk forgets it, since it knows no such lines. A message that
cannot be opened stands as one, with its sender and the reason, and is tried
again when keys come, also after a restart. Nothing that waits goes to somebody
the player has blocked since: it fails, with the reason. What was begun in a tab
stays with it when it is closed. A question about somebody's new key stands under the line that waits for
it (`docs/accounts/central-chat-sync.md` §"The rule of trust"). What keeps the
chat from working at all (`social/standing.rs`: the session ended, no display
name, terms, an update, no connection, the archive, the table's server) appears
in a strip over the list. When Central cannot be reached, the chat and contacts
buttons carry a muted sign with the reason. A passing notice marks each loss and
recovery. Pressing a button while chat is still starting asks for another
attempt. The log names each step and refusal, never a name, an id or a
word of a message.

**Check chat** (Chat & privacy; `machine/check.rs`, `sheet/check.rs`) goes
through the steps of a private message with real answers: signed in to the
service that carries it, this computer among the account's devices there, the
inbox readable, the chosen friend's keys, the last line to and from them, a
message sealed for this computer opening on it, and the table's chat at a
table. Under a step that fails stands what helps. A step nobody answers within
20 seconds fails with that. No service carries a message from an account to
itself, so the test message never leaves the computer. A problem report carries
the result in its settings (`preferences.chat`): the steps by name, counts of
what waits, was not sent or not opened, and no name, tag or text.

Draft edits retain the input field, selection and scrollback. Private drafts stay with their
recipient even if the contact disappears.

`crates/baylee-client/src/social/` draws and carries out what
`baylee_client_core::social::Social` decides. The renderer never builds a frame or an HTTP body.

- **The host.** `SocialHost` starts the machine once the lobby is signed in at
  a gateway whose `GET /info` names `social` (version and `keep_days`), and
  drops it at sign-out. Every `/social/ws` dial buys a fresh ticket with the
  session (`POST /ws-ticket {"socket":"social"}`); a `403` stops dialling for
  good, any other failure redials after 0.5 s doubling to 15 s. Standalone
  gateway accounts unlock a password-encrypted local vault off the render
  thread before chat starts; session resume may require **Unlock chat**.
  Guests and browser tabs keep chat keys/history only in memory; on Baylee's
  own page Central keeps the history for the account, sealed. Normal
  startup never reads the OS keychain, and `BAYLEE_KEY_STORE=off` does not
  enable a plaintext chat fallback. The desktop migration removes old key
  sources without reading them. See [docs/accounts/password-vault.md](../accounts/password-vault.md) for the key
  hierarchy, password changes/reset recovery, and migration. The sealed state
  file is written 2 s after its last change.

## Reading the chat window

Use the [link panel](chat-links.md) to add a card, deck, replay, player
or invitation to a conversation.
In a private conversation, see [pictures and voice messages](chat-media.md) for
sending, opening, saving and reporting a file, and [calls](calls.md) for the
telephone and the camera in its head.

- **One window, two frames.** At a table the log's panel is the chat window
  while a social session exists (`sync_log` leaves the panel to
  `social::window`); the log is one of its tabs and drawn incrementally as
  before; All merges log and chat lines in arrival order (`Arrivals`), never by
  time, and drops phase captions. The tray carries a bubble left of the scroll with the unread
  count outside its corner (rose for a whisper or a mention). The scroll and
  `L` open the panel on Log; `Esc` never closes it.
  At the table the window fits above the hand and answer controls and
  beside the stack. On a phone it uses the full height of that space
  on the left, with the rail across the top. In the lobby the window
  docks 12 units from the left and bottom edges.
  It starts at 640 × 440 and folds to its head or closes to the chat pill.
  On a phone the sheet spans the screen below the header and rises above
  the keyboard.
- **Three layouts** (`ChatLayout`, `window/layouts.rs`; owner, 01.01.2027).
  The chat's options show them as three small pictures, and the device keeps
  the choice (`ClientSettings::chat_layout`). *Roomy* has portraits and
  bubbles. *Compact* has the same, smaller and closer. *Dense* gives every
  message one line with the time and the name in front. The head, the rail
  and the composer shrink with them:

  | | Roomy | Compact | Dense |
  | --- | --- | --- | --- |
  | Head | 48 | 40 | 32 |
  | Rail, portrait | 56, 40 | 46, 32 | 36, 26 |
  | Composer | 55 | 45 | 37 |
  | Least window | 400 × 260 | 320 × 200 | 260 × 140 |

  A phone's head (40) and composer (43) keep a finger's size in all three.
  The waiting room is always dense.
- **The list** (`window/list.rs`, `rows/bubble.rs`). A line stands once
  `Arrivals` has stamped it. Its key keeps its row through a search, delivery
  changes and new arrivals. Messages from one sender in one conversation
  within five minutes share a heading. A day or unread divider breaks the
  group. Incoming messages stand on the left, the player's on the right.
  The player's heading has just the time. The delivery mark has its own
  place from the first frame. Hover or a long press brings up Reply,
  Copy and the line menu in a space beside the bubble. A horizontal
  swipe starts a reply. The dense layout and the waiting
  room keep the name on the line. Pointing at a name shows the person's card:
  the sender's, one mentioned in the words, and the one a reply quotes. An
  opponent without a team has no seat colour to lend to the name, so the
  name wears the person's own (`swatch_of`). The lock in a private conversation's
  head opens the safety numbers. The New divider is recorded before
  `Intent::Panel` reads the tab. Hiding the window tells the machine
  `Intent::Panel(None)`. After four seconds in sight the divider fades
  and holds its place. The down arrow counts new lines below the view.
  The list follows its foot or keeps the row nearest its middle while
  somebody reads further back. It starts with the latest 200 lines and
  brings in another 50 near the top, up to 500. The scroll thumb fades
  after scrolling or pointing. At the foot, an incoming line rises 8
  units and fades in over 180 ms while earlier lines glide up. The
  player's message rises from the composer over 240 ms. A switch fades
  between conversations over 90 ms and remembers the scroll position.
  A portrait replaces its initials over 120 ms. Reduced motion goes
  straight to the end. The window opens
  and closes from its corner on the HUD curve.
- **A tab of its own for each person** (`ChatView`, `window/rail.rs`).
  The rail is 56 units wide, 52 on a phone. All, Lobby, Table, Team and
  Log stand at the top where available. Groups and people scroll below
  the rule, newest first. While the pointer or keyboard cursor is on a
  conversation, reordering waits for two seconds of rest. Online appears
  immediately. Offline waits eight seconds. Counts sit in gold pills on
  the discs. All shows every line with its sender and conversation and
  writes to nobody by itself. Its box asks for a conversation, and
  `/w`, `/t`, `/g` send that one line. On every other tab a line goes
  to that tab's conversation and nowhere
  else, and the box names it. Hovering the selected person reveals a cross.
  It closes that tab, as does `Delete` on the keyboard. The history stays
  and the next message brings the tab back. The plus opens person search,
  new group, friends, All conversations and Older tables where available.
- **In the waiting room** (`window/room.rs`). The same window
  stands open on the room's page, under the seats, on the table's own tab. The
  page only keeps the place free (`RoomSlot`, asked for through
  `LobbyState::room_chat`) and the window is laid over it, because the page is
  drawn anew and the window is not. Beside the rules it takes all the height
  that is left and never less than five lines; the seats, and the rules beside
  them, then scroll by themselves (`List::Table`, `List::RoomRules`). It starts
  folded to its head, with the count of what is unread, where the seats and
  those five lines have no room together (measured once, on the page as it was
  laid out), in a window lower than 600, as on a phone held sideways, and in the
  shell's narrow phone layouts (`Frame::Phone`, `Frame::Compact`); a press opens
  it. An upright phone's page is scaled down to a wider layout, and starts with
  it open. How the player left it holds for that room, also over a lost
  connection: the page keeps the place, and the window comes back as it was. It
  takes no key by itself: a press into its field, `Enter` without another key
  held (`Ctrl`+`Enter` starts the table) or the header's chat button does, and
  only then the first explanation of the encryption comes up. While one of the
  lobby's sheets is up (`ShellStack::sheet`) it has no keys, also where the
  sheet comes up while one types, and what is said behind it stays unread. A
  draft waits at the table it was typed for. On another page it is not there.
  The game goes on with the same conversation. A room on this device has no
  chat, and its place stays free.

## A conversation at the table

- **In a game** nothing of the chat stands at the table but
  the tray's bubble with its unread count. A press on it, `/`, `R` or
  `Ctrl`/`Cmd`+`Enter` opens the window over the table; another press or `Esc`
  shuts it, and a draft waits in it. It opens on what is unread, the table's
  own first, then a whisper, then a group's line. Who watches, a replay and a
  local game have no table chat. What is said at the table while the window is
  shut comes up at the bubble (`notices.md` §Notices).
- **The older tables** (`window/older.rs`, `machine/tables.rs`). The Table tab
  is the current table's alone, stands only at a table with a chat, and starts
  empty at each new one. The "Older tables" item under the rail's plus, on every
  tab and wherever the chat stands, lists the tables before it, newest first,
  with day, opponents and format; one opens to read, and each, or all, can be
  deleted (the first press asks). Back leads to the tab it was opened from. The
  lines stay where they
  were, in this device's encrypted chat store and in the account's archive;
  the note of who sat there and in which format (`tables.bin`, sealed) stays
  on this device. They are kept for the history length the player set,
  however many they are; past 1000 conversations the oldest tables' are on
  this device alone, and the list says so. A deleted one goes from the
  account's archive and the player's other devices as well
  (`docs/accounts/central-chat-sync.md`).
- **Per-tab filters** (`⚙`) ride in `Preferences.chat` (`ChatPrefs.tabs`), so
  they follow the account. A person's or a group's tab always shows its own
  lines: its filter only says whether notices and times are drawn, and no
  stored one hides them. All shows every group with its name as the prefix.
- **Keys.** The composer holds every key but the F-keys while it has the
  caret (`ChatUi::holds_keyboard`, told to the table as
  `outside::OuterKeys::chat` and asked by `KeyClaims`, `KitHolds`, the
  shell's walker and stack). A press outside the chat's surfaces
  (`ChatSurface`) gives the keys back. In an empty composer Up recalls
  the last failed message to this recipient. Ctrl/Cmd+Tab selects the next
  unread conversation. Suggestions take precedence over recall.
- **Presses act on release** (`social::released`): a panel that closes on a
  click is still standing when the pointer comes up, so the release cannot
  land on the lobby control under it.
- **Drawer and sheets.** The friends drawer (requests, table and group
  invites, friends by presence with Whisper/Watch/Invite and a `⋯` menu,
  groups with their menu, recent players, blocked, the status menu of
  `contacts.md` §"The contact status", Chat & privacy)
  offers as recent players only people a game was
  played with (not watched, not a waiting room), newest first, and none
  who is a friend, blocked or on either side of a request: a request sent
  shows as outgoing at once and the suggestion stays away until it is
  withdrawn. The sections are requests, at a table, online, offline, groups,
  recently played and blocked. At a table are the friends who play or wait in
  a room; a connection that goes moves nobody for eight seconds.
  Offline folds from ten people on. Recently played and
  blocked start folded too. The drawer remembers each choice, and a search
  looks inside folded sections. A full unknown handle offers a request in
  its own row. A press on a friend opens the conversation, a double press
  the book. On a phone, whose chat is as wide as the screen, that press puts
  the drawer away. Each row keeps 56 pixels, a 40-pixel disc and room for actions.
  Pointing or moving the keyboard cursor onto a friend reveals Whisper,
  Watch, Join or Invite where possible and the menu. A request has its
  answers in that same space. Where a friend's table can be joined or watched,
  that button stands in the row without pointing at it. A sign before the
  activity says it at a glance: cards for playing, a chair for a room, an eye
  for watching, a moon for away. An offline friend has a dimmed portrait
  and a centred, quieter name. The format comes from a shared game, the turn
  only from a matching game in view. The open drawer lights its button.

  The drawer is a card of its own, a little way off the edges, with the
  panel's corners and one fine rim (`glass::pane`); on a phone it keeps less
  room around it. The new year's wish passes under it.

  The search, list and rows keep their entities. Each change patches the
  affected parts. Departures fade for 180 ms and neighbours glide into
  place. A scrolled list keeps its middle row in place or follows its foot.
  A return is shown at once. The dot waits eight seconds before showing
  offline, but places and permissions come only from the current presence.
  Reordering waits until the pointer and keyboard cursor have left the
  list or rested for two seconds. Reduced motion skips the transitions. It
  is open by default and docks at the right below the header, full height,
  with a scrollbar. It slides in and out over 220 ms. The header's
  siblings give it their room once (each lets go of a fixed width, `Squeezed`,
  and gets it back), and slides over the table at a table. Card links in
  the chat (history and composer) preview as a pool row does, from the
  compiled pool until the builder's has come. A
  message's notice (`notices.md` §"Notices") shows the line that raised it (`ChatToast::line`), never a
  later or hidden one, as one line of at most 80 characters
  (`Body::preview`), and its words stand at most two lines high. The
  encryption notice stands the first time the chat opens on a device, and
  from every lock; Chat & privacy holds the server settings, history length,
  this account's devices and Forget this device.

## Unread lines and sounds

- **Surface.** One fine border surrounds the window. An opaque ground
  behind the list keeps the table and lobby out of the text. The composer
  holds the share and send buttons inside its border. That border takes
  the accent only while the field has the caret. Search and the lists
  for `@` and `#` use the same colours. The glass material on the cues
  and table panels stays outside the window.
- **What counts as unread**. The public lobby channel adds
  to no count (header bubble, pill, tab, bell) unless the line mentions this
  player (`Body::mentions_tag`): whispers, team, groups and table chat do.
  Opening a tab clears its count. The head's minus folds the lobby window to its head
  and unfolds it again, and a tab pressed on the folded head opens it
  (`ChatUi::toggle_minimised`, `unfold`). Count pills are 18 px with 11 px digits and a dark rim
  (`window::COUNT_PILL`, the header's bubble and bell badges likewise), and
  the header bubble's badge beats once, 1 to 1.35 and back in 240 ms, when
  its count rises (`BadgePulse`; a transform, so no layout moves). The
  dev-control seed takes `{"arrivals":[{"kind":"whisper|group|team|lobby",
  "text":"..","mention":true}]}`: lines filed as a sealed one would be
  (the seed has no keys), unread and with their notices.
- **Where things stand** (played). The badge sits on the shoulder of the header bubble so it
  cannot cover the label. Signing out, switching accounts or quitting
  releases the keys. When locked, **Unlock chat**
  stands where the chat's pill would: the lobby's bottom-left corner, beside
  the memorial's caption where the window is short enough to share its band
  (`window::pill_left`; the pill had covered half of it), and at a table
  under the arrangement pill. At a table the friends drawer ends above the
  hand zone, whose top is the bar with the HUD's own doors (#389: run to the
  window's foot it covered them and a press on one answered nothing).
- **Sounds** use the shared short-effect bank. Chat preferences and quiet
  status apply before playback.
- `/state.chat` reports the machine and the window and every chat control
  where a pointer would press it (`controls[].press`).
- **A person's disc.** Wherever a person is shown they wear one disc
  (`shellkit::avatar::disc`): their picture where the client holds one
  (`avatar::Portraits`, kept by the account's tag and worn only by the
  whole handle Baylee Central knows it by), else a monogram on a
  tinted ground. Letters and tint are Baylee Central's own rule
  (`client-core::avatar`: the first letter of the name, or of its first two
  words; one of six tints by Central's hash over the tag in decimal), so one
  person has one colour in the client and on the website. A friend who is
  offline keeps theirs at half strength. `avatar::wear_portraits` gives a
  disc its face when it is spawned and again only when `Portraits` changes.
  The header's account pill is the disc, the name, and the tag quieter
  after it.

## Profile pictures

- The browser shows initials. On a phone even a moving portrait uses
  its still (`portraits/still_only.rs`). Desktop decodes moving portraits
  in a separate process. Use the same picture in every disc for that
  account. A missing picture or a failed fetch leaves the monogram.
  Log failures only at `debug` level (`src/portraits.rs` and
  `client-core::portrait`).
  - *Keys.* Central names a picture only by a random key, new at every
    upload, in answer to `SocialRequest::Pictures` (at most 300 tags). The
    client asks for the near tags only: the account itself, its contacts and
    requests, and its groups' members, which cost Central no lookup. It asks
    a new tag when it appears, everything again every 10 minutes and after a
    push from Central's socket (contacts, chat, presence; at most every 2
    minutes), one request at a time on the account worker and never through
    the chat bridge, so a refusal or a silence touches no chat poll, backoff
    or session. A refusal (a Central whose native listener does not answer
    the request, as before its M6) is quiet for 30 minutes; no answer backs
    off from 30 s to 10 minutes. A game gateway's tags (a recent player, a
    ranking's row) are not asked: they need not be Central's. The assigned
    opponent in a ranked curtain can use the stranger budget when Central
    verifies their handle. That budget is shared with "find or add". A disc wears
    a picture only under the whole handle Central knows the account by: a
    gateway keeps its own accounts' tags, which may equal a Central
    account's, and such a stranger keeps the monogram it already shares
    with that account. The answer is
    the only authority: a tag it leaves out (no picture, a block either way,
    a removed picture) wears its monogram whatever the cache holds, and a
    sign-out or another account forgets every key and picture.
  - *Bytes.* From the website's origin (`portraits::picture_origin`:
    `https://baylee.app`, or the loopback website a development build is
    pointed at), at Central's own path (`/api/v1/pictures/{key}.png`,
    `.sequence.avif`), on a thread of its own (`portraits/fetch.rs`), one at
    a time: no bearer, cookie or `Sec-Fetch-Site`, no redirect, no proxy,
    `https` except numeric loopback, the type the file is, a still at most
    400 KiB and a sequence at most 512 KiB (`Content-Length` and the body
    both). Only an account with a disc drawn is fetched. The raw bytes are
    kept in the cache directory by key (`pictures/`, 64 MiB, oldest first)
    and read back through the same decode.
  - *Decode.* A still is Central's PNG master, exactly 256 px square, read
    by the `image` crate with limits. A moving picture's sequence is read by
    the parent with `baylee-avif`'s safe `Sequence::read` under
    `Bounds::PICTURE` (256 px, 100 frames, 512 KiB, 10 s), which also gives
    the frames' durations, and decoded by this executable started again as
    `--picture-frames` (`portraits/helper.rs`): the file on stdin,
    exactly 256 × 256 × 4 bytes of RGBA per frame on stdout, an empty
    environment, killed and reaped at 10 s; a crash, a hang, a byte too many
    or too few or a failed exit refuses the picture and its still stands.
    Everything is kept at 128 px, alpha-weighted (`portrait::halve`); a clip
    is decoded once per key and only while one of its discs is seen, and
    the clips held are bound to 48 MiB, those seen longest ago let go first.
  - *Drawing and pacing.* One `Image` per picture, laid into `Portraits`
    for every tag that wears it. `portraits::play` writes that image's
    pixels only when the frame shown changes, by the picture's own
    durations (a frame under 20 ms plays 100 ms, as browsers play it; the
    passes repeat for ever, as `baylee-avif` does not read the loop count
    Central keeps), so a playing picture writes no disc, no `Node` and not
    `Portraits`; only bevy's own `mark_images_as_changed_if_their_assets_changed`
    marks each of its discs' `ImageNode` once per frame change. It asks for no frame: it rides the frames the pacer draws
    anyway (see [frame pacing](../overview/a-frame.md)).
    Under `reduce_motion`, with none of its discs seen
    (`InheritedVisibility`), and while the window is minimised or occluded,
    the still stands.
  - `/state.portraits` says the lookup (`asked`, `asking`, `quiet_until`,
    `origin`) and every disc drawn: `handle`, `visible`, `picture` (its face
    is the picture), `moving`, `frames` and `frame` (`null`: the still).
    `/seed {"portraits":{"af03":"moving"}}` (dev-control) lays a picture in
    without Central's lookup and keeps it: `"still"` and `"moving"` write
    fixtures to the cache directory (the moving one is the client's test
    sequence), a real key's 32 hex digits (`":moving"` after them for one
    that moves) is fetched from the development Central's website; the rest
    of the path is the shipped one.

## Moving and closing the window

- **A person’s card.** Rest on a name or portrait for 320 ms to see
  [the player card](../client-lobby/profile.md#the-player-card). Chat,
  contacts, group members and notices use `social::card::link`. Inline names
  use the enclosing line's position. The frame stays up across gaps of
  160 ms and while the pointer crosses to the controls. On the next
  name it glides and the words crossfade over 90 ms. Reduced motion
  shows the final position immediately. The social machine supplies
  presence and the actions permitted for that person. The same check
  as the contact menu decides whether to offer a seat or a place to watch.
- **The window's glass.** The window wears the solid density of the client's
  glass (`shell.md` §"One glass for every container"). The head keeps its top
  tint opaque, and the reading area and field have their own opaque grounds.
  The chat's sheets keep the reading density.
- **The window is held like any desktop window** (`social::window::held`;
  owner, 01.01.2027), in the lobby and at a table. Its whole head carries it,
  with the name and the portrait in it; only the tools are presses. Each
  edge and each corner pulls its own side and leaves the one across from it
  where it stands. Nothing is drawn for that: the pointer's shape alone says
  so, and keeps it while the window is held. A double press on the head makes
  the window as tall as its room, another brings back what it was.
  - *What is kept.* The size and the lower-left corner in unscaled interface
    pixels, for the lobby (`chat_window`, `chat_window_at`) and for a table
    (`chat_table`, `chat_table_at`) by themselves, written once when it is let
    go. Without a place the lobby's window stands in the lower-left corner
    and a table's beside the stack. A table's window that is pulled upward
    or to the left stays docked there. Without a size of its own a table takes
    the lobby's.
  - *Its room.* In the lobby the screen less the contacts drawer, at a table
    the felt above the hand and below a question. Within 10 units of a
    margin of 12 it is drawn to it. Every frame reads what is kept through
    the room there is, so a place from a larger screen is moved in and never
    lost.
  - *Folded* to its head it is carried as well. The waiting room's chat and
    a phone's sheet are placed by their page.
- **Nothing listed is an empty state** (empty states for
  lists). The contacts list with nobody in it says how a contact comes in
  (type a Name#tag above, or click a name in the chat), or, for a guest,
  that contacts come with an account; a search that finds nobody says so
  with the words searched (`drawer::nothing_listed`), never a bare hole under
  the search box.
- **Asked first** (confirmations where they matter).
  Removing a friend, blocking someone (from the contacts' menu or a chat
  line's), leaving a group and deleting one stand a question first
  (`social::sheet::Ask`, a narrower chat sheet on the reading glass): its
  head names who or what, its body says what follows (blocking can be lifted
  under Chat & privacy, a deleted group cannot come back), and it offers
  Cancel beside the step's own word in the danger ink. `Esc` and a press
  beside the sheet are Cancel; nothing is sent before the step's button.
- **Framed as the shell's windows are** ("Das Layout von
  Kontakte, Chat und Profil passt nicht zum Layout der anderen Fenster und
  Dialoge"). The chat's surfaces take their frame from `shellkit`, not from
  numbers of their own:
  - *Rim and rules.* Every chat surface, menu, dropdown and person's card
    wears the glass's rim (`glass::rim`); `rows::GLASS_EDGE`
    (`tokens::SHEET_EDGE`) edges the pills and the light rules inside, and
    `rows::GLASS_RULE` is `tokens::BORDER` (the hairline under a sheet's
    head and over its foot).
  - *Radii.* `RADIUS_PANEL` (14) for the lobby window's upper corners (it is
    docked on the window's foot, so the lower ones are square; at a table it
    keeps the log strip's), for every menu and for the card; `RADIUS_CONTROL`
    (8) for every button, field and menu row. A surface's clip is a
    rectangle, so the band at its top rounds itself to the radius less the
    border (the window's head, the card's tint band).
  - *Elevation.* The kit's tiers: `elevation_floating` under the window,
    `elevation_popover` under menus, dropdowns and the card (which adds the
    person's tint as a breath of light), `sheet_shadow` under the chat's
    sheets, `elevation_control` under the pills. The chat keeps no shadow of
    its own but the drawer's, which falls to the left because the drawer
    stands on the right edge.
  - *Contacts.* The drawer is 360 wide, 320 on a phone. Its head holds
    the player's disc (48), handle and status pill. New group, Chat &
    privacy and Close are equal squares, 32 under a pointer and 40 under
    a finger. The search below is 40 high. The list has the rest of the
    height. OK and Cancel in an entry prompt share the width through
    `surfaces::dialog_button_row`.
  - *Grounds.* Menus, the drawer and the card stand on the solid glass, as the kit's
    menus and popovers do. The window and the chat's sheets stand on
    the reading glass, as every other panel does (`shell.md` §"One glass for
    every container"). The Tower's panel at a table keeps its own ground
    under its gilded rim.
  - *Sizes.* `social::zoom::Shell` holds the kit's `ShellMetrics` for the
    chat (the lobby's window and text step; at a table the default step on
    1920 × 1080, since `UiScale` grows the chat there), and its factor is
    the chat's zoom, so a kit control and a chat row grow together.
