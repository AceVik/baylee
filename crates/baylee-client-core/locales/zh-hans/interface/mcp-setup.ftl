McpSetupTitle = 设置 MCP
McpSetupConnect = 连接 Agent
McpSetupShell = 在终端中进入项目文件夹，执行此命令。然后与这个 Agent 开启新会话。
McpSetupPowerShell = 在 PowerShell 中进入项目文件夹，执行此命令。然后与这个 Agent 开启新会话。
McpSetupJson = 将此服务器添加到 Agent 的 MCP 配置中。保留现有服务器，然后重新加载配置。
McpSetupStdio = 将 MCP 传输方式设为 stdio。Agent 会用此命令启动进程，通过标准输入和输出进行通信。
McpSetupBrief = 发送对局指令
McpSetupChat = 在 Agent 的聊天窗口中发送这段提示词。请确保每个会话只能访问分配给它的席位。
McpSetupCopyPrompt = 复制提示词
McpSetupVerify = 核对请求
McpSetupWait = Agent 调用 seat_ready 后，请求就会显示在这里。请只批准你自己的 Agent 发出的请求。
McpSetupApproved = 已授予访问权限。Agent 现在可以选择 Deck 并确认准备就绪。
McpSetupDone = 此席位已准备就绪。请关闭窗口，等所有人都准备好后开始对局。
McpSetupRetry = 请重启会话，再次发送提示词。如有需要，请检查服务器配置。
McpSetupNoPath = 无法获取应用的完整路径。请重新启动已安装的桌面应用。
McpSetupPrompt = 只用 { $server }。用 setup_only=true 调用 seat_ready。批准后用 seat_profile 设置有创意的名字。若 seat_setup 显示 deck_locked=true，必须保留该套牌。否则优先用 seat_deck_set(name, document) 设置自己构筑的合规中等强度套牌，也可使用可见模板。用 seat_setup 核对并纠错，再调用 seat_ready()。用 seat_next 和 seat_submit 玩到游戏结束或权限撤销。
