# Playing against a language model

**English** · [Deutsch](language-models.de.md) · [back to the README](../../README.md)

A chair can be played by a language model, such as one behind the
Anthropic or an OpenAI-compatible API, or a local model in LM Studio. It
plays from exactly what that seat would see, through the same questions a
person answers. No player's name is ever sent to a model: the seats are
called `P1`, `P2`, … and the model's own seat "you". The room shows which
model sits in which chair before anyone says *Ready*.

There are two ways.

## A model the server offers

Some gateways offer **gateway agents**: models that the server's operator
runs and pays for. The operator decides, for each model, which players may
seat it. If you may, an empty chair in your room offers **Gateway agent**:
pick one, and it sits down. You need nothing on your computer.

## Your own model, on your own key

This works in the desktop client, on any gateway, and costs whatever your
provider charges.

1. **Set up a profile.** Open **Settings → Language models** and choose
   *Add an adapter*: Anthropic, OpenAI, DeepSeek, LM Studio on this
   computer. A profile says which provider and model play and how hard the
   model thinks.
2. **Give it a key.** Paste the key into the key box and press *Keep*. The
   key goes into your system's keychain (macOS Keychain, Windows Credential
   Manager, the Secret Service on Linux), never into a file, and the panel
   never shows it again. A local model in LM Studio needs no key.
3. **Set caps.** Daily and monthly limits in dollars or tokens, plus a
   budget per game. Each game reserves its budget before it sits down and
   settles afterwards; the panel shows what you spent today and this month.
4. **Seat it.** In a room you host, press **Language model** on an empty
   chair, pick the profile, model and deck, and wait until the chair says
   *Ready*: the bridge first checks that the model answers.

How it gets in: your client asks the gateway for a short-lived **chair
ticket** for that chair and hands it to the seat bridge (`baylee-seat`,
which ships with the client). The model sits in the chair as *your*
delegate, named `LLM-…`, without an account of its own, so when you are
signed in with an account this works on a gateway that takes no guests too.
If the model fails, runs out of time or answers something illegal, the house
answers that one question for it.

**For tinkerers**, the same bridge runs from a terminal. Start a local
gateway and agent ([Running your own gateway](gateway.md)), then:

```bash
cargo run -p xtask -- dev-table --bridge profile:<name> --play   # you in chair 0, the model in chair 1
cargo run -p xtask -- dev-table --bridge house --play             # the house through the same bridge, as a check
```

The bridge writes what it asked and what the model answered to
`target/seat-transcripts/`. The settings file, the caps and the providers are
described in [docs/llm-seat.md](../llm-seat.md). An agent that speaks MCP can
take a chair too: [docs/client/client-mcp.md](../client/client-mcp.md).
