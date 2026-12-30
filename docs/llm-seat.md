# The language-model seat: settings and spend

The seat bridge (`baylee-seat join`, `crates/baylee-seat`) sits at a table
as an ordinary socket player and hands its questions to a mind: the house,
a script, or a language model behind an API. This page is about the language model: the
settings file that says which model plays and what it may spend, and the
spend book that holds a player's caps across games. The types are
`baylee_client_core::llmseat` (pure, every target), the files are
`llmseat::store` and `llmseat::ledger::Book` (native only), and the bridge
applies them in `baylee_seat::config` and `baylee_seat::spend`. What a
decision tells the model and what its answer may say (plans, `until`,
`react`, the deck as the provider reads it, the cache) is
`docs/llm-protocol.md`.

Both hosted and local language-model seats can accept or reject another
player's draw offer. The offer is a fresh decision with explicit yes/no
options, interrupting queued card choices. It never counts as conceding.

**No player is named to a model** (owner, 13.10.2026). Every bridge, a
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

An example file, with no key in it:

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

