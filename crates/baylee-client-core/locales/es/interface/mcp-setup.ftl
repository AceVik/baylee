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
McpSetupPrompt = Juega solo en tu asiento mediante { $server }. Llama a seat_ready con setup_only=true y espera la aprobación. Consulta seat_setup. Si no te indico un deck, usa seat_deck_set con el nombre del deck (name) y una lista válida (document). Verifica con seat_setup, corrige los errores y llama a seat_ready sin argumentos. Sigue jugando con seat_next y seat_submit hasta el final o la revocación del acceso.
