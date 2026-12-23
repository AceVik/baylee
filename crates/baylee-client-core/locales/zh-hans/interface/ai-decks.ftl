AiDecksTitle = 选择 Deck
AiDecksFixed = 固定 Deck
AiDecksRandom = 从多个中随机
AiDecksFixedHint = AI 始终使用这个 Deck。
AiDecksRandomHint = 对局开始时会从中随机选出一个 Deck。在此之前没有人知道是哪一个。
AiDecksAllGroups = 全部
AiDecksPrecons = 预组 Deck
# Arguments: count
AiDecksOneOf =
    { $count ->
       *[other] { $count } 个 Deck 之一
    }
# Arguments: count, max
AiDecksChosen = 已选 { $count } / { $max }
AiDecksUse = 使用这些 Deck
AiDecksUseOne = 使用这个 Deck
AiDecksPickFirst = 请至少选择一个 Deck。
# Arguments: max
AiDecksFull = 一个 AI 最多可有 { $max } 个 Deck。
AiDecksOwn = 默认 Deck
AiDecksFixOne = 使用固定 Deck
# Arguments: count
AiDecksAgain =
    { $count ->
       *[other] 再次从记住的 { $count } 个 Deck 中随机
    }
AiDecksRemember = 为此 AI 记住
AiDecksRemembered = 与上次相同的 Deck
AiDecksOneHere = 此服务器每个 AI 只接受一个 Deck。如果选择多个，会立即随机选出一个。
AiDecksOnlyYours = 此服务器的 Deck 不能给 AI 使用。请从你自己的 Deck 中选择。
# Arguments: deck
AiDecksDrawnNow = 刚刚随机选中：{ $deck }。此服务器每个 AI 只接受一个 Deck。
AiDecksLoading = 正在加载其他 Deck…
AiDecksNoSideboard = 不含 Sideboard
