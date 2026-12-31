# The source offer and card data

[Documentation](../README.md) › [Legal and licensing rules](../legal.md)

**What this is.** Clauses 6–9 and 11 of the **normative** project rules.
**For** gateway operators, card authors and import tool maintainers.

**In short.** A player needs the source corresponding to the program
they reach. For each data source check which fields may be kept and
where the notice belongs.

## The network clause

6. [AGPL section 13](../../LICENSE) says a user who interacts with a modified version of the program
   *remotely, over a network* must be offered its Corresponding Source — and
   the gateway is exactly that: a process other people connect to.
   Publishing the repository is not by itself the offer, because a gateway
   may be running a patch nobody pushed. So the offer is answered by the
   running process: **`GET /source`** is unauthenticated (an offer
   conditional on having an account is not an offer to the people section 13 is
   about) and names the licence, the version, the commit, the build number
   and the repository — plus `dirty`, the one field that says the commit
   does not fully describe what is running. `baylee-build` stamps all of it
   in at compile time, and the client prints the short form beside its own
   name in the lobby. Anyone who deploys a fork carries the same obligation
   and inherits the route that discharges it; a fork that publishes its
   source somewhere else says where with `BAYLEE_SOURCE_URL`. `GET /info`,
   which every client asks before it signs in, carries the same address as
   `source`, so a client can show it where players are rather than
   only where somebody knows to look. The client's front door draws it
   under the Fan Content notice, on every panel: the address the gateway
   it points at gave, else the client's own repository
   (`lobby::front::source_address`) — as text beside the full notice on a
   desktop window (Wide, Vast), and on the smaller classes as the one-line
   colophon's **Source (AGPL-3.0)**, a press away from the address itself
   (see [the notice review](../history/2026-10-01-legal.md#the-front-doors-notices-wp1-2026-10-07)).
   It is a link that opens
   the address in the player's browser on their click, with the same
   address as a QR code under it on a screen a phone can be held up to.
   Both are drawn only for an address that passes the client's own check
   at the door (`gateway_info::web_address`: plain `http(s)`, at most 200
   characters, no whitespace, control or bidi character), because the
   gateway that sent it may be hostile; the whole address stays in sight
   as text, so what a phone reads is what the screen says.

## Card data

7. **The card-script reference.** See the [guardrails](../legal.md#guardrails-for-every-change).
   The lookup leaves no corpus file in a build output and the project
   treats the generated code as independent of the corpus.
   `xtask::scripts_root` finds the checkout instead of hard-coding a path,
   which is what keeps "never vendored" true of the build as well as of the
   tree.

### The Scryfall cache

8. **A cache of someone else's data is not source.**
   `data/scryfall-cache/` is one JSON payload per card in the pool, fetched
   under clause 3 and kept because Scryfall's guidelines encourage caching.
   It is **not committed**.
   CI restores it from its own cache and `xtask` refetches whatever is
   missing, so holding the line costs nothing.

### The English Oracle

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

## Deck lists and draft

11. **Preconstructed deck lists (MTGJSON).**
    `data/decks/precon/` holds the card lists of Wizards' retail decks
    (theme, intro, commander, duel decks and the rest `docs/play/precons.md`
    names), written by `xtask decks-import` from MTGJSON's deck archive.
    MTGJSON's licence page
    (https://mtgjson.com/license/): “By using this website and its content
    you agree to the following License: […] Permission is hereby granted,
    free of charge, to any person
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
    (`xtask token-pictures` keeps, per generated
    token it matched, the Scryfall id, set code and collector number of a
    token printing the archive lists, see [the token review](../history/2026-11-legal.md#pictures-for-generated-tokens--17-november-2026)),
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
    Community sources are researched, not imported (`docs/play/precons.md`
    §"Community decks").

    **Booster draft.** The offline draft catalog uses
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
    and the [owner's rules decision](../legal.md#implementing-game-mechanics) still apply.

### Tokens and imports

Match [the token's characteristics](../history/2026-11-legal.md#pictures-for-generated-tokens--17-november-2026)
and [its ability text](../history/2026-12-legal.md#pictures-for-tokens-with-abilities--6-december-2026).
The [metadata review](../history/2026-12-legal.md#token-metadata-refreshed--17-december-2026)
covers the local Scryfall cache. Only the matching identifier, set code
and collector number go into the printing table. A mismatch leaves the
token with its text face.

The assistant reads a player's pasted export. Nothing is fetched from a
deck site. A URL import for one site may follow only when its terms allow
it or the owner frees a grey area here, with the rule quoted.
See [the terms checked](../history/2026-12-legal.md#deck-sites) and
[the separate case of a public GitHub file](../history/2026-12-legal.md#public-deck-export-files--12-december-2026).
