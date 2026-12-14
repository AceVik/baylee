# Personal Adventure epilogues

Finish every authored quest in the [active campaign](adventure.md). The last
person to receive a handover offers three more journeys. Talk to that person
to accept, follow the current objective and speak to its recipient. Each
recipient becomes the giver of the next task. The steps pay 2, 3 and 5 gold
once each. They require no fight, purchase, item or card.

## Default story

By default the coordinator builds an epilogue locally when the campaign
ends. No model or network request is involved. The first people the hero
met help determine the cast. The order of meetings, completed quest IDs
and current gold determine the route and whether the hero carries a map
or a song. When available, short memories from the speakers' authored
profiles form part of the story. The same inputs yield the same story.

## Optional local writing

To let a model choose the recipients and write the text, use an installed
model and local service on the coordinator host. Set
`BAYLEE_REALM_STORY_MODEL` on the **coordinator** and restart it.

| Service | Setting | Local request | Deadline |
| --- | --- | --- | --- |
| [Ollama](https://docs.ollama.com/api/generate) | Short model name with an optional tag | `POST 127.0.0.1:11434/api/generate` | 20 s |
| [LM Studio](https://lmstudio.ai/docs/developer/openai-compat/structured-output) | Prefix a loaded alias with `lmstudio:`, for example `lmstudio:baylee-story` | `POST 127.0.0.1:1234/v1/chat/completions` | 90 s |

Use an offline model with structured output support. For Ollama, run the
daemon in [local-only mode](https://docs.ollama.com/faq#how-do-i-disable-ollamas-cloud-features)
with `OLLAMA_NO_CLOUD=1`. The operator controls how either service handles
local requests and model aliases.

A name after the optional service prefix has at most
96 ASCII bytes. Each part starts with a letter or digit and may contain
letters, digits, periods, underscores and hyphens. The coordinator rejects
double dots, names containing `cloud`, URLs and filesystem paths. LM Studio
also accepts an installed ID of the form `lmstudio:publisher/model`. With
[just-in-time loading](https://lmstudio.ai/docs/developer/core/ttl-and-auto-evict)
this works after the model unloads. The request asks LM Studio to unload
after 15 idle minutes. The alias of a manually loaded session can disappear
when that session ends. Leave the variable
unset to turn off model requests. Saved epilogues survive this change.

## Optional DeepSeek writing

The coordinator and [world editor](../web/world-editor/README.md#optional-deepseek-drafts)
are configured separately. Both start with remote writing off. Merely
storing a credential enables neither. The supported [DeepSeek models](https://api-docs.deepseek.com/)
are selected with `deepseek:deepseek-flash` or `deepseek:deepseek-v4-pro`.
Remote requests send the content described below to DeepSeek and may incur
charges. Use fictional material and tell players before enabling this on
a shared realm.

On macOS open Keychain Access and create a generic password in the login
keychain. Set the item name to **Baylee Adventure**, the account to
**DeepSeek** and put the API key only in the password field. Select
`BAYLEE_ADVENTURE_KEYCHAIN=1` for the process that needs it. A failed
Keychain lookup cannot fall back to another credential. For a standalone
coordinator or editor a process supervisor can instead inject
`BAYLEE_ADVENTURE_DEEPSEEK_KEY` into that process alone. Keep keys out of
files, command lines, logs, the browser and the stack supervisor.

For example, to start a new macOS development realm with at most five
remote attempts and separately open an editor with per-request review,
run the two commands in separate terminals after building the editor.
Use your usual stack options and the same project file on both sides.

```sh
BAYLEE_ADVENTURE_KEYCHAIN=1 BAYLEE_REALM_STORY_MODEL=deepseek:deepseek-flash BAYLEE_REALM_STORY_REMOTE_LIMIT=5 cargo dev stack up --world
BAYLEE_ADVENTURE_KEYCHAIN=1 target/debug/baylee-world-editor --model deepseek:deepseek-flash
```

The **coordinator** automatically drafts for eligible heroes after a
conversation. The default allowance is 10 attempts per coordinator
process across all characters. `BAYLEE_REALM_STORY_REMOTE_LIMIT` is an
unsigned 32-bit count. Zero disables requests before any key lookup. Bad
values and missing credentials leave authored stories available. A failed,
cancelled or timed-out request counts. A gateway reconnect retains the
counter, a process restart resets it. There are no automatic retries.
A previously completed character with no story receives an authored one
on entry. Clear `BAYLEE_REALM_STORY_MODEL` before the next start to disable
drafting. Stopping a disposable stack discards its character database.

The **editor** shows the author request, selected world content and model
for review before each paid draft. It has its own approval step and does
not use the coordinator's counter. Starting it without `--model` keeps
manual editing and proposal import available.

## What goes to the writer

After the first conversation, the coordinator can ask for a draft in the
background. Local models may also draft for returning heroes with a
finished campaign.
The [shared client](../crates/baylee-world-model/src/lib.rs) uses a
JSON schema and a single response. Local services use direct loopback TCP.
DeepSeek uses HTTPS to `api.deepseek.com/chat/completions`, a 20 second
deadline and up to 1280 output tokens for a coordinator request.
It never follows redirects, uses an HTTP proxy, downloads a model or
invokes tools. Up to two requests run concurrently. The coordinator
requests at most 1280 tokens from Ollama or 3072 tokens from LM Studio,
including reasoning. Request and response bodies are each
limited to 32 KiB and the draft to 8 KiB.

The prompt contains fixed writing instructions, the ID of the last quest's
recipient, up to six friendly NPC IDs with their authored personalities
and histories, a met flag per NPC, gold and the number of completed quests.
Player names, account and avatar identifiers, session credentials,
conversation text, chat and inventory are excluded. The coordinator does
not log prompts or responses.

The model may supply three recipient IDs and German and English titles
and descriptions. The server verifies each ID against the offered cast,
requires a different giver and recipient, validates the text and adds
the actual destination to each instruction. It assigns the quest IDs,
links and rewards. An invalid reply, unavailable model or timeout selects
the deterministic story. If the hero finishes the campaign while a draft
is pending, the final handover saves the deterministic story immediately.
Late replies cannot replace a saved story or change a hero in battle.

## Persistence and pack updates

The realm stores the three steps in the character snapshot and records
accepted and completed IDs with the other quests. A reconnect resumes
the saved route. Only the current quest reaches the owning player's view.
Other players and simulation workers receive no epilogue. The
[realm erasure procedure](../crates/baylee-realm-store/README.md) removes
the stored story with its character.

Use IDs 1–64999 for [authored quests](../crates/baylee-world-engine/README.md).
The realm reserves 65000 and above. Epilogues currently use 65001–65003.
Keep NPC IDs stable. If the last recipient changes or a speaker disappears,
is renamed or becomes an enemy, the coordinator rebuilds a valid route on entry or
after a pending encounter settles. Already completed IDs stay paid. New
campaign quests take priority. A pack with fewer than two friendly speakers
can still run its own campaign and offers no personal deliveries.

Run `cargo test -p baylee-realm story::` for the deterministic route,
reconnect, payout, stale pack and privacy checks. Run
`cargo test -p baylee-world-model` for provider protocols with offline
fixtures. Neither suite requires credentials or an installed model.

With the optional model setting in place and the corresponding service
already running, use
`cargo test -p baylee-realm story::tests::live_local_model -- --ignored --nocapture`
to check an actual draft against the gameplay constraints using fictional
progress. This test fails on an unusable reply, so a fallback cannot mask
a model configuration issue.
