AiDecksTitle = 選擇 Deck
AiDecksFixed = 固定 Deck
AiDecksRandom = 從多個中隨機
AiDecksFixedHint = AI 一律使用這個 Deck。
AiDecksRandomHint = 對局開始時會從中抽出一個 Deck。在那之前沒有人知道是哪一個。
AiDecksAllGroups = 全部
AiDecksPrecons = 預組 Deck
# Arguments: count
AiDecksOneOf =
    { $count ->
       *[other] { $count } 個 Deck 之一
    }
# Arguments: count, max
AiDecksChosen = 已選 { $count } / { $max }
AiDecksUse = 使用這些 Deck
AiDecksUseOne = 使用這個 Deck
AiDecksPickFirst = 請至少選擇一個 Deck。
# Arguments: max
AiDecksFull = 一個 AI 最多可有 { $max } 個 Deck。
AiDecksOwn = 預設 Deck
AiDecksFixOne = 使用固定 Deck
# Arguments: count
AiDecksAgain =
    { $count ->
       *[other] 再次從記住的 { $count } 個 Deck 中隨機
    }
AiDecksRemember = 為此 AI 記住
AiDecksRemembered = 與上次相同的 Deck
AiDecksOneHere = 此伺服器每個 AI 只接受一個 Deck。若選擇多個，會立即抽出一個。
AiDecksOnlyYours = 此伺服器的 Deck 不能給 AI 使用。請從你自己的 Deck 中選擇。
# Arguments: deck
AiDecksDrawnNow = 剛剛抽中：{ $deck }。此伺服器每個 AI 只接受一個 Deck。
AiDecksLoading = 正在載入其他 Deck…
AiDecksNoSideboard = 不含 Sideboard
