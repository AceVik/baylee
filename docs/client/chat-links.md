# Adding a link to a message

[Documentation](../README.md) › [Chat](chat.md)

**What this is.** The panel above the message box. **Normative.** **For** players and client developers.

**In short.** Choose the conversation first. Press **+** and choose a tab.
The search field has its own text, so looking for something leaves your
draft alone. The foot names the destination and says what Enter will do.

Type `#` for a card or `@` for a player in a draft. The panel follows what
you type. Selecting a result replaces the part from the sign to the caret.
Press the search field to edit the search separately.

| Key | Action |
| --- | --- |
| Ctrl+Space or Cmd+Space | Open or close the link panel |
| Ctrl+Shift+Space or Cmd+Shift+Space | Open the smileys |
| Up or Down | Move by a row |
| Left or Right | Move to the next smiley or sticker |
| Page Up or Page Down | Move four rows, or three in a grid |
| Home or End | First or last row |
| Tab or Shift+Tab | Next or previous kind |
| Enter | Choose the highlighted result |
| Escape | Clear the search, then close the panel |

On a controller, use the search button in the message box, the shoulders
to change kinds, the cross to move and Back to leave. Accept inserts a
link. Use Send for deck and replay actions, invitations and stickers.
An invitation is available in a conversation with a friend who is online
when you have a table or draft to offer.

## Cards

Up to three strips offer cards visible at the table, the last 24 links on
this device and cards in the last list used in this session. A strip with
nothing in it is left out, and a line under them shows what the search
takes. Only card numbers go into the local recent list. No search terms go
to the gateway.

The search accepts [library filters](search.md), the local and English
names and words in either order. An exact name comes first, then the
beginning of a name, the beginning of a word, a part and a near match.
The search allows one edit from four letters, two from eight. Within each
group, cards at hand come first.

Use the set code or Shift+Right to cycle editions when the catalogue has
several. Enter inserts a link. Ctrl+Enter or Cmd+Enter keeps the search
open for another link. Press a link in the draft to replace it.
Shift+Enter or the paper plane sends the card as a picture. The message
keeps its name in brackets for an older reader. The attachment carries
the registry number and, when known, the printing. The receiving client
uses its own image cache.

## Players

Type `@` or choose **Player**. Friends come first, then people at the
table and recent opponents. Type the full handle, including the tag, to
distinguish two people with the same name. The mention in the draft uses
the public handle. Pointing at a received mention opens the contact card.
A mismatched tag cannot open someone else's card.

## Decks

Choose **Deck** to search the current list, device decks and saved account
lists. The open list comes first. The rest follow in order of last play,
with the most recent save first for ties. A deck opens for review before
it goes into a message. Choose whether
to include its name and sideboard and add a line in the search field.
The complete message must fit in 4,096 bytes. A missing card or a list
that is too large stops the send.

A message shows the deck's cover, its name, its size, its colours and its
curve. Press the cover to inspect the cards, copy an import list,
save a new deck or compare quantities with one of your decks. The message
keeps card numbers, quantities, commanders, format and the chosen name.
It contains no account, deck id, private note or address.
Tap a card row or press Enter to pin its picture.

## Replays

Choose **Replay**, then a game. Use **−** and **+** to choose a starting
turn and type a line above the preview. A link lets anyone signed in
who has it watch the spectator view. The public lobby and older gateways
use a reference that only players already entitled to the replay can open.
Press the round button in the message to watch. The message menu has the
same action and copies the game id.

Your live links follow your games in the picker. Use **Revoke link** to
stop new viewings. See [privacy](../privacy.md#replay-links-in-messages)
for what a viewer receives and how long a link lasts.

## Smileys

The face beside Send opens a grid of eight to a line, under the headings
of its groups. Point at a sign for its name. The foot names the
highlighted one. Search by a name or group in your language or in English.
A colon and two letters start a search inside a draft, which lists names.
The last sign among the hands cycles the skin tone for all of them.
Recent choices and tone stay on this device.

At the end of a word the composer expands shortcuts such as ` :)`,
` ;)`, ` :D` and ` <3`. Backspace restores the letters. Turn this off in
chat settings. Messages of one to three signs appear larger.
The bundled Noto Emoji face (SIL Open Font License, see the
[notices](../../NOTICE)) supplies monochrome outlines through the
shared font collection. It requires no system colour font.

Use the face beside the four quick reactions for the full selection.
The original line counts each visible sender once per sign. Point to
see who reacted. Older clients read the plain sign when they do not
recognise its reaction metadata.

## Stickers

The second tab beside Smileys shows the stickers four to a line, each
pack under its name, with favourites and recent ones first. Search by a
word in any of the catalog's languages or by pack. Use the heart,
Ctrl+Enter or Cmd+Enter to mark a favourite. On a controller use Read. Favourites and the last
24 choices stay on this device. Enter sends the highlighted sticker.

The attachment holds only a number. The accompanying word in brackets
remains readable on older clients and when the picture is missing.
The recipient looks up the number in the [signed catalog](../dev/media.md#chat-stickers).
Up to eight visible placements play at once. Reduced motion keeps the
first frame. Closing chat stops playback and releases the decoded loops.

## Offline pictures

In an offline development client with `dev-control`, send
`{"chat_links":"card","query":"bolt"}` to `/seed`. Each request opens
the memory-only chat. The optional `query` fills the search or caption.
Leave `state` out for results. Use `empty`, `loading` or `error` on any tab.

| `chat_links` | Additional `state` values |
| --- | --- |
| `card` | `recent` for the three strips, `message`, `legacy` |
| `player` | `message`, `legacy` |
| `invitation` | The invitation tab in the preview |
| `deck` | `preview`, `oversize`, `read`, `compare`, `message`, `legacy` |
| `replay` | `preview` at turn seven, `refused`, `message`, `legacy` |
| `face`, `reaction`, `sticker` | `message`, `legacy` |

The sticker scenes show the signed catalog's own pictures, from this
device's plane cache or the play site. The `legacy` scene shows the text left
after removing the attachment. It uses the current client's fonts.
