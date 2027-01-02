# Sounds at the table

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Cues, effects and the music control. **Normative.** **For** players and audio developers.

**In short.** A sound tells you about a change. Decide which event deserves a cue before asking the audio system to play anything.

## The sounds are decided before anything can play them

Every moment worth hearing is named, decided on the edge it happens on,
deduplicated against what the eye is already being shown, and handed to a
sink. `baylee-client-core/src/cue.rs` is the deciding half and
`crates/baylee-client-table/src/sound.rs` is the sink; between them there is a queue
and no audio API anywhere, which is what lets the whole model be tested
without a device and proved by a **read** of `/state` rather than by somebody
listening at the right moment.

### Shared recordings for short effects

The client embeds 44 short stereo WAV masters. The effect sources, edits
and attribution are listed in `NOTICE` and `docs/legal.md`. The table,
Tower and chat map events to clips in `sound::bank`. They share the same
lazy Bevy audio cache and respect the interface volume, device mix, focus
and mute controls. A clip enters the cache on its first audible use. Silent
and headless runs drain events without decoding audio. The existing music
stream, score and soundtrack preferences remain independent.

A call with a friend has four sounds of its own (`sound::CallSound`, played by
`social::call::ring`). They belong to none of the four groups: a ring is heard
behind other windows too, at the loudness set for it under Calls, and only
silencing everything silences it. A device that was asked for quiet does not
ring.

The table distinguishes a land drop, a spell cast and an activated ability
by their log events. `Cues::note_plays` reads only the new suffix of the
log. Loading an opening snapshot, replaying history or receiving the same
update again must not sound like new play. Counted draws and changes to
creatures use timed sections of the same recording. Their playback limits
and small pitch changes apply per voice. Repeated events share the cached
source. Chat uses one notification per batch and confirms an outgoing line
only after acceptance.

### One event, one cue

The rule the model is built on: *what the eye is shown and what the ear is
told are the same event, answered by the same arithmetic.* A triple block
sends three views a frame apart and `lifeflash` merges them into one `−7`;
`Ledger::note` says whether it started a flash or joined the one standing,
`Change` carries that as `started`, and the ear is told once. Two opponents
losing life on the same view are two numbers on two bars and **one** sound,
because two copies of a sound on one frame are not two sounds — they are one
sound played louder, which is why `Cues::push` deduplicates within the frame.

The number hangs above the life cell and rises towards the top of the window.
Beside a plate that stands at the side of a ring it stands on the plate's
inner side instead, towards the middle of the table: above the cell it would
lie on the player's name and on the edge of a card
(`lifeflash::a_standing_plates_number_stands_beside_it`).

The same discipline decides how a game ending sounds. `interaction::Outcome`
is the five *sentences* the end sheet can write, `Cue::of_outcome` collapses
them into the three *sounds* through `Outcome::won`, and `verdict` is that
same `Outcome` under a language. A table that chimed differently for team 1
and team 2 would be saying something the game does not mean — and a second
reading of `GameResult` is how the ear and the sheet would come to different
conclusions about who lost.

An ending plays alone. On other frames `sound::audible` gives priority
to refusals, time pressure and combat. It selects cues within a shared gain
budget and plays them in event order. The diagnostics still report the full
drained events, including those a muted device never played.

### A cue is a flank, and it can be taken back

Nothing in the model is asked "is it my turn"; it is told "it has become my
turn", once. `Cues` remembers one bit — whether the last question was this
seat's — because the acting seat is re-sent its own question every time
anybody at the table says anything, and a client that chimed on each of those
would be a metronome. That is the backlog's AC1, "keine Frage → Frage".

`Cues::retract` is the other half of the same idea and is why the schedule is
shaped the way it is. The standing orders and the autopilot answer in the
same half-frame that installs a question — `poll_host` → `run_autopilot`,
both in `DuelSet::Sync` — and a question the player never saw is not a
question. Every action goes out through one door, so `Duel::submit` withdraws
the chime; the drain is `sound::play_the_cues` in `DuelSet::Present`, after
everything that could decide on a cue and everything that could answer one.
A player answering a question they *did* hear reaches `submit` frames later,
when the queue no longer holds it, and the call is the no-op it should be.

The refusal cue is gated the way the prompt bar's refusal line is: `!over`. A
game that has ended keeps none of the things that answer a question, and a
refusal chiming over the end screen would be the client objecting to
something nobody can still do.

### What `/state` says

`last_cue` is a flat string — `"MyLifeLost"`, `"YourMove"`, `"GameLost"`,
`null` before anything has happened — written from `Cue::name`, which is
spelled out rather than derived from `Debug` because a `Debug` rendering is
allowed to change and a harness reads this. Conceding an offline duel and
reading `/state.last_cue` is the end-to-end proof that the whole chain is
wired, and it needs no speakers.

`last_count` beside it is the half a name cannot carry: `1` for every cue with
no amount in it, `0` before anything has been heard, and for the counted three
the number the sink was actually given. Drawing three cards and drawing one
are the same `last_cue` and two different sounds, so a harness reading only
the name could not tell a burst from a tap — which is precisely the thing the
counted cues exist to do.

### One soundtrack follows the player

Play one recorded soundtrack across scenes. A settings file that still names a suite or a bank
keeps its volume and its mute and plays the soundtrack
(`music::MusicLevel`).

Every scene plays a recording (`client-core::music::recorded`; provenance in
`docs/legal/media.md` §"Music, effects and voice"): the sign-in screen the
title theme, the lobby and the deck builder the lobby bed, a game on the
table the combat bed, a Tower run's screens outside a duel (overview, shop,
reward and every page while a run is open: `Place::Tower`) the Tower's bed,
each Adventure region its own, and the three results their endings, played
once and then silent until the scene changes. The loading screen fades the
bed out. Beds loop: the head starts under the tail (title 6 s, Tower 5 s,
lobby and combat 4 s). At most two bed voices sound; a scene change
cross-fades with equal power over 1.2 s, an ending comes in over 0.25 s, and
coming back to a bed that is still fading out fades it back up from where it
stands in the music, without a restart.

The lobby and the deck builder have three lists of their own
(`music::track::LISTS`): the ordinary one of four pieces, nine for
Christmas and three for the new year, by the look the
[season](../client-lobby/home.md#the-home) has. A list goes round without an end, each
piece crossfading into the next over 4 s, and none follows itself. Which one
opens it differs from day to day. A change of the season is a crossfade of 5 s.
A game, the Tower or the Adventure keeps the list's place: the piece goes on
where it was left, or the next begins when under 20 s of it were left.

At a game's epic moments the title melody returns as one of two stingers cut
from the title recording. `music::direct` decides it from the screen and the
`PlayerView` alone: on the rising edge of a board that reads lethal, a player
about to lose or the game's epicness at its top, the epic stinger, each of
those causes once a game (a stalled board reads lethal anew every turn); on a
big spell at high tension or this seat's own attack on a player at low life,
the call. Never in a game's first 20 seconds and at most once in 45; an edge
inside either is dropped, so a quiet game hears none and one lethal swing
exactly one. While a stinger sounds the combat bed ducks by 7 dB (80 ms down,
1.2 s back); stingers play only at the table.

One persistent `AudioPlayer` pulls one endless stream (`music::Tune`). It
spawns at zero gain after the first visible frame, and its gain envelope then
brings the music in at the player's level; volume, mute, background silence
and the priority cue's duck all act on that one player, and a silent player is
paused rather than decoded at volume 0. The Opus decoder allocates, so a
worker thread decodes into a fixed ring of about 170 ms that the audio thread
only reads; that ring is also how late the music answers a scene change. Which
recordings sound at one moment and how loud each is, `music::desk` decides for
every build, from plain data (`music::track`): a player tells it how far each
voice's track is and does what it says.

A browser is the other player (`baylee-client::music::page`). Its build
holds no recording, because they are 45 MB: they lie beside the page
(`assets/music`, laid out by `cargo dev web-staging`, without Adventure's), and
the browser itself fetches one when it is first to be heard and decodes it as it
plays, so no long frame of the page's one thread is a gap in the music. Nothing is
fetched before the player's first press, which is when a browser lets a page
sound, nor while the music is off. A hidden tab plays on like a window in the
background, or falls silent where the settings say so. While a recording is still
to come (`music::coming`), the music's row in the settings says so. One that does
not come is asked for three times and then again with the next scene, which the
row says too. Rows and levels are the same in every build.

`POST /music` of the harness plays any scene by its name.
