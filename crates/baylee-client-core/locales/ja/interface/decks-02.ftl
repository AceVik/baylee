BuildRailType = カード・タイプ
BuildRailMana = マナ総量
BuildRailShow = 表示
BuildAlsoNarrowing = 絞り込み中：{ $chips }
BuildChoosePrinting = 印刷版を選択…
BuildOpenCard = カードを開く
BuildAddToMain = メインに追加
BuildAddToSide = サイドボードに追加
BuildMoveToSide = サイドボードに移動
BuildMoveToMain = メインに移動
BuildRemoveAll = すべて削除
BuildHintMove = 移動
BuildHintAdd = 追加
BuildHintOther = もう一方のリスト
BuildHintSearch = 検索
BuildHintPreview = カード
BuildCommander = 統率者
BuildNoCommander = なし
BuildChoose = 選択
BuildPartner = パートナー
BuildTabMain = メイン
BuildTabSide = サイドボード
BuildTabStats = 統計
BuildByType = タイプ別
BuildByManaValue = マナ総量別
BuildByColour = 色別
BuildCollapseAll = すべて閉じる
BuildExpandAll = すべて展開
BuildManaValue = マナ総量{ $mana_value }
BuildManaValueUp = マナ総量{ $mana_value }以上
BuildMulticolour = 多色
BuildShakyOne = 1枚が完全には実装されていません
BuildShakyMany = { $count }枚が完全には実装されていません
BuildManaCurve = マナカーブ
BuildCurveNote = 土地以外のカードのマナ総量
BuildCurveLit = { $card_type }を強調表示中
BuildColourPips = 色マナ・シンボル
BuildLandShare = { $count } / { $total }
BuildDrawSeven = 7枚引く
BuildDrawNote = 押すたびに切り直し · デッキからカードは減りません
BuildStatsEmpty = カードを追加するとデッキの統計が表示されます
BuildLastAdded = 最後に追加
BuildPanePool = プール
BuildPaneDeck = デッキ
BuildNoCatalog = このGatewayにカード検索はありません – プールには組み込みカードのみ表示します
DeckTileIllegal = 使用不可
BuildSyntaxList = この禁止リストに含まれる
DeckTierUnranked = 未テスト
DeckTierInitiate = 銅の入門者
DeckTierApprentice = 鉄の見習い
DeckTierAdept = 青銅の熟達者
DeckTierVanguard = 銀の先駆者
DeckTierTactician = エメラルドの戦術家
DeckTierChampion = サファイアの覇者
DeckTierMaster = 黄金の達人
DeckTierGrandmaster = ルビーの大師
DeckTierArchmage = アメジストの大魔道士
DeckTierMythic = 神話の灯
DeckTierTranscendent = 霊気の永遠者
DeckTierTooltipNext = デッキランク段階 { $level }/11：{ $title }{ "\u000A" }{ $games }戦 · { $wins }勝（勝率{ $rate }%）{ "\u000A" }次のフレーム（{ $next }）：{ $next_games }戦かつ{ $next_wins }勝で獲得
DeckTierTooltipMax = デッキランク段階 { $level }/11：{ $title }（最高段階！）{ "\u000A" }{ $games }戦 · { $wins }勝（勝率{ $rate }%）
BuildCardFavDeckChip = ★ デッキのお気に入り
BuildCardFavGlobalChip = ★ 共通のお気に入り
BuildCardFavDeckItem = お気に入り（このデッキ）
BuildCardFavGlobalItem = お気に入り（共通）
BuildFavGlobalShort = 共通
BuildFavDeckTip = このデッキのお気に入りのみ表示
BuildFavGlobalChip = ★ 共通
BuildFavGlobalTip = 共通のカードお気に入りのみ表示
BuildGroupByType = タイプ別
BuildViewList = リスト表示
BuildViewGrid = グリッド表示
BuildViewCompact = コンパクト表示
BuildSortCriterionTip = 並び替え基準を選択
BuildSortDirAscTip = 並び順：昇順（クリックで降順）
BuildSortDirDescTip = 並び順：降順（クリックで解除）
BuildSortDirUnsetTip = 並び順：既定（クリックで昇順）
BuildVariantsTitle = このデッキのフォーマット別バージョン
BuildVariantSave = + 現在の状態を{ $format }版として保存
BuildVariantsNote = このデッキの各フォーマット向けカードリストを同時に保存します。各バージョンはフォーマットと禁止リストに照らして検証されます。
BuildVariantLegal = 使用可能
BuildVariantIssues =
    { $count } { $count ->
       *[other] 件の問題
    }
BuildVariantUnchecked = 未確認
BuildVariantActivate = 有効化
BuildStatAvgMana = 平均マナ総量
BuildStatManaSub =
    Σ { $total }マナ · 呪文{ $spells }{ $spells ->
       *[other] 枚
    }
BuildStatLandShare = 土地の割合
BuildStatInstantSpeed = インスタント・タイミング
BuildStatLegendary =
    伝説のカード{ $count }{ $count ->
       *[other] 枚
    }
BuildStatRecord = 戦績とランク
BuildStatNoGames = 0戦
BuildStatRecordLine = { $wins }勝 / { $games }戦（{ $percent }%）
BuildStatTierLine = 段階{ $level }/11 · { $title }
BuildPipsVsSources = コストの色マナ・シンボルとマナ源
BuildPipsDetail =
    シンボル{ $pips }{ $pips ->
       *[other] 個
    } · マナ源{ $sources }{ $sources ->
       *[other] 個
    }
BuildRarityDistribution = レアリティ分布
BuildOddsHead = 初手の確率（7枚）とシミュレーター
BuildOddsText = 土地2枚以上：{ $two_plus }% · 土地2～4枚：{ $two_to_four }% · MV 2以下のプレイ：{ $early }%
BuildHandSummary =
    引いた手札：土地{ $lands }{ $lands ->
       *[other] 枚
    } · 土地以外{ $spells }{ $spells ->
       *[other] 枚
    }
DecksAllFormats = すべてのフォーマット
DeckWithCommander = { $cards } + { $commanders }（統率者）
BuildStatsBesideCommander = 統率者を除く
