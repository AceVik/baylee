GuardAnswerFirst = 请先回答问题：它正在等你。
GuardPutAside = 问题已放到一边。重新打开后才能回答。
GuardNotOffered = 游戏现在不提供这个操作。
GuardBack = 返回选择
GuardBy = 来自 { $card }
GuardAsideTip = 放到一边，先看看牌桌。你的选择会保留。
GuardNoneSure = 确定不选？
BrowseKnown = 已知
BrowseGrow = 放大显示
BrowseShrink = 恢复原来大小
BrowseTakenNone = 尚未选择
BrowsePutBack = 取消选择
BrowseTakeAll = 全部选择 { $count } 张
BrowseStillMissing = 还差 { $count }
BrowsePeek = 仅供查看

BrowseOffered = 可选择

BrowseOthers = 不可选择

BrowseNothingHere = 这里没有可选择的牌。

ArrangeTop = 顶部

ArrangeBottom = 底部

BrowseOneMore = 多一张

BrowseOneFewer = 少一张

FlagNew = 新加入

FlagCastable = 现在可使用

FlagTaken = 已选择

ChipNonbasic = 非基本

ChipAtMost = 法术力值不大于 { $value }

ChipsMore = 更多筛选

RowCame = 回合 { $turn } · { $from }

RowExiledWith = 由 { $card } 放逐

RowPlayable = 可从此处使用

FiguresCosts = 法术力值 { $values }

FiguresCreatures =
    { $count ->
       *[other] { $count } 个生物，力量合计 { $power }，最大为 { $size } { $card }
    }

FiguresPrinted = 以牌面数值计

GaugeCards = { $name }：{ $have }/{ $need } 张牌

GaugeTypes = { $name }：{ $have }/{ $need } 种牌类别

GaugePermanents = { $name }：{ $have }/{ $need } 张永久物牌

GaugeSpells = { $name }：{ $have }/{ $need } 张瞬间与法术

GaugeFuel = { $name }，{ $card }：最多可用 { $have } 张牌支付

GaugeOthers = { $name }，{ $card }：需要另外 { $need } 张，现有 { $have } 张

OddsLibrary = 你的牌库

OddsLands =
    { $count ->
       *[other] { $cards } 张牌中还有 { $count } 张地
    }

OddsUnseen =
    { $count ->
       *[other] 你尚未看到的 { $cards } 张牌中还有 { $count } 张地
    }

OddsCard = { $card }：还有 { $count } 张

OddsLand = 抓到地的几率

OddsOneCard = 抓到 { $card } 的几率

OddsNext = 下一张牌

OddsNextThree = 接下来三张牌

OddsByTurn = 到回合 { $turn } 为止

OddsPlain = 每个抓牌步骤一张，不计额外抓牌。

OddsKnown = 你知道下一张牌：{ $card }。

OddsNone = 牌库中已没有。

OddsForeign = 这里有不属于你牌表的牌，几率只能靠猜。
