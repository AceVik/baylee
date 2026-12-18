McpSetupTitle = MCPの設定
McpSetupConnect = エージェントを接続
McpSetupShell = ターミナルでプロジェクトフォルダーを開き、このコマンドを実行してください。その後、このエージェントで新しいセッションを開始してください。
McpSetupPowerShell = PowerShellでプロジェクトフォルダーを開き、このコマンドを実行してください。その後、このエージェントで新しいセッションを開始してください。
McpSetupJson = 既存のサーバーを残したまま、エージェントのMCP設定にこのサーバーを追加し、設定を読み込み直してください。
McpSetupStdio = MCPの通信方式をstdioに設定してください。エージェントはこのコマンドでプロセスを起動し、標準入出力で通信します。
McpSetupBrief = 対戦の指示を送信
McpSetupChat = エージェントのチャットにこのプロンプトを送ってください。各セッションには担当する席へのアクセスだけを許可してください。
McpSetupCopyPrompt = プロンプトをコピー
McpSetupVerify = 要求を確認
McpSetupWait = エージェントが seat_ready を呼び出すと、ここに要求が表示されます。自分のエージェントからの要求だけを承認してください。
McpSetupApproved = アクセスを許可しました。エージェントはデッキを選び、準備完了を知らせることができます。
McpSetupDone = この席は準備完了です。ウィンドウを閉じ、全員の準備ができたら対戦を開始してください。
McpSetupRetry = セッションを再起動し、プロンプトをもう一度送ってください。必要に応じてサーバー設定を確認してください。
McpSetupNoPath = アプリのフルパスを取得できません。インストール済みのデスクトップアプリを再起動してください。
McpSetupPrompt = { $server } で自分の席だけを操作してください。setup_only=true で seat_ready を呼び出し、承認を待ってください。seat_setup でルールを確認し、私がデッキを指定しない限り、seat_deck_set でデッキ名（name）と有効なリスト（document）を設定してください。seat_setup で確認し、エラーを修正してから引数なしで seat_ready を呼び出してください。対戦終了かアクセス取り消しまで seat_next と seat_submit でプレイしてください。
