ReportButton = 問題を報告
ReportKindBug = バグ
ReportKindImprovement = 提案
ReportKindFeedback = フィードバック
ReportKindCrash = クラッシュ
ReportKindOther = その他
ReportTextHint = 何が起き、どうなることを期待していましたか？
ReportChars = { $count } / { $max }文字
ReportTextTooLong = テキストが{ $count }文字を超えています。
ReportIncludeHeading = あわせて送信（この端末に記憶）：
ReportAlways = 常に送信：入力内容、クライアントのバージョン、ゲームID。Gatewayは誰の名前も含まないゲーム記録を追加します。
ReportAlwaysLocal = 常に送信：入力内容とクライアントのバージョン。
ReportCatSystem = システムとハードウェア
ReportCatSystemHint = プラットフォーム、CPU数、GPU、ウィンドウと余白、言語、フレーム時間、FPS、カード画像のキャッシュ使用量。
ReportCatGame = あなたから見た卓
ReportCatGameHint = あなたから見える盤面、表示中の質問、選択したもの。あなたに隠されている情報は含みません。
ReportCatLog = ゲームログ
ReportCatLogHint = 他のプレイヤーの名前はPlayer A、Player Bなどに置き換えられます。
ReportCatSettings = 設定
ReportCatSettingsHint = 言語、表示設定、キー割り当て、記憶した回答。名前、アドレス、トークンは含みません。
ReportCatScreenshot = Bayleeウィンドウの画像
ReportCatScreenshotHint = このフォームを開いた時点のBaylee自身のウィンドウのみ。デスクトップや他のプログラム、他のウィンドウは含みません。他のプレイヤーの名前が写る場合があります。
ReportCatNothing = （送信するものはありません）
ReportCatNoShotOnWeb = （ブラウザー版では画像を撮影しません）
ReportCatScreenshotHintWeb = ブラウザークライアントはウィンドウを撮影できないため、ここから送るレポートにスクリーンショットは含まれません。この設定はデスクトップクライアントからの報告に適用されます。
ReportShotSize = { $width } × { $height }、{ $kilobytes } KB
ReportCrashesBox = クラッシュレポートを自動送信
ReportPreviewShow = 送信内容
ReportPreviewHide = プレビューを隠す
ReportSend = 送信
ReportClose = 閉じる
ReportSending = 送信中…
ReportPreparing = 添付ファイルを準備中…
ReportSent = ありがとうございます。レポート{ $id }を受け付けました。
ReportsUnavailable = このGatewayは現在レポートを受け付けていません。
ReportSignInAgain = セッションが終了しました。再度サインインしてからレポートを送信してください。
ReportTooLarge = レポートが大きすぎます。ウィンドウ画像かログを外して再試行してください。
ReportTooMany = 短時間に送信されたレポートが多すぎます。少し待ってから再送してください。
ReportUnreachable = Gatewayに接続できませんでした。レポートはここに残っています。
ReportNotPassedOn = Gatewayはレポートを転送できませんでした。レポートはここに残っています。後ほど再試行してください。
ReportFailed = レポートを送信できませんでした。後ほど再試行してください。
ReportNeedsSession = レポートを送るにはGatewayにサインインしてください。このクライアントには他の送信先がありません。
ReportGoesDirect = サインインしていないため、このレポートはアカウントなしで{ $url }のBayleeに直接送信されます。
ReportsDirectUnavailable = 現在、クライアントからの直接レポートは受け付けていません。Gatewayにサインインして送信してください。
ReportDirectUnreachable = レポートの送信先に接続できませんでした。レポートはここに残っています。
ReportRecordBox = このゲームの完全な記録を添付
ReportRecordHint = この端末でホストしたゲームの全操作を、シャッフルから記録したものです（{ $kilobytes } KB）。非公開の手札、ライブラリー、裏向きのカードを含む全員のカードが見えます。名前は含まれません。レポートごとに確認します。
ReportRecordNever = ゲーム記録の添付を今後提案しない
ReportConfirmTitle = このレポートを送信する？
ReportConfirmTo = 送信先：{ $url }
ReportConfirmText =
    入力内容（{ $count ->
       *[other] { $count }文字
    }）とこのビルドのバージョン
ReportConfirmPart = および：{ $label }
ReportConfirmRecord = およびこの端末でホストしたゲームの完全な記録（{ $kilobytes } KB）：非公開を含む全員のカード
ReportConfirmDevice = および、この端末がレポート用に作成したランダムなID。同じ端末からのレポートを関連付けるために使います。名前、アカウント、アドレスは含みません
ReportConfirmSend = 今すぐ送信
ReportConfirmBack = 戻る
ReportRecordLeftOut = ゲーム記録は大きすぎるため添付されませんでした。
ReportLeaked = 未送信：レポートにあなたの{ $secret }が含まれています。削除して再試行してください。
ReportTrimmed = サイズ制限に収めるため、ウィンドウ画像または古いログ行を省きました。
ReportAttachments = 添付ファイル
ReportAttachmentsCount = { $count } / { $total }
ReportSmallLine = { $count } / { $max }文字 · # カード · @ プレイヤー
ReportNowhere = 送信先がありません
ReportWhatIsSent = 送信内容
ReportRefHand = 手札
ReportRefBattlefield = 戦場
ReportRefStack = スタック
ReportRefGraveyard = 墓地
ReportRefExile = 追放
ReportRefCommand = 統率
ReportRefShown = 公開中
ReportRefLibraryTop = ライブラリーの一番上
ReportRefLogged = このゲームで見たカード
ReportRefYours = あなたの
ReportConfirmCardRefs =
    { $count ->
       *[other] カードへの参照{ $count }件
    }
ReportConfirmPlayerNames =
    { $count ->
       *[other] プレイヤー名{ $count }件
    }
ReportGoesGateway = セッションとともに{ $gateway }へ送信
ReportAccountBug = Baylee はこの不具合報告をあなたのアカウントに紐付けます。2027年1月1日午前0時（ベルリン時間）から、新しい報告を1件ずつ数えます。
ReportOpen = 問題を報告
ReportTopic = カテゴリ
ReportDescription = 説明
ReportReview = 内容を確認
ReportRetry = 再送信
ReportDelivered = レポートを送信しました
ReportCopyId = レポートIDをコピー
ReportCopyFailed = クリップボードにコピーできませんでした。
ReportDeliveryFailed = レポートを送信できませんでした
ReportSavedDraft = このセッション中は下書きが保持されます。
