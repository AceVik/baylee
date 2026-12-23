RoomStepsHint = 卓で変えたいことを伝えてください。変更はすべて事前に表示され、決めるのはあなたです。AIに渡るのはあなたの文と席の数字で、名前はあなたが書いたものだけです。
RoomStepsPrompt = 例：2チームを交互に座らせて
RoomStepsMore = どこを変えますか？
RoomStepsTitle = 提案
RoomStepsGroupLeaves = 卓から外す
RoomStepsGroupSeats = 席とチーム
RoomStepsGroupPlayers = AIとデッキ
RoomStepsGroupRules = ルールと開始時
RoomStepsGroupRoom = 部屋
RoomStepsGroupHost = 新しいホスト
RoomStepsNow = 現在
RoomStepsThen = 変更後
# Arguments: what, from, to
RoomStepsChange = { $what }：{ $from } → { $to }
# Arguments: seat
RoomStepsSeat = 席{ $seat }
# Arguments: seat
RoomStepsAiAt = 席{ $seat }のAI
RoomStepsSeating = 新しい席順
RoomStepsSpread = チームを交互に座らせる
# Arguments: player
RoomStepsFix = { $player }の席を固定
# Arguments: player
RoomStepsUnfix = { $player }の席の固定を解除
# Arguments: player, what
RoomStepsStart = { $player }の開始時：{ $what }
# Arguments: player, what
RoomStepsStartMore = { $player }の開始時に追加：{ $what }
RoomStepsCardUnknown = 不明なカード
# Arguments: player
RoomStepsStartPlain = { $player }の開始時：ルールどおり、追加なし
# Arguments: player, other
RoomStepsStartLike = { $player }の開始時：{ $other }と同じ
# Arguments: player, decks
RoomStepsDeck = { $player }のデッキ：{ $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
       *[other] { $player }のデッキ{ $count }個、1個を抽選：{ $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player }は標準のデッキを使用
# Arguments: player
RoomStepsRemove = { $player }を卓から外す
# Arguments: player
RoomStepsRemoveNote = あなたが外したことが{ $player }に伝わります。また着席できます。
# Arguments: player
RoomStepsHost = { $player }がホストになる
# Arguments: player
RoomStepsHostNote = 以後、この部屋を設定し、返せるのは{ $player }だけです。
RoomStepsReady = あなたは準備完了
RoomStepsNotReady = あなたは準備未完了
RoomStepsBegin = ゲームを開始
RoomStepsModel = AIモデル
RoomStepsAlready = すでにそうなっています
RoomStepsForGood = 元に戻せません
RoomStepsNews = 再確認済み
RoomStepsNoRemove = プレイヤーを外すには、誰を外すかをはっきり伝えてください。
RoomStepsNoPlayerDeck = デッキは各プレイヤーが選びます。
RoomStepsNoPlayerName = 名前は各プレイヤーが選びます。
RoomStepsNoPlayerReady = 準備完了は各プレイヤーが伝えます。
# Arguments: control
RoomStepsNoPassword = パスワードは「{ $control }」で自分で設定してください。
RoomStepsNoClock = 開いている部屋では時計を変更できません。
RoomStepsNoSpectators = 開いている部屋では観戦設定を変更できません。
RoomStepsNoCardDetails = 開始時のカードのカウンターとイラストは手動で設定します。
RoomStepsNoOwnModel = 自分のAIの接続と切断は手動で行います。
RoomStepsNoLeave = 退室は自分で行います。
RoomStepsNoUnclear = わからない部分がありました。別の言い方でどうぞ。
RoomStepsNoStart = ゲームは、はっきり指示したときだけ始まります。
RoomStepsNoOther = 部屋にその設定はありません。
RoomStepsNoSeat = その席はありません。
RoomStepsNoGone = その席にはもう別の人がいます。
RoomStepsNoTaken = この席にはプレイヤーがいます。
RoomStepsNoNobody = この席には誰もいません。
RoomStepsNoModelMove = AIモデルは席を移れません。
RoomStepsNoMoves = この部屋では席を移せません。
RoomStepsNoTeams = まだ2チームありません。
RoomStepsNoPersonStays = プレイヤーが席を失ってしまいます。
RoomStepsNoGiantSeats = 双頭巨人戦は4席です。
RoomStepsNoGiantLife = 双頭巨人戦の開始ライフは全員同じ30か60です。
RoomStepsNoCard = このクライアントが知らないカードが含まれています。
RoomStepsNoManyCards = 1席の開始時のカードが多すぎます。
RoomStepsNoDeck = 合うデッキが見つかりません。
# Arguments: deck
RoomStepsNoDeckFits = 「{ $deck }」はこの部屋では使えません。
RoomStepsNoOneDeck = あなたが使うデッキは1個だけです。
RoomStepsNoManyDecks = 1つのAIにデッキが多すぎます。
RoomStepsNoOldServer = このサーバーはまだ対応していません。
RoomStepsNoWhichModel = どのAIモデルか伝えてください。
RoomStepsNoModel = ここで使えるAIモデルはありません。
RoomStepsNoName = その名前は使えません。
RoomStepsNoTeam = そのチームはありません。
RoomStepsNoPerson = ホストになれるのはプレイヤーだけです。
RoomStepsNoLocal = サーバー上の部屋でのみ使えます。
RoomStepsNoReady = まだ全員の準備ができていません。
RoomStepsNoHostReady = デッキがあればあなたは常に準備完了です。開始するのはあなたです。
RoomStepsNoFreeSeats = まだ空席があります。
RoomStepsNoOneSide = 全員が同じチームになってしまいます。
RoomStepsNoWay = この部屋ではできません。
# Arguments: count
RoomStepsAccept =
    { $count ->
       *[other] { $count }件の変更を承認
    }
RoomStepsRefuse = 却下
RoomStepsRefused = 却下しました。何も変わっていません。どこを変えるか伝えてください。
RoomStepsChanged = 部屋が変わりました。印の付いた行を再確認しました。
# Arguments: piece
RoomStepsUnsure = 「{ $piece }」はここでは複数の意味に取れるため、プレイヤー名とは見なしませんでした。席の番号で伝えてください。
RoomStepsNothing = 変更する点は見つかりませんでした。
RoomStepsDraft = 先に自分の変更を保存または破棄してください。
RoomStepsAsking = アシスタントが考えています。
RoomStepsNoLine = 実行できる変更が選ばれていません。
RoomStepsNoEffect = これらの変更を合わせると、部屋は今のままです。
# Arguments: done, count
RoomStepsRunning = 手順 { $done } / { $count }
RoomStepsStopping = この変更のあとで止めます
RoomStepsStop = 止める
# Arguments: count
RoomStepsDone =
    { $count ->
       *[other] { $count }件を変更しました
    }
RoomStepsUndone = 元に戻しました。部屋は以前のままです。
RoomStepsUndonePart = 次を除いて元に戻しました：
RoomStepsStayPlayer = 退席したプレイヤーは自動では戻りません。
RoomStepsStayModel = 退いたAIモデルは自動では戻りません。
RoomStepsStayDecks = AIの以前のデッキはこの端末ではわかりません。
RoomStepsStayOwnDeck = 自分のデッキは今のままです。
RoomStepsStayList = 以前の禁止リストはこの端末ではわかりません。
RoomStepsStayReady = プレイヤーはもう一度準備完了を伝える必要があります。
# Arguments: done, count
RoomStepsStopped = 止まりました。{ $count }件中{ $done }件の手順が完了しています。
# Arguments: change
RoomStepsStoppedAt = 未実行：{ $change }
# Arguments: change
RoomStepsOpen = 未確認：{ $change }
RoomStepsStopRefused = 部屋が受け付けませんでした。
RoomStepsStopLost = サーバーに接続できませんでした。この変更は行われた可能性があります。
RoomStepsStopUnseen = 部屋にはまだこの変更が表示されていません。行われた可能性があります。
RoomStepsStopChanged = その間に別の人が部屋を変更しました。
RoomStepsStopHost = あなたが止めました。
# Arguments: control
RoomStepsPassword = パスワードはAIに送られません。「{ $control }」で設定してください。
RoomStepsTurns = チームを交互に
RoomStepsTurnsWords = チームを交互に座らせて
RoomStepsTeams = 2チーム
RoomStepsTeamsWords = 2チームを作って交互に座らせて
RoomStepsFill = AIで埋める
RoomStepsFillWords = 空席に合うデッキを持つAIを入れて
RoomStepsQuick = 短めのゲーム
RoomStepsQuickWords = ライフ30、無料マリガン1回で開始
