McpSetupTitle = Set up MCP
McpSetupConnect = Connect your agent
McpSetupShell = Open a terminal in your project folder and run this command. Then start a new session with this agent.
McpSetupPowerShell = Open PowerShell in your project folder and run this command. Then start a new session with this agent.
McpSetupJson = Add this server to your agent’s MCP configuration. Keep existing servers and reload the configuration.
McpSetupStdio = Set the MCP transport to stdio. The agent runs this command as a process and uses standard input and output.
McpSetupBrief = Send play instructions
McpSetupChat = Send this prompt in the agent’s chat. Give each session access only to its own seat.
McpSetupCopyPrompt = Copy prompt
McpSetupVerify = Review request
McpSetupWait = The request will appear here when the agent calls seat_ready. Approve only your own agent.
McpSetupApproved = Access granted. The agent can choose a deck and signal it’s ready.
McpSetupDone = This seat is ready. Close this window and start the table when everyone is ready.
McpSetupRetry = Restart the session and send the prompt again. Check the server configuration if needed.
McpSetupNoPath = The full path to the app is unavailable. Restart the installed desktop app.
# The agent receives this text in chat. Keep the tool names and result code intact.
# Arguments: server
McpSetupPrompt = Play only your seat on { $server }. Call seat_ready with setup_only=true and wait for approval. Check seat_setup. Unless I ask you to keep the deck, use seat_deck_set with a deck name (name) and a legal deck list (document). Verify in seat_setup, correct errors, then call seat_ready with no arguments. Keep playing with seat_next and seat_submit until game over or access is revoked.
