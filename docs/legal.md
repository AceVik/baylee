# Legal and licensing rules

[Documentation](README.md) · [Licence](../LICENSE) · [Notices](../NOTICE)

**What this is.** **Normative** limits for Baylee. **For** contributors and operators.

**In short.** Read the guardrails first. Follow the [clause for your
change](#where-each-rule-applies) and check the source it names. The
[reviews](#the-reviews) record earlier decisions and their limits.
For a public or commercial launch consult a Fachanwalt für Urheber- und Medienrecht. This page gives no legal advice.

## Guardrails for every change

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
  ones so far: the Mana font's mana and tap symbols (`docs/legal/symbols.md`
  §2a), foil over a card image, and a passing state over a card image while
  it lasts (dimmed while a question leaves the card out, phased out, asleep;
  the owner,
  13.10.2026, `docs/legal/images.md` §3: the image rule is about lasting
              alteration).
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
   (see [accounts and guests](protocol/accounts.md)).
   Each gateway's operator may admit guests, Central accounts or both.
   The [default](../crates/baylee-gateway/src/authmode.rs) is Central
   accounts on a linked gateway and guests on an unlinked one.
   Offline play needs neither. Central asks for no address. The policy
   review found no requirement to offer guest access.
   A guest may not upload a sleeve
   or a mat: an account anybody gets by asking cannot answer for a picture
   put on the gateway, so only an account may; clients show "unofficial fan content,
   not affiliated with Wizards of the Coast"; no WotC logos, no
   "Magic: The Gathering" in branding; no WotC asset is shipped or fetched
   except a card image under clause 3, and the symbols a client draws are
   clause 2a's subject rather than this one's.
   Baylee draws its own table effects. The [sky shader](../crates/baylee-client-table/src/shaders/sky.wesl)
   and [seasonal effects](../crates/baylee-client-table/src/shaders/sky_themes.wesl)
   compute the weather, including snowflakes. The [media rules](legal/media.md)
   cover original artwork.
   A card drawn from its text is the same case: its name bar, type
   bar, text box and P/T box are a card's functional layout, drawn by our
   own shader in flat colours with no frame art, ornament or symbol, so it
   borrows nothing from a printed frame and is not a grey area.

### Where each rule applies

| Clause | Subject |
| --- | --- |
| 2a | [Symbols and the Mana font](legal/symbols.md) |
| 3 | [Scryfall data and pictures](legal/images.md) and [recordings](legal/images.md#recordings-of-the-game-show-its-card-images) |
| 4 | [Privacy and legal notices](legal/notices.md) |
| 5 | [Music, effects and voice](legal/media.md) |
| 6 | [The source offer](legal/source.md#the-network-clause) |
| 7–9 | [The corpus, the cache and the English Oracle](legal/source.md#card-data) |
| 10 | [Identity, original artwork and website use](legal/media.md#identity-and-artwork) |
| 11 | [Preconstructed decks and draft](legal/source.md#deck-lists-and-draft) |

## Implementing game mechanics

[The October review](history/2026-10-01-legal.md#rules-implementation-policy-gap-found-during-alpha-review-2026-10-02)
records the hold and the owner's decision to lift it.

On re-reading the [Fan Content Policy and FAQ](https://company.wizards.com/en/legal/fancontentpolicy),
the answer to “Can I use all of Wizards’ IP?” expressly includes “game mechanics”
among uses requiring “our prior written permission”. This is a broader restriction
than the image/font/notice checks documented above. No such written permission
was found in AGENTS.md, CLAUDE.md, NOTICE or this document. This records a conflict
with the project's claimed policy basis, not a conclusion about copyright law.

The owner explicitly confirmed that this project proceeds as a tolerated grey
area, citing comparable community rules simulators, and authorized continuation.
This is acceptance of that uncertainty, not a claim of written Wizards permission
or proof that the Fan Content Policy grants the use. The quoted “game mechanics”
and “our prior written permission” restriction above remains documented beside
this decision. For this task, the owner-approved treatment is analogous to the
existing tolerated-use exceptions: continue the non-commercial rules engine and
card implementations while preserving notices, attribution and asset restrictions.

## Donations

[The policy review](history/2026-11-legal.md#donations--18-november-2026)
records the basis for accepting contributions towards costs.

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

## The reviews

These are records of what was checked on the day. A failed fetch
records a limit of that review. It does not settle a later change.

[September](history/2026-09-legal.md) · [1–8 October](history/2026-10-01-legal.md) ·
[11–31 October](history/2026-10-11-legal.md) · [November](history/2026-11-legal.md) ·
[December](history/2026-12-legal.md)

<a id="cjk-interface-fonts-12-december-2026"></a>[CJK interface fonts](history/2026-12-legal.md#cjk-interface-fonts-12-december-2026) ·
<a id="vista-loops-from-higgsfield--4-december-2026"></a>[Vista loops from Higgsfield](history/2026-12-legal.md#vista-loops-from-higgsfield--4-december-2026)
