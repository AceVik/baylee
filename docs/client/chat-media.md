# Pictures and voice messages in private chat

[Documentation](../README.md) › [Chat](chat.md)

**What this is.** How to share, open and report a private file.
**Normative.** **For** players and client developers.

**In short.** Choose a contact or a personal group. Press **+** and
**Picture**. Check the picture, crop or turn it and add a line before
sending. With an empty field you can also record a voice message.
A message appears only when the file has reached Central.

## Sending and reading

Installed clients ask Central for the first page of the account's files.
Only a successful answer makes the controls available. The destination
must still be a friend or a personal group the player belongs to, with
no blocked pair known to the client. A public channel, a table, a team
and a guest have no file controls. Switching tabs cannot redirect an upload.

On a desktop you can also paste a picture or drop a file on chat. The
picker reads at most 40,000,000 bytes. It accepts PNG, JPEG, still WebP
and the first frame of a GIF. The limit is 50 million pixels. The worker
applies EXIF orientation, fits the longer edge to 2,048 pixels and
discards the file. The editor uses the same source rectangle as the
encoder. **Crop** opens a frame on the picture itself: pull its corners
and sides, carry it from the inside, or choose 1:1, 4:3 or 16:9. The
arrow keys move it, **+** and **−** or Shift with an arrow size it, and
Enter keeps it. **Escape** goes one step back.

Only newly encoded pixels go into a message. Opaque pictures use JPEG
at qualities 90, 80, 68, 54 and 40 until the file fits. Pictures with
transparency use lossless WebP, and what cannot be seen in them goes out black. If necessary the worker reduces both
sides to three quarters and tries again. Neither encoder receives the
original file name, camera, date or location.

**Chat & privacy** defaults to **Ask**. The first impression is a blurred
grid of twelve colours. **Show** fetches this picture. The line under the
last picture that waits allows future pictures from this contact; that
choice ends when the friendship does. **Automatic** fetches visible
pictures. **Never** leaves their words. A received file is decoded only
if it is one of the two kinds the client itself sends: JPEG, or lossless
WebP. A file that fails for now offers another try.

Press a picture and it has the whole window. The wheel, two fingers and a
double click bring it nearer about the pointer, a drag carries it, and
the arrows go to the next picture of the conversation that was opened.
A press beside it closes it. Saving writes a new PNG in Downloads with a
name chosen here. Copying puts a PNG on the desktop clipboard. Both
actions are explicit.

The sender can withdraw the stored file for everyone. This stops further
downloads. It cannot take back copies already opened or saved. The recipient can send a note about the delivery, from the picture or from the line's own menu, also without having opened the file. The report uses the local
inbox sequence, file ID and access secret. The question about including
the decrypted picture starts at **No**. Only **Yes** adds the length and
digest to the report and sends the opened file with the returned report
ID. Failure of that second step leaves the report in place.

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

The input worker mixes channels to mono and converts the device rate
to 24,000 samples a second. Recording ends after two minutes at the latest.
The microphone closes before review. Listen to the recording, cancel it
or send it through the same file service as a picture.

A recording is fetched when you first play it, and playback starts only on a press. Press a point on the loudness line
to play from there. Change between 1×, 1.5× and 2× with the speed
button. Starting a second message stops the first. A dot marks a
received message until playback begins in this session. **Chat & privacy**
has a separate volume for voice messages. The line's menu opens the same withdrawal and report actions as a picture's.

## File format

The existing sealed message contains the translated word in brackets
and an optional caption in `text`. Its `attachment` has `kind` equal to
`media`, a UUIDv7 `id` in network order, `key`, `secret`, `len`, `sha256`
and a `description`. Byte strings are JSON arrays. The description holds
`what`, `width`, `height`, `ms` and `preview`. A `picture` has zero duration
and 4 × 3 RGB triples in row order (36 bytes). A `voice` has zero width
and height, its duration rounded up to whole milliseconds and 48 peaks.
Each peak is the maximum absolute sample in that part of the recording
divided by 128, rounded down and capped at 255. The preview budget is 64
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
the Central kind byte (1 for pictures, 2 for voice) and the original 32-bit length.
The digest in the message is SHA-256 of the unpadded encoded file.

| Test input | Expected result |
| --- | --- |
| Key bytes 00 through 1f, access bytes 20 through 3f, prefix 40 through 52, picture bytes 61 62 63 | Associated data `010100000003`, nonce suffix `0000000001` |
| Same input | Sealed length 65,571, SHA-256 `3f8d1162f3ed951b65b2c9cca450ff8fd49df714b92282f9e484b340466885e9` |
| Plain lengths 65,536 and 65,537 | Sealed lengths 65,571 and 131,123 |
| Plain length 2,031,616 (31 segments) | Sealed length 2,032,131 |
| One more byte | Refused before sealing |

The smallest sealed file exceeds Central's 1,024-byte minimum. The
largest fits in 2 MiB. The upload prefix is Central's 69-byte
`chat_media::Upload` announcement with the sealed length, SHA-256 of
the sealed bytes and SHA-256 of the access secret. A download posts the
16-byte ID and 32-byte secret in its body. Both routes use the native
session and Central's protocol header. Neither follows redirects.

### Voice format and vector

The unsealed file starts with the four ASCII bytes `BVCM`, version byte
1 and a little-endian 32-bit sample count from 1 to 2,880,000. Samples
are signed 16-bit mono at 24 kHz. Each block contains 481 samples except
the last, which may be shorter. The first sample is the little-endian
predictor, followed by an IMA ADPCM step index from 0 to 88 and a zero
reserved byte. The remaining samples are standard four-bit IMA ADPCM
codes, low nibble first. A spare high nibble is zero. The first index is
zero and the encoder carries the final index into the next header.
Each full block is 244 bytes and can be decoded independently.

For PCM `0, 1, 1, 0, 0` the complete file in hexadecimal is
`42 56 43 4d 01 05 00 00 00 00 00 00 00 01 09`. Decoding gives
the same five samples and a declared duration of 1 ms.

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
file in this session. Closing the sheet cancels outstanding preparation
or sending. Sign-out and shutdown cancel the file work and discard its
results.

The account history keeps the encrypted message. A session keeps sealed
file bytes with its chat lines in memory. Active pictures use transient
display textures. Together with their CPU copies and decoded voice samples they count towards
200,000,000 bytes, oldest first. Dropping the history or signing out
releases them. No automatic export or plaintext file cache is made.
Central normally keeps a sealed file for 30 days.

## Checks before display

A worker checks the exact response length, every tag, padding, plaintext
length and digest before any decoder. It checks the header against the
declared dimensions before allocating pixels, sets decoder limits (2,048
per side and 32 MiB for received pictures) and checks the output again.
Only single JPEG or static WebP pictures are accepted. A failed line
gets an explanation and no automatic second decode.

| Input | Check |
| --- | --- |
| Truncation or trailing bytes | Exact stream size and end of input |
| Swapped segments or changed byte | Counter and authentication tag |
| Incorrect final flag | Final nonce derived from the declared length |
| Correct size but changed digest | SHA-256 before decoding |
| Highly compressed picture with excessive dimensions | Pixel and allocation limits before decoding |
| Different declared dimensions | Header and output must agree with the message |
| Oversized voice sample count or different duration | Refuse before allocating samples, including when the byte count disagrees |
| Damaged voice block | Check step index, reserved byte and final nibble. A predictor never depends on earlier decoded blocks |
| Another file's ID with this access secret | Unavailable, never accepted on length alone |

## Offline scenes

After **Play offline** in a development client, send
`{"chat_media":"picture"}` to `POST /seed`. Other values are `blurred`,
`sending`, `failed`, `gone`, `broken`, `sheet`, `crop`, `full`, `voice`,
`recording`, `listen` and `refused`. The optional `query` supplies the
caption. The landscape and audio samples are synthetic. These scenes
use no account, file service or microphone.
