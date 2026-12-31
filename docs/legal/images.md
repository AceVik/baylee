# Scryfall data and card images

[Documentation](../README.md) › [Legal and licensing rules](../legal.md)

**What this is.** Clause 3 of the **normative** project rules.
**For** anyone fetching, displaying or publishing a card.

**In short.** Check the terms for the actual use. A cache, a public
list and a recording have different limits. For a picture in the README
or on the site, also follow [the publication checks](../dev/media.md).

## Fetches, attribution and storage

3. **Scryfall** (wording as read in the [policy check](../history/2026-11-legal.md#scryfall--4-november) at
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

[Card tools](../../crates/baylee-cards-codegen/src/scryfall/pace.rs)
send one request at a time, waiting at least 500 ms before each of
the four slower routes and 100 ms before every other. On a 429 they
respect `Retry-After` or wait a minute if it gives no usable delay.
If the wait exceeds ten minutes the run stops. A command that lacks
fifty or more cards takes them from the `oracle_cards` bulk file first and
asks singly only for the rest. A held payload is asked for again only when
its card's header disagrees with it or a run is told to refetch.

**The background fill goes straight to Scryfall**. In the online
lobby a desktop client builds the player's local picture cache
ahead of need. It asks `cards.scryfall.io` and `backs.scryfall.io`
directly, once the player is signed in and as long as the switch is on (it is
by default), and never a gateway and never `api.scryfall.com`. It has no rate to keep and takes at most three at once
out of courtesy; it honours a 429 and `Retry-After`, backs off on a 5xx and
stops after eight failures in a row. A picture is filed by what it shows and
not by the host that served it, so the copy is one copy per device. It goes
no further than that directory: nothing serves, shares or ships it.

"Data and images provided by Scryfall" attribution in clients:
`Phrase::ScryfallCredit`, under the Fan Content notice on the front door and
under the version in the game menu, which a client seated straight into a
game shows instead. The cache is for our own players and never a
mirror for anyone else, because their terms forbid republishing or
proxying their data: the gateway's `/art` serves only a signed-in session
and marks what it serves `private`. `/catalog/text`, `/catalog/search`,
`/pool`, `/pool/facts` and `/printings` serve only a signed-in session
too (see [the catalog routes](../protocol/catalog.md)). The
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

## Catalog and ban lists

**`/catalog/text` offers a card's other wordings, bounded**.
The client's language comes first, with English as the fallback.
Beside the one printing it serves per card, an entry carries
`candidates`: the card's other printings in the asked language, their
printing id, layout and rules text only, newest first, a repeated wording
left out, at most 6 printings and 4 KiB of text per card (500 cards a
request, so an answer grows by 2 MB at most). Nothing else about those
printings is sent (no name, artist, date, set or image), and the route is
unchanged otherwise: a signed-in session only, no cache header that would
let a shared cache keep it, answered for our own client's rows and never
a mirror. A client without a gateway builds the same field from
Scryfall's own answer to it (`baylee_cardtext::card_entry`).

**`GET /pool/facts` is the game's own table, not a feed** (the
rule: "You may not simply repackage, republish, or proxy
Scryfall data"). It serves the client's filters and, later, its deck
validation, and it holds only what they read: per card of this game's own
pool, keyed on our registry index and not on a Scryfall id, each format's
status, and which `(set, rarity)` pairs the card has printings in; set
names, because the dialog offers sets by name. No printing id, collector
number, language, artist, price, image, date or card text is in it, and a
card outside the pool is not. It answers a
signed-in session only, as `/pool` does. A client keeps a copy for its
own use, by version, as it keeps card text. A new field needs this look
again before it is added (`crates/baylee-cardtext/src/poolfacts.rs`).
The official ban lists (`GET /banlists`, `docs/banlists-and-formats.md`)
say no more than this table does: the pool's cards a format bans or
restricts, for the same signed-in sessions, and no card outside the pool.

**`GET /bans` is public, and says facts with their source**. The
website and the client show a ban or a trial with its end date.
The route answers without a session, unlike every route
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

## The feedback console and the website

**The feedback service's admin UI shows card pictures, and fetches none
of them**. A report names cards (`[Lightning
Bolt]`, `docs/feedback/moderation.md` §"References in the text") and the set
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

**The landing page's card status shows card pictures the same way.**
`web/site`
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
test Baylee Central's card import makes). `UB_SETS` adds a check on
the set. The per-printing mark decides mixed sets like Secret Lair.
A card whose own printing is
Universes Beyond shows another printing of it where one exists; every
other card is listed by name. Unlike the admin console the page is
public, so it rests on the same reading as the client's art: the page
never fetches, stores, caches or passes on a picture, so it neither
republishes nor proxies Scryfall's data ("You may not simply repackage,
republish, or proxy Scryfall data"); each picture is shown whole and
credited, on a free page. The [public-page review](../history/2026-10-11-legal.md#public-card-pictures--13-october)
records the request for the owner's approval.

## Recordings of the game show its card images

The README's pictures and the website's screenshot section are recordings
of the client as it plays, card images included. The rule above,
"No card images are committed to the repo",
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
best image to use for videos or other high-quality content").
The conditions, each from those pages: a recording shows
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
(`data/decks/showcase/`), whose every printing
`cargo tools site showcase` holds to the same Universes Beyond rule as
the site's card status before the picture is committed
(`docs/dev/media.md` §"Pictures for publication").

## What may touch a card

**Nothing we paint lies on a card image**. Scryfall asks that an
image is not covered, cropped, blurred, sharpened, desaturated, colour-shifted
or stamped, and the artist's name
and the © line run along its bottom edge. The print fills
the card. Other information lies on **objects** of ours, each
with its own shadow, none of them paint in the image. Five of them touch
a card, each by the owner's decision:
- the **strip**, a small dark label lying on the art's bottom-left edge,
  where a modern frame's art meets its type line. The owner allowed a
  wider strip carrying the counter chip and identity crests beside the
  keyword marks on one condition. It reads as a lifted object with its
  own shadow. It never lies over the name, the cost, the type line or the
  artist (`cardrail::the_strip_lies_on_the_art_between_the_name_and_the_type_line`);
- the **plate**, a card's power and toughness, loyalty or chapter where
  the print cannot say it, sits at the card's bottom right. It is a small dark plate with its own
  shadow, beside the printed box over the black border where its row
  leaves the room, on its own card in a fanned row (right-aligned to what
  of the card is in sight, its foot above the printed box, over the foot
  of its own text box), and upright under a tapped card in its lane's
  air. It never lies over the name, the cost, the type
  line, the strip, the printed power/toughness box or the artist's and
  ©/™ lines (`cardplate::tests::the_plate_lies_on_nothing_its_card_says`,
  measured on 112 Scryfall scans), nor on another card's print: a tapped
  card whose neighbours' prints fill the air under it shows none
  (`layout::tests::plates::no_plate_lies_on_a_print_drawn_under_it`);
- the **count badge** of a merged group, at the card's top-right corner,
  outside it, on the felt. It sits over the card's top edge where the rows leave the room (a
  duel), beside its right edge where they do not (a ring), its shadow
  then ending on the print's own border. It never lies on another card's
  print either. Over the card no card of its row
  reaches it, and it stays upright when its card taps; beside the card
  the gap after a merged card is held whole. A row too tight for that
  and a legible fan (at least a third of each card showing) scrolls
  sideways instead, in all three rows: it shows a run of whole cards,
  draws nothing of the rest, and has a scrollbar saying there is more
  (`cardplate::nothing_of_the_badge_reaches_past_the_printed_border`,
  `table::badge_tests::no_badge_lies_on_another_cards_print`,
  `table::badge_tests::every_drawn_card_stands_inside_its_lane`).
  To keep the count legible at every seat count, a badge whose figures would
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
- the **shell** of a protected permanent: a slim
  animated **border** standing round the card from a hair above its face
  down to the felt, one layer each for indestructible, defender and
  hexproof or shroud, and summoning sickness's wave of moonlight a
  hair over the face. The owner and PM set two limits.
  Over its own print the border and the ring it
  lies down to are exactly transparent: a mask follows the real camera's
  ray through each of their points to the card's face
  (`shellmat::the_mask_is_exactly_zero_over_the_print`, and
  `every_colour_but_the_waves_carries_the_mask` holds every other return
  to it); a keyword lasts as long as the keyword, so it is no passing
  state (below). **The owner approved one exception for the wave.**
  It passes over the print and leaves nothing behind, as the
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
sweep and the zone-change doors.
`cardmat::nothing_but_the_finish_is_drawn_on_the_print` holds both
card shaders to that; `docs/client.md` §"The print fills the card" has
the rest.

### Temporary changes of state

**The owner reads the rule as being about lasting alteration.**
Scryfall's guideline says "Do not blur, sharpen,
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

## Lookups by a model seat

**A language-model seat asks Scryfall's API only for a profile that
says so** ([reports and lookups](../llm-seat/reports.md)). A
seat's card lookups read this build's compiled Oracle first and its
gateway's catalog under its own session second; only a profile with
`"lookup": "scryfall"` asks `api.scryfall.com`, for a card's rulings and
for a card neither knows. The seat sends one request at a time, waiting
100 ms after each response. Processes sharing a cache directory take
turns under a lock. A successful lookup stays in the user's local cache
for a week for those seats alone. There is no mirror or proxy.
The seat identifies itself (`User-Agent: baylee-seat/<version>`, `Accept:
application/json;q=0.9,*/*;q=0.8`). A request carries the card's name
and nothing about the game or the player; the rulings' address is
followed only on `api.scryfall.com`. The text a model is told names
Scryfall as its source. See [the lookup review](../history/2026-10-11-legal.md#card-lookups--31-october).

**Rate limit to check.** The [seat](../../crates/baylee-seat/src/lookup/scryfall.rs)
uses the same 100 ms delay for `/cards/named`. That delay alone cannot
enforce the limit of two requests a second for this route. The limit
in [the API terms](#fetches-attribution-and-storage) still applies.
