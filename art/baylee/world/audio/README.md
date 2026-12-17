# Sonnenhain audio

Created in collaboration with [ElevenLabs](https://elevenlabs.io).
These recordings were made for Baylee on 13 and 14 December 2026 from original
text prompts. No reference recording, artist imitation, third-party music
or Wizards media went into the prompts. The game embeds the edited audio.
There is no service call or voice model on the player's machine.

The [campaign recordings](campaign.md) add two regional scores, five
environmental loops and 15 bilingual quest offers. That register also
documents Tavi's revised introduction.
The [regional music register](highlands.md) covers the nine additional
instrumental scores created on 17 December for the expanded world.

## Town music

`sonnenhain.opus` is the Adventure scene of the existing Saga score.
The same player crossfades from the lobby and hands off to the table.
The loop starts its head under the last 3.5 seconds of the tail.
Synthesised themes use their lobby movement, as they do for the Tower.

Higgsfield ran `elevenlabs_music_v2` once with instrumental mode enabled
and a duration of 64 seconds. Job `304f4e9c-fb3b-4322-b362-d1bfd3bfaf10`
returned an MP3 with SHA-256
`c7bad34f94d17ba68da6ada532cce86201aaeb82a2fb64d41fbeeaeeeed9dca7`.
The brief asked for the sound of coming home to a lantern-lit town with
limestone bridges and rooftop gardens. A fingerpicked lute figure and
low cello fifth open the piece. The strings broaden the tune and leave
space for conversation.

The edit trims the opening silence and shortens the final release.
FFmpeg 9.1 produced 2,880,000 playable stereo frames.

```sh
ffmpeg -i original.mp3 -af 'atrim=start=0.18:duration=60,asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=0.01,afade=t=out:st=59.9:d=0.1' -ac 2 -ar 48000 -c:a libopus -b:a 128k -application audio -frame_duration 20 -map_metadata -1 sonnenhain.opus
```

## Dialogue

The [world content](../../../../crates/baylee-world-engine/content/sonnenhain.json)
contains the spoken text. An approved conversation selects a cue and the
client resolves the language locally. Missing cues leave the text available.
If a line changes, give it a new cue so older clients stay silent for it.
The [speech masters](../../../../crates/baylee-client/assets/world/audio)
follow the account's sound preference and the device's interface channel.
The music switch is independent.

All 30 speakers have one greeting in each language. Each recording
is a single ElevenLabs `eleven_v4` take. The German and English performances
for one role use the same voice and direction.

The original ten speakers use professional library voices.

| Speaker | Library voice | Voice ID | Direction |
| --- | --- | --- | --- |
| Mira | Kerstin | `P2ygBICzuOljdRNfs7RT` | Warm, then concerned |
| Juna | Trixi | `Igbv47LyIpSi4uRxWzlV` | Urgent, then determined |
| Fen | Rupert | `ePq0nhpHQHo8zKNrjiFX` | Playful |
| Sol | Auré Lia | `KSCfwwaXLQsqVymGuS2M` | Warm |
| Arel | Cornelius | `2baru8J0e15nxuG3bzXy` | Wistful |
| Lio | Andy | `hiRIE2rUsBxDiYaYgOk2` | Cheerful |
| Shadow scout | Marek | `VatflTWtrbEh3nBzvwpy` | Taunting |
| Thorn keeper | Lola | `KzAyD2tTf9r77ytc2bYC` | Stern |
| Lord of ash | Elderbark | `2HmIg4yvRgcH2ZDgiwGz` | Ominous |
| Neri | Rika Sturm | `Jpm0FNvrnzdW3k4rnWVH` | Concerned |

The nine speakers in the paper boat story, the seven in the bell
foundry and the four additional townsfolk and travellers use ElevenLabs
voices listed as `premade`. The words in brackets
preceded each text in both languages. Jori’s German prompt split “leidtut”
into two words. All 40 takes were reviewed by ear before inclusion.

| Speaker | Premade voice | Voice ID | Direction |
| --- | --- | --- | --- |
| Nela | Laura | `FGY2WhTYpPnrIDTdsKH5` | `[excited]` |
| Bork | George | `JBFqnCBsd6RMkjVDRZzb` | `[wistful]` |
| Jan | Roger | `CwhRBWXzGAHq8TQ4Fs17` | `[amused]` |
| Tavi | River | `SAz9YHcvj6GT2YYXdXww` | `[playful]`, then `[warmly]` |
| Ida | Sarah | `EXAVITQu4vr4xnSDxMaL` | `[warmly]` |
| Sela | Bella | `hpp4J3VqNfWAUOO0d1Us` | `[quietly]` |
| Jori | Charlie | `IKne3meq5aSn9XLyUdCD` | `[relieved]` |
| Kuno | Callum | `N2lVS1w4EtoT3dr4eOWO` | `[playfully]` |
| Moss runner | Harry | `SOYHLrjzK2X1ezoPC6cr` | `[taunting]` |
| Oda | Matilda | `XrExE9yKIg1WjnnlVkGX` | `[concerned]` |
| Soot Warden | Will | `bIHbv24MWmeRgasZH58o` | `[challenging]` |
| Glass Caller | Lily | `pFZP5JQG7iQjIQuC4Bku` | `[tense]` |
| Cantor of the Deep | Chris | `iP95p4xoKVk53GoZ742B` | `[solemn]` |
| The Bellkeeper | Eric | `cjVigY5qzO86Huf0OWal` | `[menacing]` |
| Pim | Liam | `TX3LPaxmHKxFdv7VOQHJ` | `[worried]` |
| Veitlin | Alice | `Xb7hH8MSUJpSbSDYk0k2` | `[determined]` |
| Varo | Adam | `pNInz6obpgDQGcFmaJgB` | `[gravely]` |
| Niss | Jessica | `cgSgspJ2msm6clMCkdW9` | `[delighted]` |
| Brum | Brian | `nPczCjzI2devNBz1zQrb` | `[sheepishly]` |
| Jasp | Daniel | `onwK4e9ZLuTAKqWW03F9` | `[hushed]` |

Source identifiers and checksums identify the original takes without
publishing links to private generation history.

| Cue | File | Generation | MP3 SHA-256 |
| --- | --- | --- | --- |
| `mira.welcome` | `mira-de.wav` | `8AMPR2wGOKNPLuQQxj7V` | `ee89a89e9573ba13f74756d538bc37340f600dbc6d76b94683d8f29c4504701e` |
| `mira.welcome` | `mira-en.wav` | `tR1D0cZ4xIraJdBDMlv6` | `1a2354ac018cfe6b4ef91bc491405dfc8902a9334fb55b6969ddad5ef42b17bb` |
| `juna.bridge` | `juna-de.wav` | `ikuMDtg0fNr5Pln1AGKr` | `44ae4285e26f1ffe9d9466432fb51f8ab1a926b12e88574f36ed51a44c401561` |
| `juna.bridge` | `juna-en.wav` | `arMNWrA49jXPustghK0o` | `4dde6fb357797b69651fdf80e1218b2f7056d282ac93ca8bc0a85951d8002e26` |
| `fen.dew` | `fen-de.wav` | `ylN4j3zPwwsjFGHuHA5v` | `fafd8ee35e503f8f6def6c8bd7548630da3c2a6dd2846187fbd1a2078ce11f8a` |
| `fen.dew` | `fen-en.wav` | `XhgAVGeKQhqc2p8oEehk` | `25e818a33e9a9691d7261a3adcaaef7da444413589cc7c22a04a8b87829c63b0` |
| `sol.charms` | `sol-de.wav` | `be5WD860Q2w7osWWG6gk` | `2f5ab9554dd10150dadca5e0d8258cc06a538ba3b5108604884b9d14855d1269` |
| `sol.charms` | `sol-en.wav` | `0Fo5GEXr4zeOIFaB3Rxc` | `bf81fb45e5e488546585cae4e3534f9b218959f9eb53a18bbed5116c8dd47c4c` |
| `arel.bells` | `arel-de.wav` | `H11ezCGZxiZH9tmZ1glv` | `de2321ba2204b1064512bf305cd34ffb370cedac967fb2052ecf611f829a4a02` |
| `arel.bells` | `arel-en.wav` | `jb2vABdcPggqI59K689u` | `66a35d18e104daf84dcf3e810eb4b671b063fa6071be417f4a631215fa21b369` |
| `lio.stalls` | `lio-de.wav` | `ayuYyeqnWAYwGRK5pC4H` | `1f2c87b5e7fd6f1b41aa277f9246fd04803e6fd4ddd052f9e5aba38941ca0ee2` |
| `lio.stalls` | `lio-en.wav` | `8PIeQMIdTGyr5iKqsvou` | `14212229bbea0977f977fdb6751c1e14eee01b51887210b08f3319c07c22ac46` |
| `scout.challenge` | `scout-de.wav` | `dM6R6A2KgmCSHvEF3cuK` | `d61bce84f6ca21fa801bf8ae63b0a02e434e9e515bed218fb6f4075c5b09aeaa` |
| `scout.challenge` | `scout-en.wav` | `bw0QFsnhynXqGD1HX1xg` | `4483728201431395a0117a29709cba9b04677a776df32f077ec6a3bbc0e1fdf8` |
| `thorn.paths` | `thorn-de.wav` | `OrwDDLDF9NkjhotqPUOz` | `2347b06c1cddf1661307e23c8bb3332c09ec03e4c0edce21fbdc5a6baba48988` |
| `thorn.paths` | `thorn-en.wav` | `ipx6y0eCyobjJaTEF3VE` | `7d8293408639371350fb009333e08dee64827d055c660c88569794b45b6d1136` |
| `ash.ember` | `ash-de.wav` | `guBQRvvgOEMogtTdF54N` | `e71adbca7f3838c6e7adf52c054d4a6e5885d48dced61af5708923391962158e` |
| `ash.ember` | `ash-en.wav` | `Dr0xdiYpic1LTNPxCOoh` | `c7a7427d833b22c4f41a1739a38be770df4c84af323cec9fe5ba1579dbc912d7` |
| `neri.clearing` | `neri-de.wav` | `gpcd2fupjzRb8hmyXCnb` | `59220a50f408586d03143a7d1f3f882e622c08c6a9528c41ef3840849833ec8f` |
| `neri.clearing` | `neri-en.wav` | `U9XvCRZjGfP0nhqdp939` | `b0f3fd79b29533c41d52e259f264632a6e11c5cc65b3e00343d1f8d31c52dd58` |
| `nela.sail` | `nela-de.wav` | `H3Xz2WCGYVO68msB4Feg` | `86b1f53e1af87505e3037ba9e620c1cc2c3c80f1d6fdcf1a84f6194cb1b6b19c` |
| `nela.sail` | `nela-en.wav` | `TdrkxhpqqHUh20oEgzkz` | `1b95c06face4406d3de937fb649a5a363a9683f5040b9e76ea0bd858291772fd` |
| `bork.verse` | `bork-de.wav` | `jgPkFOVvYggaEzoeNVv1` | `961a7e91349fe50a8aca3e8012afc5df414c3a08966371c5a4f0815ba835a55f` |
| `bork.verse` | `bork-en.wav` | `FEoyuQ0GMBrPKGPZHFf2` | `602b73e47321171070c6b9c3bd060d17d7e18e1fec38e15931ed7467033d01f6` |
| `jan.boots` | `jan-de.wav` | `8PaYXwelKkJCwdEKFGfr` | `d563a98b711d5a219702d7f378d4cae550c496c8d09e568023ef21b8bdd0dd3b` |
| `jan.boots` | `jan-en.wav` | `yYgfPYkSvyodkthm4nm8` | `02538fd5052636aa49a65415d784a1ac98910bda5d799a30ec5a36a4e95b4b93` |
| `tavi.boots` | `tavi-de.wav` | `BsizkbfNaU1x57QU0F98` | `1d1f88dfb43121318bd04cfc3501ba99d45bf6c89a6b8d173950ab2822d60fec` |
| `tavi.boots` | `tavi-en.wav` | `iXkEoFIIWnG8W5yZauRC` | `2ad4ed261fa2e301e32f16d8cbf7518040b3233c95d7285ed6e9b9b84b333c4c` |
| `ida.cake` | `ida-de.wav` | `DkI5Y1Vn70E6BCHMIGf9` | `ecf340423f8902e76db3e6f0b29c9c13e424db7f3085b37533e44da1f84d206b` |
| `ida.cake` | `ida-en.wav` | `hFAYW7ka0Efx7f3CanOs` | `312b4ed8bfd9f75d02d973216857fdac12ed90af683f4ce8138a63d4e586bcf1` |
| `sela.whistle` | `sela-de.wav` | `Ndovq5a5u10fPwusEdOn` | `f4a2385bd8b176cb3f53814e2ff60a5b6e41dfa008914355e779fce89cc2fa0c` |
| `sela.whistle` | `sela-en.wav` | `oLrEIUXr7CtYpaIbANy3` | `22d09928d264f1b4637a4c212fbb80b1180d3164a6739243e678e9b367764cea` |
| `jori.home` | `jori-de.wav` | `YRvU0zBPkI8OU5rL1L6Q` | `e230d2b007f436672fe9630f2a3e8eb85a017ac68946758a9fb87960c0e844d0` |
| `jori.home` | `jori-en.wav` | `LknyXXThyLB8uhLL0Ypv` | `e56ec7b3aa387f4adaa35c26a62b4be379e9eac0e018a63af1d7c8646767523b` |
| `kuno.charm` | `kuno-de.wav` | `Z3swb6iE2lEtmEa5eOsP` | `82326d765412271407b9757713c664823bc15eaa8650d2ff2f5f5dac70c7654c` |
| `kuno.charm` | `kuno-en.wav` | `lLpzUX41RMTH0nti2V2t` | `513a06298f1c04e77d31b22ff5f6d0d43061fe7c435e50c88d31ce7313fe33ff` |
| `echo.moss` | `echo-de.wav` | `tBDFunfESjJDRlogu1QK` | `9e140d66dd9b0c4deb0af8f3eba381837f00b81c7c363548ca5084460f88e9dc` |
| `echo.moss` | `echo-en.wav` | `w5nWBWaSuOgzoBOxam0W` | `68480e35a1f61869a8fafd0e1e03b81d8a604c6e875f3e1545b060dd728cc961` |
| `oda.foundry` | `oda-de.wav` | `XdhiBzwvt42uIqpbnPcT` | `4a43c1529fc872cb9925d64e367fc354b56938893c43fb9d11223848de4845a4` |
| `oda.foundry` | `oda-en.wav` | `57FSitBqSJqmBHQXDu91` | `760299e6ce1e349afdb69bce4df45acb1fad7661756fa398a0a38709a5ce2a41` |
| `soot.forge` | `soot-de.wav` | `oNuScRVlppdCDUuwlbpT` | `4035b7e3bf351b9cd16cacff5a55cc99d6fe4e1145847d1da8568ddffe445600` |
| `soot.forge` | `soot-en.wav` | `hiJM5kahjtjbyJOKbH25` | `a074871f464010d49e0bf78316e2f8606f3215bc34d27bd85154257521a776d4` |
| `glass.crack` | `glass-de.wav` | `zGsQADZY6apw6KyreSzp` | `14baa006685df7a2dca05ee7f99ee58bd3f64c5d01a9fd00bd77cddc25b34970` |
| `glass.crack` | `glass-en.wav` | `Jthvq1W3GTVn5yOjmYV0` | `497a8afa96e30928ccc2b18e97111d453c4ffe455227374d039aa3e6df8286d3` |
| `cantor.choir` | `cantor-de.wav` | `ZGB5nth1xky22gLekbLJ` | `088196c12485bc80849b5c3ab0b4c57e7d8e6acedc129430e26981b5657e0f0e` |
| `cantor.choir` | `cantor-en.wav` | `xiyi5heSPSu0zGI1uJJF` | `80605e9154a6f0de5834bb462a43ab8d445ad1a82ee1771c12f10a0afff4233d` |
| `bell.fourth` | `bell-de.wav` | `jk29yrIVzkYdwEttZhxX` | `bb28ee3ee138ee4c757e87fe5f9fcdadafdded7d63fe036d742d6ff9949ad268` |
| `bell.fourth` | `bell-en.wav` | `qwOsamiQKKDP1ak3ltjh` | `58f2a118bc48391dad5f9385f36d0b6b89e615385b5fe0694d2e4199abe5cd9d` |
| `pim.sail` | `pim-de.wav` | `lN92Ul1xmvYKS8qnRFkq` | `99eed8831d2a0c99c01f5d7568c9e57cad6dea92a88fbf6c2bddc6c5207e8f15` |
| `pim.sail` | `pim-en.wav` | `A3ZxYSlctytSxVVwrAxh` | `7791a4db15b99feaf11ea51eb5f2a5eefbaeaee0516c43abb85223a3f0d0d30b` |
| `veitlin.hall` | `veitlin-de.wav` | `ZfaCGnW6tnvwDdROIOqU` | `4be160eab898830e5a12f6125a29c6b12431bc3b15bb18a09a106a29de0eed03` |
| `veitlin.hall` | `veitlin-en.wav` | `et3gVlnEf1JrxlhmaHMG` | `8005c2e441e12d087e141217a0e713eb48d458b1d99ae0b4cfa363a8b77496ef` |
| `varo.stone` | `varo-de.wav` | `0uASRFXOtPXn9pnx3zpf` | `abe5100c8c48af9c53709083a3e79a3559e38f7f6bf1d61873f9b3375d4d560a` |
| `varo.stone` | `varo-en.wav` | `0mIXVXg8Z7kDzfHy3otQ` | `9ccc52c2f3c66d457625f8d47cf136fc39f78fb6516e8479d7f21583f7a8df3a` |
| `niss.scarf` | `niss-de.wav` | `Maofjwv2eiV2vKHE9MvS` | `40246fb8a88193683b42edf2b7598fb3159cfcfb2f889395d39c6aaaa702b754` |
| `niss.scarf` | `niss-en.wav` | `ocvp4yegMzHeC5OKN9YR` | `49ab49c9f6bba6041174b59538c8c0ee5fb7ceb2584117f0a68870c8dbfcd64a` |
| `brum.bees` | `brum-de.wav` | `flTCsJYTJ61PC9mXJ3nl` | `caa06ebea0d70a60078c7962bbeff42cb343b64a1054483d0612b8820b5d9858` |
| `brum.bees` | `brum-en.wav` | `NRv5aeui9VBbEHypsZ8x` | `97148308e8b78f93c5f072b3ce2aa68b9eb495e67a831f79c19ef6161ee154d7` |
| `jasp.boots` | `jasp-de.wav` | `jSnnQZi4GuZbRi8IsUxF` | `580ba76e34b111ef5b4de2f31b4871a2b19715965e45ba5a5a1087398caa0fdd` |
| `jasp.boots` | `jasp-en.wav` | `AP6Yx04Jaatqtkx9Lsf7` | `44b5e15d31c2e3673188bb7497e1ce7965bcd55df449b0b0ab61fca83f7eec94` |

All takes use the same loudness target and short head and tail padding.

```sh
ffmpeg -i mira-de.mp3 -af 'loudnorm=I=-17:LRA=9:TP=-3,aresample=32000,adelay=80:all=1,apad=pad_dur=0.1' -ar 32000 -ac 1 -c:a pcm_s16le -map_metadata -1 mira-de.wav
```

## Scope of use

The paper boat, bell foundry and four additional greetings use original scripts and stock voices. The
[ElevenLabs EEA terms](https://elevenlabs.io/terms-of-use-eu) §4(a)
permit use of downloadable output outside the service subject to those
terms and the [Prohibited Use Policy](https://elevenlabs.io/use-policy).
Under §12 of that policy, the recordings cannot be offered to others on
more permissive terms. Keep these provider terms with the recordings.
The [Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
asks creators to “respect other people’s IP.” No card data, imagery,
Scryfall access or unofficial notices changed with these lines.

These are game assets for the non-commercial project. No exclusive rights
are claimed. Keep the recordings and derived data out of model training.
Do not offer the score as a music library. Commercial rights vary by plan.
The town music was generated through Higgsfield, whose provider agreement was
not available for review. See the [asset review](../../../../docs/legal.md),
[Higgsfield terms](https://higgsfield.ai/terms-of-use-agreement) §§4.4 and
5.2(iv), [ElevenLabs EEA terms](https://elevenlabs.io/terms-of-use-eu) §4,
[Voice Library Addendum](https://elevenlabs.io/vlaeu) §2 and
[Music Terms](https://elevenlabs.io/music-terms) §4.
