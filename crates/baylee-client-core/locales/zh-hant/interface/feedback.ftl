ReportButton = 回報問題
ReportKindBug = 程式錯誤
ReportKindImprovement = 建議
ReportKindFeedback = Feedback
ReportKindCrash = 當機
ReportKindOther = 其他
ReportTextHint = 發生了什麼事？你原本預期會如何？
ReportChars = { $count } / { $max } 個字元
ReportTextTooLong = 文字超過 { $count } 個字元。
ReportIncludeHeading = 同時傳送（記錄於此裝置）：
ReportAlways = 一律傳送：你的文字、此 Client 版本及遊戲識別碼。Gateway 會附上自己的遊戲紀錄，其中不包含任何人名。
ReportAlwaysLocal = 一律傳送：你的文字及此 Client 版本。
ReportCatSystem = 系統與硬體
ReportCatSystemHint = 平台、CPU 數量、GPU、視窗和邊距、語言、影格時間、FPS 和卡圖快取用量。
ReportCatGame = 你看到的牌桌
ReportCatGameHint = 你的場面視圖、目前問題與已選項目。不含對你隱藏的資訊。
ReportCatLog = 你的遊戲紀錄
ReportCatLogHint = 其他玩家的名稱會替換為玩家 A、玩家 B 等。
ReportCatSettings = 設定
ReportCatSettingsHint = 語言、顯示設定、按鍵綁定及固定回答。不含名稱、地址或 Token。
ReportCatScreenshot = Baylee 視窗圖片
ReportCatScreenshotHint = 只包含你開啟此表單時的 Baylee 視窗，絕不包含桌面、其他程式或視窗。圖片可能顯示其他玩家的名稱。
ReportCatNothing = （此處沒有可傳送的內容）
ReportCatNoShotOnWeb = （瀏覽器版本不會擷取圖片）
ReportCatScreenshotHintWeb = 瀏覽器 Client 無法擷取視窗，因此從此處傳送的報告絕不包含 Screenshot。此設定適用於從桌面 Client 回報時。
ReportShotSize = { $width } × { $height }，{ $kilobytes } KB
ReportCrashesBox = 自動傳送當機報告
ReportPreviewShow = 傳送的內容
ReportPreviewHide = 隱藏預覽
ReportSend = 傳送
ReportClose = 關閉
ReportSending = 傳送中…
ReportPreparing = 正在準備附件…
ReportSent = 謝謝。已收到報告 { $id }。
ReportsUnavailable = 此 Gateway 目前不接受報告。
ReportSignInAgain = 你的工作階段已結束。請重新登入後再傳送報告。
ReportTooLarge = 報告太大。請移除視窗圖片或紀錄後重試。
ReportTooMany = 短時間內傳送的報告過多。請稍候再傳送。
ReportUnreachable = 無法連線至 Gateway。你的報告仍在此處。
ReportNotPassedOn = Gateway 無法轉送報告。你的報告仍在此處；請稍後重試。
ReportFailed = 無法傳送報告。請稍後重試。
ReportNeedsSession = 請登入 Gateway 以傳送報告。此 Client 沒有其他可傳送的地址。
ReportGoesDirect = 你尚未登入，因此此報告會不經 Account 直接傳送至 Baylee 的 { $url }。
ReportsDirectUnavailable = 該處目前不接受直接從 Client 傳送的報告。請登入 Gateway 以傳送。
ReportDirectUnreachable = 無法連線至報告地址。你的報告仍在此處。
ReportRecordBox = 附上此遊戲的完整紀錄
ReportRecordHint = 此裝置主持的遊戲從洗牌開始的每一步（{ $kilobytes } KB）。包含所有席位的卡牌，包括隱藏的手牌、牌庫及面朝下的牌。不含任何人名。每次回報時都會再次詢問。
ReportRecordNever = 不再提議附上遊戲紀錄
ReportConfirmTitle = 傳送此報告？
ReportConfirmTo = 收件處：{ $url }
ReportConfirmText =
    你的文字（{ $count } { $count ->
       *[other] 個字元
    }）及此版本的版本號
ReportConfirmPart = 以及：{ $label }
ReportConfirmRecord = 以及此裝置主持的遊戲完整紀錄（{ $kilobytes } KB）：所有席位的牌，包括隱藏的牌
ReportConfirmDevice = 以及此裝置為報告產生的隨機識別碼，用於連結來自同一裝置的報告；絕不包含你的姓名、Account 或地址
ReportConfirmSend = 立即傳送
ReportConfirmBack = 返回
ReportRecordLeftOut = 遊戲紀錄太大，無法附加，已予省略。
ReportLeaked = 未傳送：報告包含你的 { $secret }。請移除後重試。
ReportTrimmed = 為符合大小限制，已省略視窗圖片或較早的紀錄。
ReportAttachments = 附件
ReportAttachmentsCount = { $count } / { $total }
ReportSmallLine = { $count } / { $max } 個字元 · # 卡牌 · @ 玩家
ReportNowhere = 沒有可傳送的目的地
ReportWhatIsSent = 傳送的內容
ReportRefHand = 手牌
ReportRefBattlefield = 戰場
ReportRefStack = 堆疊
ReportRefGraveyard = 墳墓場
ReportRefExile = 放逐區
ReportRefCommand = 統帥區
ReportRefShown = 已展示
ReportRefLibraryTop = 牌庫頂
ReportRefLogged = 本局已見
ReportRefYours = 你的
ReportConfirmCardRefs =
    { $count ->
       *[other] { $count } 個卡牌參照
    }
ReportConfirmPlayerNames =
    { $count ->
       *[other] { $count } 個玩家名稱
    }
ReportGoesGateway = 隨你的工作階段傳送至 { $gateway }
ReportAccountBug = Baylee 會將這份錯誤回報連結至你的帳號。自柏林時間 2027 年 1 月 1 日 00:00 起，每份新回報只計算一次。
ReportOpen = 回報問題
ReportTopic = 類別
ReportDescription = 說明
ReportReview = 確認內容
ReportRetry = 重試
ReportDelivered = 報告已傳送
ReportCopyId = 複製報告 ID
ReportCopyFailed = 無法複製到剪貼簿。
ReportDeliveryFailed = 報告未傳送
ReportSavedDraft = 草稿會保留到本次工作階段結束。
