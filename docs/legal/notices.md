# Who gives which notice

[Documentation](../README.md) › [Legal and licensing rules](../legal.md)

**What this is.** Clause 4 of the **normative** project rules.
**For** website and gateway maintainers.

**In short.** A visitor to the website and a player on a gateway deal
with different services. Each service describes its own processing.
[The developer inventory](../privacy.md) helps locate the code.

4. **Privacy:** self-hosted; minimal account data; account deletion
endpoint ([`DELETE /account`](../protocol/accounts.md#deleting-an-account)) and no tracking.

## The website's privacy notice

`web/site/datenschutz.html`, in German and English, linked from every
page's footer and beside the contact form. It names the controller only
by pointing to the Impressum; says that the server is rented from netcup
in Germany and that the site writes no access log
(`scripts/server/site.caddy`); that there are no cookies and no
tracking, only the language choice in `localStorage` and GitHub's
answers in `sessionStorage` (section 25(2) no. 2 TDDDG); that the visitor's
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

## Which notice covers the game

A party's
processing is described in the texts of the party the player has the
contract with: the official gateway's in its terms of use, section 16
(`docs/gateway-legal/official/`), Baylee Central's in Central's privacy
policy. The website's notice covers the website only and links both; the
landing page shows the gateway's terms in force, read from the gateway
(`web/site/nutzungsbedingungen.html`). `docs/privacy.md` stays the
developers' inventory, with file and symbol, and is no notice to players.
The draft for the open beta and its open points:
`docs/history/2026-12-30-proposals/legal-open-beta.md`.

## The Impressum

The landing page carries an Impressum
(`web/site/impressum.html`, linked from the footer and the contact
section): "Angaben gemäß &#167; 5 DDG" for a private, non-commercial project
of a private individual, with name, postal address, e-mail address and
telephone number, and the contact form as an additional channel. No
company, VAT, register or profession lines, because there are none. No
"Verantwortlich nach &#167; 18 Abs. 2 MStV": the site is a project page
(what Baylee is, downloads, card status, release data), not a
journalistic-editorial offer. No ODR or consumer-arbitration block (no
contracts with consumers); one neutral sentence says so. The owner's
details are in no file of the repository: they live in a private JSON
on the owner's machine, `crates/baylee-tools/src/site/impressum.rs` turns them into
an obfuscated blob that only the server holds, and the page's script
renders them at runtime; robots.txt, `X-Robots-Tag` and a same-origin
check keep crawlers off (`web/site/README.md` §"The Impressum").
Every field is drawn character by character in a shuffled DOM order
among invisible decoys, so whatever reads the DOM as
text (textContent, innerText, the accessibility tree) gets a jumble, and
the page holds no `mailto:`/`tel:` link: writing, calling and copying
happen in a click handler. The details load only when the visitor presses
*Impressum anzeigen* and the browser has solved a proof of work of about
a second, handed out by the feedback service, which also keeps a
honeypot ([the feedback service](../feedback/service.md#the-impressum)).

**No person is ever locked out.** The
Impressum must stay easy to reach (one click from every page, the
details one click more), so nothing refuses a person: a request that
looks like a robot gets a harder puzzle (at most 16 times the work),
and only a robot beyond doubt, or an address that followed the
honeypot's invisible link, gets invented details; the contact form and
the no-JavaScript sentence stay as the other way. There is no hard
block.
**Trade-off, accepted by the owner:** the
drawn block is `aria-hidden`, so a screen reader cannot read the address
either; a sentence only screen readers hear says so and points to the
copy buttons (which put the right text on the clipboard) and to the
contact form.
