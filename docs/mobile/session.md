# Leaving and returning on a phone

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** Reconnection, memory pressure, files and moving pictures. **For** players and mobile developers.

**In short.** Return to the same seat while the host still holds it. Save what matters before leaving the screen because the system can stop the app in the background.

## Returning to a hosted game

On iOS and Android the table listens for Bevy's `AppLifecycle` after
processing outstanding host messages. At `WillSuspend` or `Suspended`
it releases the socket and any unfinished ticket request, keeps the
in-memory seat and board, and stops the local retry schedule. The first
`Running` after suspension brings the next dial forward immediately.
Repeated events, initial startup and changes in window focus trigger
no additional dials. Local games, finished games and final refusals stay
outside this path.

The connection notice stays visible until a replacement view arrives.
The player may need to choose again if the connection broke during a
decision. The client never resends an ambiguous move. The server still
decides how long the seat is available, and only Central can confirm a
pause of both ranked clocks. This flow assumes the OS kept the process
alive. See [the retry
policy](../client/hosts.md#when-the-socket-goes-away).

## When memory is short

Android ends an app that holds too much, and a game with it, and it is
likeliest to choose one that is off the screen. The client lets go of what it
can fetch again at three moments: when Android warns (`onTrimMemory`, off the
screen or before Android 14), when Android says memory is short in answer to a
question asked every ten seconds (since Android 14 nobody warns the app that
is being used), and when the client loses the focus, which on a phone comes
a few frames before it leaves the screen: freeing takes those frames, and
afterwards none runs. All three send one message,
`memory::LetGo` (`crates/baylee-client-table/src/memory.rs`), and every cache
of pictures hears it, the lobby's during a game as well: a picture on the
screen stays, one still on its way stays, the rest goes and comes back from the
disk the next time it is drawn. Of the table's cards a quarter of the cache may
stay, those on the screen first. Fetching ahead stops for half a minute and then
goes on; a phone that is still short by then has said so again. A new cache of
pictures that a phone can fill has to hear it too. A material counts: it holds
its picture.

## Links and files

**A `baylee:` link** starts the client or comes to the one that runs: the
manifest has the intent filter, `singleTask` keeps it to one activity, and
`activity.rs` hands the text to `links::arrived`, where every platform's links
go. Any app and any page can send one, so nothing is taken but a `baylee:`
address, its length is asked before it is copied, and the player is asked as
on a desktop (`docs/client/links.md` §"Links from the website"). A link is not
followed twice: a client that Android ended and brings back, or one opened from
the list of recent apps, gets its old intent again and ignores it. Another app
can claim the same scheme; Android then asks the player which to open. The
pairing link is built for that: its secret is worth nothing without the code
both screens show (`docs/history/2026-12-30-proposals/deep-links.md`).

```sh
adb shell am start -a android.intent.action.VIEW -d "'baylee://open'"
```

**The file dialog** is Android's document picker (`filepick/android.rs`). It
needs no permission: the player chooses one document and the client may read
that one, never past the limit of what it is for. Only a `content:` address is
opened, so no answer can point at one of the client's own files. The document
is read on a thread of its own, because its app may have to download it. If
Android ends the client while the picker is open, the answer finds no question
and is dropped, and so is one that comes after the import or the page it was
asked from was left, on every platform (`filepick.rs`, `Desk::leave`).

**Nothing is saved as a file yet.** Android has no folder an app may simply
write to, and its dialog for a new document (`ACTION_CREATE_DOCUMENT`) is not
built. So a phone offers no *Save* (`can_save_files`): a deck's export is
copied, and the account's own data comes from the website.

**A profile picture that moves** stands still on a phone: a stranger's film is
decoded in a second process only, and a phone starts none.

## Login and lobby motion

Android and iOS embed two 1280 × 720, 30 fps AVIF tracks in place of
the desktop movies (`vista/loops/mobile.rs`). Both run for eight seconds.
The first frame supplies the motion mask over the existing high-resolution
still, so the background retains its detail in stationary regions. The
player uses two decoder threads and four lookahead frames per scene,
about 7 MiB per active ring including its reference frame. Reduced motion
and Low ambient effects still stop playback.

The decoder wakes as ring slots become available or playback changes.
The renderer selects the nearest mobile frame and records the plane
copies in Bevy's frame encoder. At most eight staging buffers are in
flight or ready for reuse. After the menu settles, phones match the
track's 30 fps until the next interaction. A table rests the same way three
seconds after the last thing moved, and a finger, held or moving, brings the
full rate back. Its scene is drawn at three quarters of the window's size to
begin with (`docs/client.md`, *Table resolution*), and everything the render
world does runs on one thread. What that saves is measured in
`docs/client/perf-client.md` §"The phone". To measure this on a device,
build with `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 cargo dev android`
and sample the activity's actual presentation timestamps after warm-up.

The Android ARM64 packaging crate links its shared library with
`-Wl,-Bsymbolic` so rav1d's NEON instructions can address their local
lookup tables with PC-relative relocations. No external player is needed.
