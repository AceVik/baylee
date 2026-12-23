VaultTitle = Cofre local criptografado
VaultExplain = A senha da conta desbloqueia as chaves locais do chat. Após redefinir a senha, use a senha anterior do cofre. Uma nova senha protege as mesmas chaves. Repita-a no último campo. Criar um cofre adiciona um novo dispositivo de chat. Visitantes e abas de navegador mantêm chaves apenas na memória.
VaultOpen = Desbloquear chat
VaultPassword = Senha do cofre
VaultPasswordAgain = Repita a nova senha do cofre
VaultPasswordMismatch = As duas novas senhas do cofre são diferentes.
VaultNewPassword = Nova senha do cofre (opcional)
VaultUnlock = Desbloquear / alterar senha do cofre
VaultCreate = Criar novo cofre criptografado
VaultConfirmCreate = Confirmar: criar novo dispositivo de chat
VaultLater = Continuar sem chat · Esc
VaultWorking = Desbloqueando… Você pode continuar jogando enquanto isso termina.
VaultWrongPassword = Não foi possível desbloquear: senha original incorreta ou cofre danificado. Nada foi substituído.
VaultMissing = Nenhum cofre criptografado encontrado. Você pode criar um novo.
VaultBusy = Outra operação ou processo do Baylee ainda está usando o cofre.
VaultExists = Já existe um cofre ou dados de chat. Desbloquear preserva as chaves existentes.
VaultFailed = Não foi possível ler ou salvar o cofre com segurança. Os dados existentes foram preservados.
MessageDropped = Uma mensagem falhou na verificação e foi descartada
UnknownDevice = Uma mensagem de { $player } veio de um dispositivo que não pôde ser verificado e foi descartada
MisaddressedDropped = Uma mensagem que não pertencia a esta conversa foi descartada
DeviceAdded = { $player } adicionou um dispositivo ({ $device } · { $date })
DeviceRemoved = { $player } removeu um dispositivo
VerifyAgain = Os dispositivos de { $player } mudaram · Verifique novamente
VerifyToSend = Sua mensagem aguarda até você verificar os dispositivos de { $player } · abra o cadeado
VerifyToRead = { $player } escreveu de dispositivos que você ainda não verificou · abra o cadeado para ler
OwnDeviceAdded = Um novo dispositivo foi adicionado à sua conta: { $device } · { $date }. Não foi você? Remova-o em Configurações → Chat e privacidade → Seus dispositivos; o administrador do gateway pode redefinir sua senha.
RosterMismatch = O servidor listou alguém que não está nesta mesa; sua mensagem não foi enviada a essa pessoa
NoChatHere = { $player } não tem chat neste servidor e não verá suas mensagens da mesa
NoChatYet = { $player } ainda não configurou o chat · sua mensagem aguarda até que configure
SendFailed = Não enviada
SendNotAllowed = Você não pode escrever nesta conversa
SendTooLarge = Essa mensagem é longa demais
SendRecipientFull = Essa pessoa tem mensagens demais aguardando; tente mais tarde
SendStale = O relógio do seu computador está incorreto, então a mensagem foi recusada
ChatOff = Este servidor não tem chat
SendRefused = O servidor recusou a mensagem
UnknownCommand = Comando desconhecido /{ $command } – /help lista os comandos
MissingName = /{ $command } precisa de um nome
MissingText = /{ $command } precisa de uma mensagem
NoTable = Você não está sentado em uma mesa
NoTeam = Esta mesa não tem equipes
NoGroup = Não há grupo para escrever
NoGroupNumber = Você não tem grupo número { $number }
NoReply = Ninguém enviou um sussurro a você ainda
NoSuchPlayer = Ninguém chamado “{ $name }” entre seus amigos, sussurros recentes ou nesta mesa
AmbiguousName = “{ $name }” pode ser: { $candidates }
GuestsCannot = Visitantes não têm lista de amigos ou grupos
PrivateCard = A identidade desse card não é sua para compartilhar
OwnCardHint = Você está nomeando um card que só você pode ver
MemberJoined = { $player } entrou no grupo (aviso do servidor)
MemberLeft = { $player } saiu do grupo (aviso do servidor)
GroupRenamed = O grupo agora se chama { $group } (aviso do servidor)
OwnerNow = { $player } agora é dono do grupo (aviso do servidor)
Invited = { $player } convidado
InviteDeclined = { $player } recusou
WhoLine =
    { $count ->
        [one] { $player } · { $count } dispositivo
       *[other] { $player } · { $count } dispositivos
    }
WhoNobody = Ninguém mais está nesta conversa
Cleared = Histórico limpo neste dispositivo
Muted = Esta conversa está silenciada
Unmuted = Esta conversa não está mais silenciada
Ignoring = Ocultando mensagens de { $player } neste dispositivo
NotIgnoring = Mostrando novamente mensagens de { $player }
NickSet = { $player } agora aparece como { $nick } neste dispositivo
NickCleared = { $player } volta a aparecer com seu próprio nome
HiddenLines = { $count } mensagens ocultas
HiddenLine = 1 mensagem oculta
EncryptedTo =
    Criptografado para { $count } { $count ->
        [one] jogador
       *[other] jogadores
    } ({ $devices } { $devices ->
        [one] dispositivo
       *[other] dispositivos
    })
NoteOneDevice = 1 dispositivo
NoteDevices = { $count } dispositivos
NoteOnePerson = 1 pessoa
NotePeople = { $count } pessoas
EncryptedWith =
    Criptografado de ponta a ponta · { $player } ({ $count } { $count ->
        [one] dispositivo
       *[other] dispositivos
    })
NoticeBody =
    As mensagens são criptografadas de ponta a ponta para os dispositivos destinatários listados. Compare números de segurança por um canal confiável: o gateway fornece chaves do primeiro contato e membros de grupos e mesas, então um operador malicioso pode representar falsamente os destinatários. Chaves verificadas de contatos, por si só, não verificam os membros do grupo. O servidor guarda mensagens criptografadas por até { $count } { $count ->
        [one] dia
       *[other] dias
    } até a entrega e vê quem escreve para quem, nomes de grupos e estado online. Denunciar envia essa mensagem aos moderadores. Quem puder usar seu dispositivo desbloqueado poderá ler o histórico do chat.
KeysInPasswordVault = Suas chaves são criptografadas localmente. A senha da conta desbloqueia o cofre; uma redefinição de senha não pode recuperá-lo. Guarde sua senha original até também alterar a senha do cofre.
KeysInCentralVault = Suas chaves de chat são criptografadas na sua conta Baylee. Uma sessão da conta usa a identidade compartilhada de chat; entrar restaura seu arquivo criptografado e entregas pendentes.
CentralDeviceSignOut = Saia da conta para desconectar esta instalação. A identidade compartilhada de chat permanece disponível no próximo dispositivo.
ArchivePending = Backup do chat pendente · mantenha este dispositivo online
ArchiveFailed = Falha no backup do chat · alterações recentes podem existir apenas neste dispositivo
ArchiveSaved = O chat deste dispositivo tem backup
KeysInMemory = Suas chaves são mantidas apenas na memória e são perdidas quando Baylee fecha.
SafetyCompare = Compare estes números com { $player }, pessoalmente ou por voz. Se forem iguais, marque como verificado.
SafetyVerified = Verificado
SafetyNotVerified = Não verificado
ToastFriendRequest = { $player } quer sua amizade
ToastFriendAccepted = { $player } aceitou seu pedido de amizade
ToastJoinInvite = { $player } convida você para { $table }
ToastWatchInvite = { $player } convida você para assistir a { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } convida você para um draft de boosters: { $table }
ToastGroupInvite = { $player } convida você para o grupo { $group }
ToastGroupInvited = Você foi convidado para o grupo { $group }
ToastReported = Denunciado. Obrigado.
ToastWhisper = { $player } sussurra: { $message }
ToastWhisperQuiet = { $player } enviou um sussurro
ToastMention = { $player } mencionou você
ToastGroupLine = { $player } escreveu em { $group }
ToastOnline = { $player } está online
ToastTooManyDevices = Esta conta já tem o máximo de dispositivos de chat; remova um em Configurações → Chat e privacidade
ToastRegisterFailed = Não foi possível iniciar o chat neste dispositivo
ToastDeviceRemoved = Este dispositivo foi removido do seu chat; seu histórico foi excluído
ToastRefused = O servidor recusou
ToastNoSuchPlayer = Não existe jogador { $handle }
