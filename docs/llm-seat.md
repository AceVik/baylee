# The language-model seat: settings and spend

[Documentation](README.md) › Players

**What this is.** How to put a model in a chair, limit its spending
and tell who answered. **For** players, bridge developers and operators.

**In short.** The seat bridge (`baylee-seat join`) connects as a player.
A profile chooses the provider, model and budget. Keep the key out of the
file. The [decision protocol](protocol/llm-protocol.md) explains what the
model sees and which answers the bridge can accept.

## The file

Start with [the profile fields](llm-seat/settings.md#the-file) and this
example. The [settings tests](../crates/baylee-client-core/src/llmseat/tests.rs)
read this block directly.

```json
{
  "default": "sonnet",
  "caps": {
    "day_usd": 10,
    "month_usd": 60,
    "day_tokens": 20000000,
    "month_tokens": 200000000
  },
  "profiles": {
    "sonnet": {
      "provider": "anthropic",
      "model": "claude-sonnet-5-5",
      "effort": "medium",
      "game_usd": 3,
      "think_secs": 60
    },
    "opus": {
      "provider": "anthropic",
      "model": "claude-opus-5-5",
      "effort": "high",
      "max_tokens": 24000,
      "game_usd": 6
    },
    "deepseek": {
      "provider": "openai",
      "model": "deepseek-chat",
      "base_url": "https://api.deepseek.com/v1",
      "key_env": "DEEPSEEK_API_KEY",
      "answer": "json",
      "game_tokens": 3000000
    }
  }
}
```

### Where a key is kept

[Choose a credential source for the endpoint](llm-seat/settings.md#where-a-key-is-kept).

### Managed API sessions (optional)

[Use a provider session across decisions](llm-seat/settings.md#managed-api-sessions-optional).

### Models and efforts

[Choose the model and how much reasoning to request](llm-seat/settings.md#models-and-efforts).

### The settings panel

[Edit a profile in the client](llm-seat/settings.md#the-settings-panel).

### The spend book

[Reserve and settle each game's share of the budget](llm-seat/settings.md#the-spend-book).

### A fallback profile

[Decide who plays on after a limit or failure](llm-seat/settings.md#a-fallback-profile).

## A language model at your table

[Give a chair to a bridge](llm-seat/tables.md#a-language-model-at-your-table)
or read about [tables with special rules](llm-seat/tables.md#tables-with-modes).

### An agent over MCP

[Pair an agent with one seat](llm-seat/tables.md#an-agent-over-mcp).

### A hosted seat

[Offer profiles through a gateway](llm-seat/tables.md#a-hosted-seat).

### Changing a chair during the game

[Hand control back or change the profile](llm-seat/tables.md#changing-a-chair-during-the-game).
The [record](llm-seat/tables.md#what-the-games-record-says-played) identifies the mind that played.

## Reports and lookups

[Check a rule or file a report](llm-seat/reports.md#reports-and-lookups).

### Giving the reports a status

[Follow up on a report](llm-seat/reports.md#giving-the-reports-a-status).

## The ranked runner

[Run an AI account](llm-seat/ranked.md#the-ranked-runner).

### Ranked MCP controller

[Connect a trusted controller](llm-seat/ranked.md#ranked-mcp-controller).

### Reports from ranked games

[Inspect queued and refused reports](llm-seat/ranked.md#reports-from-ranked-games).

### The setup at Central

[Manage the account and its decks](llm-seat/decks.md#the-setup-at-central).

### The AIs of the upper leagues

[Choose access paths and limits](llm-seat/decks.md#the-ais-of-the-upper-leagues).

### Deck building

[Build, check and improve decks](llm-seat/decks.md#deck-building).

## What the provider learns

**No player is named to a model**. Every bridge, a
hosted one on the operator's machine and a player's own `baylee-seat` on
their device, with every provider, names the
chairs `P1…Pn` (seat order) and its own seat "you" in everything it sends:
the prompt's prefix says `P2 is an opponent.`, never a display name,
handle, tag or account id; neither the game's id nor the deck's own name
is in a prompt or a managed session's label.
There is no option that names them: `GameContext` carries no names, and
the narrator's roster for the log writes `P2`
(`baylee_seat::narrator`). The people at the table did not choose the
provider, and the terms say so. What the requests carry besides the game
text: the API's own fields (`model`, `messages`/`system`, `max_tokens`
or, for `OpenAI`'s own API, `max_completion_tokens`,
`tools`/`tool_choice`, `response_format`, `reasoning_effort`,
`output_config`, `cache_control`), never an OpenAI `user` or an
Anthropic `metadata`; the headers `content-type`, `anthropic-version`,
the key (`x-api-key` or `authorization`) and, for a managed session, the
`x-session-id` its endpoint issued; the HTTP library's own `user-agent`
(`ureq/<version>`).
