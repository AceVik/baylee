# Legal & Licensing Policy

### LAN party · 23 December 2026

`baylee-party` lets people on one network play without a server (`docs/lan-party.md`).
What passes between their computers is names, decks as rows of text, moves and the
views of the game, which name cards by number. No picture, no card text and no
sleeve or mat goes from one player to another: every client draws what it has or
fetches it itself, as at an online table. Nothing about it is sold or advertised,
and it adds no asset. The guardrails below are met; no new third-party licence
comes in with it (`tokio-rustls` and `socket2`, MIT or Apache-2.0, were in the
tree).

### Starhaven · 17 December 2026

The five districts use original geography, architecture, writing and
[text-prompted map art](../art/baylee/world/starhaven.md). They add no
card art, new image service, third-party game assets or recordings.
The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
review of 16 December remains applicable to the card-table boundary.
The [Higgsfield terms](https://higgsfield.ai/terms-of-use-agreement) §4.4
say “Company does not claim ownership of any of your Inputs or Outputs”
and give no exclusivity guarantee. Keep the output and derived data out
of AI training under §5.2(iv). Website use allowed, owner 18.12.2026: the
Adventure maps, the Tower scenes, the ranked arena and the rank artwork,
the Higgsfield world art included, may be shown on baylee.app (Baylee
Central's `docs/assets-sunlight.md` records which files and how they were
made). The restrictions above travel with them. The Scryfall API and
image documentation were unavailable during this check. Existing image
rules remain in force.

### Adventure worldbuilding · 16 December 2026

Point 4 of the [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
excludes Wizards IP in other games even when free. Its FAQ covers places,
characters, plots and histories. Use original settings, names, stories and
visual designs for Adventure, including generated quests. An independently
designed vampire village is one example. Recreating an existing Magic town
under a new name can still reproduce protected expression. A disclaimer
does not grant a licence. For use beyond the policy, request written
permission via [Wizards support](https://support.wizards.com/).
This review does not clear the separate card-table integration.

### Sonnenhain · 13 December 2026

Adventure extends Baylee's existing non-commercial desktop client and
uses the existing tables and decks under the 2 October owner decision.
The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
limits reuse of Wizards IP in other games. Keep the world, characters,
story, sound and models independent. No Wizards media, new card scripts,
copied maps, commercial game assets or additional card image service are
part of this change. Retain the project's unofficial fan notices.

The second art pass uses the project's own models, original terrain and
map drawings and [text-prompted portraits and equipment](../art/baylee/world/icons/README.md).
The [paper boat dialogue](../art/baylee/world/audio/README.md) uses stock
voices and original writing. Keep the provider restrictions, including
the [ElevenLabs use policy](https://elevenlabs.io/use-policy), with these
recordings. The [nine additional region scores](../art/baylee/world/audio/highlands.md)
use the same Higgsfield and ElevenLabs workflow as the town recording.
The software licence does not grant separate media rights.

The [asset register](../art/baylee/world/README.md) records the inputs and
providers. The review covers [Higgsfield](https://higgsfield.ai/terms-of-use-agreement)
§§4.4 and 5.2(iv), [ElevenLabs EEA terms](https://elevenlabs.io/terms-of-use-eu)
§4, the [Voice Library Addendum](https://elevenlabs.io/vlaeu) §2 and the
[Music Terms](https://elevenlabs.io/music-terms) §4. Use is limited here to
embedded non-commercial game media. For the world's pictures, website
use allowed, owner 18.12.2026 (see Starhaven above). Keep outputs out of
training sets and do not redistribute as a music library. No claim of
exclusivity or blanket rights clearance. The music provider's own
agreement with Higgsfield was unavailable. Recheck account terms and
distribution scope before release.

Private, non-commercial fan project hosted as open source on GitHub.
Not legal advice; for a public/commercial launch consult a Fachanwalt für
Urheber- und Medienrecht.

### CJK interface fonts (12 December 2026)

The client uses subsets of Google Fonts’ [Noto Sans JP](https://github.com/google/fonts/tree/main/ofl/notosansjp),
[KR](https://github.com/google/fonts/tree/main/ofl/notosanskr),
[SC](https://github.com/google/fonts/tree/main/ofl/notosanssc) and
[TC](https://github.com/google/fonts/tree/main/ofl/notosanstc). The four
licences are identical. The [OFL 1.1, clause 2](https://openfontlicense.org/open-font-license-official-text/)
permits bundling “provided that each copy contains the above copyright
notice and this license”. Both travel in
`assets/fonts/licenses/OFL-NotoSansCJK.txt`. The subsets retain the Noto
family names. None uses the [reserved name “Source”](https://github.com/google/fonts/blob/main/ofl/notosansjp/OFL.txt).
[Noto Emoji](https://github.com/google/fonts/tree/main/ofl/notoemoji), one
colour and under the same licence (`OFL-NotoEmoji.txt`), draws the emoji players
write; it is read when the first one is to be drawn.
The fonts cover client text and add no card imagery, logos or game symbols.

### Names in Arabic and Hebrew

The client uses unmodified [DejaVu Sans](https://dejavu-fonts.github.io/)
for Arabic and Hebrew names and messages. The Bitstream Vera and Arev
licences permit redistribution with the copyright, trademark and permission
notices in `assets/fonts/licenses/DejaVu.txt`. The DejaVu changes
are in the public domain. The font supplies no game symbols or artwork.
The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
notice, free access and runtime handling of Scryfall images remain unchanged.

### Previous reviews

Central login review (19 October 2026): the [Wizards Fan Content Policy and
FAQ](https://company.wizards.com/en/legal/fancontentpolicy) was checked for the
new account-first native screen. Its access rule says: "You can’t require
payments, surveys, downloads, subscriptions, or email registration to access
your Fan Content;". The FAQ separately permits sign-in for private group play.
The implementation asks for a username/password, no email or payment, and keeps
offline access available. This is an account-service UI change, with no new
card art, symbols, fonts, music or other third-party assets. Existing asset and
Scryfall requirements below still apply; the API page returned HTTP 403 during
this check, so no claim of newly verified Scryfall wording is made here.

Desktop feedback review (25 October 2026, PRs #395/#396): the
[Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
was checked, including “Tell the Community it’s unofficial.” The retained
headers keep the existing notice and access to About. The changes use existing
licensed icon fonts and procedural surfaces; no third-party assets or corpus
files were added. The Zombie token UUID resolves through Scryfall to the black
2/2 Zombie from tm20, collector number 6. Scryfall’s API documentation returned
HTTP 403 during this review; the existing image terms and recorded decisions
below remain the basis for runtime card images and finishes.

## Guardrails for every change

The Ranked lobby tile uses an original generated arena. Its artwork and prompt
provenance are recorded in the [activity art notes](../crates/baylee-client/assets/tower/scenes/README.md#ranked-arena--23-november-2026).
The 23 November review checked the [Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
The illustration depicts Baylee's own arena and uses no franchise imagery.

The 22 November league badge gallery and desktop client use original text-prompted
helmets and abstract card backs. Its generated paintings, Rust-made division
clasps, procedural material shader and use of the bundled OFL fonts are recorded in the
[art notes](../art/baylee/ranks/README.md). We rechecked the
[Wizards Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
including “Please respect other people’s IP.” Baylee's unofficial notice is
in `NOTICE`. The client embeds the 73 paintings and 76 original frame engravings.
The Rust source for each player and deck frame lives with the art exporter.
Placement marks and promotion light rings are original procedural drawings.
The gallery uses no third-party game artwork or card data. The
[Scryfall API](https://scryfall.com/docs/api) and
[image terms](https://scryfall.com/docs/api/images) both returned HTTP 403
during this review.

The Ring's emblem and the painted dungeon map (23 December 2026) are generated
from text prompts alone: a plain gold band without inscription, and scenes of
the kind of a room (a cave, a forge). No printed dungeon card, film or game was
a reference or is imitated; room names and effects are the game's data and
stand in no picture. Prompts and job numbers are beside the pictures, in
`art/baylee/table/ring/README.md` and `art/baylee/table/dungeon/README.md`.

The six heads of the zone dialog (29 December 2026) are generated from text
prompts alone, without a reference picture: a shelf of books, a mossy
wall, a door ajar and the like, with no person, no letters, no card frame and
no mana symbol. Prompts, job numbers and digests are in
`art/baylee/zones/README.md`. A card's own picture is shown there as Scryfall
serves it, whole, and not cut into a banner of our own.

The 16 November run-ending/editor pass rechecked the same
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy).
The victory and defeat landscapes are original generated fantasy settings,
without supplied franchise art or logos; prompts and provenance are in
`crates/baylee-client/assets/tower/endings.md`. The editor reuses existing runtime
card-image and font paths; no card-image files or script corpus are added.
The Scryfall API documentation still returned HTTP 403. Existing notices and
image restrictions remain applicable; this is not a broader legal approval.

The same day's Tower language palette stores only public printing identifiers
and the edition facts required to prove an exact-language match. The maintenance
tool fetches bounded metadata with an identifying User-Agent and Accept header,
at least 150 ms between serial requests, explicit opt-in and reusable local cache.
No card image, rules corpus or price is bundled. Runtime pictures retain the
existing whole-image delivery, caching and attribution paths; no new proxy or
metadata service is introduced. Provenance is beside `assets/tower/print-languages.json`.

The 16 November runic-equipment pass rechecked the
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
including “Tell the Community it’s unofficial.” The ten item atlases are original
generated fantasy objects with no supplied franchise reference, logo, card face
or card-script content. Their prompts and provenance are recorded in
`crates/baylee-client/assets/tower/runic/README.md`. Existing unofficial notices,
font licences and runtime-card-image rules remain applicable. Scryfall's image
documentation returned HTTP 403; no new download path is added by this pass.
This records the changed-asset review, not a broader legal approval.

The 15 November Echoes presentation pass rechecked the
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
including “Tell the Community it’s unofficial.” The item portraits are original
analytic shaders. Card previews use the existing registry's English rules and
the already approved, bundled Mana font; the normal unofficial notices remain
available. No card-script corpus, third-party artwork or font file is added.
Scryfall's image documentation returned HTTP 403 during this check; its wording
was not newly verified, and this pass adds no new image download path. This is
the presentation asset review, not a broader legal approval.

Challenge surfaces review (13 November 2026): the
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were checked, including “Tell the Community it’s unofficial.” The new task
descriptions and badge shapes are original; no artwork, logo, music or card-script
corpus is added. Existing free access, account and runtime-card-image rules still
apply. Scryfall's image documentation returned HTTP 403 in this check; its wording
was not newly verified.

The 14 November presentation pass rechecked the same policy's “Tell the Community
it’s unofficial.” requirement. It adds original procedural landscape illustrations
and uses additional marks from the already shipped, licensed Font Awesome font.
It adds no third-party picture, font file, logo or card-image treatment. Existing
unofficial notices and vendored font licences remain applicable.

The same day's Tower-supply pass rechecked the policy's “Tell the Community it’s
unofficial.” requirement. Potion names, rules sentences and the starting Plant
are original custom-mode content. Their registry entries have no Scryfall image
identifier, copied artwork, external logo or Oracle-card identity; no third-party
asset is added. Original rules sentences are labelled as such in the source.

The native Tower Grove pass (14 November 2026) rechecked the same
[policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy), including
“Tell the Community it’s unofficial.” The four Grove definitions use original
names and rules sentences, with the existing procedural text face and no
Scryfall image identity. They add no copied art, logo, font or external asset;
the existing unofficial notice remains required. This records the asset review,
not a broader legal approval.

- Unofficial non-commercial fan project. No WotC assets in the repo, except
  the card images inside recordings of the game (§3, "Recordings of the game
  show its card images").
- The card-script reference is an external, GPL-licensed corpus that codegen
  may read as an automated lookup from a local checkout. No file of it is
  ever copied into this repository or distributed with it. `NOTICE` names it
  exactly and is the one place that does; everywhere else it is "the corpus".
- Every change to cards, icons, symbols, card images, fonts, audio or
  anything else shown to a player is checked against the rules we depend on:
  the Wizards Fan Content Policy and its FAQ, Scryfall's API and image
  terms, and the licences of what we ship (`docs/legal.md`, #270). Quote the
  rule from its page, never from memory.
- A grey area (the rule's wording is met loosely or not at all, but the
  practice is tolerated) is allowed only with the owner's explicit okay,
  recorded in `docs/legal.md` with the rule quoted beside it. The accepted
  ones so far: the Mana font's mana and tap symbols (§2a), foil over a
  card image, and a passing state over a card image while it lasts (dimmed
  while a question leaves the card out, phased out, asleep; the owner,
  13.10.2026, §3: the image rule is about lasting alteration).
- Anything **clearly forbidden** is never built, merged or shipped quietly.
  Stop and tell the owner in plain words, with the rule quoted verbatim and
  the file and line that break it. A session tells the PM, and the PM tells
  the owner. This applies even when the change was requested and even when
  it looks small.

## The rules we depend on

1. **Code license:** AGPL-3.0-only (`LICENSE`). `NOTICE` carries the fan
   content disclaimer.
2. **WotC Fan Content Policy:** the service is and stays completely free
   (no paywall, no paid features), and asks for no e-mail address, which
   the policy names beside payment as a price fan content may not charge:
   an account is Baylee Central's, a username and a password, with no
   address asked for, and a guest is a display name and nothing else
   (#269; `docs/protocol.md` §"Usernames", §"Playing as a guest"). Since
   30.10.2026 each gateway's operator chooses whom it lets in: guests,
   Central's accounts (the default) or both (`BAYLEE_AUTH_MODE`,
   `docs/central-login.md` §"Who a gateway lets in"), so guests are no
   longer offered everywhere; offline play needs neither, and Central asks
   for no address (the Fan Content Policy check of 30.10.2026 found guests
   not required). A guest may not upload a sleeve
   or a mat: an account anybody gets by asking cannot answer for a picture
   put on the gateway, so only an account may; clients show "unofficial fan content,
   not affiliated with Wizards of the Coast"; no WotC logos, no
   "Magic: The Gathering" in branding; no WotC asset is shipped or fetched
   except a card image under clause 3, and the symbols a client draws are
   clause 2a's subject rather than this one's.
   The same rule reaches everything the table is made of: the felt,
   the seat mats, the sky and **the weather over the table** are computed
   rather than shipped
   (`crates/baylee-client/src/shaders/atmosphere.wgsl`). The weather is the
   sharpest case of it, because a falling leaf, a snowflake and a shaft of
   light are exactly the three things a renderer normally reaches for a
   downloaded sprite sheet to draw — so there is no `textures/` directory to
   audit for the weather.
   A card drawn from its text (#259) is the same case: its name bar, type
   bar, text box and P/T box are a card's functional layout, drawn by our
   own shader in flat colours with no frame art, ornament or symbol, so it
   borrows nothing from a printed frame and is not a grey area.
2a. **The symbols, and the one clause this project does not satisfy.**
   This used to read "mana symbols drawn by the client itself, or the
   open-licensed `mana` font — never WotC assets", and that sentence was
   wrong twice over. It was wrong about the code, because the client stopped
   drawing its own pips: `baylee_client_core::manapip` picks a glyph out of
   the Mana font and `crates/baylee-client-table/src/face.rs` only paints the disc
   under it. And it was wrong about the law, because an open licence on a
   typeface answers a different question than the one asked. Andrew Gioia
   licenses the Mana font under the SIL OFL 1.1 — confirmed in the upstream
   README, in the font's own `name` table (family `Mana`, v1.18,
   `license = SIL OFL 1.1`, designer Andrew Gioia), and by the bundled file
   being byte-identical to upstream's, so the Reserved Font Name clause is
   met. The same README says "All mana, tap, and card type symbol images are
   copyright Wizards of the Coast", and a licence cannot grant what its
   author does not hold. The OFL covers Gioia's *drawing* of the symbol; the
   symbol is Wizards'.

   Wizards are specific about which symbols. The Fan Content Policy's FAQ
   carries a table headed "a list of Wizards' most frequently asked about
   trademarks and logos that you may not include in your Fan Content", and
   the table is images rather than words, which is why reading the page
   rather than remembering it matters: beside the Magic, Arena and D&D
   logos it holds `MTG_PWSymbol.png` (the planeswalker symbol),
   `Mana_Symbols.png` and `guild_symbols.png`. The mana symbols are on the
   do-not-use list, by name, in the very policy this project claims to
   follow.

   So the honest statement is three tiers, not one rule:

   - **Named on that list — not used.** The planeswalker symbol, the guild
     and clan and family and school watermarks, any Magic or Arena logo.
     The Mana font draws all of them (499 mapped codepoints, far more than
     mana), which makes "it is in the font we already ship" the exact
     argument that must not be allowed to decide anything.
   - **Mana symbols and the tap symbol — used anyway, deliberately.** A
     client that cannot print `{T}: Add {G}` cannot show a player their own
     game. There *is* a lawful synonym — a coloured disc with a letter on it,
     which is nobody's mark, and which this client drew for a while — and the
     printed symbol is used instead, knowing that. The reason is that a mana
     cost is read at a glance and in a row, and the pictographs are what a
     player has been reading for thirty years; a rail of letters is a
     translation the reader has to perform. Every free tool in this space
     renders them (Scryfall, Moxfield, Archidekt, Forge, Cockatrice), and no
     such tool is known to have been asked to stop.
     This is therefore **tolerated, not permitted**, and the policy reserves
     the right "to stop or restrict your use of Wizards' IP at any time —
     for any reason or no reason". Under German law the descriptive-use
     carve-out (§ 23 MarkenG) is the argument a Fachanwalt would weigh; the
     preamble above already says that call is not made here.
   - **Everything else in the font — the same footing as the card text.**
     The Arena ability icons (flying, haste, hexproof, …), the card-type
     symbols, loyalty, saga, the counter marks: Wizards' graphics, and
     *not* on the trademark list. The policy permits Wizards' art and
     graphics in free fan content, which is the footing card names, oracle
     text and Scryfall's card images already stand on here. Using them in
     place of icons drawn for the purpose changes nothing categorically —
     it is one more thing on the pile clause 2 keeps free and unbranded.

   Two mechanical consequences for whoever writes the next glyph. A new
   codepoint is checked against that table **before** it is used, and the
   check is reading the policy page, not recalling it. And the glyph
   constants stay behind one door per purpose — `manapip::glyph` for the mana
   symbols, `cardrail::MARK_GLYPHS` for the keyword strip's twelve marks,
   `cardcrest::GLYPHS` for the three the identity column wears — because a
   scattered `'\u{e6xx}'` is a decision nobody can audit later. All three
   doors are in `baylee-client-core`, which draws nothing, so the set in use
   can be read without opening a renderer, and each door's doc comment
   carries the date its codepoints were held against the table.

   The third door was opened on 17.09.2026 and is the worked example of the
   rule. Three codepoints — `ms-commander` (E9C6), `ms-token` (E96D),
   `ms-ability-copy` (EA60) — read off the page rather than off memory: the
   table still holds fifteen images and none of the three is among them. The
   argument is *not* that the font's own stylesheet files `ms-commander`
   beside the card types; what that glyph draws is the Commander format
   symbol, and what clears it is the third tier — an expansion symbol on the
   same footing as the card images Scryfall already serves here. The
   planeswalker symbol at E623 is named on the table and is used nowhere.

3. **Scryfall** (wording as read on 04.11.2026 at
   [scryfall.com/docs/api](https://scryfall.com/docs/api) and
   [/docs/api/rate-limits](https://scryfall.com/docs/api/rate-limits)). The
   rate limits are for `api.scryfall.com` only: ten requests a second, and two
   a second for `/cards/search`, `/cards/named`, `/cards/random` and
   `/cards/collection`. "The direct file origins located at *.scryfall.io do
   not have rate limits." "We encourage you to cache the data you download
   from Scryfall or process it locally in your own system, at least for 24
   hours." "If you need to rapidly look up card names, prices, or resolve a
   large number of card images, you must use the bulk data files." "You may not
   simply repackage, republish, or proxy Scryfall data. Your software must
   create additional value for end-users." "It is not acceptable to ignore HTTP
   429 responses."

   What the client does under that: a picture is fetched by a URL built from a
   printing's id the client already holds (the compiled registry, a game's
   print table), so resolving a picture calls no API. A draw asks `cards.scryfall.io` and
   `backs.scryfall.io`, which have no rate limit, or a gateway's `/art`, and
   nothing paces it. `api.scryfall.com` is asked for a card's text in a game
   with no gateway, one request at a time and under two a second, and for a
   card's printings when a player opens that dialog.

   What the card tools do under that (`crates/baylee-cards-codegen/src/scryfall.rs`,
   23.12.2026): one request at a time, at least 500 ms before each of the four
   routes held to two a second and 100 ms before every other. A 429 is waited
   out for as long as its `Retry-After` says, or a minute. A command that lacks
   fifty or more cards takes them from the `oracle_cards` bulk file first and
   asks singly only for the rest. A held payload is asked for again only when
   its card's header disagrees with it or a run is told to refetch.

   **The background fill goes straight to Scryfall** (asked for by the owner,
   04.11.2026; `docs/client.md`, "The cache fills itself"). A desktop client
   keeps every fully implemented card's pictures in the player's own cache
   directory ahead of need. It asks `cards.scryfall.io` and `backs.scryfall.io`
   directly, once the player is signed in and as long as the switch is on (it is
   by default), and never a gateway and never `api.scryfall.com`. It has no rate to keep and takes at most three at once
   out of courtesy; it honours a 429 and `Retry-After`, backs off on a 5xx and
   stops after eight failures in a row. A picture is filed by what it shows and
   not by the host that served it, so the copy is one copy per device. It goes
   no further than that directory: nothing serves, shares or ships it. The
   notes of an HTTP 403 further down this page are each of the day of their
   entry; the pages answered on 04.11.2026.

   "Data and images provided by Scryfall" attribution in clients:
   `Phrase::ScryfallCredit`, under the Fan Content notice on the front door and
   under the version in the game menu, which a client seated straight into a
   game shows instead (#325). The cache is for our own players and never a
   mirror for anyone else, because their terms forbid republishing or
   proxying their data: the gateway's `/art` serves only a signed-in session
   and marks what it serves `private` (#273; `docs/protocol.md` §"Card
   art"), and `/catalog/text`, `/catalog/search`, `/pool`, `/pool/facts` and
   `/printings` serve only a signed-in session too (#270; §"Card text"). The
   gateway
   asks Scryfall on nobody's behalf: it no longer fetches a printing its
   catalog lacks for whoever asked. A free account is enough, a guest's
   included, which the terms allow: "If you have an account system,
   end-users should be able to access card data anonymously or with free
   accounts." No card images are committed to the repo — and that includes the
   **card back**, which is fetched from Scryfall's own shelf for it
   (`backs.scryfall.io`) exactly like a printing's front rather than shipped
   as an asset. It is the same rule and it is worth spelling out, because the
   back is the one card image a client would be tempted to bundle: it never
   changes and every game needs it.

   **`/catalog/text` offers a card's other wordings, bounded** (17.11.2026,
   for the owner's rule "the client's language first, English as the
   fallback"). Beside the one printing it serves per card, an entry carries
   `candidates`: the card's other printings in the asked language, their
   printing id, layout and rules text only, newest first, a repeated wording
   left out, at most 6 printings and 4 KiB of text per card (500 cards a
   request, so an answer grows by 2 MB at most). Nothing else about those
   printings is sent (no name, artist, date, set or image), and the route is
   unchanged otherwise: a signed-in session only, no cache header that would
   let a shared cache keep it, answered for our own client's rows and never
   a mirror. A client without a gateway builds the same field from
   Scryfall's own answer to it (`baylee_cardtext::card_entry`).

   **`GET /pool/facts` is the game's own table, not a feed** (4.11.2026; the
   rule read that day: "You may not simply repackage, republish, or proxy
   Scryfall data"). It serves the client's filters and, later, its deck
   validation, and it holds only what they read: per card of this game's own
   pool, keyed on our registry index and not on a Scryfall id, each format's
   status, and which `(set, rarity)` pairs the card has printings in; set
   names, because the dialog offers sets by name. No printing id, collector
   number, language, artist, price, image, date or card text is in it, and a
   card outside the pool is not: about 12 500 of 39 000 cards. It answers a
   signed-in session only, as `/pool` does. A client keeps a copy for its
   own use, by version, as it keeps card text. A new field needs this look
   again before it is added (`crates/baylee-cardtext/src/poolfacts.rs`).
   The official ban lists (`GET /banlists`, `docs/banlists-and-formats.md`)
   say no more than this table does: the pool's cards a format bans or
   restricts, for the same signed-in sessions, and no card outside the pool.

   **`GET /bans` is public, and says facts with their source** (23.12.2026,
   the owner's order: the website and the client show that a card is banned,
   or on trial until a day). It answers without a session, unlike every route
   above, because of how little it holds: the names of the cards a paper
   format bans, restricts or has on trial, the days of the changes, and each
   format's rule in a sentence of our own. That a card is banned in a format is
   a decision its keeper publishes; the name and the day state it, and no text
   of the announcement or of the council's page is copied. No other field of
   Scryfall's feed is in it (no id, set, price, picture or card text), no list
   of the cards a format takes, and no count or list of this game's pool, so
   it neither repackages nor republishes their data. Every list names who it
   was read from and links there, and the format's own page where that is
   another one. The answer is cached and an address may ask sixty times a
   minute. A field more needs this look again
   (`crates/baylee-cardtext/src/bans.rs`).

   **What the lists are read from.** Scryfall's bulk files, once a day at most
   (`baylee-catalog refresh`, or the gateway by itself, `docs/dev/database.md`
   §"Gateway and catalog"), as their documentation asks: the bulk files alone,
   with our user agent, and longer pauses after each failure. And the European
   Highlander council's rules page, once a day per gateway
   (`crates/baylee-banlists`): its `robots.txt` allows it, the request is one
   person's worth, and only names, groups and days are kept of it.

   **The feedback service's admin UI shows card pictures, and fetches none
   of them** (beta.7, 10.10.2026). A report names cards (`[Lightning
   Bolt]`, `docs/feedback.md` §"References in the text") and the set
   progress page lists a set's cards; the admin's browser loads each
   picture straight from Scryfall's own image host (`cards.scryfall.io`,
   `web/feedback/src/reports/scryfall.ts`), the URL built from the
   printing's id alone, under the same clause as the client's art: "You
   may not simply repackage, republish, or proxy Scryfall data". The
   service never fetches, stores, caches or passes on a card image, so it
   is neither a proxy nor a mirror; its CSP names that host as the one
   foreign image source and nothing else (`crates/baylee-feedback/src/web.rs`,
   `scryfall_is_the_one_foreign_origin_and_only_for_images`), `connect-src`
   stays `'self'` so the page cannot call Scryfall's API, and its referrer
   policy is `no-referrer`, so Scryfall sees a card id and nothing of a
   report. The pictures are seen by signed-in admins only, with "Image:
   Scryfall" under each, and are loaded on hover or on opening a set's list,
   never in bulk.

   **The landing page's card status shows card pictures the same way**
   (12.10.2026; narrowed after a legal review, 13.10.2026). `web/site`
   lists every set and, when a visitor opens one, that set's cards with
   their status; the visitor's browser loads each picture from
   `cards.scryfall.io` (`small` in the grid, `normal` when a card is shown
   large, `loading="lazy"`), the URL built from a printing id alone. The
   page and its server never fetch, store or pass on an image, the page
   never calls Scryfall's API (its CSP: `img-src` names that one foreign
   host, `connect-src` only `'self'`, GitHub's API and our feedback
   service; `scripts/server/site.caddy`), its referrer policy is
   `no-referrer`, and nothing lies on a picture: it is shown whole
   (`object-fit: contain`), never filtered, faded or tinted whatever the
   card's status, which only the badge under it says
   (`baylee-tools site checks` holds the CSS to that). Each card is a
   link to its page on Scryfall, where its artist and printing are. Each
   opened set says "Images: Scryfall · © Wizards of the Coast", the set
   list says the images are © Wizards of the Coast and shown unaltered from
   Scryfall, and the footer carries the Fan Content Policy notice in
   Wizards' English and official German wording, linked to the policy, a
   rights and trademark line, and "Card data and images provided by
   Scryfall". What the page publishes itself is the ledger's own facts
   (name, set) plus our status, the Scryfall identifiers needed to show
   and link a picture (`oracle_id`, a printing id, that printing's
   Scryfall page) with its artist's name as the credit, and Scryfall's set
   names; no card text, price or other Scryfall field. Pictures are shown
   only for cards in the pool and never for Universes Beyond cards, whose
   properties are not Wizards' to permit: `crates/baylee-tools/src/site/card_status.rs`
   writes a printing id only for a card in the pool (or on the never-built
   list) not listed in a crossover set, and only for a printing whose
   Scryfall payload it read and which that payload does not mark Universes
   Beyond: no `promo_types` "universesbeyond", no triangle security stamp,
   not of a crossover set (`crates/baylee-tools/src/site/bulk.rs`, the
   test Baylee Central's card import makes). The stamp alone missed the
   newer Marvel and Avatar sets (13.10.2026), and the set list alone missed
   Star Trek and Marvel: Darkhold Destiny, whose basics the page showed as
   Alpha's until 18.12.2026; `UB_SETS` now lists every crossover set
   Scryfall marks, as a belt under the per-printing mark, which alone
   decides mixed sets like Secret Lair. A card whose own printing is
   Universes Beyond shows another printing of it where one exists; every
   other card is listed by name. Unlike the admin console the page is
   public, so it rests on the same reading as the client's art: the page
   never fetches, stores, caches or passes on a picture, so it neither
   republishes nor proxies Scryfall's data ("You may not simply repackage,
   republish, or proxy Scryfall data"); each picture is shown whole and
   credited, on a free page. A public page is a new surface: the PM routes
   this entry to the owner for the okay.

   **Recordings of the game show its card images** (owner, 23.10.2026).
   The README's pictures and the website's screenshot section are recordings
   of the client as it plays, card images included; until then they used the
   text view. The rule above, "No card images are committed to the repo",
   was written against shipping an image as an asset (the card back); a
   recording of the game is community content, which both rules name:
   Wizards' Fan Content Policy ("You can use Wizards' IP (except for the
   restrictions listed in #3) to make Fan Content"; Wizards IP includes
   "cards, … pictures, … artwork", and Fan Content "fan art, videos, …
   websites"; it excludes only "the verbatim copying and reposting of
   Wizards' IP") and Scryfall ("Scryfall provides our card data and image
   database free of charge for the primary purpose of creating additional
   Magic software, performing research, or creating community content (such
   as videos, streams, podcasts, etc.)"; its image page calls the PNG "the
   best image to use for videos or other high-quality content"), both read
   on 23.10.2026. The conditions, each from those pages: a recording shows
   cards as the client draws them, scaled uniformly and never in a passing
   dimmed or tinted state ("Do not blur, sharpen, desaturate, or color-shift
   card images", "Do not distort, skew, or stretch card images"), with
   framings that keep each card's artist and copyright line ("Do not cover,
   crop, or clip off the copyright or artist name on card images"), and
   nothing of ours on a card ("Do not add your own watermarks, stamps, or
   logos to card images"); no Universes Beyond card appears (above: their
   properties are not Wizards' to permit); every place that shows them
   credits "Card images: Scryfall · © Wizards of the Coast" next to them and
   stays free with the unofficial-fan-content notice ("Portions of the
   materials used are property of Wizards of the Coast."); and
   `docs/images/readme/` and `web/site/img/` say that the card images in
   their files are Wizards of the Coast's, provided by Scryfall, and not
   under this repository's licence. No card image is committed as an asset
   of its own. Such a picture is dealt from the showcase decks
   (`data/decks/showcase/`; owner, 18.12.2026: "Am besten für die Bilder
   Presettings wählen, wo definitiv keine drin sind"), whose every printing
   `cargo tools site showcase` holds to the same Universes Beyond rule as
   the site's card status before the picture is committed
   (`docs/dev/media.md` §"Pictures for publication").

   **Nothing we paint lies on a card image** (#274). Scryfall asks that an
   image is not covered, cropped, blurred, sharpened, desaturated, colour-shifted
   or stamped, and the artist's name
   and the © line run along its bottom edge. #274 drew each print whole in
   the window of a frame of ours and said everything about the card on the
   frame; the owner did not want the frame, and since #298 the print fills
   the card again and what the frame said lies on **objects** of ours, each
   with its own shadow, none of them paint in the image. Five of them touch
   a card, each by the owner's decision:
   - the **strip**, a small dark label lying on the art's bottom-left edge,
     where a modern frame's art meets its type line. The owner allowed it
     wider under #298, carrying the counter chip and the identity crests
     beside the keyword marks (the sleep moon it carried too went when
     summoning sickness became a wave, below),
     on one condition: it reads as a lifted object over the card with its
     own shadow. It never lies over the name, the cost, the type line or the
     artist (`cardrail::the_strip_lies_on_the_art_between_the_name_and_the_type_line`);
   - the **plate**, a card's power and toughness, loyalty or chapter where
     the print cannot say it, which left the strip on the owner's word of
     25.09 for the card's bottom right: a small dark plate with its own
     shadow, beside the printed box over the black border where its row
     leaves the room, on its own card in a fanned row (right-aligned to what
     of the card is in sight, its foot above the printed box, over the foot
     of its own text box), and upright under a tapped card in its lane's
     air (the PM, 25.09). It never lies over the name, the cost, the type
     line, the strip, the printed power/toughness box or the artist's and
     ©/™ lines (`cardplate::tests::the_plate_lies_on_nothing_its_card_says`,
     measured on 112 Scryfall scans), nor on another card's print: a tapped
     card whose neighbours' prints fill the air under it shows none
     (`layout::tests::plates::no_plate_lies_on_a_print_drawn_under_it`);
   - the **count badge** of a merged group, at the card's top-right corner,
     outside it, on the felt (the owner, 25.09: "the right edge and a bit
     higher"): over the card's top edge where the rows leave the room (a
     duel), beside its right edge where they do not (a ring), its shadow
     then ending on the print's own border. It never lies on another card's
     print either (the owner, 25.09). Over the card no card of its row
     reaches it, and it stays upright when its card taps; beside the card
     the gap after a merged card is held whole. A row too tight for that
     and a legible fan (at least a third of each card showing) scrolls
     sideways instead, in all three rows: it shows a run of whole cards,
     draws nothing of the rest, and has a scrollbar saying there is more
     (#298; `cardplate::nothing_of_the_badge_reaches_past_the_printed_border`,
     `table::badge_tests::no_badge_lies_on_another_cards_print`,
     `table::badge_tests::every_drawn_card_stands_inside_its_lane`). Until
     25.09 the tightest rows let it overhang the card before it, its
     top-right cost corner included. Since 16.12.2026 (the owner's option A,
     to have the count read at every seat count) a badge whose figures would
     stand under 10 interface pixels on the screen lies on its **own**
     card's top-right corner instead, over its cost and the top of its art:
     an object of ours with its own shadow, as the strip and the plate are,
     no wider than the card and no lower than the art's foot or the strip,
     never on another card's print, never over the type line, the text box,
     the printed box or the artist's and © lines; it goes back off the print
     wherever the card is drawn large enough
     (`cardplate::tests::a_count_on_the_table_reads_at_every_size_from_its_own_corner`);
   - the **offer's light** on the felt round a card, which the card lies on
     and which the next card of a fanned lane covers; the owner accepted
     that it shows only on the felt there.
   - the **shell** of a protected permanent: since 13.10.2026 a slim
     animated **border** standing round the card from a hair above its face
     down to the felt, one layer each for indestructible, defender and
     hexproof or shroud (the owner replaced #298's steel rim, glass domes
     and brick wall with it), and summoning sickness's wave of moonlight a
     hair over the face. Two rules hold them, by the owner's and the PM's
     decisions under #298. Over its own print the border and the ring it
     lies down to are exactly transparent: a mask follows the real camera's
     ray through each of their points to the card's face
     (`shellmat::the_mask_is_exactly_zero_over_the_print`, and
     `every_colour_but_the_waves_carries_the_mask` holds every other return
     to it); a keyword lasts as long as the keyword, so it is no passing
     state (below). **The wave is the one exception, by the owner's okay of
     25.09:** it passes over the print and leaves nothing behind, as the
     arrival sweep does, and where no crest is it draws nothing. No shell
     ever lands on another card's print: where a border standing round its
     card would reach another card's face this frame it lies down on the
     felt as a ring, and the wave is not drawn
     (`table::shell_tests::a_standing_border_never_lands_on_another_cards_print`
     and `a_wave_never_lands_on_another_cards_print`, swept over duels and
     rings, fanned rows, fliers, hovers and every seat's camera). The hover
     preview wears the same shells, standing, and holds the same rule: its
     border is exactly transparent over the preview's print, the mask being
     the card's own outline seen from straight over it, and only the wave
     lies over it (`shellui::tests::every_colour_but_the_waves_carries_the_mask`).
   What reaches the image itself: its own **finish** (a foil is what that printing is, the one
   exception the owner accepted) and light that passes over the whole card
   and leaves nothing behind — the table's lamp pool, the one-second arrival
   sweep and the zone-change doors. The brushed coating every card used to
   wear lifted the image's blacks, the artist's line included, and was taken
   off. `cardmat::nothing_but_the_finish_is_drawn_on_the_print` holds both
   card shaders to that; `docs/client.md` §"The print fills the card" has
   the rest.

   **Owner decision (13.10.2026): the rule is read as being about lasting
   alteration.** Scryfall's guideline says "Do not blur, sharpen,
   desaturate, or color-shift card images", and draws no line between a
   lasting change and a passing one. The owner reads it as forbidding a
   change to the image for good, and decided that a *passing* visual state
   may lie on the print for as long as it lasts ("gilt nur für permanent,
   für vorübergehend ist es voll okay"). That reading and the risk in it
   are his decision, not something Scryfall has said. Three states do, each ending with the game state that
   causes it and leaving the print exactly as it was: a card the question
   this seat is answering will not take is **dimmed** until it is answered;
   a **phased-out** permanent is drawn grey and faded until it phases in
   (CR 702.26b); a creature under **summoning sickness** wears a cool
   moonlit edge until it may attack (CR 302.6). They are one term in each
   card shader, weighed by the card's own `veil` and zero on every other
   card (`cardmat::veil`, `card_common.wesl`'s `veiled`); the guard test
   above allows that one term and no other, so a lasting stamp, a keyword
   for instance, is still refused there. A keyword lasts as long as the
   keyword, so its border stays off the print (the shell's mask, above).

   **A language-model seat asks Scryfall's API only for a profile that
   says so** (31.10.2026, `docs/llm-seat.md` §"Reports and lookups"). A
   seat's card lookups read this build's compiled Oracle first and its
   gateway's catalog under its own session second; only a profile with
   `"lookup": "scryfall"` asks `api.scryfall.com`, for a card's rulings and
   for a card neither knows. It keeps the requirements recorded above: at
   most ten requests a second (one at a time, 100 ms apart, for every
   seat of this machine that keeps the same cache directory: its processes
   take turns under a lock file there), what it fetched kept (a week, in
   the user's cache directory,
   for this machine's seats alone: no mirror, no proxy), and it names
   itself (`User-Agent: baylee-seat/<version>`, `Accept:
   application/json;q=0.9,*/*;q=0.8`). A request carries the card's name
   and nothing about the game or the player; the rulings' address is
   followed only on `api.scryfall.com`. The text a model is told names
   Scryfall as its source. Scryfall's API documentation answered HTTP 403
   to this check on 31.10.2026, so no newly verified wording is claimed here;
   the headers are the project's brief.
4. **Privacy:** self-hosted; minimal account data; account deletion
   endpoint (`DELETE /account`, `docs/protocol.md` §"Deleting an account
   (#292)"); no tracking.

   **The website's privacy notice** (13.10.2026, after a legal review):
   `web/site/datenschutz.html`, in German and English, linked from every
   page's footer and beside the contact form. It names the controller only
   by pointing to the Impressum; says that the server is rented from netcup
   in Germany and that the site writes no access log
   (`scripts/server/site.caddy`); that there are no cookies and no
   tracking, only the language choice in `localStorage` and GitHub's
   answers in `sessionStorage` (§ 25(2) no. 2 TDDDG); that the visitor's
   browser itself asks GitHub's API and, for an opened set or a card shown
   large, Scryfall's image server, both in the USA; what the contact form
   and the Impressum's protection keep and for how long (as
   `docs/privacy.md`); the legal bases (Art. 6(1)(f), the contact form also
   (b)); the data subject's rights, the complaint to a supervisory
   authority (the LDI NRW for the owner); and that no automated decision
   is made. **A draft for the owner's lawyer**: in particular whether a
   processing agreement with netcup is needed and in place, how long the
   server's system journal keeps what it keeps, and the transfers to the
   USA (GitHub, Scryfall) are for them to confirm.

   **Where the game's privacy notice lives (owner, 25.11.2026).** A party's
   processing is described in the texts of the party the player has the
   contract with: the official gateway's in its terms of use, § 16
   (`docs/gateway-legal/official/`), Baylee Central's in Central's privacy
   policy. The website's notice covers the website only and links both; the
   landing page shows the gateway's terms in force, read from the gateway
   (`web/site/nutzungsbedingungen.html`). `docs/privacy.md` stays the
   developers' inventory, with file and symbol, and is no notice to players.
   The draft for the open beta and its open points:
   `docs/proposals/legal-open-beta.md`.

   **Impressum (owner decision, 13.10.2026).** The landing page carries one
   (`web/site/impressum.html`, linked from the footer and the contact
   section): "Angaben gemäß § 5 DDG" for a private, non-commercial project
   of a private individual, with name, postal address, e-mail address and
   telephone number, and the contact form as an additional channel. No
   company, VAT, register or profession lines, because there are none. No
   "Verantwortlich nach § 18 Abs. 2 MStV": the site is a project page
   (what Baylee is, downloads, card status, release data), not a
   journalistic-editorial offer. No ODR or consumer-arbitration block (no
   contracts with consumers); one neutral sentence says so. The owner's
   details are in no file of the repository: they live in a private JSON
   on the owner's machine, `crates/baylee-tools/src/site/impressum.rs` turns them into
   an obfuscated blob that only the server holds, and the page's script
   renders them at runtime; robots.txt, `X-Robots-Tag` and a same-origin
   check keep crawlers off (`web/site/README.md` §"The Impressum").
   Every field is drawn character by character in a shuffled DOM order
   among invisible decoys (owner, 13.10.2026), so whatever reads the DOM as
   text (textContent, innerText, the accessibility tree) gets a jumble, and
   the page holds no `mailto:`/`tel:` link: writing, calling and copying
   happen in a click handler. The details load only when the visitor presses
   *Impressum anzeigen* and the browser has solved a proof of work of about
   a second, handed out by the feedback service, which also keeps a
   honeypot (`docs/feedback.md` §"The Impressum: `/site/impressum`").
   **The rule (owner, 13.10.2026): no person is ever locked out.** The
   Impressum must stay easy to reach (one click from every page, the
   details one click more), so nothing refuses a person: a request that
   looks like a robot gets a harder puzzle (at most 16 times the work),
   and only a robot beyond doubt, or an address that followed the
   honeypot's invisible link, gets invented details; the contact form and
   the no-JavaScript sentence stay as the other way. There is no hard
   block: the owner decided against fail2ban (13.10.2026), and the files
   for it were removed.
   **Trade-off, accepted by the owner:** the
   drawn block is `aria-hidden`, so a screen reader cannot read the address
   either; a sentence only screen readers hear says so and points to the
   copy buttons (which put the right text on the clipboard) and to the
   contact form.
5. **Audio.** On 13 December 2026 the owner requested new game and chat
   effects made with Higgsfield. The 24 original takes in
   `art/baylee/foley/source/` were generated with Mirelo Text to Audio on
   Higgsfield from text prompts written for Baylee. No reference recording,
   named artist, external sample pack or catalogue track was used. The
   27 edited WAV masters from those takes are in `out/`.

   On 18 December 2026 the owner requested original effects for player
   elimination and returning to the lobby. Two additional embedded WAV
   masters use four text-only ElevenLabs Sound Effects v2 takes, without
   voice models, samples from other games or reference recordings. The
   [foley register](../art/baylee/foley/README.md) lists the sources and
   edit recipe. They were made on a paid ElevenLabs plan (owner,
   19.12.2026), so no attribution is required and the free plan's
   non-commercial limit does not apply; keep the provider terms and use
   restrictions above with the files. The music below is unchanged.

   On 23 December 2026 three further takes were made with Mirelo on
   Higgsfield from text alone, for the Ring's temptation and the dungeons;
   the same register describes them.

   [Higgsfield's terms](https://higgsfield.ai/terms-of-use-agreement),
   checked 13 December 2026, §4.4 allow users to “transfer or sublicense
   your rights in Outputs to your clients or other third parties”. Under
   §5.2(iv) these outputs and derived data stay out of AI training. The
   project's training pipeline does not use this audio. No exclusive
   copyright in generated output is claimed. The underlying provider's
   own terms were not independently reviewed.

   The [Wizards Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
   rechecked for this change, say “Don’t use Wizards’ Video or Music in
   your Fan Content.” The new effects use neither. Scryfall's API and image
   documentation were inaccessible during this check. The audio change
   introduces no card image or API use.

   **The synthesised score left on 22 December 2026** at the owner's request:
   the fifteen suites, the memorial's piano performance, and the CC0 1.0
   recordings they were played with (VCSL, VSCO 2 Community Edition, FreePats
   Bagpipe and Osiris Piano), with their settings, their preparation tools
   and `art/music/`. Nothing of them is in this source tree or in a build made
   from it, so their credits left `NOTICE` and the About sheet as well; CC0
   asks for none. Earlier releases still carry them: this section, `NOTICE`
   and the licence files at a release's tag (`v0.4.3-beta.o1`, for example)
   name every source, pinned revision, hash and recordist. The dated entries below that describe the
   score (2 and 26 October, 10 and 15 November 2026) are the record of those
   releases. No new asset, recording or licence came with the removal.

   **The recorded soundtrack (18 November 2026).** The client's
   music outside the Adventure is nine recordings, joined on 24 December 2026
   by the lobby's playlists (§"The holidays in the lobby"): `title`, `lobby`,
   `combat`, `tower`, `victory`, `defeat`, `draw`, `stinger_call` and
   `stinger_epic`, shipped as Ogg-Opus in
   `art/baylee/score/out/` and embedded by `client-core::music::recorded`.
   The facts, and no stronger claim:
   - The nine files are **AI-generated instrumental music**, made on 17–18
     November 2026 with the owner's own paid account on Artlist's AI toolkit
     (the model shown there as "Lyria 3 Pro"), from text prompts written for
     this project. No reference audio and no third-party recording was given
     to it.
   - They are **not** Artlist catalog music. That catalogue's licence
     excludes games without an enterprise licence, and it is not used.
   - Artlist's Terms of Use (their AI output section, read 17 November 2026)
     claim no ownership of AI output and do not restrict its commercial use.
     AI-generated music may not be protectable by copyright. The underlying
     model provider's own terms were not read. The outputs must not be used
     to train AI models.
   - These files were **not** checked against a list of melodies to avoid; the
     test that once did so covered composed note data only.
   - The untouched downloads are kept in `art/baylee/score/source/` (MP3).
     What ships is cut and levelled from them with `ffmpeg`, by the commands
     in `art/baylee/README.md`.
   - They were made at the owner's request (17.11.2026: new music
     for login, lobby, combat, result screens and the Tower run, generated
     with the Artlist AI toolkit).
   - The decoder is `opus-decoder` 0.1.1 (MIT OR Apache-2.0, pure Rust, no
     FFI; a patched copy, `vendor/README.md`), the Ogg pages are read by our own code; neither ships audio of
     its own.

   This records the change; it is not a broader legal approval.
6. **AGPL §13 — the network clause.** This is the one licence obligation the
   project's own architecture triggers, and it was written down nowhere.
   §13 says a user who interacts with a modified version of the program
   *remotely, over a network* must be offered its Corresponding Source — and
   the gateway is exactly that: a process other people connect to.
   Publishing the repository is not by itself the offer, because a gateway
   may be running a patch nobody pushed. So the offer is answered by the
   running process: **`GET /source`** is unauthenticated (an offer
   conditional on having an account is not an offer to the people §13 is
   about) and names the licence, the version, the commit, the build number
   and the repository — plus `dirty`, the one field that says the commit
   does not fully describe what is running. `baylee-build` stamps all of it
   in at compile time, and the client prints the short form beside its own
   name in the lobby. Anyone who deploys a fork carries the same obligation
   and inherits the route that discharges it; a fork that publishes its
   source somewhere else says where with `BAYLEE_SOURCE_URL`. `GET /info`,
   which every client asks before it signs in, carries the same address as
   `source` (#270), so a client can show it where players are rather than
   only where somebody knows to look. The client's front door draws it
   under the Fan Content notice, on every panel: the address the gateway
   it points at gave, else the client's own repository
   (`lobby::front::source_address`) — as text beside the full notice on a
   desktop window (Wide, Vast), and on the smaller classes as the one-line
   colophon's **Source (AGPL-3.0)**, a press away from the address itself
   (see §"The front door's notices", below). Since #299 it is a link that opens
   the address in the player's browser on their click, with the same
   address as a QR code under it on a screen a phone can be held up to.
   Both are drawn only for an address that passes the client's own check
   at the door (`gateway_info::web_address`: plain `http(s)`, at most 200
   characters, no whitespace, control or bidi character), because the
   gateway that sent it may be hostile; the whole address stays in sight
   as text, so what a phone reads is what the screen says.
7. **The card-script reference.** Code generation may read an external,
   GPL-licensed corpus of rules scripts from a checkout the developer
   supplies. It is an automated lookup: no file of it is copied into this
   repository, vendored, or present in any build output, and nothing here is
   a derived work of it. `NOTICE` names the project precisely and is the
   only place that does — the code and the rest of the documentation call it
   "the corpus", which is a naming choice and not a claim about provenance.
   `xtask::scripts_root` finds the checkout instead of hard-coding a path,
   which is what keeps "never vendored" true of the build as well as of the
   tree.
8. **A cache of someone else's data is not source.**
   `data/scryfall-cache/` is one JSON payload per card in the pool, fetched
   under clause 3 and kept because Scryfall's guidelines encourage caching.
   It is **not committed** — 1371 files of it were, until it was taken out.
   CI restores it from its own cache and `xtask` refetches whatever is
   missing, so holding the line costs nothing.
9. **The English Oracle, compiled in.**
   `crates/cards/src/generated_oracle.rs` holds the English Oracle
   text of every card in the pool, one string per face. It is not a new kind
   of thing in the tree: every card file already carries the same words as
   its `//! Oracle:` header, on the footing clause 2a names for card names
   and Oracle text — Wizards' material in free fan content — and the table
   is those words again, with the face boundary a header cannot mark. It is
   **not** clause 8's cache: it is written from the cache the way a card
   file is, and it holds the words and nothing else — no image, no price, no
   other Scryfall field. It exists because a client with no gateway and no
   network still has to show a player what an ability does, and the owner's
   rule is that what it shows is the card's own English, never a sentence
   the client made up.
10. **Baylee's identity and sanctuary (26.09.2026).** The owner requested
    a logo, app icon and richly detailed animated login inspired by the sense
    of crossing a threshold in *World of Warcraft: Midnight*. They explicitly
    permitted generated textures and Baylee as a mascot. The result is an
    original moonlit conservatory garden with limestone architecture, water,
    botanical reliefs and warm lamps; it replaces the earlier procedural geode.
    No Blizzard or Wizards image, texture, model, logo, font, character or
    recognizable location is copied, traced, sampled or bundled.

    `art/baylee/sanctuary-master.png`, `assets/scenes/sanctuary-world.png`,
    `sanctuary-frame.png`, `baylee-guardian.png` and the two brand
    masters are generated with the built-in image tool. The cat's identity
    references the owner's supplied photographs; those photos and the people
    appearing in them are not shipped. `wayfinder-lantern.png` is a render of
    our original Blender model (`art/baylee/wayfinder-lantern.blend`); its
    source script and GLB export accompany it. Real-time water, mist, light
    and particles are original WGSL. Exact prompts and asset provenance are
    recorded in `art/baylee/`. Project-authored materials are distributed under
    the repository's AGPL-3.0-only licence, to the extent rights apply. No
    third-party stock artwork or additional font is introduced.

    Checked the [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
    on 26.09.2026: “Please respect other people's IP.” Its FAQ prohibits
    incorporating Wizards' logos and trademarks without written consent;
    this identity contains only Baylee and original lettering/ornament.
    The existing unofficial-content notice remains on the front door. Its later
    layout revision changes whitespace only, retaining all words and punctuation
    in three centred sentence lines. Clause 2 was checked again directly:
    “Tell the Community it’s unofficial.” A regression test compares the quoted
    notice after whitespace normalization. Water/cloud shader geometry and the
    shared lobby/editor view use only the existing original project artwork. The
    later empty-state card backs are original UI geometry (rounded rectangles
    and diamond inlays), with no card images or third-party emblems. The same
    policy's “Please respect other people's IP.” was checked directly for this
    addition; the notice, bundled font licences and source link are retained.
    Checked the [Scryfall API and image rules](https://scryfall.com/docs/api)
    directly (HTTP fetch after the browser returned 403): “Do not add your own
    watermarks, stamps, or logos to card images.” This logo and scene never
    sample or alter a card image. The existing bundled Alegreya Sans and
    Faustina notices state: “This Font Software is licensed under the SIL
    Open Font License, Version 1.1.” Those fonts remain unmodified; the
    generated logo does not bundle a new font. No policy exception is needed.
11. **Preconstructed deck lists (MTGJSON, 30.09.2026).**
    `data/decks/precon/` holds the card lists of Wizards' retail decks
    (theme, intro, commander, duel decks and the rest `docs/precons.md`
    names), written by `xtask decks-import` from MTGJSON's deck archive.
    MTGJSON's licence page, read on 30.09.2026
    (https://mtgjson.com/license/): “By using this website and its content
    you agree to the following License: Copyright © 2018 – Present, Zach
    Halpern Permission is hereby granted, free of charge, to any person
    obtaining a copy of this software and associated documentation files
    […] to deal in the Software without restriction, including without
    limitation the rights to use, copy, modify, merge, publish, distribute
    […] subject to the following conditions: The above copyright notice and
    this permission notice shall be included in all copies or substantial
    portions of the Software.” So the notice and the permission text are in
    `NOTICE`, and every file's header names the source, the licence and
    `NOTICE`.
    What is kept is the least the lists need: a count, the ledger's card
    name, the printing (set and collector number, language, foil) and, per
    file, the product's name, type, set code and release date. No price,
    image, rules text, flavour text or any other MTGJSON field is kept
    (one widening, 17.11.2026: `xtask token-pictures` keeps, per generated
    token it matched, the Scryfall id, set code and collector number of a
    token printing the archive lists; §"Pictures for generated tokens"),
    and the 260 MB archive is a gitignored cache (`data/mtgjson-cache/`, the
    same footing as clause 8). The card names are Wizards' material on
    clause 2a's footing, exactly as a card file's header is.
    `https://mtgjson.com/robots.txt` says `Disallow: /api/v5/*.json` to
    every agent, so neither `DeckList.json` nor any per-deck `.json` is
    fetched: the importer downloads the one archive
    (`AllDeckFiles.tar.gz`), which that line does not cover. Some product
    names are people's names — the World Championship and 1996 Pro Tour
    decks are sold under their players' names — and are kept as the product
    titles Wizards printed; no user or author of any deck site is stored.
    Community sources are researched, not imported (`docs/precons.md`
    §"Community decks").

    **Booster draft (20 December 2026).** The offline draft catalog uses
    the [MTGJSON MIT licence](https://mtgjson.com/license/) under the same
    notice. The source is the [set archive](https://mtgjson.com/api/v5/AllSetFiles.tar.gz),
    version 5.3.0+20261222. The archive and unpacked files stay in the
    ignored cache. `xtask/examples/draft_catalog.rs` retains set codes,
    names and release days, the names of cards Baylee has no file for, and per
    set the weighted pack layouts and print sheets of one booster product as
    Baylee registry indices with this set's rarity groups. The weights model the
    products from community data. No claim is made about factory print runs
    or official endorsement. There are no new images, text or delivery paths
    for card assets. The existing [fan-content notice](https://company.wizards.com/en/legal/fancontentpolicy)
    and the owner's rules implementation decision below still apply.


The table UI icon map (`baylee-client-core/src/tableicons.rs`) was checked on
17.09.2026 against the same policy table and the upstream Mana 1.18 stylesheet
(https://github.com/andrewgioia/mana/blob/master/css/mana.css). It uses zone,
untap, sorcery, combat/ability and counter marks, with generic end/cleanup
controls from Font Awesome. It adds no logos or faction watermarks.

### Room and gateway interface review (2026-09-26)

The room controls and textured gateway surfaces are original code; no new
third-party artwork, logos, fonts or audio are added. The existing fan-content
and source notices remain visible in the login footer. The owner requested
that these notices appear only in the login area, preserving room and lobby
space for play. Checked the
[Wizards policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy):
“Tell the Community it’s unofficial.” The FAQ also explicitly says:
“Yes. You can require a login/sign up to play a private group game.”
Optional room passwords use the existing private-group access model; guest
access and the public source offer remain available. Starting permanents use
the existing registry and licensed image-delivery path documented above.

The room's starting-card dropdown and badges reuse the existing licensed card
image loader and catalog printing picker; they add no bundled card artwork.
The 2026-09-26 review reconfirmed the policy wording: “Don’t mess with the legal
notices in our stuff.” Whole card thumbnails/previews preserve those notices,
and finish choices use the already recorded foil treatment approval above.
Scryfall's API documentation returned HTTP 403 during this review; the existing
catalog/cache/rate-limit path and its previously documented terms are unchanged.

The native app title and Dock icon reuse the original Baylee branding already
shipped in the bundle. No third-party logo is added. Rechecked the
[Wizards policy](https://company.wizards.com/en/legal/fancontentpolicy) on
2026-09-26: “Don’t use Wizards’ logos and trademarks.” The Baylee icon depicts
the owner's cat, moon and flowers; the existing fan-content notice remains.

## Curated evaluation decks (2026-10-01)

The fifteen lists in `data/decks/eval/` are original deck selections over
Baylee's existing implemented, tested pool. Printing references come from
the committed card headers; these files contain counts and printing
identifiers, with no images, symbols, fonts, audio or copied corpus scripts.
The repository licence and `NOTICE` continue to apply.

Checked the [Wizards policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
and [Scryfall API and image terms](https://scryfall.com/docs/api) directly:
“Tell the Community it’s unofficial.” The existing notice remains in place.
Scryfall requires: “Your software must create additional value for end-users.”
These curated archetypes supply repeatable evaluation matchups, rather than
republishing a card database. No image is added or altered and no new
third-party asset licence or policy exception is introduced.

## Feedback interface corrections (2026-10-01)

The copied-token lookup reuses existing registered token printings, matching
name, base power/toughness, colour and card types. It adds no bundled art.
Charge-counter labels sit outside the card image; stack scrollbars, attack
controls and the finite yes-series button are original interface elements.
The existing font files and their bundled SIL Open Font License notices are
unchanged. The OFL permits embedding and redistribution provided each copy
contains the copyright notice and licence (condition 2).

Checked the [Wizards policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy):
“Don’t mess with the legal notices in our stuff.” The existing unofficial
notice remains. Checked [Scryfall's image terms](https://scryfall.com/docs/api):
“Do not cover, crop, or clip off the copyright or artist name on card images.”
The full-image rendering path remains, and the counter label is outside the
print. No new asset or policy exception is introduced.

The follow-up public hand-limit badge uses only original localized interface
text and the existing font's infinity character. It sits in the player's
status area, outside card images; the same quoted rules and font licence apply.

The remaining-combat-damage button likewise uses original localized interface
text and existing fonts. It is drawn in the prompt bar outside all card images;
the reviewed policy, full-image path and bundled font licence remain applicable.

Life-total fitting changes only original status text, using the existing font
files and preserving complete card images and all notices.

Target filters are original localized controls. Choice-button previews reuse
the existing full-card image renderer and licensed image delivery, keeping
artist/copyright lines intact; the battlefield cue uses the existing hover
transform. No new external asset, font or policy exception is introduced.


Food stack presentation (2026-10-02) reuses the full registered ELD token
image and its verified Oracle sentence from
[Scryfall's token record](https://scryfall.com/card/teld/15/food).
The sentence is displayed beside the image, with no bundled artwork.
Rechecked the policy/FAQ and Scryfall page quoted above: “Don’t mess with the
legal notices in our stuff.” and “Do not cover, crop, or clip off the copyright
or artist name on card images.” Existing fonts, attribution and notices apply;
no new asset licence or exception is introduced.


Readability review (2026-10-02): larger previews, text and less-overlapping
rows change layout only, using the existing fonts and symbols under their
recorded licences. The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were rechecked: “Don’t mess with the legal notices in our stuff.”
[Scryfall API/image terms](https://scryfall.com/docs/api), retrieved directly,
require “Do not cover, crop, or clip off the copyright or artist name on card images.”
The preview still fits the entire card at its original aspect ratio; native
QA includes its bottom artist/copyright line. No new asset, symbol or legal
exception is introduced.

The follow-up camera/HUD pass uses the same bundled OFL fonts and original
geometry. It reduces decorative table margin, keeping complete card images
and notices. No additional assets or licence exceptions are needed.

Score follow-up (2026-10-02): only original note scheduling and orchestration
changed. The existing VSCO 2 Community Edition bank is unchanged. Rechecked
the [publisher's sample licence](https://versilian-studios.com/vsco-community/):
“Licensed under CC0 (Creative Commons Zero) you can do whatever you want with
these samples.” Attribution and the bundled CC0 dedication remain intact;
no third-party melody or additional recording was imported. The login fade
changes original procedural button surfaces only.

The decision clock beside each player's plate (2026-10-08) uses the `clock`
glyph (U+F017) already in the bundled Font Awesome Free font, under the
same licence line quoted below; it is drawn on our own pill on the table's
overlay, never on a card image.

Compact charge labels (2026-10-02) use the battery-half glyph already in the
bundled Font Awesome Free font, distinct from the player's energy symbol.
The [upstream licence](https://raw.githubusercontent.com/FortAwesome/Font-Awesome/6.x/LICENSE.txt)
says: “the SIL OFL license applies to all icons packaged as web and desktop
font files.” Existing font notices and embedding remain unchanged. The
label sits outside the card image; full localized counter text appears on
card hover. No new font or artwork is shipped.

The compact waiting-room pass (2026-10-02) rearranges original controls and
text using the same bundled fonts. Card thumbnails and hover previews use
the unchanged full-image path. The policy and image-term quotations above
continue to apply; there is no additional asset or licence exception.

Annotation collision placement additionally keeps text outside the complete
hover-preview rectangle. The full image and its artist/copyright lines remain
visible in the 1280×800 native comparison. This is layout arithmetic only;
no new asset, font or symbol is introduced.


## Rules-implementation policy gap found during Alpha review (2026-10-02)

The owner explicitly authorized Codex to implement the remaining Alpha cards
and their tests, overriding the model assignment in CLAUDE.md:179 for this task.
That authorization does not establish permission from Wizards.

On re-reading the [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
the answer to “Can I use all of Wizards’ IP?” expressly includes “game mechanics”
among uses requiring “our prior written permission”. This is a broader restriction
than the image/font/notice checks documented above. No such written permission
was found in AGENTS.md, CLAUDE.md, NOTICE or this document. This records a conflict
with the project's claimed policy basis, not a conclusion about copyright law.

A concrete existing example is the triggered land-tap/damage implementation in
`crates/cards/sets/1993/src/lea/manabarbs.rs:25`; completing
Power Surge would add another rules implementation. The legal guardrail (§"Guardrails for every change")
requires stopping and telling the owner when a requested change conflicts with
an explicit prohibition. Further card implementation is therefore held pending
clarification of the applicable permission or a reviewed change to that project
rule. Existing code is preserved; nothing was deployed or deleted. No broader
legal audit or claim that earlier policy checks settled this issue is implied.


### Owner decision: rules implementation as tolerated practice (2026-10-02)

The owner explicitly confirmed that this project proceeds as a tolerated grey
area, citing comparable community rules simulators, and authorized continuation.
This is acceptance of that uncertainty, not a claim of written Wizards permission
or proof that the Fan Content Policy grants the use. The quoted “game mechanics”
and “our prior written permission” restriction above remains documented beside
this decision. For this task, the owner-approved treatment is analogous to the
existing tolerated-use exceptions: continue the non-commercial rules engine and
card implementations while preserving notices, attribution and asset restrictions.
The temporary hold recorded above is lifted by this explicit owner instruction.

The resumed original-card batches 51 and 55 (2026-10-15) continue under this
owner decision. The [official policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were re-read: “Tell the Community it’s unofficial.” remains covered by the
existing notices. Rules and behavioral tests introduce no artwork, music,
font or corpus source files. The Scryfall API terms endpoint returned HTTP 403
during this check; no fresh successful read of that page is claimed, and the
existing API/image obligations remain in force.


The Black Vise completion (2026-10-02) follows that owner decision. Its new
client annotation is ordinary seat-name text in the existing licensed fonts;
full card images, notices and attribution use the unchanged rendering path.
No artwork, symbol or font asset is added.


Mana Flare (2026-10-02) follows the same owner-approved rules-implementation
exception above. It adds no assets and uses the existing mana-choice UI,
licensed fonts/symbols, complete card rendering and attribution unchanged.

Balance (2026-10-02) follows the owner-approved rules-implementation exception
above. Its keep prompt and public-choice log are plain text in the existing
licensed fonts. No artwork, font, symbol or other asset is added; the complete
card-image and attribution path is unchanged.

Gloom (2026-10-02) follows the owner-approved rules-implementation exception
above. Its cost increases and planning hints add no assets or player-facing
symbols. Card images, attribution, fonts and existing mana symbols are unchanged.

Cyclopean Tomb (2026-10-02) follows the same owner-approved rules-implementation
exception above. Its new mark-removal prompt is ordinary text using the existing
licensed fonts. No card artwork, symbols, font or other asset is added.

Creature Bond (2026-10-02) follows the owner-approved rules-implementation
exception above. The policy's instruction “Tell the Community it’s unofficial.”
([official page](https://company.wizards.com/en/legal/fancontentpolicy), checked
2026-10-02) remains satisfied by the existing project notices. This rules/test
change introduces no artwork, symbol, font or other shipped asset; the existing
Scryfall attribution and complete-image rendering path is unchanged.

Consecrate Land (2026-10-02) uses the same recorded owner exception and the
policy/asset checks above. Only card rules, engine checks and tests changed;
no new artwork, font, symbol or other asset is shipped.

Animate Artifact (2026-10-02) uses the same recorded owner exception. The
official policy and FAQ were reread; “Tell the Community it’s unofficial.”
remains covered by the existing notices. This change adds only rules and tests;
no artwork, font, symbol, image distribution or attribution behavior changes.

Nether Shadow (2026-10-02) uses the same recorded owner exception. The
[policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy) were
reread: “Tell the Community it’s unofficial.” remains covered by the existing
notices. The graveyard-order instruction is plain text in the existing licensed
fonts; no new asset or change to the image/attribution path is introduced.
The bundled Alegreya Sans and Faustina licenses state: “This Font Software is
licensed under the SIL Open Font License, Version 1.1.”

Sunglasses of Urza (2026-10-02) follows the recorded owner exception and policy
review above. Its rules and mana-planning changes introduce no shipped assets,
symbols or fonts and do not alter complete-image rendering or attribution.
The existing unofficial notice still satisfies “Tell the Community it’s unofficial.”
from the [official policy](https://company.wizards.com/en/legal/fancontentpolicy).

Sengir Vampire (2026-10-02) follows the same recorded owner exception. The
[official Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
and [Scryfall API/image terms](https://scryfall.com/docs/api) were re-read.
“Tell the Community it’s unofficial.” remains satisfied by the project notices;
“Do not cover, crop, or clip off the copyright or artist name on card images.”
remains unchanged by this rules-only completion. No assets, fonts or corpus
source files are added.

The Shift-preview correction (2026-10-02) reuses the existing image cache and
selected printing: only the requested face changes, while print id, language
and finish stay identical. No card images are bundled or newly licensed assets
introduced. The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy),
re-read today, says: “Don’t mess with the legal notices in our stuff.” The full
reverse image retains its notices just like the front. Foil continues under the
already recorded owner approval. The Scryfall API terms endpoint again returned
HTTP 403 during this check; the existing image-delivery restrictions above
remain in force, without claiming a fresh successful read of that page.
The preview's keyboard hints use the already licensed UI font and original,
simple line geometry for Shift and Option; no additional icon or font asset is
shipped, and the hints sit outside the complete card image.

Earthbind (2026-10-02) follows the recorded owner exception and today's official
policy review above. Its rules and tests add no assets, font, artwork or corpus
source files. The policy requirement “Don’t mess with the legal notices in our
stuff.” remains satisfied by the unchanged complete-image rendering path.

The remaining-25 Alpha completion pass (2026-10-02) follows the same recorded
owner exception. The [official policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were reread for this pass: “Tell the Community it’s unofficial.” is covered by
the existing notices. Oracle and rulings are fetched for local verification;
no image, font, audio or corpus source asset is added. The Scryfall API terms
page still returns HTTP 403; no fresh successful terms-page read is claimed.

The same pass extends the existing Mana-font rendering path to gameplay
prompts and error text in `hud/ledge.rs::sentence`, where brace tokens could
previously appear as literal text. No new font, glyph artwork or external
asset is added. The recorded owner exception for the Mana font in §2a applies.

## Desktop installers (2026-10-06)

The installers (`docs/releasing.md` §"Installers") add three pictures, drawn
by `baylee-tools installers art` and committed: the dmg window's
background (a gradient, eight dots, an arrow and two lines of text set in the
bundled Alegreya Sans), and the Windows `.ico` and Linux icon, both resized
from the existing Baylee brand icon. No third-party art, logo or symbol is
used. The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
was reread on 2026-10-06: “Don't use Wizards' logos and trademarks.” None is
used. “Tell the Community it's unofficial. Make it clear that your Fan
Content is not endorsed or sponsored by Wizards—i.e., unofficial.” The dmg
background says “Unofficial fan content, not affiliated with Wizards of the
Coast.”, and so does the `.deb`'s description; the installed tree is the
archive's, with its `README.txt`, `LICENSE` and `NOTICE`. The fonts' licence
says: “This Font Software is licensed under the SIL Open Font License,
Version 1.1.”; text set in them inside a picture is a document made with the
font, not the font. dmgbuild, appimagetool and dpkg only build the files.

## A rounder app icon (2026-10-08)

The owner asked for a rounder, less square icon on 08.10.2026, and reported
it missing on Windows. Every app icon
(`baylee.icns`, the Windows `.ico`, the Linux hicolor PNGs and the window
icon) is now the same Baylee brand painting, the owner's cat, cut by
`baylee-tools installers art` to a rounded square whose corners are a
plain superellipse, with transparent corners and, on macOS, a soft shadow.
The mask and the shadow are geometry computed by the script; Apple's 824 of
1024 grid is a proportion, not an Apple asset. No third-party art, logo,
template or symbol is used, so the Fan Content Policy line quoted in the
2026-10-06 entry above (“Don't use Wizards' logos and trademarks.”) holds
unchanged. The executables now carry the same icon as a Windows resource, and
their version information names the program "Baylee"; nothing in it claims
an affiliation.
Two tools put a program part of their own into what we publish: Inno
Setup's setup stub, under the Inno Setup licence (“Permission is granted to
anyone to use this software for any purpose, including commercial
applications, and to alter and redistribute it”, provided the copyright
notices it carries stay in place, which an unmodified stub does), and the
AppImage type2 runtime (MIT; its README: “a statically linked runtime …
Since the runtime is linked statically, libfuse2 is no longer required”).
Open for the owner: the runtime statically links FUSE code, whose upstream
libfuse is LGPL-2.1; what that asks of a project that redistributes the
pinned runtime binary (20251108, sources public at that tag) has not been
reviewed here.

## The front door's notices (WP1, 2026-10-07)

The shell redesign (`.claude/ux-b6/DESIGN-v5.md` §3, principle 8, owner-
approved 06.10.2026; its Q12 recommends exactly this amendment) keeps the
notices on every face of the front door at every size class, and changes
where their *full* text stands on the smaller ones:

- **Wide and Vast** (a desktop window): under the card, on a mist plate,
  the Fan Content notice **word for word**
  (`lobby::front::FAN_CONTENT_NOTICE`, pinned by
  `the_notice_is_the_policy_s_own_words`) and Scryfall's credit, set as a
  short centred paragraph; and in the window's **top-left corner**, on a
  mist plate, the source offer: its QR code, "Source code (AGPL-3.0)" and
  under it the address, the whole tile a link to it. Moved to a corner on
  09.10.2026 at the owner's request (the notices had been run into one
  squeezed line), and to the left the same day, when the owner put the
  community's Discord invitation in the top-right corner as a tile of the
  same shape (no notice the policies ask for; it is hidden below Wide):
  the same sentences, all on screen on every face, none a press away. The build
  stands under the text row on every class (`door::version_line`); it is
  no notice the policies ask for.
- **Narrow, Compact and Phone**: the **one-line colophon** on every face —
  **"Unofficial Fan Content"** (which opens About), "Card data and images
  by Scryfall", and **"Source (AGPL-3.0)"** (which opens the address); the
  build stands under the text row — and the **About** sheet, one press away from every face (the
  text row's About, and the colophon's notice), with the notice word for
  word, Scryfall's credit, the licence, the source address as text and
  link, its code, and the third-party licences.

Checked against the
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy),
reread for this change: "Tell the Community it's unofficial. Make it clear
that your Fan Content is not endorsed or sponsored by Wizards—i.e.,
unofficial." Every face says "Unofficial Fan Content" at every size; the
full notice the policy gives is in the client on every face, one press
away where a phone's height has no room for its three sentences. This is
the grey-area record §"Guardrails for every change" asks for: the policy's own notice is not on
every *screen* of a phone face, only one press from it. The owner approved
the design that does this (06.10.2026, DESIGN-v5 Q12); the PM routes this
entry to the owner for the explicit okay on the wording above. Scryfall's
attribution ("data and images provided by Scryfall") and the AGPL §13
offer (an "opportunity to receive the Corresponding Source" for every
user interacting remotely) are met on every face: the credit is on the
line itself, the offer is a press on the same line. The third-party
licences (Alegreya Sans, Faustina, Font Awesome, Mana — OFL 1.1; MTGJSON
— MIT; the Rust crates, under their own) are now named in the client
itself (About, N4-8), not only in `NOTICE`.


### Performance and partial-card completion review (2026-10-11)

The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were re-read for this work; the owner decision of 2026-10-02 above remains the
basis for rules implementation. This work changes executable rules, tests and
rendering workload without adding artwork, fonts, audio or corpus files.
The [Scryfall API terms](https://scryfall.com/docs/api) were also re-read:
“You may not simply repackage, republish, or proxy Scryfall data.”
The existing attribution, authenticated catalog and original card-image path
remain in place. Rendering fewer offscreen cards does not change their images.

The completion of Mage Siege adds the central 0/1 black Wizard token definition
and its verified [TFIN #14 identifier](https://scryfall.com/card/tfin/14/wizard).
Only the identifier and independently implemented rules enter the repository.
The existing client image-fetch path and attribution apply; the image-integrity
rule quoted above from the [Scryfall API terms](https://scryfall.com/docs/api)
continues to apply to this token too. No image or corpus file is distributed.

The next completion batch registers the verified [TMH3 Servo](https://scryfall.com/card/tmh3/33/servo),
[TFRC Phyrexian Mite](https://scryfall.com/card/tfrc/16/phyrexian-mite), and
[TFDC Phyrexian Germ](https://scryfall.com/card/tfdc/4/phyrexian-germ) identifiers.
Their characteristics and abilities were checked against those API printings.
The existing Scryfall attribution and original image-fetch path remain in use;
no artwork is committed. Serpent Generator's colorless artifact Snake has no
matching token printing in the checked catalog, so it has no image identifier
and uses the existing rules-face fallback. It never borrows an image depicting
a different Snake's colors, types or abilities.

Batch 26 completes four existing card definitions and corrects the death-return
path of two others without adding media, printing identifiers or corpus files.
The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were checked again; “Don’t mess with the legal notices in our stuff.” continues
to apply. Attribution and the existing original-image path are retained. Rules
implementation continues under the explicit owner decision above, without a
claim of new permission from Wizards. No additional asset licence is needed.

Batch 27 implements the existing Starting Town, Halfdane, Hazezon Tamar and
Giant Slug definitions using the current Comprehensive Rules, including
603.7b-e for delayed triggers and 612.1/612.3 for text and granted abilities.
It adds no media, printing identifiers, copied scripts or external assets;
the policy review and owner decision recorded above continue to apply.

Batch 28 completes Field of Dreams, Revelation, Dream Coat and Alchor's Tomb.
Dream Coat's permanent color change and allowed combinations were checked
against the official rulings served by [Scryfall](https://api.scryfall.com/cards/07edbbf4-c3d6-4ec1-ae9b-4ae202fb6998/rulings),
and against CR 105.4, 303.4m and 608.2h. Public hand browsing uses the existing
card text and image paths; this batch introduces no assets or copied scripts.
The policy review and explicit owner decision above continue to apply.

Batch 29 completes Urza, Lord High Artificer, Cori Mountain Monastery and Nivix,
Aerie of the Firemind. Nivix's duration and normal payment/timing restrictions
were checked against the official rulings served by
[Scryfall](https://api.scryfall.com/cards/a025a42d-cbcc-4bd2-9331-5c7dc677da20/rulings).
The current Comprehensive Rules supply 400.7, 514.2, 601.3e and 614.10a for exact
card identity, cleanup, alternate spell characteristics and skipped turns.
No media, printing identifiers or corpus scripts are added. The existing policy
review and explicit owner decision continue to apply.

Batch 30 completes Birgi, God of Storytelling // Harnfel, Horn of Bounty.
The [official rulings](https://api.scryfall.com/cards/44657ab1-0a6a-4a5f-9688-86f239083821/rulings)
confirm that Birgi's trigger uses the stack, boasting still requires attacking,
and Harnfel grants ordinary play permissions independent of its source's later
presence or controller. CR 602.5b, 702.142a and 514.2 govern the activation tally,
boast restriction and mana-retention lifetime. This uses the existing card
printing and adds no assets or external scripts; the policy review and owner
decision recorded above continue to apply.

Batch 31 completes Planar Nexus, Nearby Planet, Teferi's Isle, The Grey Havens,
Plaza of Heroes and Skycoach Waypoint using existing printings. The official
[Nexus rulings](https://api.scryfall.com/cards/28603c1c-f9b4-4001-bc56-d1453d5cacf5/rulings)
confirm its interaction with the Urza lands. The
[Nearby Planet rulings](https://api.scryfall.com/cards/da785d1b-6b90-4b65-9efb-d7f329405318/rulings)
state: “Nearby Planet can't be tapped for {C}.” Its five basic land subtypes
supply the corresponding colored mana abilities. CR 604.3, 502.1 and 723.3a
were checked in the current Comprehensive Rules for CDAs, simultaneous phasing
and preparation. This batch adds no assets, printing identifiers or corpus
scripts; the existing policy review and explicit owner decision remain applicable.

The preparation correction follows CR 723.2b, 723.3 and 723.3c in the
[2026-11-06 Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt).
Prepare characteristics are copiable, the physical card cannot be cast using
its inset characteristics, and the designated permanent creates a persistent
copy in exile. Fatehold Chronologist / Peer Review and Emeritus of Woe keep
their existing printings; this correction adds no art, external scripts or
other assets. The policy review and owner decision above remain applicable.

Batch 32 completes Hall of Tagsin, The Great Mound, Junktown and Sokenzan,
Crucible of Defiance. Token characteristics were checked against the official
Scryfall records for [Powerstone](https://api.scryfall.com/cards/d45fe4b6-aeaf-4f84-b660-c7b482ed8512),
[Vibranium](https://api.scryfall.com/cards/7f9e9b3a-c515-449a-95da-ee3f5175b74f),
[Junk](https://api.scryfall.com/cards/62c4a6f6-6425-4c0c-b35a-880fcab42aad) and the
[ordinary Spirit](https://api.scryfall.com/cards/c672ee51-0e77-463f-8586-191b413c44dd).
CR 111.10w defines Vibranium; CR 205.3g includes Heartwood, Lander, Mutagen and
Vibranium, which the current Scryfall artifact-type catalog omits. Codegen
supplements those names without modifying the cached API response or reassigning
any existing subtype ID. Only rules data and existing printing identifiers are
added; no images, audio or corpus scripts are copied. The Fan Content Policy
review, Scryfall terms and explicit owner decision recorded above apply.

Batch 33 completes Country Roads, Reef Roads, Rocky Roads, Foul Roads, Wild
Roads and Realm of Koh. The token definitions use the verified Scryfall records
for the [Aetherdrift Pilot](https://api.scryfall.com/cards/8672d795-04f9-4089-9c92-6d6ff628da12)
and [Realm of Koh Spirit](https://api.scryfall.com/cards/f59eba51-458a-40e0-b754-999f91d5d839).
Crew and saddle follow CR 702.122a-b and 702.171a-c in the
[current Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt),
including the noncopiable, temporary saddled designation and payment-only
Pilot power bonus. Only rules data and existing printing identifiers are added;
no artwork or external scripts are copied. The policy review, Scryfall terms
and explicit owner decision above remain applicable.

Batch 34 completes the existing Ur-Drago, Lord Magnus and Detection Tower
printings. CR 609.4 in the
[current Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)
states: “This applies only to the stated effect.” Their as-though permissions
therefore leave the landwalk and hexproof abilities intact. CR 702.11b-c and
702.14c define the affected targeting and blocking restrictions. No assets,
printing identifiers or external scripts are added; the policy review and
explicit owner decision recorded above continue to apply.

### Counter rules and completed cards, batch 35 (2026-10-11)

The eight card implementations add original rules code and retain their
existing Oracle/Scryfall headers; no new art, recordings, fonts or corpus
source are shipped. The existing fan-project authorization and Scryfall
data handling documented above continue to apply.

The primary [Comprehensive Rules, 2026-11-06](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)
say in CR 613.7c: “Each counter receives a timestamp as it’s put on an object or player.”
Keyword counters therefore enter the normal layer ordering (122.1b), hone
counters apply independently of Equipment abilities (122.1j), and counter
limits apply both to placement and to excess-counter state-based actions
(122.4, 704.5r). Source and attachment last-known information follows 608.2h;
returning permanents retain no previous incarnation's turn-start marker
(400.7). The source file was inspected locally against that published edition.

Batch 36 completes the existing Mikaeus, the Unhallowed, Nim Deathmantle and
Borg Queen, Perfection Manifest printings using original engine code. The
existing policy review and owner authorization above cover these unchanged
headers and identifiers; no artwork, recordings or corpus code are added.
The [current Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)
provide the rules basis: 603.10a for pre-departure abilities, 702.93a and
702.79a for return-keyword counter conditions, 400.7 for incarnation identity,
and 611.2e for characteristic changes applied simultaneously with entry.

Batch 37 completes the existing Fire // Ice, Pyrotechnics and Shatterskull
Smashing printings with original rules code and unchanged identifying
headers. No new assets or corpus source are distributed; the existing
policy review and owner authorization above still apply.
The primary [Zendikar Rising release notes](https://magic.wizards.com/en/news/feature/zendikar-rising-release-notes-2020-09-10)
state: “If X is 6 or more, you divide twice X damage”. Accordingly, the
engine announces the doubled total before costs, preserves each chosen
share through copying and retargeting, and never redistributes an illegal
target's lost share. CR 601.2d, 603.3d, 608.2b and 707.10 govern the shared
implementation, checked against the current published rules cited above.

Batch 38 completes the existing Brain Freeze, Flusterstorm and Storm-Kiln
Artist printings with original rules code and unchanged identifying headers.
No assets or corpus code are added; the existing policy review and owner
permission above still cover this work. The primary
[Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt),
checked in the published text, define the storm cast trigger and earlier-spell
count in 702.40a, and distinguish copying from casting in 707.10. Each copy
retains its original decisions and offers independent target changes.

Batch 39 completes the existing nine discard/connive/recruit printings with
original rules code and their identifying headers retained. The existing fan
policy review and recorded owner permission above still apply. The only added
presentation metadata is the identifier for the matching white 1/1 Human Soldier,
[THOB token 2](https://scryfall.com/card/thob/2/human-soldier), verified against
Scryfall's API on 2026-10-11. No image or corpus source is added to the repository.
The [published Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt)
state in 701.50e: “If a permanent would connive 0, no connive event occurs.”
Sections 701.50a–f and 701.70a govern connive and recruit, 701.9c governs undefined
characteristics of unrevealed hidden-zone discards, 113.6k allows hand discard
triggers, and 101.4 governs simultaneous choices and actions. These sections were
read in the published text rather than inferred from reminder text.

Batch 40's counter foundation extends existing card printings with original
rules code and retains their identifying headers. The fan-policy review and
recorded owner permission above continue to apply; no art, font, audio or corpus
source is introduced. Counter behaviour was checked against the
[published Comprehensive Rules](https://media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt):
122.6a assigns the placing player, 701.34a defines proliferate, and 614.16 limits
replacements worded around effects to the relevant placement events. The
[Modern Horizons 3 release notes](https://magic.wizards.com/en/news/feature/modern-horizons-3-release-notes)
confirm that energy is a persistent player counter resource and that a payment
requires the specified number of counters.


Batch 45's rules work was reviewed on 2026-10-12 against the
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
and [Scryfall API and image terms](https://scryfall.com/docs/api). The former
requires: “Don’t mess with the legal notices in our stuff.” The latter states:
“You may not simply repackage, republish, or proxy Scryfall data.” Existing
attribution and the original card-image path remain intact. The recorded owner
decision above continues to govern independent rules implementation. This batch
adds no artwork, audio, fonts, or corpus source. Its Jace token has an original
rules definition and uses the existing text fallback without an image identifier.
Rules were checked against the published September 25, 2026 Comprehensive Rules
and the cards' Wizards rulings served through Scryfall, including the distinct
requirements for casting card copies, escape, entry counters and outside-game
choices. Scryfall's documentation returned HTTP 403 to the web reader; the same
page was successfully retrieved directly before this review was recorded.

Batch 46's in-progress implementation was reviewed on 2026-10-12 against the
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
and [Scryfall API and image terms](https://scryfall.com/docs/api). Wizards states:
“Don’t mess with the legal notices in our stuff.” Scryfall requires:
“Your software must create additional value for end-users.” The existing owner
permission recorded above continues to govern independent rules implementation.
The new printing facts describe rule-relevant watermarks, silver borders and
acorn stamps; they introduce no artwork or copied corpus implementation.
Cryptic Spires' circles are player choices outside the unmodified card image.
Scryfall's page returned HTTP 403 to the web reader but its official HTML was
successfully read directly; quotes were checked against that response.

The [Lost Caverns of Ixalan release notes](https://magic.wizards.com/en/news/feature/the-lost-caverns-of-ixalan-release-notes)
confirm that Myriad Pools copies casting decisions, retains the recipient's
counters and other noncopy effects, and causes no new battlefield entry.
The implementation therefore retains exact original spell incarnations for
later copies and separately restores temporary copied rules and decisions.


### Speed display and generated-card test pilot (2026-10-15)

The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy) were reread: “Tell the Community it’s unofficial.” Existing unofficial notices, attribution and the owner decision on rules implementation above remain in place. The Raceway implementation and Destroy Evil / Nature's Claim tests introduce no copied implementation, imagery, recordings or fonts. The speed display uses ordinary text and numerals in the existing licensed font. Scryfall's API documentation returned HTTP 403 during this check; cached card data were used, and no new API consumption or image handling is introduced.

- 2026-10-15, 32-card Oracle-blind test trial: behavioral tests and generated rule bindings only; no new card images, symbols, audio, or corpus source are distributed. The existing owner-approved rules-implementation exception remains applicable. The Fan Content Policy requirement “Tell the Community it’s unofficial.” remains satisfied by the existing unofficial fan-project notice (https://company.wizards.com/en/legal/fancontentpolicy). Agony Warp's independent-target behavior was checked against Wizards' Modern Masters 2015 release notes (https://magic.wizards.com/en/news/feature/modern-masters-2015-edition-release-notes-2015-05-12); corpus lookup stays external and generation remains through xtask.

### 2026-10-18 — Completing mutate, venture and Hanweir meld

Independent rules code completes Gemrazer, Dungeon Descent and Hanweir Battlements,
and adds Hanweir Garrison with its identifying header. No corpus implementation,
card image, font, icon or audio is copied into the repository. Dungeon room names
and choices use the existing text renderer; card images use the existing Scryfall
pipeline without alteration. The owner-approved rules-implementation decision
above continues to apply.

The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were checked: “Tell the Community it’s unofficial.” Existing notices and credits
remain in place. The [Scryfall API/image terms](https://scryfall.com/docs/api)
returned HTTP 403 to both the web reader and direct HTTP access during this check;
that access failure is recorded rather than presented as a fresh verification of
those terms. Existing Scryfall licensing decisions and delivery restrictions above
remain applicable; no new distribution or image treatment is introduced.

### Lobby discovery refinement (18.10.2026)

This change draws original UI geometry, text, borders and transitions with the
existing licensed font stack. No new art, symbol, font, audio or card-image
asset is introduced. The [Wizards Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were checked: “Tell the Community it’s unofficial.” and “Don't mess with the
legal notices in our stuff.” The existing disclaimer/source links and card-image
pipeline remain in place; existing Scryfall image and font licence checks above
continue to apply.

### 2026-10-19 — Tour visibility at fractional Windows scale

The tour fix changes placement of our own UI bubble and adds development
diagnostics. Existing fonts, artwork, card images and notices are unchanged;
no recorded system audio is shipped. The
[Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were reread: “Tell the Community it’s unofficial.” The existing notice remains.
The [Scryfall API/image terms](https://scryfall.com/docs/api) returned HTTP 403
in this check; no new image usage or distribution is introduced, and the
existing decisions above continue to apply.

### 2026-10-24 — Shared translucent navbar and compact deck controls

The navbar and deck controls use original UI geometry and the existing
unmodified Font Awesome font for action icons, under the bundled SIL OFL 1.1
(`crates/baylee-client/assets/fonts/licenses/OFL-FontAwesome.txt`, `NOTICE`).
No artwork, card-image treatment, corpus source or font asset is added.
The [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy)
were reread: “Tell the Community it’s unofficial.” Existing notices and credits
remain. The [Scryfall API/image terms](https://scryfall.com/docs/api) returned
HTTP 403 during this check; this change introduces no new image or API usage,
and the existing licensing decisions above remain applicable.

### Baylee memorial · 26 October 2026

The owner explicitly requested freely usable repertoire and a memorial album
using his five supplied cat photographs. The revised menu performance uses
complete **public-domain Mutopia editions** of Debussy's *Clair de lune*
(Keith OHara, after E. Fromont 1905) and Satie's *Gymnopédie No. 1* (Evin
Robertson). Edition pages and source hashes are in `art/music/memorial/`.
The [Debussy edition](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1778),
[Satie edition](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=37), and
[Mutopia terms](https://www.mutopiaproject.org/legal.html) identify these
particular editions as public domain; checked 26.10.2026. This is the owner's
documented exception to the original-only tune rule. The earlier OpenScore
Lieder arrangement and its source files have been removed. No Yiruma melody
or recording is used; the reference described the desired mood.

New grand-piano samples are **Osiris Piano**, Versilian Studios/Karoryfer,
[Yamaha C2, CC0](https://shop.karoryfer.com/pages/free-osiris-piano). The
[publisher's sample policy](https://shop.karoryfer.com/pages/free-samples)
confirms CC0; checked 26.10.2026. Files are pinned to
`sfzinstruments/Osiris_Piano@18c6afccb60cff458edbf7c394571783e074e1e9`.
Full stereo solo-violin/cello recordings use the existing approved
`sgossner/VSCO-2-CE@440300901dfe9275fd84e0b7763af1f8443ae62e` CC0 collection;
its [publisher page](https://versilian-studios.com/vsco-community/) was rechecked.
Both unmodified legal texts are shipped in `assets/chamber/`; recording credits
remain in NOTICE. The preparation manifest pins every original hash, output
hash, source rate and velocity layer. Python soxr (LGPL-2.1-or-later) is an
offline authoring dependency only; no soxr code or binary is shipped in Baylee.
The runtime newly performs notes from the scores; it does not copy a finished
performance. All game compositions and their sample-bank licences are unchanged.

The [Wizards Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
was rechecked the same day. Existing fan-content notices remain. The new images derive from the
owner's authorized references and original image-generation calls. No Wizards
artwork/audio, third-party game art or new Scryfall request is introduced.
Photograph derivatives omit location and capture metadata. Existing fan-content
and source notices remain visible and unchanged.

### Tavern music and the vista loops · 10 November 2026

PR #420 replaced the memorial's music at login and in the lobby with four
tavern pieces: *Greensleeves*, *Scarborough Fair*, *Si Bheag, Si Mhor*
(Turlough O'Carolan) and *Kemp's Jig* (Playford's *The English Dancing
Master*, 1651). They are traditional or 16th- and 17th-century melodies,
public domain by age. Their notes are written into our own score data
(`crates/baylee-client-core/src/music/score/memorial.rs`) and played by our
own orchestra on the existing CC0 banks; no recording is bundled. The PR
named no source edition, so none is recorded here.

The owner kept them (10.11.2026), knowing that *Greensleeves* and
*Scarborough Fair* are on `art/music/avoid.json`. That list guards the
original game suites. Like the Mutopia editions before them, these four are
the owner's documented exception for the login and the lobby; the game
suites stay original. The Debussy and Satie editions above no longer play.

The two vista loops (`scenes/world-loop.mp4`, `scenes/tavern-loop.mp4`) were
AI-generated by the owner (owner, 10.11.2026). Per #420 they were upscaled
to 3840 × 2160 at 60 fps with Topaz Video AI and cross-faded into seamless
loops; `art/baylee/README.md` lists them with their stills. They show no
Wizards artwork and no other game's art; a shader comment that named a
third party's game world was neutralised in the review. Neither change adds
a Scryfall request, card image, symbol or font. This entry re-reads no
policy page: the Fan Content Policy quotation in §5 ("Don't use Wizards'
Video or Music in your Fan Content.") is from 10.10.2026, and no Wizards
video or music is used.

### The vista loops as AVIF, and their decoder · 12 November 2026

The two loops now ship as AVIF image sequences inside the client's binary
(`crates/baylee-client-table/src/vista/loops/world.avif`, `tavern.avif`:
1280 × 720, 30 frames a second, about a megabyte each). They are the
owner's same two loops and nothing else: each was made from its 3840 × 2160
master with one `ffmpeg` call (SVT-AV1; `art/baylee/README.md` has the
command), and the masters moved from `assets/scenes/` to `art/baylee/loops/`,
so the 114 MB of `.mp4` no longer go into a package. No frame was drawn,
generated or borrowed for this; they show no Wizards artwork and no other
game's art, as the entry above records. The client no longer starts a
player's `ffmpeg`.

The decoder is `re_rav1d` 0.1.3 (the maintained Rust port of dav1d; BSD-2-Clause,
as dav1d is), built with its ARM64 NEON assembly on `aarch64` (scalar 8-bit on
other native targets) behind `crates/baylee-avif`. It is one of "the Rust crates,
under their own" licences that `NOTICE` and the client's About name; `deny.toml`
allows BSD-2-Clause already. AV1 and AVIF are the Alliance for Open Media's
royalty-free formats. Shipped scene loops use the streaming `Player` (`Bounds::SHIPPED_LOOP`),
while untrusted avatars go only through the pure-Rust `Sequence::read` path (`Bounds::PICTURE`)
inside the client's process. Since 19.11.2026 (the PM's decision, for the owner's
request that moving profile pictures move in the client too) their frames are
decoded by `Player` in a child process of the client's own executable
(`--picture-frames`, `crates/baylee-client/src/portraits/helper.rs`): the file
read and bounded by the parent first, nothing but RGBA of the expected size
taken back, the child killed and reaped at its deadline. A damaged or hostile
stream costs one picture, never the client. The decoder, its licence and what
it reads are unchanged; another player's picture is Central's re-encoding of
an upload, shown as Central serves it (`docs/client.md` §"Profile pictures").
Neither change adds a Scryfall request, a card image, a symbol or a font. This entry
re-reads no policy page.

### Original Tower inventory portraits · 15 November 2026

The table/preview follow-up reuses these same locally shipped portraits and
original rarity settings inside unused areas of the native items' procedural
faces. Names, types and rules remain visible. Only compiled original token
identities qualify; printed cards, hidden faces and unknown identities never
receive these illustrations. No new asset, download path or policy permission
is introduced by this reuse.

The token-workshop addition supplies four original generated portraits (Seed
Cradle, Swarm Banner, Harvest Wheel, Root Reservoir), without external reference
images. Exact prompts and source/target paths are in
`art/baylee/tower/token-portraits-generation.json`. Their sixteen original artifact
definitions use no Oracle/Scryfall identity and retain the procedural table face.
The same day's check re-read the [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
including “Tell the Community it’s unofficial.” Existing notices remain. Scryfall's
image documentation returned 403; no new download path or borrowed asset is added.

The life-workshop addition uses four further original generated illustrations:
Spring Chalice, Hearthstone, Blood Amber and Life Coil, with no external image
references. Their prompts/provenance are in `art/baylee/tower/life-portraits-generation.json`.
The sixteen original native artifact definitions have no Oracle or Scryfall
identity; their on-table rendering uses the existing procedural text face.
The inventory portraits ship locally. No copied third-party art is added.

At the owner's explicit request, seven original fantasy item illustrations were
generated with the built-in image-generation tool: Heartwood, Satchel, Compass,
Grove, Healing, Mana and Mythic elixirs. No existing game's art or reference
image was supplied. They contain no Wizards logos, card images, fonts or copied
interface elements. Generated alpha PNGs ship in the client's own asset bundle;
the exact prompt set and source paths are in
`art/baylee/tower/portraits-generation.json`. The UI's original rarity settings
and the existing unofficial fan-content notice remain in place.

The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
was re-read during this work on 15 November. This asset addition does not change
the previously documented owner decision about the rules implementation, and
does not claim third-party permission or legal approval.

### 4K 60 fps vista loops and public-domain classical/tavern score overhaul · 16 November 2026

At the owner's request (15–16.11.2026), the two front-door and lobby vista loops
were regenerated from the owner's supplied 720p/24p clips (`login.mp4`,
`lobby.mp4`): optical-flow closed and interpolated to 60 fps with Topaz Video AI
(`apo-8`), super-resolved to 3840 × 2160 with `4x-ClearRealityV1` (SPAN),
stripped of audio (`-an`), saved as seamless endless masters
(`art/baylee/loops/world-loop.mp4`, `tavern-loop.mp4`), exported as
colour-matched 3840 × 2160 frame-0 stills (`assets/scenes/baylees-world.png`,
`tavern-lobby.png`), and encoded with SVT-AV1 into compact 3840 × 2160 60 fps
AVIF sequences (`crates/baylee-client-table/src/vista/loops/world.avif` 30.95 MiB,
`tavern.avif` 31.11 MiB; `art/baylee/README.md` records the exact commands).
They show no Wizards artwork and no third-party game art.

Also at the owner's request (15.11.2026), the runtime Login (`Movement::Title`),
Lobby/Deckbuilder (`Movement::Lobby`), five D-centric table suites
(`score/manuscript.rs`), and three outcome cues (`Victory`, `Defeat`, `Draw`)
were newly arranged in Rust (AGPL-3.0-only) after worldwide-public-domain
compositions whose authors died more than 100 years ago and whose underlying
musical works were published before 1905 (replacing the 10.11.2026 *Greensleeves*
and *Scarborough Fair* exception):

- **Gaspar Sanz** (1640–1710), *Españoleta*, from *Instrucción de música sobre la guitarra española* (1674).
- **Johann Sebastian Bach** (1685–1750), *Suite in E minor, BWV 996: V. Bourrée* (c. 1712) and *Prelude in C minor, BWV 999* (c. 1720).
- **George Frideric Handel** (1685–1759), *Suite in D minor, HWV 437: IV. Sarabande* (1733).
- **Fernando Sor** (1778–1839), *Study in B minor, Op. 35 No. 22* (1828).
- **Ludwig van Beethoven** (1770–1827), *Symphony No. 7 in A major, Op. 92: II. Allegretto* (1812).
- **Modest Mussorgsky** (1839–1881), *Pictures at an Exhibition: Promenade* and *The Great Gate of Kiev* (1874).
- **Antonín Dvořák** (1841–1904), *Symphony No. 9 in E minor, Op. 95 ("From the New World"): II. Largo* and *IV. Allegro con fuoco* (1893).
- **Edvard Grieg** (1843–1907), *Peer Gynt Suite No. 1, Op. 46: II. Åse's Death* (1875 / 1888).
- **Francisco Tárrega** (1852–1909), *Lágrima* (1891) and *Adelita* (c. 1901).
- **Erik Satie** (1866–1925), *Gnossienne No. 1* (1890).

No third-party audio recording, MIDI transcription, commercial edition, soundfont,
or synthesizer preset was imported for this overhaul. The physical-modelled
Acoustic Tavern Guitar (`orchestra/plucked.rs`: waveguide strings, soundboard
resonators, sympathetic open-string filters) and the hybrid orchestral synthesizer
voices (`orchestra/synth.rs`: French horn swell, bowed string ensemble pad,
celesta, and Bessel-modal kettle drum) are original native 48-kHz Rust DSP code
under AGPL-3.0-only. Recorded acoustic layers continue to use exclusively the
existing pinned, hash-verified CC0 1.0 collections (`sgossner/VCSL`,
`sgossner/VSCO-2-CE`, `freepats/bagpipe`, and `sfzinstruments/Osiris_Piano`)
already documented above. All 75 suite phrases and all 6 sign-in/tavern sheet
arrangements pass the six-directed-interval check against `art/music/avoid.json`;
no Wizards, Blizzard, film, or game soundtrack material is used. Neither change
adds a Scryfall request, card image, symbol or font.

### Pictures for generated tokens · 17 November 2026

Tokens a reader wrote out of the card-script reference had no picture and were
drawn as text faces. `cargo xtask token-pictures` now holds each of them against
the token printings MTGJSON's deck archive lists (the gitignored
`data/mtgjson-cache/AllDeckFiles.tar.gz` that `decks-import` already reads; the
tool never downloads) and writes an exact match, and only an exact match, into
`crates/cards/src/tokens/printing_rows.rs`: name, card types, supertypes,
subtypes, colours, power, toughness and a rules box of nothing but the token's
keywords. A token with abilities of its own, or with no printing that matches
every characteristic, keeps its text face; it never borrows a picture of a
different token, the rule the Serpent Generator Snake entry above set. The first
run matched 60 of 223 generated tokens (MTGJSON build 5.3.0+20261113). The
local card catalog was empty on this machine and keeps no colours, so it was not
a source.

Only the identifier, set code and collector number are kept, under MTGJSON's
MIT licence, whose notice `NOTICE` carries and now names this file too. No image
is committed: the client fetches the picture through its existing whole-image
path from `cards.scryfall.io`, with the existing attribution and image-integrity
rules. The [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy)
was re-read on 17 November: “Tell the Community it’s unofficial”. The existing
unofficial notices remain. Scryfall's image documentation
(`https://scryfall.com/docs/api/images`) returned HTTP 403 again, so its wording
was not newly verified and is not quoted here; the rules recorded in §3 stand.
This records the change, not a broader legal approval.

### Pictures for tokens with abilities · 6 December 2026

`cargo xtask token-pictures` no longer skips a generated token only because it
has abilities. Such a token is matched when a token printing agrees on every
characteristic above and its rules box says exactly the token's keywords plus
the printed sentence the registry already keeps for each of its abilities
(`baylee_cards::tokens::ability_text`), word for word after case, whitespace,
reminder text and the token's own name ("this creature", "this artifact") are
normalised. An ability with no sentence on record, or any difference in the
words, still leaves the token with its text face. Two definitions of one and
the same token (every characteristic and ability equal, such as the
hand-written and the generated Servo) now share one printing instead of one of
them going without; two different tokens still never wear one printed card, and
no token borrows the picture of another. Rows an earlier run chose are kept; a
run only adds.

Nothing else changes: the sources are the same (MTGJSON's deck archive and
Scryfall token metadata), only identifier, set code and collector number are
committed, and the client fetches the picture through its existing path from
`cards.scryfall.io`. This records the change, not a broader legal approval.

The Scryfall token metadata was fetched the same day with the owner's
explicit agreement: `token-pictures --scryfall <file> --fetch` pages through
the public `/cards/search?q=layout:token&unique=prints` route at the existing
rate limit, follows a next page only on the API's own origin, and keeps the
result as a gitignored cache (`data/scryfall-cache/`). No image and no rules
text is committed. With it the table grew from 409 to 511 rows (Lander and the
Rats with abilities among them).

### Token metadata refreshed · 17 December 2026

With the owner's explicit agreement of 17.12.2026 ("Ja", in the PM's session),
`token-pictures --scryfall <file> --fetch` paged through the public
`/cards/search?q=layout:token&unique=prints` route again, at the existing rate
limit and on the API's own origin only: 3095 token printings, kept as the
gitignored cache `data/scryfall-cache/`. Sources unchanged (MTGJSON deck archive
and that cache); no image and no rules text is committed, only identifier, set
code and collector number. The run added one row (Tribble, 511 to 512 rows).

Two reports (01a27585 Jellyfish, 01a27552 Cursed Role) asked for pictures
that the route does not hold: it lists no Jellyfish token, and the Wilds of
Eldraine Roles are not `layout:token` but `flip` cards that carry two Roles each
("Wicked // Cursed", "Monster // Sorcerer", ...), found by a one-off
`type:Role is:token include_extras=true` lookup of six records. Such a card
stands for two tokens, so no Role wears one; the matcher's plain-token layout
check already refuses it and a test now says so. Both tokens keep their text face.
This records the change, not a broader legal approval.

### New 4K vista loops · 18 November 2026

At the owner's request (17.11.2026: the 16.11. loops were poor in image
quality and did not close), both vista loops were made anew. The owner
supplied the two paintings (`login_img.jpeg`, `lobby_img.jpeg`) and paid for
the generations with the owner's own account on Artlist's AI toolkit; nothing here
comes from Artlist's stock catalogue (footage, music or otherwise).

- **Stills.** Both paintings were enlarged to 4K with an image model there
  (shown as "Nano Banana Pro"). The gate got glowing runes and leaves on the
  wind. The tavern's playing cards got frames and backs of their own design:
  no Wizards card frame, card back, mana symbol or real card is shown, and
  the cards carry no legible text.
- **Clips.** Each still was animated natively at 3840 × 2160 by an
  image-to-video model there (the world: shown as "Omni 1.2", start frame
  only; the tavern: shown as "Kling 3.0", the still as start and end frame),
  from prompts written for this project. The untouched downloads are kept as
  `art/baylee/loops/world-source.mp4` and `tavern-source.mp4`.
- **Loops.** Our own processing closes them (a cross-fade for the world, the
  model's own return to its start pose for the tavern), interpolates them to
  60 fps with Topaz Video AI (the owner's licensed copy) and encodes them with
  `ffmpeg` and SVT-AV1; `art/baylee/README.md` records every command. No
  frame is upscaled any more: 4K is the clips' native size.

What was read, and what was not: Artlist's Terms of Use (the section on AI
output, read 17.11.2026) claim no ownership of what a user generates and do
not restrict its commercial use; they say such output may not be protectable
by copyright, and that it must not be used to train AI models. The terms of
the model providers behind the toolkit were **not** read. The clips are
therefore recorded as AI-generated material of uncertain copyright status
that the owner may use here, not as works we hold exclusive rights in; no
licence of ours (AGPL-3.0-only for code) is claimed to make them exclusive.
They show no Wizards artwork and no other game's art, add no Scryfall
request, card image, symbol or font, and no Wizards video or music is used.
This records the change; it is not a broader legal approval.

### Donations · 18 November 2026

The owner set up three places where people can give money towards what the
work costs him (servers, domains, the AI and development tools): GitHub
Sponsors, Liberapay and Ko-fi, each under his developer name (AceVik), not
under the project's. The repository names them in `.github/FUNDING.yml` and
in both READMEs; the Central website and the client are to show them too.

What was read: Wizards' Fan Content Policy at
`company.wizards.com/en/legal/fancontentpolicy`, fetched 18.11.2026 (the
page says it was last updated on 15 November 2017). Its first rule forbids
making anybody pay, subscribe or register by e-mail to reach fan content,
and in the same breath allows subsidising it with sponsorships, ad revenue
and donations as long as that does not get in the way of the community's
access. Its sponsorship rule asks that Wizards is not associated with a
sponsor in any way. Its FAQ answers the question directly: recouping costs
through “donations on sites like Patreon” is fine while the content stays
free and the policy is followed.

What follows for every place the donations are shown:

- **Nothing is sold.** A donation buys no feature, no advantage in a game, no
  earlier or exclusive access, no badge, no cosmetic and no name on a list:
  there are no reward tiers, and no donor is named or thanked in the game,
  on the website or in the repository. Clause 2 above (the service is and
  stays completely free) is unchanged by this.
- **Wizards stays out of it.** No sentence, picture or screen puts Wizards,
  Magic or a card beside a request for money, and the fan content notice is
  not part of a donation text. The request is for the developer's costs.
- **It is a gift to a private person**, not a payment to a company and not a
  charitable donation: where there is text, it says that donations are not
  tax-deductible. Whether and how such gifts are taxed is the owner's
  question for a tax adviser, not something this file decides.
- **Other people's money data stays with the platforms.** Payment runs
  through GitHub, Liberapay (Stripe, PayPal) and Ko-fi (Stripe, PayPal);
  Baylee's programs take no payment and learn no donor's name. If a goal's
  progress is shown, it is a sum the platforms publish or report, never a
  list of who gave.

The words “non-commercial” in the READMEs, `NOTICE` and this file keep
their meaning: nothing is sold and nobody is charged. Donations that go
towards costs do not change that, and the policy this project depends on
says so itself. This records the change and the reading it rests on; it is
not legal or tax advice.

### Generated token & emblem printing identifiers · 1 December 2026

Extended `crates/cards/src/tokens/printing_rows.rs` (398 of 597 generated
tokens, via `cargo xtask token-pictures --scryfall ... --write`, keeping the
exact-characteristic match rule and never borrowing a mismatched token's
picture) and added `crates/cards/src/emblems.rs` (45 official printed emblem
identifiers matched to compiled `CreateEmblem` cards). Only Scryfall UUIDs,
set codes and collector numbers are committed — no images, rules text or
prices — and the client fetches whole images at runtime from
`cards.scryfall.io` under the existing §3 rules and Fan Content Policy notices.
This records the change; it is not a broader legal approval.

### The assistant's deck import reads pasted text, not deck sites · 2 December 2026

The assistant (`docs/client.md` §"The assistant") was asked to import decks
from a link, with Baylee Central fetching the page. The deck sites' own terms
were read first, on 2 December 2026:

- [Moxfield's Terms of Service](https://moxfield.com/help/terms) (effective
  9 July 2026, §4c): a visitor may not "use any robot, spider or other
  automatic device, process or means to access the Site for any purpose,
  including monitoring or copying any information or material on the Site,
  except as expressly approved by Moxfield".
- [Archidekt's Terms of Use](https://archidekt.com/terms) (Acceptable Use
  Policy): a visitor may not "use software or automated agents or scripts
  … to generate automated searches, requests, or queries to the Site".
- [MTGGoldfish's Terms of Use](https://www.mtggoldfish.com/policies/terms-of-use):
  "You may download or copy the contents and other downloadable materials
  displayed on the Website for your personal use only"; its `robots.txt`
  closes `/deck/download*` to every crawler.
- TappedOut answered with a browser challenge and Scryfall's documentation
  with HTTP 403; neither was read.

A fetch by Central is an automated request, so for Moxfield and Archidekt it
is clearly forbidden, and MTGGoldfish is at best a grey area. Decided (PO,
2 December 2026, on the owner's standing rule that a grey area needs his
explicit okay): the import takes text the player pastes, the export any of
these sites offers its users, and Central's model reads it, prints included
(set code and collector number). Nothing is fetched from a deck site. A URL
import for one site may follow only when its terms allow it or the owner
frees a grey area here, with the rule quoted.

### Public deck export files · 12 December 2026

The desktop import can read a public text file through the
[GitHub Contents API](https://docs.github.com/en/rest/repos/contents#get-repository-content).
GitHub permits this endpoint to be used "without authentication or the
aforementioned permissions if only public resources are requested".
The player requests one file. No repository is crawled and the deck-site
restrictions above remain in force. See `docs/deck-format.md` §"A pasted link".

### A patched copy of wgpu-hal · 29 December 2026

`vendor/wgpu-hal` is the published crate `wgpu-hal` 30.0.2 with one correction
the wgpu project made later (gfx-rs/wgpu#10264), and it is in every client we
publish. The crate is under MIT or Apache-2.0, at our choice, and both allow a
modified copy. Both licence texts stay in the folder; `NOTICE` and
`vendor/README.md` name the modified file, which is what Apache-2.0 §4(b) asks
for. No trademark, asset or card data is involved.

### A patched copy of opus-decoder · 29 December 2026

`vendor/opus-decoder` is the published crate `opus-decoder` 0.1.1 with one
change its project made later (a fast Fourier transform in place of a slow
one). It is in every native client we publish. The crate is under MIT or
Apache-2.0, at our choice, and both allow a modified copy. The published crate
leaves the two licence texts out, so they lie beside the folder, taken from the
project at the same commit. `NOTICE` and `vendor/README.md` name the change and
the files, as Apache-2.0 §4(b) asks. No trademark, asset or card data is
involved.

### A patched copy of winit · 29 December 2026

`vendor/winit` is the published crate `winit` 0.30.13 with one change of our
own (a controller's axes on Android are handed on and are no touch). It is in
every client we publish; the changed code is compiled for Android only. The
crate is under Apache-2.0, which allows a modified copy. The licence text stays
in the folder; `NOTICE`, `vendor/README.md` and the two files themselves name
the change, as Apache-2.0 §4(b) asks. The crate's own documentation has three
drawings of keys under CC BY-SA 4.0 (`docs/res/`), unchanged and with the
attribution beside them; no build of ours contains them. No trademark, asset or
card data is involved.

### Hardware playback of the vista loops · 17 December 2026

The HEVC companions are local transcodes of the December animations
described below. They introduce no additional artwork or audio. The
[encoding record](../art/baylee/loops/HEVC.md) identifies the source
tracks and encoder. The client includes neither the x265 encoder nor
FFmpeg binaries. On Linux it can use an existing system FFmpeg installation
for hardware decoding. Other supported native platforms use system APIs.

### The system's file dialog · 22 December 2026

The client opens the file dialog of the player's own system through `rfd`
0.18 (MIT), with `pollster` (MIT OR Apache-2.0) and, on macOS,
`objc2-uniform-type-identifiers` (Zlib OR Apache-2.0 OR MIT): "the Rust
crates, under their own" licences, as every other. On Linux it speaks to the
desktop portal and links no GTK. It ships no picture, font or text of its own.

### Vista loops from Higgsfield · 4 December 2026

At the owner's request both vista loops were made anew a third time
(`art/baylee/README.md` §"Login and lobby loops from 4 December 2026"). The
generations ran on Higgsfield, through the Higgsfield account signed in on
the owner's machine; nothing comes from a stock catalogue.

- **Keyframes.** Image-model edits there (shown as "GPT Image 2.6" and
  "Seedream 5.5") that keep the composition of the earlier stills, which
  came from the owner's two paintings (§"New 4K vista loops"): the same gate
  with its two angels, the same tavern and its people.
- **Clips.** Each keyframe was animated natively at 3840 × 2160 by an
  image-to-video model there (shown as "Kling 4.0"), from prompts written for
  this project. The untouched downloads are not committed; their SHA-256 and
  job ids are in `art/baylee/README.md`.
- **Loops.** Our own processing closes them, interpolates them to 60 fps
  with Topaz Video AI (the owner's licensed copy) and encodes them with
  SVT-AV1, as before.
- **The tavern's playing cards.** The cards in the dwarf's hand now carry a
  layout like a modern Magic card frame: a coloured border per card, a name
  bar with a cost mark top right, an art box, a type line with a round mark
  and a text box. They are painted by the model, carry no legible text, and
  show no real card, no Wizards logo and no recognisable mana symbol. This
  departs from the 18 November record ("no Wizards card frame"). Decided
  (owner, 4 December 2026, asked with the old and new cards side by side):
  they stay as they are, because they are not real cards.

What was read, and what was not: [Higgsfield's Terms of Use](https://higgsfield.ai/terms)
(last updated 23 October 2026, read 4 December 2026). §4.4: the company
"does not claim ownership of any of your Inputs or Outputs" and "does not
restrict your commercial use of Outputs"; under the same section it may use
inputs and outputs to train its own models. §5.2(iv) forbids using outputs
to train any machine-learning model; these clips feed none of ours. §13.2
gives no warranty of originality or legality and leaves rights clearance of
inputs to the user; the inputs here are the owner's own paintings and the
earlier stills made from them. The terms of the model providers behind
Higgsfield were **not** read. The clips are therefore recorded, like the
18 November ones, as AI-generated material of uncertain copyright status
that the owner may use here, not as works we hold exclusive rights in. They
add no Scryfall request, card image, symbol or font, and no Wizards video or
music. This records the change; it is not a broader legal approval.

### The lobby's painted home · 23 December 2026

The lobby's home (`docs/client-lobby.md` §"The home") is our tavern still,
continued downwards by a round table with six objects. The pictures were made
on Higgsfield with the owner's account as edits of that still (shown there as
"Seedream 5.5"; the beam from words alone, "Nano Banana 3"), then cut, blended
and encoded here. Every job, request and step is in
`art/baylee/lobby/README.md`. The only reference pictures were our own. The
cards on the table lie with their backs up; the back is an invented grey
ornament and not Magic's. The plates and labels are painted empty, and the
client writes on them with its own fonts. The view of the same table from close
behind Play, with a deck box, wrapped packs without a mark and a bell, was made
the same way from that picture, and so was the open guest book seen from above,
whose pages are painted blank. On 24 December 2026 the six things were cut out of
that picture, so that each can move, and the bare table under them was painted
the same way. Terms and limits are those of the
section above: material of uncertain copyright status that may be used here,
no exclusive right claimed, and none of it trains a model.

### The plane on the Create-table page · 30 December 2026

`crates/baylee-client/assets/scenes/lobby/plane.webp` stands for Planechase
where a host switches it on. It was made on Higgsfield with the owner's account
("Nano Banana 3"), from words about a landscape alone: a world of our own, no
plane named, no card shown and no official symbol. The words are in
`art/baylee/lobby/README.md`. Terms and limits are those of the Vista loops
above.

### The holidays in the lobby · 24 December 2026

From 1 December to 6 January the lobby shows a decorated tree, a countdown and
fireworks, and plays lists of its own (`docs/client-lobby.md` §"The home").

- **Pictures.** The tree in its two dresses, what stands before it and the
  countdown's frame were made on Higgsfield with the owner's account, as edits of
  our own lobby painting ("Seedream 5.5"; the frame, the frost on the pane and the
  snow at the sign-in from words alone, "Nano Banana 3"). Jobs, requests and steps
  are in `art/baylee/lobby/README.md`. The fireworks, the falling snow and what
  glimmers on the tree are our own shaders. Terms and limits are those of the section above.
- **Carols.** Seven old tunes in the public domain, each in an arrangement of our
  own from notes typed for it; no edition or score was used. Our own program
  plays them with recorded notes from two collections: VSCO 2: Community Edition
  (`github.com/sgossner/VSCO-2-CE`, commit `44030090`) and the FreePats Spanish
  classical guitar (`github.com/freepats/spanish-classical-guitar`, commit
  `6f4eb1b0`). Both are CC0 1.0; their licence files were read and the recordings
  fetched on 24 December 2026. CC0 asks for no credit; VSCO's read-me asks for
  one, and `NOTICE` gives it to both. The recordings are not in this repository. *Stille Nacht* (Franz Xaver Gruber, died 1863, in print
  1833), *O Tannenbaum* (1799), *Es ist ein Ros entsprungen* (1599), *God Rest Ye
  Merry, Gentlemen* (1855), *Greensleeves* (1580), *Deck the Halls* (1794) and
  *Auld Lang Syne* (1799). Read on 24 December 2026 on each tune's Wikipedia page.
- **Generated music.** Twelve pieces for small ensembles with a guitar, made with
  ElevenLabs Music v2.5 through the same account (`art/baylee/README.md` §"The
  lobby's playlists"). No prompt names a tune, an artist, a composer or a game.
- **Terms.** ElevenLabs' [Music Terms](https://elevenlabs.io/music-terms) of
  9 October 2026 and [Higgsfield's Terms of Use](https://higgsfield.ai/terms-of-use-agreement)
  of 16 December 2026, read on 24 December 2026. The generated pieces are part of
  the game and are not licensed for reuse on their own.
- **Sounds.** The fireworks' bursts and the rocket are synthesised from noise by
  our own program. No recording and no model went into them.

None of it shows or names a card, a character or a place of anybody else's, and
none of it trains a model. This records the change; it is not a broader legal
approval.

### A controller's buttons · 28 December 2026

While a controller is in hand, a prompt shows the button to press. The 39
signs are original drawings of this project (`art/baylee/pad-glyphs`): letters
in a disc, a cross, a circle, a square and a triangle in a disc, places, lines
and outlines, in one ink. They say which button is meant, which the player has
in hand anyway.

- No name, logo or colour of a maker is in a picture, and there is no home or
  guide button, which is where makers put their mark.
- No foreign icon pack and no brand icon of Font Awesome is used.
- The settings name the four sets by what one sees on the buttons ("Letters",
  "Shapes" …), never by a maker or a product.
- A controller is recognised by its maker's number on the bus, from the public
  list of the USB ID Repository (`usb.ids`, version 2025.12.13), and by words
  of the name it reports. Both are facts for telling devices apart. They stand
  in `crates/baylee-client-core/src/padfamily.rs`, in tests that play such a
  device and in the instructions for those (`docs/input.md`), and the client
  never shows them.

The four shapes together are known from one maker's controllers. Shown alone,
as plain geometry and only to a player who holds such a controller, they
describe and do not advertise. This is our own reading and no lawyer's opinion.
The client falls back to the neutral places with one line of code
(`glyph::pad::button`) if somebody objects.

### Dice, coins and the planar die · 30 December 2026

The client throws dice and coins for cards and for the first turn
(`crates/baylee-dice`). Shapes, materials and movement are code. The figures
are drawn from the interface's own font. The marks of the coin and of the
planar die are our own drawings
([marks.svg](../art/baylee/dice/marks.svg)): a sun and a broken star, a door
with a road through it for planeswalking and a split stone for chaos.

The planar die has a planeswalker symbol and a chaos symbol on two of its
faces (CR 901.3a). Both are Wizards' own designs, so neither is used, traced
or imitated: a planar die in Baylee says the same with other pictures, as the
interface does for the mana and set symbols. The rule itself, two marked
faces of six, is play and no design. No dice maker's or publisher's figures,
logo or pattern was a model for anything here. The upkeep dice's eight motifs
stay what they were, a preview in development clients (see
[their register](../art/baylee/upkeep-dice/README.md)).

The coin's sound is a synthesised ring over a thud made with Mirelo on
Higgsfield from text alone; the two dice taps are the ElevenLabs takes of 19
December 2026, made on the paid plan and shipped from this change on. The
[foley register](../art/baylee/foley/README.md) lists all of them.
