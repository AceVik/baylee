BuildRailType = 카드 유형
BuildRailMana = 마나 값
BuildRailShow = 표시
BuildAlsoNarrowing = 추가 필터: { $chips }
BuildChoosePrinting = 판본 선택…
BuildOpenCard = 카드 열기
BuildAddToMain = 메인에 추가
BuildAddToSide = Sideboard에 추가
BuildMoveToSide = Sideboard로 이동
BuildMoveToMain = 메인으로 이동
BuildRemoveAll = 모두 제거
BuildHintMove = 이동
BuildHintAdd = 추가
BuildHintOther = 다른 목록
BuildHintSearch = 검색
BuildHintPreview = 카드
BuildCommander = Commander
BuildNoCommander = 없음
BuildChoose = 선택
BuildPartner = 파트너
BuildTabMain = 메인
BuildTabSide = Sideboard
BuildTabStats = 통계
BuildByType = 유형별
BuildByManaValue = 마나 값별
BuildByColour = 색별
BuildCollapseAll = 모두 접기
BuildExpandAll = 모두 펼치기
BuildManaValue = 마나 값 { $mana_value }
BuildManaValueUp = 마나 값 { $mana_value } 이상
BuildMulticolour = 다색
BuildShakyOne = 카드 1장이 완전히 구현되지 않았습니다
BuildShakyMany = 카드 { $count }장이 완전히 구현되지 않았습니다
BuildManaCurve = 마나 곡선
BuildCurveNote = 마나 값별 대지가 아닌 카드
BuildCurveLit = { $card_type } 강조됨
BuildColourPips = 색 마나 기호
BuildLandShare = { $count } / { $total }
BuildDrawSeven = 일곱 장 뽑기
BuildDrawNote = 누를 때마다 새로 섞음 · Deck에서 카드가 빠지지 않음
BuildStatsEmpty = Deck의 수치를 보려면 카드를 추가하세요
BuildLastAdded = 최근 추가
BuildPanePool = 카드 풀
BuildPaneDeck = Deck
BuildNoCatalog = 이 Gateway에는 카드 검색 기능이 없습니다 – 카드 풀에 컴파일된 카드만 표시됩니다
DeckTileIllegal = 사용 불가
BuildSyntaxList = 이 금지 목록에 있음
DeckTierUnranked = 테스트 안 됨
DeckTierInitiate = 구리 입문자
DeckTierApprentice = 철 견습생
DeckTierAdept = 청동 숙련자
DeckTierVanguard = 은 선봉대
DeckTierTactician = 에메랄드 전술가
DeckTierChampion = 사파이어 챔피언
DeckTierMaster = 황금 마스터
DeckTierGrandmaster = 루비 그랜드마스터
DeckTierArchmage = 자수정 대마법사
DeckTierMythic = 미식 스파크
DeckTierTranscendent = 에테르 영원자
DeckTierTooltipNext = Deck 랭크 등급 { $level }/11: { $title }{ "\u000A" }{ $games }게임 · { $wins }승 (승률 { $rate }%){ "\u000A" }다음 프레임 ({ $next }): { $next_games }게임 및 { $next_wins }승 달성 시
DeckTierTooltipMax = Deck 랭크 등급 { $level }/11: { $title } (최고 등급!){ "\u000A" }{ $games }게임 · { $wins }승 (승률 { $rate }%)
BuildCardFavDeckChip = ★ Deck 즐겨찾기
BuildCardFavGlobalChip = ★ 전체 즐겨찾기
BuildCardFavDeckItem = 즐겨찾기 (이 Deck)
BuildCardFavGlobalItem = 즐겨찾기 (전체)
BuildFavGlobalShort = 전체
BuildFavDeckTip = 이 Deck의 즐겨찾기만 표시
BuildFavGlobalChip = ★ 전체
BuildFavGlobalTip = 전체 카드 즐겨찾기만 표시
BuildGroupByType = 유형별
BuildViewList = 목록 보기
BuildViewGrid = 격자 보기
BuildViewCompact = 간략히 보기
BuildSortCriterionTip = 정렬 기준 선택
BuildSortDirAscTip = 정렬 방향: 오름차순 (클릭하여 내림차순)
BuildSortDirDescTip = 정렬 방향: 내림차순 (클릭하여 해제)
BuildSortDirUnsetTip = 정렬 방향: 기본 순서 (클릭하여 오름차순)
BuildVariantsTitle = 이 Deck의 포맷별 버전
BuildVariantSave = + 현재 상태를 { $format } 버전으로 저장
BuildVariantsNote = 여러 포맷에 맞춘 이 Deck의 카드 목록을 동시에 저장합니다. 각 버전은 해당 포맷과 금지 목록을 기준으로 검사합니다.
BuildVariantLegal = 사용 가능
BuildVariantIssues =
    { $count ->
       *[other] 문제 { $count }개
    }
BuildVariantUnchecked = 확인 안 됨
BuildVariantActivate = 활성화
BuildStatAvgMana = 평균 마나 값
BuildStatManaSub =
    마나 총 { $total } · { $spells ->
       *[other] 주문 { $spells }개
    }
BuildStatLandShare = 대지 비율
BuildStatInstantSpeed = 순간 속도
BuildStatLegendary =
    { $count ->
       *[other] 전설적 카드 { $count }장
    }
BuildStatRecord = 전적 및 랭크
BuildStatNoGames = 0게임
BuildStatRecordLine = { $games }게임 { $wins }승 ({ $percent }%)
BuildStatTierLine = 등급 { $level }/11 · { $title }
BuildPipsVsSources = 비용 기호와 마나 원천
BuildPipsDetail =
    { $pips ->
       *[other] 마나 기호 { $pips }개
    } · { $sources ->
       *[other] 원천 { $sources }개
    }
BuildRarityDistribution = 희귀도 분포
BuildOddsHead = 시작 손 확률 (7장) 및 시뮬레이터
BuildOddsText = 대지 2장 이상: { $two_plus }% · 대지 2~4장: { $two_to_four }% · MV 2 이하 플레이: { $early }%
BuildHandSummary =
    뽑은 손: { $lands ->
       *[other] 대지 { $lands }장
    } · { $spells ->
       *[other] 대지 아닌 카드 { $spells }장
    }
DecksAllFormats = 모든 포맷
DeckWithCommander = { $cards } + { $commanders } Commander
BuildStatsBesideCommander = Commander 제외
