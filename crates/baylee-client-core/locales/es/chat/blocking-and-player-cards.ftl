ConfirmBlockBody = { $name } ya no puede escribirte, invitarte ni pedirte amistad, y no verás nada más de esa persona. Puedes desbloquearla en Chat y privacidad.
ConfirmLeaveGroupTitle = ¿Salir de «{ $name }»?
ConfirmLeaveGroupBody = Ya no leerás ni escribirás en «{ $name }». Solo una nueva invitación te permite volver.
ConfirmDeleteGroupTitle = ¿Eliminar «{ $name }»?
ConfirmDeleteGroupBody = «{ $name }» desaparece para todos los miembros, con su historial. Esto no se puede deshacer.
ConfirmRemove = Quitar
ConfirmLeave = Salir
ConfirmDelete = Eliminar
FilterTitle = { $tab } · lo que muestra esta pestaña
KindGlobal = Chat de la lobby
KindLog = Registro de partida
KindTable = Chat de mesa
KindTeam = Chat de equipo
KindWhispers = Mensajes privados
KindGroups = Grupos
KindNotices = Avisos
KindPresence = Amigos en línea/desconectados
KindTimestamps = Marcas de tiempo
FilterNote = Una línea se muestra en cada pestaña que tenga marcado su tipo. El nombre de la pestaña y dónde escribes no cambian.
EmptyGlobal = ¡Saluda a todos en la lobby! El chat de la lobby es público y no está cifrado.
EmptyGlobalGuest = Aún no hay nada aquí. El chat de la lobby es público y no está cifrado.
EmptyTable = Aún no se ha dicho nada. Lo que escribas aquí llega cifrado a los jugadores de esta mesa.
EmptyRoom = Saluda: los jugadores que se sienten aquí lo leerán.
EmptyTeam = Aún no hay conversación de equipo. Solo tu equipo lee esta pestaña.
EmptyPrivate = Aún no hay mensajes privados. Escribe /w Nombre#etiqueta o haz clic en un nombre del chat.
EmptyGroupNone = Aún no estás en ningún grupo.
EmptyGroup = Nadie ha escrito aún en { $group }.
EmptyAll = Todo tranquilo por ahora.
EmptyFiltered = Esta pestaña no muestra nada. ⚙ elige lo que muestra.
WriteWhisper = Mensaje privado a { $player }…
TypeWhisper = Escribe /w Nombre#etiqueta…
CopyButton = Copiar
ReplyButton = Responder
AddFriendButton = Añadir amigo
GuestTag = Invitado
GuestNamed = { $name } (invitado)
GuestNoLobbyChat = Los invitados pueden leer el chat de la lobby, pero no escribir
GuestNoContact = Los invitados no pueden añadirse ni recibir mensajes
IgnoreButton = Ignorar
ReportMessage = Denunciar mensaje
RetryButton = Reintentar
RemoveButton = Quitar
GotIt = Entendido
MarkVerified = Marcar como verificado
ClearVerified = Quitar verificación
EncryptionTitle = Cifrado de extremo a extremo
SafetyWith = Número de seguridad con { $player }
DevicesOf = Dispositivos de { $player }: { $devices }
NoKeysYet = Aún no se conocen sus claves: escríbele una vez.
PrivacyTitle = Chat y privacidad
WhoMayWhisper = Quién puede enviarme mensajes privados
WhispersFriends = Solo amigos
WhispersTables = Amigos, mi mesa y mi mundo de Aventura
AcceptRequests = Aceptar solicitudes de amistad
ShareTable = Mostrar a mis amigos en qué mesa estoy
KeepHistory = Conservar el historial de chat en este dispositivo
HistoryOff = Desactivado
HistoryDays =
    { $count ->
        [one] { $count } día
       *[other] { $count } días
    }
SoundsLabel = Sonidos
SoundMention = Menciones
SoundFriendOnline = Un amigo se conecta
ToastTextLabel = Mostrar texto del mensaje en notificaciones
YourDevices = Tus dispositivos
ThisDevice = Este dispositivo
ForgetDevice = Olvidar este dispositivo
ForgetConfirm = Elimina las claves y el historial de chat de este dispositivo aquí y en el servidor. Pulsa de nuevo para confirmar.
BlockedPlayers = Jugadores bloqueados
OnLabel = Activado
OffLabel = Desactivado
Members = Miembros
YouMark = (tú)
InvitedMark = (invitado)
OwnerMark = propietario
InviteToWatch = Invitar a observar
NotAtTable = Siéntate en una mesa para invitar a amigos
ChatOffline = El chat se está reconectando…
RecentPlayers = Jugadores recientes
StatusLabel = Estado: { $status }
GroupInviteFrom = { $group } · de { $player }
SectionPlaying = Jugando
SectionAtTable = En una mesa
SectionInLobby = En la lobby
UnreadMarker = Nuevo
PrivacyButton = Chat y privacidad…
NoticeUnread =
    { $count ->
        [one] { $count } mensaje de chat sin leer
       *[other] { $count } mensajes de chat sin leer
    }
NoticeFriendRequest = Solicitud de amistad de { $player }
CardYou = Eres tú
CardFriend = Amigos
CardFriendToday = Amigos desde hoy
CardFriendDays =
    { $count ->
        [one] Amigos desde hace { $count } día
       *[other] Amigos desde hace { $count } días
    }
CardFriendMonths =
    { $count ->
        [one] Amigos desde hace { $count } mes
       *[other] Amigos desde hace { $count } meses
    }
CardFriendYears =
    { $count ->
        [one] Amigos desde hace { $count } año
       *[other] Amigos desde hace { $count } años
    }
CardAskedYou = Quiere ser tu amigo
CardAsked = Solicitud de amistad enviada
CardBlocked = Bloqueado
CardGuest = Invitado · no se puede añadir
CardPlayedToday = Jugasteis juntos hoy
CardPlayedDays =
    { $count ->
        [one] Jugasteis juntos hace { $count } día
       *[other] Jugasteis juntos hace { $count } días
    }
CardOwnGames =
    { $count ->
        [one] { $count } partida · { $wins } ganadas
       *[other] { $count } partidas · { $wins } ganadas
    }
CardNoGames = Aún no habéis jugado partidas
