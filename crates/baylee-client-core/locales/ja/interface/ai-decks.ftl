AiDecksTitle = デッキを選ぶ
AiDecksFixed = 固定デッキ
AiDecksRandom = 複数からランダム
AiDecksFixedHint = AIは常にこのデッキを使います。
AiDecksRandomHint = ゲーム開始時に、この中から1つが抽選されます。それまでは誰にも分かりません。
AiDecksAllGroups = すべて
AiDecksPrecons = 構築済みデッキ
# Arguments: count
AiDecksOneOf =
    { $count ->
       *[other] { $count }個のデッキから1つ
    }
# Arguments: count, max
AiDecksChosen = { $count } / { $max } 個を選択中
AiDecksUse = これらのデッキを使う
AiDecksUseOne = このデッキを使う
AiDecksPickFirst = デッキを1つ以上選んでください。
# Arguments: max
AiDecksFull = AIのデッキは{ $max }個までです。
AiDecksOwn = 標準のデッキ
AiDecksFixOne = 固定デッキにする
# Arguments: count
AiDecksAgain =
    { $count ->
       *[other] 記憶した{ $count }個のデッキからもう一度選ぶ
    }
AiDecksRemember = このAI用に記憶する
AiDecksRemembered = 前回と同じデッキ
AiDecksOneHere = このサーバーでは、AI1人につきデッキは1つです。複数選ぶと、すぐに1つが抽選されます。
AiDecksOnlyYours = このサーバーのデッキはAIに使えません。自分のデッキから選んでください。
# Arguments: deck
AiDecksDrawnNow = 抽選されたデッキ：{ $deck }。このサーバーでは、AI1人につきデッキは1つです。
AiDecksLoading = ほかのデッキを読み込み中…
AiDecksNoSideboard = サイドボードなし
