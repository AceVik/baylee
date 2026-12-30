GuardAnswerFirst = 先に質問に答えてください。あなたの回答待ちです。
GuardPutAside = 質問はわきに置かれています。答えるにはもう一度開いてください。
GuardNotOffered = 今はその操作を選べません。
GuardBack = 選択に戻る
GuardBy = { $card }による
GuardAsideTip = わきに置いてテーブルを見ます。選択はそのまま残ります。
GuardNoneSure = 本当に選びませんか？
BrowseKnown = 既知
BrowseGrow = 大きく表示
BrowseShrink = 元の大きさに戻す
BrowseTakenNone = まだ選択なし
BrowsePutBack = 選択を外す
BrowseTakeAll = { $count }枚すべて選ぶ
BrowseStillMissing = あと{ $count }
BrowsePeek = 閲覧のみ

BrowseOffered = 選べるカード

BrowseOthers = 選べないカード

BrowseNothingHere = ここに選べるカードはありません。

ArrangeTop = 上

ArrangeBottom = 下

BrowseOneMore = 1枚増やす

BrowseOneFewer = 1枚減らす

FlagNew = 新着

FlagCastable = 今プレイ可能

FlagTaken = 選択済み

ChipNonbasic = 基本でない

ChipAtMost = マナ総量{ $value }以下

ChipsMore = 他のフィルター

RowCame = ターン{ $turn } · { $from }

RowExiledWith = { $card }により追放

RowPlayable = ここからプレイ可能

FiguresCosts = マナ総量 { $values }

FiguresCreatures =
    { $count ->
       *[other] クリーチャー{ $count }体、パワー合計{ $power }、最大は{ $size } { $card }
    }

FiguresPrinted = カード記載の値

GaugeCards = { $name }：カード{ $have }／{ $need }枚

GaugeTypes = { $name }：カード・タイプ{ $have }／{ $need }種類

GaugePermanents = { $name }：パーマネント・カード{ $have }／{ $need }枚

GaugeSpells = { $name }：インスタントとソーサリー{ $have }／{ $need }枚

GaugeFuel = { $name }、{ $card }：最大{ $have }枚で支払える

GaugeOthers = { $name }、{ $card }：他に{ $need }枚必要、現在{ $have }枚

OddsLibrary = あなたのライブラリー

OddsLands =
    { $count ->
       *[other] 残り{ $cards }枚中、土地は{ $count }枚
    }

OddsUnseen =
    { $count ->
       *[other] まだ見ていない{ $cards }枚中、土地は{ $count }枚
    }

OddsCard = { $card }：残り{ $count }枚

OddsLand = 土地を引く確率

OddsOneCard = { $card }を引く確率

OddsNext = 次の1枚

OddsNextThree = 次の3枚

OddsByTurn = ターン{ $turn }まで

OddsPlain = ドロー・ステップごとに1枚。追加のドローは含みません。

OddsKnown = 次のカードは分かっています：{ $card }。

OddsNone = ライブラリーには残っていません。

OddsForeign = リストにないカードが含まれているため、確率は推測になります。
