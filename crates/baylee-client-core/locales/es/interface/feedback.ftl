ReportButton = Informar de un problema
ReportKindBug = Error
ReportKindImprovement = Sugerencia
ReportKindFeedback = Feedback
ReportKindCrash = Fallo
ReportKindOther = Otro
ReportTextHint = ¿Qué ocurrió y qué esperabas?
ReportChars = { $count } / { $max } caracteres
ReportTextTooLong = El texto supera los { $count } caracteres.
ReportIncludeHeading = Enviar también (se recuerda en este dispositivo):
ReportAlways = Siempre se envían tu texto, la versión de este cliente y el identificador de la partida. El gateway añade su propio registro de la partida, que no nombra a nadie.
ReportAlwaysLocal = Siempre se envían tu texto y la versión de este cliente.
ReportCatSystem = Sistema y hardware
ReportCatSystemHint = Plataforma, número de CPU, GPU, ventana y márgenes, idioma, tiempo por fotograma, FPS y uso de la caché de cartas.
ReportCatGame = La mesa como la ves
ReportCatGameHint = Tu vista del campo, la pregunta abierta y lo que habías seleccionado. Nada que esté oculto para ti.
ReportCatLog = Tu registro de partida
ReportCatLogHint = Los nombres de otros jugadores se sustituyen por Jugador A, Jugador B, …
ReportCatSettings = Ajustes
ReportCatSettingsHint = Idioma, ajustes de pantalla, teclas y respuestas permanentes. Sin nombres, direcciones ni tokens.
ReportCatScreenshot = Imagen de la ventana de Baylee
ReportCatScreenshotHint = Solo la ventana de Baylee tal como estaba al abrir este formulario: nunca tu escritorio, otros programas ni otras ventanas. Puede mostrar nombres de otros jugadores.
ReportCatNothing = (nada que enviar aquí)
ReportCatNoShotOnWeb = (la versión de navegador no toma imágenes)
ReportCatScreenshotHintWeb = El cliente de navegador no puede capturar su ventana, así que los informes enviados aquí nunca incluyen una captura. Este ajuste se aplica cuando informas desde el cliente de escritorio.
ReportShotSize = { $width } × { $height }, { $kilobytes } KB
ReportCrashesBox = Enviar informes de fallos automáticamente
ReportPreviewShow = Qué se envía
ReportPreviewHide = Ocultar vista previa
ReportSend = Enviar
ReportClose = Cerrar
ReportSending = Enviando…
ReportPreparing = Preparando archivos adjuntos…
ReportSent = Gracias. Se recibió el informe { $id }.
ReportsUnavailable = Este gateway no acepta informes ahora.
ReportSignInAgain = Tu sesión ha terminado. Inicia sesión de nuevo y envía el informe.
ReportTooLarge = El informe es demasiado grande. Omite la imagen de la ventana o el registro e inténtalo de nuevo.
ReportTooMany = Demasiados informes en poco tiempo. Espera un poco y vuelve a enviarlo.
ReportUnreachable = No se pudo conectar con el gateway. Tu informe sigue aquí.
ReportNotPassedOn = El gateway no pudo transmitir el informe. Tu informe sigue aquí; inténtalo más tarde.
ReportFailed = No se pudo enviar el informe. Inténtalo más tarde.
ReportNeedsSession = Inicia sesión en un gateway para enviar un informe. Este cliente no conoce otra dirección de envío.
ReportGoesDirect = No has iniciado sesión, así que este informe va directamente a Baylee en { $url }, sin cuenta.
ReportsDirectUnavailable = Ahora no se aceptan allí informes directos de un cliente. Inicia sesión en un gateway para enviarlo.
ReportDirectUnreachable = No se pudo conectar con la dirección de informes. Tu informe sigue aquí.
ReportRecordBox = Adjuntar el registro completo de esta partida
ReportRecordHint = Cada movimiento de la partida alojada en este dispositivo, desde que se barajó ({ $kilobytes } KB). Muestra las cartas de todos los asientos, incluidas manos ocultas, bibliotecas y cartas boca abajo. No nombra a nadie. Se te volverá a preguntar por cada informe.
ReportRecordNever = No volver a ofrecer adjuntar el registro de una partida
ReportConfirmTitle = ¿Enviar este informe?
ReportConfirmTo = Para: { $url }
ReportConfirmText =
    Tu texto ({ $count } { $count ->
        [one] carácter
       *[other] caracteres
    }) y la versión de esta compilación
ReportConfirmPart = y: { $label }
ReportConfirmRecord = y el registro completo de la partida alojada en este dispositivo ({ $kilobytes } KB): las cartas de todos los asientos, incluidas las ocultas
ReportConfirmDevice = y un identificador aleatorio creado por este dispositivo para informes, que permite vincular informes del mismo dispositivo; nunca tu nombre, cuenta ni dirección
ReportConfirmSend = Enviar ahora
ReportConfirmBack = Volver
ReportRecordLeftOut = El registro de la partida era demasiado grande para adjuntarlo y se omitió.
ReportLeaked = No enviado: el informe contiene tu { $secret }. Elimínalo e inténtalo de nuevo.
ReportTrimmed = Para respetar el límite de tamaño se omitió la imagen de la ventana o líneas antiguas del registro.
ReportAttachments = Adjuntos
ReportAttachmentsCount = { $count } de { $total }
ReportSmallLine = { $count } / { $max } caracteres · # una carta · @ un jugador
ReportNowhere = Sin destino para enviarlo
ReportWhatIsSent = Qué se envía
ReportRefHand = Mano
ReportRefBattlefield = Campo de batalla
ReportRefStack = Pila
ReportRefGraveyard = Cementerio
ReportRefExile = Exilio
ReportRefCommand = Mando
ReportRefShown = Mostradas
ReportRefLibraryTop = Carta superior de la biblioteca
ReportRefLogged = Vistas esta partida
ReportRefYours = tuyas
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } referencia a carta
       *[other] { $count } referencias a cartas
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } nombre de jugador
       *[other] { $count } nombres de jugador
    }
ReportGoesGateway = Se envía a { $gateway } con tu sesión
ReportAccountBug = Baylee vincula este informe de error a tu cuenta. A partir del 1 de enero de 2027 a las 00:00 (hora de Berlín), cada nuevo informe cuenta una sola vez.
ReportAiAsk = Consultar a la IA
ReportAiConsent = Si lo pides, Central envía la descripción y parte del registro a { $provider }. Omite datos personales. Se adjunta el análisis salvo que lo quites.
ReportAiDraftConsent = Central solo envía tu descripción a { $provider }. Omite datos personales. Se adjunta el análisis salvo que lo quites.
ReportAiPending = Analizando… Puedes enviar sin esperar.
ReportAiFailed = IA no disponible. Puedes enviar igualmente.
ReportAiWarning = Posible confusión de reglas · Análisis de IA sin verificar adjunto. Puedes enviar igualmente.
ReportAiAttached = Análisis de IA adjunto · Sin verificar
ReportAiRemove = Quitar análisis
ReportOpen = Informar de un problema
ReportTopic = Categoría
ReportDescription = Descripción
ReportReview = Revisar
ReportRetry = Reintentar
ReportDelivered = Informe enviado
ReportCopyId = Copiar ID del informe
ReportCopyFailed = No se pudo copiar al portapapeles.
ReportDeliveryFailed = Informe no enviado
ReportSavedDraft = Tu borrador se conserva durante esta sesión.
