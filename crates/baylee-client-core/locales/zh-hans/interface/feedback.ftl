ReportButton = 报告问题
ReportKindBug = 错误
ReportKindImprovement = 建议
ReportKindFeedback = Feedback
ReportKindCrash = 崩溃
ReportKindOther = 其他
ReportTextHint = 发生了什么？你原本期望发生什么？
ReportChars = { $count } / { $max } 个字符
ReportTextTooLong = 文本超过 { $count } 个字符。
ReportIncludeHeading = 同时发送（此设备会记住）：
ReportAlways = 始终发送：你的文字、此 Client 的版本及游戏 ID。Gateway 会附加自己的游戏记录，其中不包含任何人的姓名。
ReportAlwaysLocal = 始终发送：你的文字和此 Client 的版本。
ReportCatSystem = 系统和硬件
ReportCatSystemHint = 平台、CPU 数量、GPU、窗口和边距、语言、帧时间、FPS 和卡图缓存用量。
ReportCatGame = 你看到的牌桌
ReportCatGameHint = 你的战场视图、当前问题和已选择的内容。不包含对你隐藏的信息。
ReportCatLog = 你的游戏日志
ReportCatLogHint = 其他玩家的名称会被替换为玩家 A、玩家 B 等。
ReportCatSettings = 设置
ReportCatSettingsHint = 语言、显示设置、按键绑定和固定回答。不含名称、地址或 Token。
ReportCatScreenshot = Baylee 窗口图片
ReportCatScreenshotHint = 仅包含打开此表单时 Baylee 自己的窗口：绝不包含桌面、其他程序或其他窗口。图片可能显示其他玩家的名称。
ReportCatNothing = （这里没有可发送的内容）
ReportCatNoShotOnWeb = （浏览器版不拍摄图片）
ReportCatScreenshotHintWeb = 浏览器 Client 无法截取窗口，因此在此发送的报告绝不会包含 Screenshot。此设置适用于从桌面 Client 发送的报告。
ReportShotSize = { $width } × { $height }，{ $kilobytes } KB
ReportCrashesBox = 自动发送崩溃报告
ReportPreviewShow = 发送的内容
ReportPreviewHide = 隐藏预览
ReportSend = 发送
ReportClose = 关闭
ReportSending = 正在发送…
ReportPreparing = 正在准备附件…
ReportSent = 谢谢。已收到报告 { $id }。
ReportsUnavailable = 此 Gateway 目前不接收报告。
ReportSignInAgain = 你的会话已结束。请重新登录后发送报告。
ReportTooLarge = 报告过大。请去掉窗口图片或日志后重试。
ReportTooMany = 短时间内报告过多。请稍等后再发送。
ReportUnreachable = 无法连接 Gateway。你的报告仍保留在此。
ReportNotPassedOn = Gateway 无法转发报告。你的报告仍保留在此；请稍后重试。
ReportFailed = 无法发送报告。请稍后重试。
ReportNeedsSession = 登录 Gateway 以发送报告。此 Client 不知道其他可发送的地址。
ReportGoesDirect = 你尚未登录，因此此报告将直接发送至 { $url } 的 Baylee，不附带 Account。
ReportsDirectUnavailable = 此处目前不接收 Client 直接发送的报告。请登录 Gateway 后发送。
ReportDirectUnreachable = 无法连接报告地址。你的报告仍保留在此。
ReportRecordBox = 附上此局游戏的完整记录
ReportRecordHint = 此设备主持的游戏从洗牌开始的每一步操作（{ $kilobytes } KB）。其中显示所有席位的卡牌，包括隐藏的手牌、牌库和面朝下的牌。不包含任何人的姓名。每次报告都会再次询问。
ReportRecordNever = 永不建议附加游戏记录
ReportConfirmTitle = 发送此报告？
ReportConfirmTo = 收件地址：{ $url }
ReportConfirmText =
    你的文字（{ $count } 个{ $count ->
       *[other] 字符
    }）及此版本的版本号
ReportConfirmPart = 以及：{ $label }
ReportConfirmRecord = 以及此设备主持的游戏完整记录（{ $kilobytes } KB）：所有席位的卡牌，包括隐藏的牌
ReportConfirmDevice = 以及此设备为报告生成的随机 ID，以便关联同一设备的报告；绝不包含你的姓名、Account 或地址
ReportConfirmSend = 立即发送
ReportConfirmBack = 返回
ReportRecordLeftOut = 游戏记录过大，无法附加，已将其排除。
ReportLeaked = 未发送：报告包含你的 { $secret }。请移除后重试。
ReportTrimmed = 为符合大小限制，窗口图片或较早的日志行已被排除。
ReportAttachments = 附件
ReportAttachmentsCount = { $count } / { $total }
ReportSmallLine = { $count } / { $max } 个字符 · # 卡牌 · @ 玩家
ReportNowhere = 没有发送目标
ReportWhatIsSent = 发送的内容
ReportRefHand = 手牌
ReportRefBattlefield = 战场
ReportRefStack = 堆叠
ReportRefGraveyard = 坟墓场
ReportRefExile = 放逐区
ReportRefCommand = 统帅区
ReportRefShown = 已显示
ReportRefLibraryTop = 牌库顶
ReportRefLogged = 本局已见
ReportRefYours = 你的
ReportConfirmCardRefs =
    { $count ->
       *[other] { $count } 个卡牌引用
    }
ReportConfirmPlayerNames =
    { $count ->
       *[other] { $count } 个玩家名称
    }
ReportGoesGateway = 使用你的会话发送至 { $gateway }
ReportAccountBug = Baylee 会将此错误报告关联到你的账号。从柏林时间 2027 年 1 月 1 日 00:00 起，每份新报告只计一次。
ReportOpen = 报告问题
ReportTopic = 类别
ReportDescription = 描述
ReportReview = 核对内容
ReportRetry = 重试
ReportDelivered = 报告已发送
ReportCopyId = 复制报告 ID
ReportCopyFailed = 无法复制到剪贴板。
ReportDeliveryFailed = 报告未发送
ReportSavedDraft = 草稿将保留至本次会话结束。
