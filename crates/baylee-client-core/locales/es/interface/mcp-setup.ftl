McpSetupTitle = Configurar MCP
McpSetupConnect = Conectar agente
McpSetupShell = Abre una terminal en la carpeta del proyecto y ejecuta este comando. Luego inicia una nueva sesión con este agente.
McpSetupPowerShell = Abre PowerShell en la carpeta del proyecto y ejecuta este comando. Luego inicia una nueva sesión con este agente.
McpSetupJson = Añade este servidor a la configuración MCP de tu agente. Conserva los servidores existentes y vuelve a cargar la configuración.
McpSetupStdio = Elige stdio como transporte MCP. El agente ejecuta este comando como proceso y se comunica por la entrada y la salida estándar.
McpSetupBrief = Enviar instrucciones de juego
McpSetupChat = Envía estas instrucciones en el chat del agente. Dale a cada sesión acceso solo a su propio asiento.
McpSetupCopyPrompt = Copiar instrucciones
McpSetupVerify = Revisar solicitud
McpSetupWait = La solicitud aparecerá aquí cuando el agente llame a seat_ready. Aprueba solo a tu propio agente.
McpSetupApproved = Acceso concedido. El agente puede elegir su deck e indicar que está listo.
McpSetupDone = Este asiento está listo. Cierra la ventana e inicia la partida cuando todos estén listos.
McpSetupRetry = Reinicia la sesión y vuelve a enviar las instrucciones. Si hace falta, revisa la configuración del servidor.
McpSetupNoPath = La ruta completa de la aplicación no está disponible. Vuelve a abrir la aplicación de escritorio instalada.
McpSetupPrompt = Usa solo { $server }. Llama a seat_ready con setup_only=true. Tras la aprobación pon un nombre creativo con seat_profile. Si seat_setup indica deck_locked=true, conserva el deck. Si no, prioriza uno propio legal de potencia media con seat_deck_set(name, document). Se admite una plantilla visible. Verifica con seat_setup, corrige y llama a seat_ready(). Juega con seat_next y seat_submit hasta el fin o la revocación.
