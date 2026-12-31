# News while you play

[Documentation](../README.md) › [Client](../client.md)

**What this is.** What gets a notice, a sound or an entry under the bell. **Normative.** **For** players and interface developers.

**In short.** Open a notice to go to its subject. Ordinary news can wait while you decide. A message read there should disappear from the queue too.

### Notices

What comes up by itself comes up in one lane with one card
(`baylee-client/src/notices.rs`), whether the chat, the
lobby, the waiting table or the ranked search raised it. What a notice is and
when the lane stands back is pure (`client_core::notices`).

- **One card per matter.** A notice says what it is about (`About`: a
  conversation, a request, an invitation, the waiting table …). A second one
  about the same changes the words in place and raises the count. The
  sender's disc, age, count and cross have their own places on a 360-wide
  desktop card. One chat line takes 68 pixels, two take 88. There is room for
  up to five lines for requests and twelve for
  what the lobby itself says, including an administrator's reason.
  A press leads there. The cross and a pull to the right by a third of the
  width dismiss only that card, by number. A shorter pull springs back.
- **Time and replies.** The line at the foot runs down over 12 s. While the
  pointer rests on a card or a chat field has the keys, time in the lane
  stands still. What asks for an answer waits. In the lobby, Reply on a
  whisper or group message opens a field under the text. The reply icon
  shares the column of the close button.
  It writes to that conversation through the usual composer and leaves
  the open tab and its draft in place. A slash in this field is text.
- **The bell** opens from the header or the count of further cards.
  It groups what needs an answer, today's news and earlier news. Mark all
  read clears unread counts. Requests and invitations still need an answer.
- **The table's own chat** comes up at the tray's chat button
  (`notices/bubble.rs`) with the sender's disc and up to two lines.
  On a phone that button lives inside a menu, so the bubble takes the
  compact shape at the top and gives way to another notice there.
  It stands 5 s, longer under the pointer. A further line takes its
  place and raises the count. A press opens the chat. On the tray a
  card or button underneath keeps its click. The bubble follows the
  kind's sound level and stays clear of the hand, stack and question.
- **Read there is read everywhere.** Every frame the lane drops what is read,
  answered or taken back (`Social::settled`, `Bell::unread`). The chat in
  front of the player raises nothing,
  whether the window has the focus or not; without it the line still counts
  and sounds.
- **Nothing covers a decision.** While the player owes the table an answer
  (`notices::asked`), while a sheet stands (`ModalScrim`, or one of the chat's) and in the
  Adventure, a notice waits without ageing; it is counted and listed at once.
  A ranked game found, trouble and urgent announcements come through
  at once (`About::cannot_wait`).
- **Where.** In the lobby at most three cards in the bottom-right corner, one
  gap above the `About` footer pill (`door::FOOTER_BOTTOM + door::FOOTER_PILL_H`).
  With the drawer open two stand to its left. A phone shows one card,
  280 by 52 points, centred under the header in the space beside the drawer.
  Tap to open or swipe up or sideways to dismiss it. The count on the last
  card opens the bell. Desktop notices stand above the chat window if it occupies the
  corner (`social::drawer::clear_the_lane`). At a
  table one, at the right above the hand. What the lobby said, and news of the
  waiting table, go as a table opens.
- **How loud** is set per kind in Settings › Notifications: Off (the bell and
  the counts still have it), Silent, With sound (`notices::Levels`, in
  `Preferences.chat.notices`, so it follows the account; the older sound
  switches are read into it where they stand alone; an account that holds both
  names drops the older one, `RETIRED` in `baylee-account`). A found ranked game cannot be switched off.
  Updates offers Off and Silent, and Off also keeps the update card down.
  Under Do not disturb nothing of the chat's comes up or sounds, invitations
  and requests included; the bell and the counts have them.

The update card holds the same corner, so the lane stands on top of it, right
edge on right edge and one gap above, and follows it as it comes, grows and
goes (`notices::place::LaneRest::place_above`, `stand_over_the_update_card`);
over a modal what does not wait stands one gap above its foot (`ModalFoot`),
clear of its buttons.

## Status and waiting

Keep routine confirmations on the screen that requested them. For example, the client's own lines in `client_core::lobby::QUIET`
(signing in, playing offline, a table being arranged or opened, a seat taken,
a deck saved, a gateway checked) stand where they are said, on the front
door's status line, and leave the lane as it was (`Lobby::status_quiet`). A
refusal and anything a gateway says always raise one.

### A wait is not a veil

`lobby/systems::waiting` reports the operation on each frame. Show the
loading screen only after `loading::GRACE` (250 ms), so a local answer
on the next frame causes no flash. Remove it immediately when the wait
ends or a duel takes over. There is no minimum display time.
