VaultTitle = Bóveda local cifrada
VaultExplain = La contraseña de tu cuenta desbloquea las claves locales del chat. Tras restablecer la contraseña, usa la contraseña anterior de la bóveda. Una nueva contraseña protege las mismas claves. Repítela en el último campo. Crear una bóveda añade un nuevo dispositivo de chat. Los invitados y las pestañas de navegador conservan las claves solo en memoria.
VaultOpen = Desbloquear chat
VaultPassword = Contraseña de la bóveda
VaultPasswordAgain = Repetir nueva contraseña de la bóveda
VaultPasswordMismatch = Las dos contraseñas nuevas de la bóveda no coinciden.
VaultNewPassword = Nueva contraseña de la bóveda (opcional)
VaultUnlock = Desbloquear / cambiar contraseña de la bóveda
VaultCreate = Crear nueva bóveda cifrada
VaultConfirmCreate = Confirmar: crear un nuevo dispositivo de chat
VaultLater = Continuar sin chat · Esc
VaultWorking = Desbloqueando… Puedes seguir jugando mientras termina.
VaultWrongPassword = No se puede desbloquear: contraseña original incorrecta o bóveda dañada. No se reemplazó nada.
VaultMissing = No se encontró una bóveda cifrada. Puedes crear una nueva.
VaultBusy = Otra operación de bóveda o proceso de Baylee sigue usando la bóveda.
VaultExists = Ya existe una bóveda o datos de chat. Desbloquear conserva las claves existentes.
VaultFailed = No se pudo leer o guardar la bóveda de forma segura. Se conservaron los datos existentes.
MessageDropped = Un mensaje falló la comprobación y se descartó
UnknownDevice = Un mensaje de { $player } procedía de un dispositivo que no se pudo comprobar y se descartó
MisaddressedDropped = Se descartó un mensaje que no pertenecía a esta conversación
DeviceAdded = { $player } añadió un dispositivo ({ $device } · { $date })
DeviceRemoved = { $player } eliminó un dispositivo
VerifyAgain = Cambiaron los dispositivos de { $player } · Verifica de nuevo
VerifyToSend = Tu mensaje espera hasta que verifiques los dispositivos de { $player } · abre el candado
VerifyToRead = { $player } escribió desde dispositivos que aún no has verificado · abre el candado para leerlo
OwnDeviceAdded = Se añadió un dispositivo nuevo a tu cuenta: { $device } · { $date }. ¿No has sido tú? Elimínalo en Ajustes → Chat y privacidad → Tus dispositivos; el administrador del gateway puede restablecer tu contraseña.
RosterMismatch = El servidor incluyó a alguien que no está en esta mesa; no se le envió tu mensaje
NoChatHere = { $player } no tiene chat en este servidor y no verá tus mensajes de mesa
NoChatYet = { $player } aún no ha configurado el chat · tu mensaje espera hasta que lo haga
SendFailed = No enviado
SendNotAllowed = No puedes escribir en esta conversación
SendTooLarge = Ese mensaje es demasiado largo
SendRecipientFull = Esa persona tiene demasiados mensajes pendientes; inténtalo más tarde
SendStale = El reloj de tu equipo está desajustado, así que se rechazó el mensaje
ChatOff = Este servidor no tiene chat
SendRefused = El servidor rechazó el mensaje
UnknownCommand = Comando desconocido /{ $command } – /help muestra la lista
MissingName = /{ $command } necesita un nombre
MissingText = /{ $command } necesita un mensaje
NoTable = No estás sentado en una mesa
NoTeam = Esta mesa no tiene equipos
NoGroup = No hay ningún grupo al que escribir
NoGroupNumber = No tienes ningún grupo con el número { $number }
NoReply = Nadie te ha enviado aún un mensaje privado
NoSuchPlayer = Nadie llamado «{ $name }» entre tus amigos, mensajes privados recientes o en esta mesa
AmbiguousName = «{ $name }» podría ser: { $candidates }
GuestsCannot = Los invitados no tienen lista de amigos ni grupos
PrivateCard = La identidad de esa carta no te corresponde compartirla
OwnCardHint = Estás nombrando una carta que solo tú puedes ver
MemberJoined = { $player } se unió al grupo (aviso del servidor)
MemberLeft = { $player } salió del grupo (aviso del servidor)
GroupRenamed = El grupo ahora se llama { $group } (aviso del servidor)
OwnerNow = { $player } es ahora propietario del grupo (aviso del servidor)
Invited = Invitación enviada a { $player }
InviteDeclined = { $player } rechazó
WhoLine =
    { $count ->
        [one] { $player } · { $count } dispositivo
       *[other] { $player } · { $count } dispositivos
    }
WhoNobody = Nadie más está en esta conversación
Cleared = Historial borrado en este dispositivo
Muted = Esta conversación está silenciada
Unmuted = Esta conversación ya no está silenciada
Ignoring = Ocultando los mensajes de { $player } en este dispositivo
NotIgnoring = Mostrando de nuevo los mensajes de { $player }
NickSet = { $player } aparece ahora como { $nick } en este dispositivo
NickCleared = { $player } vuelve a aparecer con su propio nombre
HiddenLines = { $count } mensajes ocultos
HiddenLine = 1 mensaje oculto
EncryptedTo =
    Cifrado para { $count } { $count ->
        [one] jugador
       *[other] jugadores
    } ({ $devices } { $devices ->
        [one] dispositivo
       *[other] dispositivos
    })
NoteOneDevice = 1 dispositivo
NoteDevices = { $count } dispositivos
NoteOnePerson = 1 persona
NotePeople = { $count } personas
EncryptedWith =
    Cifrado de extremo a extremo · { $player } ({ $count } { $count ->
        [one] dispositivo
       *[other] dispositivos
    })
NoticeBody =
    Los mensajes están cifrados de extremo a extremo para los dispositivos destinatarios indicados. Compara los números de seguridad por un canal de confianza: el gateway proporciona las claves del primer contacto y la pertenencia a grupos y mesas, así que un operador malicioso puede falsear los destinatarios. Las claves verificadas de los contactos por sí solas no verifican la pertenencia al grupo. El servidor conserva los mensajes cifrados hasta { $count } { $count ->
        [one] día
       *[other] días
    } hasta su entrega y ve quién escribe a quién, los nombres de grupos y el estado de conexión. Denunciar envía ese mensaje a los moderadores. Cualquiera que pueda usar tu dispositivo desbloqueado puede leer su historial de chat.
KeysInPasswordVault = Tus claves están cifradas localmente. La contraseña de tu cuenta desbloquea la bóveda; restablecer la contraseña no puede recuperarla. Conserva tu contraseña original hasta que también hayas cambiado la contraseña de la bóveda.
KeysInCentralVault = Tus claves de chat están cifradas en tu cuenta de Baylee. Una sesión de cuenta usa la identidad compartida del chat; iniciar sesión restaura su archivo cifrado y las entregas pendientes.
CentralDeviceSignOut = Usa el cierre de sesión de la cuenta para desconectar esta instalación. La identidad compartida del chat seguirá disponible en tu próximo dispositivo.
ArchivePending = Copia de seguridad del chat pendiente · mantén este dispositivo conectado
ArchiveFailed = Falló la copia de seguridad del chat · los últimos cambios podrían existir solo en este dispositivo
ArchiveSaved = El chat de este dispositivo tiene copia de seguridad
KeysInMemory = Tus claves se conservan solo en memoria y se pierden cuando Baylee se cierra.
SafetyCompare = Compara estos números con { $player }, en persona o por voz. Si coinciden, marca como verificado.
SafetyVerified = Verificado
SafetyNotVerified = Sin verificar
ToastFriendRequest = { $player } quiere ser tu amigo
ToastFriendAccepted = { $player } aceptó tu solicitud de amistad
ToastJoinInvite = { $player } te invita a { $table }
ToastWatchInvite = { $player } te invita a observar { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } te invita a un draft de sobres: { $table }
ToastGroupInvite = { $player } te invita al grupo { $group }
ToastGroupInvited = Estás invitado al grupo { $group }
ToastReported = Denunciado. Gracias.
ToastWhisper = { $player } te escribe: { $message }
ToastWhisperQuiet = { $player } te envió un mensaje privado
ToastMention = { $player } te mencionó
ToastGroupLine = { $player } escribió en { $group }
ToastOnline = { $player } está en línea
ToastTooManyDevices = Esta cuenta ya tiene el máximo de dispositivos de chat; elimina uno en Ajustes → Chat y privacidad
ToastRegisterFailed = No se pudo iniciar el chat en este dispositivo
ToastDeviceRemoved = Este dispositivo fue eliminado de tu chat; su historial se borró
ToastRefused = El servidor rechazó eso
ToastNoSuchPlayer = No hay ningún jugador { $handle }
