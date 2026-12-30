GuardAnswerFirst = 請先回答問題：它正在等你。
GuardPutAside = 問題已放到一旁。重新開啟後才能回答。
GuardNotOffered = 遊戲現在不提供這個操作。
GuardBack = 返回選擇
GuardBy = 來自 { $card }
GuardAsideTip = 放到一旁，先看看牌桌。你的選擇會保留。
GuardNoneSure = 確定不選？
BrowseKnown = 已知
BrowseGrow = 放大顯示
BrowseShrink = 恢復原來大小
BrowseTakenNone = 尚未選擇
BrowsePutBack = 取消選擇
BrowseTakeAll = 全部選擇 { $count } 張
BrowseStillMissing = 還差 { $count }
BrowsePeek = 僅供查看

BrowseOffered = 可選擇

BrowseOthers = 不可選擇

BrowseNothingHere = 這裡沒有可選擇的牌。

ArrangeTop = 頂部

ArrangeBottom = 底部

BrowseOneMore = 多一張

BrowseOneFewer = 少一張

FlagNew = 新加入

FlagCastable = 現在可使用

FlagTaken = 已選擇

ChipNonbasic = 非基本

ChipAtMost = 魔法力值不大於 { $value }

ChipsMore = 更多篩選

RowCame = 回合 { $turn } · { $from }

RowExiledWith = 由 { $card } 放逐

RowPlayable = 可從此處使用

FiguresCosts = 魔法力值 { $values }

FiguresCreatures =
    { $count ->
       *[other] { $count } 個生物，力量合計 { $power }，最大為 { $size } { $card }
    }

FiguresPrinted = 以牌面數值計

GaugeCards = { $name }：{ $have }/{ $need } 張牌

GaugeTypes = { $name }：{ $have }/{ $need } 種牌類別

GaugePermanents = { $name }：{ $have }/{ $need } 張永久物牌

GaugeSpells = { $name }：{ $have }/{ $need } 張瞬間與巫術

GaugeFuel = { $name }，{ $card }：最多可用 { $have } 張牌支付

GaugeOthers = { $name }，{ $card }：需要另外 { $need } 張，現有 { $have } 張

OddsLibrary = 你的牌庫

OddsLands =
    { $count ->
       *[other] { $cards } 張牌中還有 { $count } 張地
    }

OddsUnseen =
    { $count ->
       *[other] 你尚未看到的 { $cards } 張牌中還有 { $count } 張地
    }

OddsCard = { $card }：還有 { $count } 張

OddsLand = 抽到地的機率

OddsOneCard = 抽到 { $card } 的機率

OddsNext = 下一張牌

OddsNextThree = 接下來三張牌

OddsByTurn = 到回合 { $turn } 為止

OddsPlain = 每個抽牌步驟一張，不計額外抽牌。

OddsKnown = 你知道下一張牌：{ $card }。

OddsNone = 牌庫中已沒有。

OddsForeign = 這裡有不屬於你牌表的牌，機率只能靠猜。
