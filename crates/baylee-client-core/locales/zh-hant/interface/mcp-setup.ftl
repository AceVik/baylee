McpSetupTitle = 設定 MCP
McpSetupConnect = 連接代理程式
McpSetupShell = 在終端機切換到專案資料夾，執行這個指令。接著與這個代理程式開啟新的工作階段。
McpSetupPowerShell = 在 PowerShell 切換到專案資料夾，執行這個指令。接著與這個代理程式開啟新的工作階段。
McpSetupJson = 將這台伺服器加入代理程式的 MCP 設定。保留原有的伺服器，再重新載入設定。
McpSetupStdio = 將 MCP 傳輸方式設為 stdio。代理程式會用這個指令啟動處理程序，透過標準輸入與輸出通訊。
McpSetupBrief = 傳送對戰指示
McpSetupChat = 在代理程式的聊天視窗中傳送這段提示詞。請確保每個工作階段只能存取分配給它的席位。
McpSetupCopyPrompt = 複製提示詞
McpSetupVerify = 核對請求
McpSetupWait = 代理程式呼叫 seat_ready 後，請求就會顯示在這裡。請只核准自己的代理程式送出的請求。
McpSetupApproved = 已授予存取權。代理程式現在可以選擇 Deck 並確認準備就緒。
McpSetupDone = 此席位已準備就緒。請關閉視窗，等所有人都準備好後開始對戰。
McpSetupRetry = 請重新啟動工作階段，再次傳送提示詞。必要時請檢查伺服器設定。
McpSetupNoPath = 無法取得應用程式的完整路徑。請重新啟動已安裝的桌面應用程式。
McpSetupPrompt = 請透過 { $server } 只操作你的席位。呼叫 seat_ready，傳入 setup_only=true 並等待核准。用 seat_setup 查看規則。除非我指定了套牌，否則用 seat_deck_set 設定套牌名稱（name）和符合規則的牌表（document）。用 seat_setup 核對並修正錯誤，再呼叫 seat_ready，不帶參數。用 seat_next 和 seat_submit 繼續遊戲，直到遊戲結束或權限被撤銷。
