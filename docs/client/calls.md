# Calls with a friend

[Documentation](../README.md) › [Chat](chat.md)

**What this is.** How to call a contact, with a picture or without, and what
the call looks like while it goes on. **Normative.** **For** players and client
developers.

**In short.** Open a private conversation with a friend and press the
telephone or the camera. The same two stand in the contact's menu and on their
card. A call rings as a small card, goes on as a narrow bar, and a video call
as a window that you move and size like any other.

## Calling and being called

Only friends can call each other, and never a guest. Where calls do not work
the two buttons are not there. While a call goes on they stay in their place,
switched off, and say why. There is one call at a time.

Whoever is called answers with their microphone alone or with their camera
too. To a video call the card offers all three: with a picture, without, and
decline. Nobody's camera starts because somebody else rang, and one that was
lost or that somebody else took is not switched on again by itself when it is
back: its button goes pale, says why, and takes another press.

Before the first call the client says once that a direct call shows the other
side a network address, and asks: directly, or always through the server. Until
that is answered nothing has left the device (`social/call/ask.rs`). The answer
can be changed under Settings, Calls.

A call that nobody took leaves one line in the private conversation: the
caller's client sends it, so it also reaches somebody who was away. It reads
"Missed call" for the one and "Call not answered" for the other, and the round
button after it calls back. The line is a sealed message like every other, with the
attachment `missed_call` and a fixed English text. A client that does not know
the attachment shows that text. The line is drawn as a missed call only if the
attachment, the exact text and a private conversation come together, and
writing the words by hand does not make one (`baylee_client_core::social::missed`).

## The surfaces

| What goes on | In the lobby | At a table |
| --- | --- | --- |
| It rings here or there | A card under the middle of the header | A smaller card in the upper right corner, left of an open stack |
| Taken, not connected yet | The bar or the window with "Connecting" in the clock's place and an unlit line | The same |
| Talking | A bar: face, name, clock, line, microphone, camera, devices, hang up | The same bar |
| A picture is there | A window of a third of the width | A window of a fifth of the width, in the corner |
| Over | The bar or the card says why, with "call again", and goes by itself | The same |

A goodbye stays three seconds. What asks for an answer (busy, declined, not
reachable, connection lost) stays nine, and no surface goes while a pointer or
the keyboard is on it.

At a table a call takes no key of the game and lies on no control of it. Its
surfaces wear the table's blue there, and the lobby's amber elsewhere
(`shellkit::look`).

**Moving and sizing.** Every surface is moved by its body. The window is sized
at all eight edges and corners, never under 288 × 180 and never over the glass,
and sticks to an edge it comes near. A double click on it fills the glass and
brings it back, and so do its button and `Esc`. Where a surface was put stays
for the session, once for the lobby and once for the table, and a smaller glass
moves it back into sight (`social/call/hold.rs`).

**The picture.** Theirs fills the window and is cut at the sides unless that
would hide much of it. One's own stands small beside it, mirrored, and never
over a button. In the window and over the whole glass the controls go three
seconds after the last movement and come back with the next. They stay while
there is no picture, while the pointer rests on one of them, while something
hangs from the call and while the keyboard walks it. Their picture turns darker and says so when it has stood still for a
second and a half.

**The line.** Three bars with a colour each say good, weak or very weak, and the
tooltip says so in words. Pressed, they open the figures: there and back, loss,
the way (direct or through the server), and the size and rate of both pictures.
What is not known is a dash, and every figure keeps its place.

**Devices.** The gear opens microphone, loudspeaker and camera. What is chosen
is used at once and kept for this device. A device that is unplugged leaves the
system's own in its place and is used again when it is back.

## Keyboard, touch and sound

While there is a call, `Ctrl`+`Shift` (`Cmd`+`Shift` on a Mac) with a letter
reaches it from anywhere, also from a text and from a game: `A` answers with the
microphone alone, `E` declines or hangs up, `M` and `K` turn the microphone and
the camera off and on, and `C` lets the keyboard walk its buttons. Each tooltip names its key.
Without a call those keys do nothing here. While the keyboard walks the call, or
the call fills the glass, every key is the call's and `Esc` leads back one step
(`social/call/keys.rs`).

On a phone every button is as large as a finger needs, and a tap on the picture
brings the controls back.

It rings every 3.6 seconds until somebody answers, and stops with the press,
not with the last note. The ring has its own switch and loudness and is heard
behind other windows; a device asked for quiet shows the card only. The sounds
are in [Audio](sound.md).

As long as a call goes on the machine does not go to sleep, and with a picture
its screen does not go dark either. The game may be minimized or lie behind
other windows meanwhile: the call goes on as before (`social/call/awake.rs`). On
Linux this needs a desktop that listens for it, as the large ones do. A phone
keeps its screen on in every call, for a call does not go on there without it.

## Settings, Calls

Microphone with a level meter, loudspeaker, camera, noise suppression, "I use
headphones" (no echo to cancel), ring tone and its loudness are this device's
(`ClientSettings::calls`). Who may call (friends, nobody) and "always through
the server" belong to the account (`ChatPrefs`). The meter opens the
microphone only after a press on **Start** and closes it when the page is left.

## For developers

`social/call/state.rs` is all that the interface and the part that runs a call
say to each other. That part writes `Calls` (the call and how it stands) and
`Devices` (what there is, and the meter's level) and reads the message `Press`.
No type of the network, the sound or a codec is in it. What changes often, the
clock, the two levels and the pictures, is written into the standing surface.
Everything else is a `Shape`, and only a new shape draws a surface anew.

Three crates carry a call, each testable without the one above it:

| Crate | What it knows |
| --- | --- |
| `baylee-call` | What a call is: its letters, its encrypted line, and how much of each voice and picture the line gets. No socket, no device, no clock of its own |
| `baylee-phone` | This machine: sockets, microphone, loudspeaker, camera, and the threads that run the call ahead of the game's |
| `baylee-client`, `social/exchange/` | The account: it seals a call's letters for the friend's devices, sends and fetches them through Central on a thread of its own, and passes on what the player chose |

The letters of a call are sealed like chat messages. Central keeps one for at
most 45 seconds and cannot read it. Two who find no direct line talk over a
gateway, which sees sealed packets only ([the parts of a
call](../architecture.md#calls)). Central names up to two. The client takes the
first and keeps the second for when the first gives no place, does not answer or
falls silent; the other end follows by itself. It asks for them again when none
is left, and every few minutes while the call needs one. To the player this is
"through the server", whichever it is. Neither side's address leaves its device
before the call is taken.

**How a picture goes.** `baylee-camera` gives the newest picture of a camera.
`baylee-video` codes it with the machine's own chip, AV1 before H.265 before
H.264, in what both sides can read, and reads what arrives in a locked process
of its own. `baylee-call` says how large, how often and how finely
(`film/ladder.rs`): first fewer bits, then a smaller picture, and fewer pictures
a second only at the very end. Each side tells how large it shows the other, so
a small window or a hidden one costs nobody a line (`Calls::seen`). A machine
without such a chip sends no picture and still shows the other side's.

`baylee_phone::film` joins these. Both pictures reach the client as plain light
and colours, and the shader of the chat's videos draws them
(`social/media/video/screen.rs`), so a new size on the line changes textures and
not the interface.

The loudspeaker's reserve (`sound/booth.rs`) learns from how near it came to
running dry and shrinks only after two calm minutes, so a machine that is late
now and then is heard once and not every time.

`cargo run --release -p baylee-phone --example long -- 60` talks for an hour
between two phones on one machine and counts every gap. Under Linux
`tc qdisc add dev lo root netem …` in a network namespace of its own gives it a
bad line.

A client that is driven through the harness without sound opens no device. It
hums and shows a made-up person who sways, and `GET /call` says how the line,
the voice, both pictures and the devices do, so two such clients can hold a real
call (`devctl/calls.rs`).

`POST /seed {"call":"video"}` stages a call without a line, a microphone or a
camera: `incoming`, `incoming-video`, `outgoing`, `outgoing-video`, `joining`,
`video-joining`, `voice`, `muted`, `deaf`, `mending`, `video`, `video-muted`, `video-off`, `video-held`,
`video-mending`, `video-bar`, `video-full`, `ended`, `busy`, `declined`,
`lost`, `nobody`, `missed`, and `none` to take it away. `lines` writes what
calls leave into the conversation with the first friend. `"sheet"` opens `line`,
`devices` or `microphones`. Its buttons answer, and the devices are made up
(`social/call/scene.rs`).
