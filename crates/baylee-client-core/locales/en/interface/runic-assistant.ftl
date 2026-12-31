# Arguments: count
RunicRewardDrain = Each opponent loses { $count } life
# Arguments: count
RunicRewardScry = Scry { $count }
# Arguments: count
RunicRewardPlant =
    { $count ->
        [one] Create { $count } 1/1 green Plant creature token
       *[other] Create { $count } 1/1 green Plant creature tokens
    }
RunicRewardDraw = Draw a card
# Arguments: count
RunicRewardSoldier =
    { $count ->
        [one] Create { $count } 1/1 white Soldier creature token
       *[other] Create { $count } 1/1 white Soldier creature tokens
    }
RunicRewardMana = Add one mana of any color
# Arguments: count
RunicRewardGuard = Creatures you control get +0/+{ $count } until end of turn
# Arguments: count
RunicRewardPower = Creatures you control get +{ $count }/+0 until end of turn
RunicRewardLoot = Draw a card, then discard a card
RunicAttackDrain = Whenever one or more creatures you control attack, each opponent loses 1 life.
RunicDiscardLife = Whenever you discard a card, you gain 1 life.
FilterChipHideInDeck = not in deck
FilterChipHideInSide = not in sideboard
FilterResetAll = Reset filters
FilterSectionSort = Sort
FilterSectionQuery = Advanced search query
PlatePlayerRank = Player
PlateDeckRank = Deck
PlateTopAward = Top badge
PlateEstimated = Deck (estimate)
PrivateDeckChanged = This deck changed on another device. Load its current version before saving.
PrivateDraftRecoveredCopy = This deck changed on another device. Your unsaved edits opened as a separate copy.
# What kind of mind an AI player is, inside its badge's spoken words.
AiKindHouse = house AI
AiKindModel = language model
AiKindNet = Baylee AI
AiKindOther = AI
# An AI player's badge read aloud and in its hint.
# Arguments: label, kind
AiBadgeSpoken = AI player: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (AI)
AiPlaysFair = It plays from its own view, as you do.
AiModelProvider = Its provider receives the moves of the games it plays.
# ---- The assistant (docs/client/assistant.md §"The assistant"): words to a filter
# or a table

# Its name: the popover's head and the wand's tooltip.
AssistName = Assistant

# The prompt's placeholder in the deck builder's search.
AssistSearchHint = Describe what you're looking for …

# The prompt's placeholder at the top of the Create-table form.
AssistTableHint = Describe your table …

# Under the prompt, while the search box already holds a filter.
AssistRefines = Refines your current filter.

# The tiers, quickest first.
AssistTierLow = Fast
AssistTierMedium = Balanced
AssistTierHigh = Thorough

# Who answers, and how many requests are left today.
# Arguments: provider, left, daily
AssistVia = via { $provider } · { $left } of { $daily } today

# Said once per provider, before the first request: where the words go.
# Arguments: provider
AssistPrivacy = Your text is sent to { $provider }, an outside provider, to be processed.

# The search popover's button.
AssistCreateFilter = Create filter

# The table prompt's send button (a tooltip).
AssistFillTable = Fill in table

# Calls a running request off.
AssistCancel = Cancel

# A running request: seconds so far, and the tier's limit.
# Arguments: secs, limit
AssistProgress = { $secs } s of at most { $limit } s

# The prompt's length, shown near its limit.
# Arguments: count, limit
AssistCount = { $count } / { $limit }

# A filter landed and the model said nothing about it.
AssistFilterSet = Filter set.

# A table was filled in and the model said nothing about it.
AssistTableFilled = Table filled in. Check the marked fields.

# Puts back what was there before the answer.
AssistUndo = Undo

# A field the assistant set (a tooltip).
AssistMarked = Set by the assistant

# A request came to nothing: one sentence each.
AssistTimeout = That took too long. Try fewer words or "Fast".
AssistUnreadable = The answer wasn't usable. Try other words.
AssistUnavailable = The assistant isn't available right now.
# Why the assistant's controls are drawn off: their tooltip.
AssistNeedsCentral = The assistant needs a Baylee Central account. Sign in to use it.
AssistNotOffered = Baylee Central doesn't offer the assistant right now.
AssistRunning = A request is still running. One moment.
AssistExhausted = Used up for today. More tomorrow.
AssistBusy = It's busy right now. Try again in a moment.
AssistFailed = That didn't work. Please try again.

# ---- The assistant in the import dialog: pasted text no format read whole

# Offered under the report when no format read the text, or one skipped lines.
AssistDeckOffer = Ask AI to identify cards and printings. Review the list before taking it.
# The button that sends the pasted text.
AssistReadDeck = Read with the assistant

# The pasted text is longer than the assistant reads (`central_api::assistant::MAX_TEXT_CHARS`).
AssistDeckTooLong = The assistant reads at most 60,000 characters. Paste less.

# A paste the assistant read. `$count` rows, `$copies` cards.
# Arguments: count, copies
AssistDeckRead = Read by the assistant. Rows: { $count } · Cards: { $copies }. It can misread: check the list before you take it.

# A deck the assistant read was taken. `$count` rows, `$copies` cards.
# Arguments: count, copies
AssistDeckTook = Imported with the assistant. Rows: { $count } · Cards: { $copies }

# The assistant found no deck list in the text.
AssistNoDeck = The assistant found no deck list in this text.
