# The end of tokens in socket addresses

[Documentation](../README.md) › [Connecting](../protocol/connecting.md)

**What this is.** The transition through 31 October 2026.
**For** maintainers reading an older client.

**In short.** The gateway gave older clients until the end of October
to switch to tickets. The description below records the transition.

**The old way, until 2026-10-31.** Clients from before #294 (beta.1) send
the token in the query and nothing else. The gateway still accepts
`?token=` on `/lobby/ws`, `/games/{id}/ws` and `/games/{id}/cosmetics`
until **2026-10-31 (UTC)**, the last day; from 2026-11-01T00:00:00Z it
refuses them with `401` ("a token in the address is no longer accepted;
update the client"). The date is enforced at run time
(`wsticket::LEGACY_UNTIL`), not by a test that fails when it passes; every
use inside the window is logged at `info`, naming the route and never the
token, so an operator sees when the last old client stopped.
`BAYLEE_WS_LEGACY_TOKENS=off` ends the window early; nothing makes it
longer, and any other value refuses startup. A ticket, when both are sent,
wins.

`PROTOCOL_VERSION` did not move: an old client still gets in during the
window, and nothing about the frames changed. A new client needs a gateway
that sells tickets, which one build (gateway first) guarantees.

Nothing is left in an address: the browser client's page took a seat in its
own (`?game=…&token=…`) until 0.4.4 and obeys nothing there since
(`docs/client.md` §"In the browser").
