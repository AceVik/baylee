# Sonnenhain campaign recordings

Created in collaboration with [ElevenLabs](https://elevenlabs.io) on 14 December 2026.
Each file came from one text-only generation. The original prompts used
no reference audio, third-party characters, artist names, player data or
private account information. These are local game assets.

## Spoken performances

The [story pack](../../../../crates/baylee-world-engine/content/sonnenhain.json)
contains the words under each quest's `description` and Tavi's `dialogue`.
The [cast register](README.md#dialogue) lists the voice IDs. Each role
retains the voice of its original greeting. One German and one English
`eleven_v4` take per row were reviewed by ear. The first direction opens
the performance. The second follows the named sentence, in either language.

| Step | File stem | Speaker | Opening | Change |
| --- | --- | --- | --- | --- |
| 1 | bridge | Mira | worried | quietly after the first sentence |
| 2 | spark | Juna | urgent | determined after the first sentence |
| 3 | dew | Mira | delighted | concerned after the first sentence |
| 4 | ember | Fen | mischievous | excited after the second sentence |
| 5 | stroke | Sol | warmly | curious after the first sentence |
| 6 | light | Arel | wistful | hopeful after the first sentence |
| 7 | sail | Mira | relieved | intrigued after the first sentence |
| 8 | notes | Nela | excited | playful after the first sentence |
| 9 | verse | Bork | nostalgic | curious after the first sentence |
| 10 | pillars | Sela | hushed | urgent after the first sentence |
| 11 | slice | Jori | sheepishly | relieved after the first sentence |
| 12 | four | Ida | uneasy | worried after the second sentence |
| 13 | forge | Oda | anxious | firmly after the first sentence |
| 14 | voice | Pim | frantic | urgent after the first sentence |
| 15 | echo | Veitlin | determined | hopeful after the first sentence |
| Introduction | tavi | Tavi | playful | warmly after the first sentence |

Each tag used square brackets. The [usual voice edit](README.md#dialogue)
levels the takes to a target of −17 LUFS and adds 80 ms before and 100 ms
after the speech. Quest recordings have the prefix `quest-`. The
[transcripts](../../../../crates/baylee-client/src/world/audio/offers.rs)
tie each file to the words a player sees. Changing a description or
speaker cue silences that recording until its replacement is available.
The old Tavi cue retired with the old equipment advice.

## Regional music

Each instrumental track uses `eleven_music_v2` with a 64-second duration.
The player overlaps the last 3.5 seconds of the 60-second cut with its
opening. Each Ogg Opus file decodes to 2,880,000 stereo frames at 48 kHz.

* **Whisperwood** — Instrumental original dark fantasy RPG exploration underscore for a blue-green forest. Sixty-four seconds. Deep warm low strings sustain D and A, a delicate fingerpicked archlute answers a solitary wistful low whistle, with distant dulcimer and breathing violas. A measured 74 bpm lilting 6/8 walk, gentle organic swells, traces of danger in shadows, a hopeful D dorian tune. Intimate natural chamber recording. Restrained dynamic range under spoken dialogue. Begin and return to the same arpeggiated flute-free ostinato for seamless looping. No vocals, no percussion hits, no modern electronics, no big ending.
* **Echo Vault** — Instrumental original dark fantasy RPG exploration underscore inside an ancient subterranean bell foundry. Sixty-four seconds. One soft deep resonant bronze bell over high bowed glass harmonics. Brooding bass viol and viola da gamba in A minor, sparse plucked theorbo, hollow frame drum pulse at 62 bpm, an eerie rising phrase carried by a bass clarinet. Vast cold reverberation, subtle dread. Delicate evolving background under dialogue, quiet dynamics. Begin and return to the same sustained low drone for seamless looping. No vocals, brass, loud strikes, trailer crescendos or modern synths.

```sh
ffmpeg -i source.mp3 -af 'atrim=duration=60,asetpts=PTS-STARTPTS,loudnorm=I=-20:LRA=8:TP=-6,aresample=48000,atrim=end_sample=2880000,afade=t=in:d=0.008,afade=t=out:st=59.9:d=0.1' -ac 2 -ar 48000 -c:a libopus -b:a 128k -application audio -frame_duration 20 -map_metadata -1 track.opus
```

## Environmental recordings

`eleven_text_to_sound_v2` ran with looping enabled and prompt influence
0.48. The market, woods and vault sources run for 21 seconds each.
The fountain and fire run for 11 seconds. The edit below folds the
opening second into the last with an equal-power crossfade, leaving
20 or 10 seconds of mono PCM at 24 kHz. Audibility follows the hero's
distance from the market, fountain, canal, braziers and wall sconces.

* **Market** — Natural sound ambience, quiet lantern-lit medieval village market square at twilight. A warm, lively crowd murmurs far away, no distinct language or intelligible speech, slight shuffling and occasional tiny ceramic clink. Open air, constant low level, absolutely no music.
* **Forest** — Immersive pristine ancient woodland atmosphere. Soft, layered wind stirring high pine branches, faint rustling fern leaves, very sparse distant little forest bird whistles. Still mysterious twilight. Pure field recording, no music, no people, no dramatic events.
* **Vault** — Vast ancient underground stone chamber, atmospheric field recording. A steady faint airy draft blowing through cool hollow corridors, rare irregular water droplets at different distances with a very long natural reverb, haunting stillness. No music, no melody, no voices.
* **Water** — Small courtyard fountain spilling sparkling freshwater into a round stone basin, fluid splashing and gentle bubbling ripples, constant natural atmosphere. Crisp close recording outdoors. No wind, no music or people.
* **Fire** — Close field recording of a small fire in an iron fire bowl. Warm low flames breathing softly, occasional light crackles of dry kindling, a continuous flickering bed. No wind, music, voices or sharp pops.

```sh
ffmpeg -i source.mp3 -af 'aformat=channel_layouts=mono,highpass=f=60,loudnorm=I=-20:LRA=8:TP=-5,aresample=24000,asplit=2[head][tail];[head]atrim=end_sample=24000,asetpts=PTS-STARTPTS[a];[tail]atrim=start_sample=24000,asetpts=PTS-STARTPTS[b];[b][a]acrossfade=ns=24000:c1=qsin:c2=qsin' -ac 1 -ar 24000 -c:a pcm_s16le -map_metadata -1 effect.wav
```

## Source records

Hashes identify the original MP3s before the edits above.

| Embedded file | Generation | MP3 SHA-256 |
| --- | --- | --- |
| `tavi-de.wav` | `BsizkbfNaU1x57QU0F98` | `1d1f88dfb43121318bd04cfc3501ba99d45bf6c89a6b8d173950ab2822d60fec` |
| `tavi-en.wav` | `iXkEoFIIWnG8W5yZauRC` | `2ad4ed261fa2e301e32f16d8cbf7518040b3233c95d7285ed6e9b9b84b333c4c` |
| `quest-bridge-de.wav` | `PBTcbmJ2w1J61VEms4D1` | `141067ec05c19133b1c191f893b85b103072b6baeb42954a9fad5112b968a6ef` |
| `quest-bridge-en.wav` | `phHg5u7qHaH9sYzPZRKn` | `18955bc6169c5f5d610fb363334df8b84335ddbfdd0fbcefc2d8cda60743f46c` |
| `quest-spark-de.wav` | `XzZgaLuwmAFNvcatoERZ` | `7f2ebeef6aa11743bf3d7ff0590510acc1c0aeef1223d4d2f6d30134be414b63` |
| `quest-spark-en.wav` | `uqtMj4Ewh5xhmDBhQPS7` | `83a5d9447a2a73783f16b16b752a9acd2e97f5553a35b7f577967ede3e2794c1` |
| `quest-dew-de.wav` | `l5q7OxCErUgv4xACJWgg` | `ac36128f4e24800b2c90546e58b4e715aeb49efbcafd0087cf8ea46a0861b7db` |
| `quest-dew-en.wav` | `anU43cBIqkwKATrXyw2q` | `799777dd68ee229f866e254b33426177583c777e494ca2c44a7127aad14ae136` |
| `quest-ember-de.wav` | `4X6eJOqHF4ZwFDHY09Yr` | `e1700b315af6a11ef001a2b5fddd6242de036d1d4c1f579917e4e2736006241c` |
| `quest-ember-en.wav` | `0iheRjEnagVU5dx56gtp` | `85458b55b2f2975ec066eefe3ee0da4fa612b5b452628ebc70e05c1e136d7327` |
| `quest-stroke-de.wav` | `qc0HLH7fvJQF7iKQf7od` | `b10a22c93efaa0d2d88d50729d3318a33e7dfe769da91c87811200503f4e91be` |
| `quest-stroke-en.wav` | `P7qRZeXUUKaEB54WCpme` | `b0b31f7157c9c6681fff2c3fa472d162c41be03417a7b67ea6fbfbe3029c57e6` |
| `quest-light-de.wav` | `raXp5KO8awXa5NuDNkeQ` | `b96badf7c8d8d3385b8f8a03d1941b3e4b3cffaaa83958345e5971c5d1fb079b` |
| `quest-light-en.wav` | `vX7xhdPnuthCRlhkoCaS` | `90e4ca4159daf50e8e891dbe1b9756440347bcec0728b1ca92b01c8cdcfe8d81` |
| `quest-sail-de.wav` | `u6HC5BNfKtMTZbi2rsWA` | `930c428cdc2af95b324ecad67b58cc915f54cca070b91d2f8eeef6620f942c23` |
| `quest-sail-en.wav` | `2PiRnzQ3J80rlznwlGcu` | `e906eb6c144d7fbae0c95de78211bbda439f039cac10c12e66284b1e344e06ab` |
| `quest-notes-de.wav` | `O0GVRDsZ9QYJ3n4zpxbV` | `137666616deb8b13ecd9d99d6368925d76307b8e16c7121348a267dead16c854` |
| `quest-notes-en.wav` | `3543KVqb8rSO4WgZlaOg` | `f09b0eacec5fabf98ba155b2fd94149565fc2ae196978ff270fb107d2cde4bbb` |
| `quest-verse-de.wav` | `i8AHsjtuMTHzmSvAST4Y` | `c5525a819a3e4c01ca6d113ffc834705390d62c63b5049869e614d98ec016d4d` |
| `quest-verse-en.wav` | `vtJItDo5k3xkkyiORuHp` | `d9024f0484dbb0984173fabefa0695211594dacccf742c4dcebd364238c499d7` |
| `quest-pillars-de.wav` | `paWnYYGmaessylLbTEZj` | `c2709d83a1f6285ee8e2ee418e54c7c3d09498e4f47776b410c0b9e14c145947` |
| `quest-pillars-en.wav` | `OHeiHLwBO1ROngJCoCrt` | `9498d9f21d0c70d83889a9f19ee5cfddeeea6de67f2fa9a38db306f437762ae6` |
| `quest-slice-de.wav` | `jvmv9rJ1hddgfogmBSIE` | `c2cbbf32762bc6ffe1d4ab1cfba04f3c0ca48d08e200b521ea2a1f033d07ec6a` |
| `quest-slice-en.wav` | `mfLa18B2Ryyrx4VoX3dO` | `4a4b978b8686f90f01ba645d0310c987d45e4a4df2a099028d6b61e68bdd1068` |
| `quest-four-de.wav` | `rQQQkL4ATpqZ0boIW7gp` | `c0fbe6836338ed57a62ba25ed4127ad9436f09224f29bbb6146e1993df67ea97` |
| `quest-four-en.wav` | `ojAmPUDnUPXJCZ3xLmt1` | `e27b0d387112a928a8f49269901f5b040333dfcb1022f7b8336bfee91eb8bcba` |
| `quest-forge-de.wav` | `yMC8BtHpe3Mex3JAqFVq` | `f498e9a8a0488f3969a6f3a22012f728428fba24f9c5d68f05f4f899db66203d` |
| `quest-forge-en.wav` | `2dnMMiqYqNB2d8IlgV6B` | `6ba793cef47df98870337d9ece6a25a55561c9d7fc90f27b9a936a1d63884381` |
| `quest-voice-de.wav` | `chgQUNkYBFzbsmZR8j5m` | `712d5abfc8c9995c8df960ef9704edf30a4ea38c430885307998d6bdbd95d615` |
| `quest-voice-en.wav` | `RuCZVQMvnIvoeR2d96tB` | `29e9545b0397f927ef094878a7a72d99aec8737e65d846087f9c896f128dea16` |
| `quest-echo-de.wav` | `NCtB9o7vidnhG1RLCzOr` | `44f112c43106e29e4d5cebf2b442b2423efa8dd3e7d04fb5c8f0f4d57b7d9df6` |
| `quest-echo-en.wav` | `9AXaZRClZsONxtC0ts4m` | `c5d5689e367774be333c0cffad87a6fa322c3ecb82b884c9d0b0cc6dca50aa66` |
| `whisperwood.opus` | `4LOKFK3RkZdlgGEAlzqZ` | `9375b7dfaaec3e87ad5dd02b1aeb627f940aba9b94a9bf51ddd4b05114f992b9` |
| `vault.opus` | `OFaoAP5LB0FIb2Lu55Mq` | `60679effcbba55583f53090d2d881642fa634976e6888db26a5518c228e0bf74` |
| `amb-market.wav` | `6mMWRGNqvcMvRmye7iFZ` | `f6c953b8cf13a378fa84486f7ffaa5889ebf282ed4fbe2a14e6b37001b65a5f0` |
| `amb-forest.wav` | `ZUBe5cAbniIs1yiUE04g` | `0e6dbdcfcb04ece83786e7c4c9868d3c56a070496620154142ecf5eae4c89720` |
| `amb-vault.wav` | `9dLynp4cT9IslqIrmNJl` | `451bfa4858bd927db54ef023946b6c3e80376ff2f1a56e165ee00f9f83c007bb` |
| `amb-water.wav` | `4xTL3R8gZvpHH12OEjqJ` | `d8d4256a0bda6e17cae5be03d0f94bbb3a789480af8edbdca85644841cda0b1a` |
| `amb-fire.wav` | `I9XbAPQUeWJmz9G7eb8f` | `9d28d8f3d9df6bc709d012cc8d2606ebb9cff7a06b2a84e6d5efb7eb4b427a0a` |

## Use in Baylee

Keep these recordings with the non-commercial game and the attribution
in [NOTICE](../../../../NOTICE). The software licence grants no separate
rights to the recordings. Keep them out of training data and music libraries.
The [EEA terms](https://elevenlabs.io/terms-of-use-eu) §4,
[Voice Library Addendum](https://elevenlabs.io/vlaeu),
[Prohibited Use Policy](https://elevenlabs.io/use-policy) and
[Music Terms](https://elevenlabs.io/music-terms) §4 and Exhibit A
govern use. Reassess the plan, game classification and distribution rights
before any commercial release. See the [asset review](../../../../docs/legal.md).
