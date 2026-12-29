# Security

## Report a vulnerability in private

Open the **Security** tab of this repository and choose
[**Report a vulnerability**](https://github.com/AceVik/baylee/security/advisories/new).
Only you and the maintainers can read what you write there. Please do not open
an issue for it, and do not write it in the Discord.

Tell us what you did, what happened, and which version you used. The smallest
example that shows it helps most. Please try things out on a gateway of your
own ([how to start one](docs/guide/gateway.md#1-start-it)), never on the
public one or in other people's games.

## What belongs there

Anything that lets somebody do what they should not be able to do:

- see cards, messages or data that are not theirs;
- answer for another player's seat, or use another account;
- run code on a gateway or on another player's device, or stop it from outside;
- get an update installed that Baylee did not sign.

A fault in accounts or sign-in may belong to
[Baylee Central](https://github.com/AceVik/baylee-central). You can report it
here as well.

Not sure whether it counts? Report it in private.

## What belongs elsewhere

- **A card or a rule plays wrong**, or the game crashes or looks wrong: press
  <kbd>F8</kbd> in the game. The report can carry the game's record, and with
  it we can play the moment again.
- **Everything else**: an ordinary
  [issue](https://github.com/AceVik/baylee/issues).

## Which versions get fixes

The newest release, and no older one. Clients and gateways fetch it
themselves, unless somebody has switched that off.

Baylee is one person's spare-time project, so we cannot promise when you will
hear from us.
