ReportButton = 문제 보고
ReportKindBug = 버그
ReportKindImprovement = 제안
ReportKindFeedback = Feedback
ReportKindCrash = 충돌
ReportKindOther = 기타
ReportTextHint = 어떤 일이 있었으며 무엇을 예상했나요?
ReportChars = { $count } / { $max }자
ReportTextTooLong = 텍스트가 { $count }자를 초과합니다.
ReportIncludeHeading = 추가로 보내기 (이 기기에 기억됨):
ReportAlways = 항상 전송됨: 작성한 내용, 이 Client 버전 및 게임 ID. Gateway가 누구의 이름도 포함하지 않는 게임 기록을 추가합니다.
ReportAlwaysLocal = 항상 전송됨: 작성한 내용과 이 Client 버전.
ReportCatSystem = 시스템 및 하드웨어
ReportCatSystemHint = 플랫폼, CPU 수, GPU, 창과 여백, 언어, 프레임 시간, FPS 및 카드 이미지 캐시 사용량.
ReportCatGame = 내가 보는 테이블
ReportCatGameHint = 내가 보는 전장, 열려 있는 질문 및 선택한 항목. 내게 숨겨진 정보는 포함되지 않습니다.
ReportCatLog = 내 게임 로그
ReportCatLogHint = 다른 플레이어의 이름은 플레이어 A, 플레이어 B 등으로 바뀝니다.
ReportCatSettings = 설정
ReportCatSettingsHint = 언어, 화면 설정, 키 배정 및 저장된 응답. 이름, 주소 또는 Token은 포함되지 않습니다.
ReportCatScreenshot = Baylee 창 이미지
ReportCatScreenshotHint = 이 양식을 열었을 때의 Baylee 창만 포함됩니다. 바탕화면, 다른 프로그램 또는 창은 포함되지 않습니다. 다른 플레이어의 이름이 보일 수 있습니다.
ReportCatNothing = (보낼 항목 없음)
ReportCatNoShotOnWeb = (브라우저 버전은 이미지를 캡처하지 않습니다)
ReportCatScreenshotHintWeb = 브라우저 Client는 창을 캡처할 수 없어 여기서 보내는 보고서에 Screenshot이 포함되지 않습니다. 이 설정은 데스크톱 Client에서 보고할 때 적용됩니다.
ReportShotSize = { $width } × { $height }, { $kilobytes } KB
ReportCrashesBox = 충돌 보고서 자동 전송
ReportPreviewShow = 전송 내용
ReportPreviewHide = 미리 보기 숨기기
ReportSend = 보내기
ReportClose = 닫기
ReportSending = 보내는 중…
ReportPreparing = 첨부 파일 준비 중…
ReportSent = 감사합니다. 보고서 { $id }을 받았습니다.
ReportsUnavailable = 이 Gateway는 지금 보고서를 받지 않습니다.
ReportSignInAgain = 세션이 종료되었습니다. 다시 로그인한 뒤 보고서를 보내세요.
ReportTooLarge = 보고서가 너무 큽니다. 창 이미지나 로그를 제외하고 다시 시도하세요.
ReportTooMany = 짧은 시간에 너무 많은 보고서를 보냈습니다. 잠시 기다린 뒤 다시 보내세요.
ReportUnreachable = Gateway에 연결할 수 없습니다. 보고서는 여기에 남아 있습니다.
ReportNotPassedOn = Gateway가 보고서를 전달하지 못했습니다. 보고서는 여기에 남아 있습니다. 나중에 다시 시도하세요.
ReportFailed = 보고서를 보내지 못했습니다. 나중에 다시 시도하세요.
ReportNeedsSession = 보고서를 보내려면 Gateway에 로그인하세요. 이 Client에는 보낼 다른 주소가 없습니다.
ReportGoesDirect = 로그인하지 않아 이 보고서는 Account 없이 { $url }의 Baylee로 직접 전송됩니다.
ReportsDirectUnavailable = 현재 이 주소에서는 Client가 직접 보내는 보고서를 받지 않습니다. Gateway에 로그인하여 보내세요.
ReportDirectUnreachable = 보고서 주소에 연결할 수 없습니다. 보고서는 여기에 남아 있습니다.
ReportRecordBox = 이 게임의 전체 기록 첨부
ReportRecordHint = 이 기기에서 호스팅한 게임의 섞기부터 모든 행동 ({ $kilobytes } KB). 숨겨진 손, 서고, 뒷면 카드를 포함해 모든 자리의 카드가 표시됩니다. 이름은 포함되지 않습니다. 보고서마다 다시 묻습니다.
ReportRecordNever = 게임 기록 첨부를 다시 제안하지 않기
ReportConfirmTitle = 이 보고서를 보낼까요?
ReportConfirmTo = 받는 곳: { $url }
ReportConfirmText =
    작성한 내용 ({ $count ->
       *[other] { $count }자
    }) 및 이 빌드의 버전
ReportConfirmPart = 추가: { $label }
ReportConfirmRecord = 추가: 이 기기에서 호스팅한 게임의 전체 기록 ({ $kilobytes } KB): 숨겨진 카드를 포함한 모든 자리의 카드
ReportConfirmDevice = 추가: 이 기기가 보고서용으로 만든 임의 ID. 같은 기기의 보고서를 연결하는 데 사용되며 이름, Account 또는 주소는 포함되지 않습니다
ReportConfirmSend = 지금 보내기
ReportConfirmBack = 뒤로
ReportRecordLeftOut = 게임 기록이 너무 커서 첨부하지 않았습니다.
ReportLeaked = 전송되지 않음: 보고서에 { $secret } 포함되어 있습니다. 제거한 뒤 다시 시도하세요.
ReportTrimmed = 크기 제한에 맞추기 위해 창 이미지 또는 오래된 로그 줄을 제외했습니다.
ReportAttachments = 첨부 파일
ReportAttachmentsCount = { $count } / { $total }
ReportSmallLine = { $count } / { $max }자 · # 카드 · @ 플레이어
ReportNowhere = 보낼 곳 없음
ReportWhatIsSent = 전송 내용
ReportRefHand = 손
ReportRefBattlefield = 전장
ReportRefStack = 스택
ReportRefGraveyard = 무덤
ReportRefExile = 추방
ReportRefCommand = 커맨드
ReportRefShown = 표시됨
ReportRefLibraryTop = 서고 맨 위
ReportRefLogged = 이 게임에서 봄
ReportRefYours = 내 것
ReportConfirmCardRefs =
    { $count ->
       *[other] 카드 참조 { $count }개
    }
ReportConfirmPlayerNames =
    { $count ->
       *[other] 플레이어 이름 { $count }개
    }
ReportGoesGateway = 세션과 함께 { $gateway }에 전송
ReportAccountBug = Baylee는 이 버그 신고를 회원님의 계정에 연결합니다. 2027년 1월 1일 00:00(베를린 시간)부터 새 신고는 각각 한 번만 집계됩니다.
ReportOpen = 문제 보고
ReportTopic = 카테고리
ReportDescription = 설명
ReportReview = 내용 확인
ReportRetry = 다시 보내기
ReportDelivered = 보고서를 보냈습니다
ReportCopyId = 보고서 ID 복사
ReportCopyFailed = 클립보드에 복사하지 못했습니다.
ReportDeliveryFailed = 보고서를 보내지 못했습니다
ReportSavedDraft = 이번 세션이 끝날 때까지 초안이 유지됩니다.
