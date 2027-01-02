# Pictures, videos and voice messages in private chat

[Documentation](../README.md) › [Chat](chat.md)

**What this is.** How to share, open and report a private file.
**Normative.** **For** players and client developers.

**In short.** Choose a contact or a personal group. Press **+** and
**Picture** or **Picture or video**. Check the picture, crop or turn it, or choose
the part of a video that goes out, and add a line before
sending. With an empty field you can also record a voice message.
A message appears only when the file has reached Central.

## Sending and reading

Installed clients ask Central for the first page of the account's files.
Only a successful answer makes the controls available. The destination
must still be a friend or a personal group the player belongs to, with
no blocked pair known to the client. A public channel, a table, a team
and a guest have no file controls. Switching tabs cannot redirect an upload.

On a desktop you can also paste a picture or drop a file on chat. The
picker reads at most 40,000,000 bytes: PNG, JPEG, WebP, GIF and AVIF, still
or moving, up to 64 million pixels. EXIF orientation and the colour profile
are applied. A still keeps up to 4,096 pixels on its longer edge, a moving
one 1,280 pixels and its first minute. **Crop** opens a frame on the picture
itself: pull its corners and sides, carry it from the inside, or choose 1:1,
4:3 or 16:9. The arrow keys move it, **+** and **−** or Shift with an arrow
size it, and Enter keeps it. **Escape** goes one step back. The cut and the
turn also work on a moving picture.

Everything goes out as AVIF, coded on the sender's device
(`baylee_avif::picture`). The encoder judges its own result against the
original and looks for the smallest file whose loss nobody sees. Moving
pictures run at no more than 30 frames a second, and the dither of a GIF is
smoothed first, since it costs most of the bytes and carries nothing. If
the file is still over 8 MiB, both sides go to three quarters and it starts
again. Only pixels reach the encoder, never the file's name, camera, date or
place. What is cut away or fully transparent does not go out either.

It is made while you still write the words: once a picture has stood as it is
for 0.4 seconds, or a recording has ended, a worker codes and seals it, and
**Send** has only the upload left. Another cut or turn starts again. The
helper that codes runs below the game's own priority, so no frame waits for
it. Nothing leaves the device before **Send**.

**Send** closes the sheet at once (`social/media/away.rs`). The file stands
at the foot of its conversation with a bar and a cross, and the player writes
on, looks at other conversations or sends the next one. Up to 12 wait and go
out in the order they were sent. Its own line takes the same place without a
download. What a moment may mend is tried again after 4 and 20 seconds, and
then the reason stands under the file with **Send again**.

**Chat & privacy** defaults to **Ask**. The first impression is a blurred
grid of twelve colours. **Show** fetches this picture. The line under the
last picture that waits allows future pictures from this contact; that
choice ends when the friendship does. **Automatic** fetches visible
pictures. **Never** leaves their words. A received file is read only if it is
exactly what this client writes: the reader builds the header that the
message's size, frames and duration call for and wants the same bytes. A file
that fails for now offers another try.

A moving picture plays in its line while it is on the glass, at most three at
once, and rests while the window is covered or minimised. With reduced motion
the lines show the first frame, and it plays when you open it.

Press a picture and it has the whole window. The wheel, two fingers and a
double click bring it nearer about the pointer, a drag carries it, and
the arrows go to the next picture of the conversation that was opened.
A press beside it closes it. Saving writes a PNG in Downloads with a name
chosen here, and a moving picture as the AVIF it came in. Copying puts a PNG
on the desktop clipboard. Both actions are explicit.

The sender can withdraw the stored file for everyone. This stops further
downloads. It cannot take back copies already opened or saved. The recipient can send a note about the delivery, from the picture or from the line's own menu, also without having opened the file. The report uses the local
inbox sequence, file ID and access secret. The question about including
the decrypted picture starts at **No**. Only **Yes** adds a copy's length and
digest to the report and sends that copy with the returned report ID. A
picture goes as a JPEG of at most 2,048 pixels, and a moving one as a sheet of
up to 16 frames from its first to its last, so the reports' desk needs no
video decoder. A recording goes as it came. Failure of that second step leaves the report in place.

## Videos

On macOS and Linux **Picture or video** takes a video too, and so does a file
dropped on chat. The system's own players read it, so what they know is what
can be chosen: MP4, MOV and M4V on macOS, and on Linux also WebM, MKV and what
else the distribution's FFmpeg opens. The file stays where it is and is never
read as a whole; twelve of its pictures stand in a strip within moments, also
for a film of hours (`social/media/video/part.rs`).

At most 60 seconds go out. Pull the two ends of the frame on the strip, or
carry it along by its middle. An end pulled past 60 seconds takes the other
end with it. The stage above plays just this part, with its sound.

| What goes out | Limit |
| --- | --- |
| Size | 3,840 × 2,160 pixels, upright the same turned |
| Pictures | 30 a second on average; what was recorded with 60 loses every other one |
| Length | 60 seconds |
| File | 64 MiB for the format, and what the Central installation allows |
| Colour | 8 bits, BT.709; HDR recordings are brought to it |

The sender's device codes the video, by its hardware wherever that can:
AV1 with Opus in WebM, else H.265, else H.264, both with AAC in MP4. The
quality is aimed at a level at which nobody tells the result from the source.
If the file would be too large, the quality gives way a little first and then
the size. Nothing but pictures, sound and their times is written: no name,
camera, place or date. It is made in the background like a picture, once the
part has stood for 1.2 seconds (`baylee_video::make`).

A received video shows its first picture, its length and a play button. Up to
8 MiB come by themselves where pictures do. A larger one waits with the
blurred impression and its size, and opens as soon as it is here. It then has
the whole window. Click or press Space or K to hold it, the arrow keys for
five seconds back and forth, M for its sound, and take the line at the foot to
go anywhere. Bar and buttons go while it plays and nobody moves. Save keeps
the file as it came. A report adds a sheet of 16 of its pictures.

Sound leads and the pictures follow it (`social/media/video.rs`): a picture
that comes too late is left out, and the sound is never stretched. The
volume of voice messages in **Chat & privacy** holds for it too, and the
game's own sounds are quiet meanwhile.

Windows plays received AV1 videos on the processor and nothing else yet.
Android shows the blurred impression. The browser shows the message's words.

## Voice messages

On a desktop or Android, hold the microphone in an empty composer and
release it to stop. A short tap starts a recording that continues until
you tap **Stop**. Slide away while holding or press **Escape** to
discard it. A bar stands in the place of the field while you record, listen and send. Its red dot, timer and moving line show the recording in progress. Losing focus, leaving the sheet or suspending the app ends
capture. There is no camera access. The browser and iOS omit the microphone.

The first press is the first time the client asks for access. Android
requests `RECORD_AUDIO` on the activity thread. The macOS package has
the audio input entitlement and localised microphone usage descriptions.
If access is denied, the bar points to the device's privacy settings.
No automatic retry opens an input device.

The input worker mixes channels to mono and converts the device rate to
48,000 samples a second. Noise is taken out and the loudness is brought to
the same level for everybody (`baylee-audio`). The game's sounds are mute
while you record and quiet while a message plays. Recording ends after five
minutes at the latest. The microphone closes before review. Listen to the
recording, cancel it or send it through the same file service as a picture.

A recording is fetched when you first play it, and playback starts only on a press. Press a point on the loudness line
to play from there. Change between 1×, 1.5× and 2× with the speed
button; the voice keeps its pitch. Starting a second message stops the first. A dot marks a
received message until playback begins in this session. **Chat & privacy**
has a separate volume for voice messages. The line's menu opens the same withdrawal and report actions as a picture's.

## File format

The existing sealed message contains the translated word in brackets
and an optional caption in `text`. Its `attachment` has `kind` equal to
`media`, a UUIDv7 `id` in network order, `key`, `secret`, `len`, `sha256`
and a `description`. Byte strings are JSON arrays. The description holds
`what`, `width`, `height`, `ms`, `frames` and `preview`. A still `picture`
has one frame and no duration. A moving one has 2 to 2,000 frames, at most
60,000 ms and at least 30 ms a frame on average. The preview of both is 4 × 3
RGB triples in row order (36 bytes). A `voice` has zero width, height and
frames, its duration rounded up to whole milliseconds and 48 levels. Each is
the loudness of that part of the recording, from −50 dB (0) to −8 dB (255).
A `video` has 1 to 60,000 ms, at most 31 frames for each begun second and two
more, sides of 32 to 3,840 pixels of which the shorter is at most 2,160, and
the preview of its first picture.
The preview budget is 64
bytes. The complete JSON body, including escaping, fits in 4,096 bytes.
A reader that ignores the attachment still shows the text. A received
sequence number is taken from the inbox and kept in the encrypted
history only. Ordinary message reports exclude the file credentials.

Each upload has an independent random 32-byte key, 32-byte access
secret and 19-byte nonce prefix. Integers below are big-endian.
The sealed file starts with the prefix. XChaCha20-Poly1305 STREAM-BE32
uses 65,536-byte plaintext segments and appends a 16-byte tag to each.
The last segment is padded with zeroes to its full size. An exact multiple
takes no extra segment. No empty file is valid. The nonce is the prefix,
the zero-based 32-bit segment index and one byte that is 1 on the final
segment and 0 elsewhere. The six bytes of associated data are version 1,
the Central kind byte (1 for pictures, 2 for voice, 3 for videos) and the original 32-bit length.
The digest in the message is SHA-256 of the unpadded encoded file.

| Test input | Expected result |
| --- | --- |
| Key bytes 00 through 1f, access bytes 20 through 3f, prefix 40 through 52, picture bytes 61 62 63 | Associated data `010100000003`, nonce suffix `0000000001` |
| Same input | Sealed length 65,571, SHA-256 `3f8d1162f3ed951b65b2c9cca450ff8fd49df714b92282f9e484b340466885e9` |
| Plain lengths 65,536 and 65,537 | Sealed lengths 65,571 and 131,123 |
| Picture of 8,323,072 bytes (127 segments) | Sealed length 8,325,123 |
| Voice message of 2,031,616 bytes (31 segments) | Sealed length 2,032,131 |
| Video of 67,043,328 bytes (1,023 segments) | Sealed length 67,059,715 |
| One more byte | Refused before sealing |

The smallest sealed file exceeds Central's 1,024-byte minimum. The
largest fits in 8 MiB for a picture, 2 MiB for a recording and 64 MiB for a
video. The upload prefix is Central's 69-byte
`chat_media::Upload` announcement with the sealed length, SHA-256 of
the sealed bytes and SHA-256 of the access secret. A download posts the
16-byte ID and 32-byte secret in its body. Both routes use the native
session and Central's protocol header. Neither follows redirects.

### Voice format

The unsealed file is Ogg Opus: one stream, mono, 48 kHz, about 40 kbit/s, and
28 where a long recording would not fit otherwise. The header carries the
encoder's delay and the last page the exact end, so a recording comes back
with as many samples as went in. The reader takes one such stream of at most
five minutes, and its length must match the declared duration.

### Video format

The unsealed file is WebM with one AV1 and at most one Opus track, or MP4 with
one H.265 or H.264 and at most one AAC track, its index in front
(`baylee_video::file`). The reader writes what it understood once more and
refuses whatever is not the same byte for byte, so no box, track or header of
another writer reaches a decoder.

## The process that reads files

On a desktop no picture is decoded or coded in the client itself. It starts
its own executable again as `--chat-picture`, with no environment, and hands
over one order and one file on standard input
(`crates/baylee-client/src/social/media/worker/native/apart.rs`). Frames or the finished
file come back on standard output. The client ends the process when the work
is called off, when nobody looks any more, or when an answer takes 40
seconds. A moving picture is never held in memory as a whole: two frames wait
in front of the one on the glass, and the full pipe makes the process rest.

The codecs are safe Rust on every platform. The process still locks itself in
like the one for videos below, and so does the one that reads moving profile
pictures. A phone starts no second process, so the same code runs there on a
thread of its own.

What comes back is checked like a stranger's answer: frame sizes against the
order, and a finished picture by the reader that the other side will use.

Videos have a process of their own, `--chat-video` (`baylee_video::apart`).
The system's decoders are not safe Rust, so before a received file reaches
them the process gives up what it does not need: on Linux it locks itself with
Landlock and a seccomp filter, on macOS in a sandbox that denies by default.
It then opens none of the player's files, starts nothing and reaches no
network. Where there is no such lock, only decoders in safe Rust read a received
video. On a phone, which has no second process, that leaves its first
impression. Looking into a file the player chose needs its path, and of the
player's files that process may read this one alone. The system reads it, so
without a lock it is not read at all: it may be a received video that was saved.

Before a decoder gets a picture, the reader has checked that it is one picture.
What comes back is believed once and in its order, and a size only if the
graphics library can show it.

Pictures that play do not go through the pipe, which would take longer than
decoding them. On Linux and macOS the client sets aside three places of memory
that both processes see (`baylee_video::apart::memory`) and hands them over as
the process's standard error. The process writes a picture there and names its
place in the pipe, and the client copies it and names the place as free. The
client checks every place and size, the memory cannot be made shorter, and
whatever lies there is only ever read as numbers. Elsewhere pictures come
through the pipe.

## Delivery and storage

Two workers at most prepare, transfer or open files beside ordinary chat.
The upload moves from picked to prepared, sealing and sending with byte
progress. A storage receipt releases exactly one message to the normal
sealed outbox. After a lost answer the worker walks the owner's list and
checks candidates of the same kind and size with the original secret.
Only an exact ciphertext match counts. Retrying an uncertain upload
checks the list again. It never issues another PUT on that evidence.

A 429 or 503 waits 250, 750 and 2,000 ms before up to three further
attempts. A 403 prompts one session check. A 404 ends lookups for the
file in this session. Closing the sheet before **Send** cancels the
preparation, and the cross on a file on its way cancels that one. Sign-out and shutdown cancel the file work and discard its
results.

The account history keeps the encrypted message. A session keeps sealed
file bytes with its chat lines in memory. Active pictures use transient
display textures. Together with their CPU copies and decoded voice samples they count towards
200,000,000 bytes, oldest first. Dropping the history or signing out
releases them. No automatic export or plaintext file cache is made.
Central normally keeps a sealed file for 30 days. After that it is only where
a device kept it.

### On the device

An installed client keeps every file it fetched or sent, exactly as Central
has it: sealed (`baylee-client-core/src/social/disk/files.rs`). The key is in
the message, in the encrypted history, and never beside the file.

| In the account's folder `vault/<scope>/` | What it is |
| --- | --- |
| `files-1/<16 hex>` | A whole file |
| `files-1/<16 hex>.part` | The beginning of one whose transfer broke off |
| `files-1/<16 hex>.left` | A whole file that no message names just now |
| `files-1.lock` | Held by the one client that uses the folder |
| `files-1.<uuid>.gone` | A folder on its way out |

- *Names.* HKDF under the account's vault key over a digest of everything the
  message says about the file, so a name tells nobody who, what or when. It
  stands for the whole reference and not for Central's ID alone: a message
  with somebody else's ID and another key has a name of its own, and what
  comes of it does not touch the true file.
- *Reading.* A file on the disk is trusted no more than one from the network.
  It must be an ordinary file of exactly the sealed length before anything is
  allocated, and then passes the checks below. One that does not is removed,
  counts as not there and is fetched again. It reaches the same separate
  process as one from the network. There is no list beside the files that could
  disagree with them: the folder is the list, and the modification time says
  when somebody last looked.
- *Order.* A line asks the disk first, also while Central cannot be reached or
  has nothing any more. A large video (over 8 MiB) that is here opens its
  first picture by itself. It stays on the disk and is read when it plays.
- *What broke off.* Transfers that end early are tried again after 4, 20 and
  120 seconds, whether or not the line is on the screen. One large video
  comes at a time, so a worker stays free for pictures. Central hands out
  whole files only. The next attempt therefore streams from the start,
  compares what is there and writes the rest.
- *Until when.* A file goes with the last message that names it: after a
  removed line or chat at once, after the days of the history with the
  pruning at the next start. The same holds for a history the player shortens
  or turns off. From then on nothing new is kept without one. A file its
  sender takes back is removed from the sender's device.
- *Not named is not removed.* Only a message that was removed takes its file
  along at once (`Social::lost_files`). Each start also holds the folder
  against the whole history. What no message names there is renamed to
  `.left` and can still be read. It is back as soon as a message names it
  again. Its message may have been in a damaged copy of the history, come from
  a device that has not synced yet, or be one that only a later version reads.
  After 30 days it goes, but not while a damaged copy lies beside the folder.
  That is also how a file goes whose message was removed just before a crash.
  When the account leaves a device its folder is renamed first and then
  removed, and the next start finishes what was cut off, also for an account
  that is not opened again.
- *How much.* 2 GB on a desktop and 500 MB on a phone, for each account, until
  the player chooses another limit (`ClientSettings::chat_files`). Files that no
  message names go first, then those nobody looked at for longest. A smaller limit holds once the sheet
  is closed. On a disk with less than 2 GB free (500 MB on a phone) a new file
  only takes the place of older ones, so the disk gets no fuller.
- *Beside each other.* Each account has a folder of its own. A second client of
  one account waits for the first as it does for the history, and uses the
  session's memory until then.

Every write and removal is done on the thread `chat files` or by the worker
that fetched the file (`baylee-client/src/social/media/kept.rs`). The window
only asks what is there.

A browser keeps none of this. Whoever serves the page could read it.

A line whose file is neither here nor at Central says why: its 30 days are
over, or it went before. The second happens when its sender took it back or the
two accounts are no longer allowed to exchange files. Central does not say
which.

## Checks before display

A worker checks the exact response length, every tag, padding, plaintext
length and digest before any decoder. It checks the header against the
declared dimensions, frames and duration before allocating pixels, and the
decoder refuses a picture of any other size in the middle of a stream. A
failed line gets an explanation and no automatic second decode.

| Input | Check |
| --- | --- |
| Truncation or trailing bytes | Exact stream size and end of input |
| Swapped segments or changed byte | Counter and authentication tag |
| Incorrect final flag | Final nonce derived from the declared length |
| Correct size but changed digest | SHA-256 before decoding |
| Highly compressed picture with excessive dimensions | Pixel and allocation limits before decoding |
| Different dimensions, frame count or duration | Header and output must agree with the message |
| Any other AVIF, or another format | Refused, since only this client's own header is read |
| Oversized voice sample count or different duration | Refuse before allocating samples, including when the byte count disagrees |
| Damaged recording | Every Ogg page has its checksum, and the Opus decoder is safe Rust |
| Another file's ID with this access secret | Unavailable, never accepted on length alone |

## Offline scenes

After **Play offline** in a development client, send
`{"chat_media":"picture"}` to `POST /seed`. Other values are `blurred`,
`sending`, `failed`, `gone`, `expired`, `broken`, `sheet`, `crop`, `full`, `voice`,
`recording`, `listen` and `refused`. The optional `query` supplies the
caption, and `file` names a picture or GIF of this machine that takes the
place of the synthetic landscape. Both go through the encoder, the seal and
the decoder. The audio samples are synthetic. These scenes
use no account, file service or microphone. `files` and `files-empty` open the
chat's settings with files on this device, the second after the first press on
**Empty**.
