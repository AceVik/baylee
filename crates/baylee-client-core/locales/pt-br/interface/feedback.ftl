ReportButton = Relatar um problema
ReportKindBug = Erro
ReportKindImprovement = Sugestão
ReportKindFeedback = Feedback
ReportKindCrash = Falha
ReportKindOther = Outro
ReportTextHint = O que aconteceu e o que você esperava?
ReportChars = { $count } / { $max } caracteres
ReportTextTooLong = O texto tem mais de { $count } caracteres.
ReportIncludeHeading = Enviar também (lembrado neste dispositivo):
ReportAlways = Sempre enviados: seu texto, a versão deste cliente e o ID do jogo. O gateway acrescenta seu próprio registro do jogo, sem nomes.
ReportAlwaysLocal = Sempre enviados: seu texto e a versão deste cliente.
ReportCatSystem = Sistema e hardware
ReportCatSystemHint = Plataforma, número de CPUs, GPU, janela e margens, idioma, tempo por quadro, FPS e uso do cache de cards.
ReportCatGame = A mesa como você a vê
ReportCatGameHint = Sua visão do campo, a pergunta aberta e o que você selecionou. Nada que esteja oculto para você.
ReportCatLog = Seu registro do jogo
ReportCatLogHint = Nomes de outros jogadores são substituídos por Jogador A, Jogador B, …
ReportCatSettings = Configurações
ReportCatSettingsHint = Idioma, configurações de tela, teclas atribuídas e respostas permanentes. Sem nomes, endereços ou tokens.
ReportCatScreenshot = Imagem da janela do Baylee
ReportCatScreenshotHint = Apenas a própria janela do Baylee, como estava ao abrir este formulário: nunca sua área de trabalho, outros programas ou janelas. Pode mostrar nomes de outros jogadores.
ReportCatNothing = (nada para enviar aqui)
ReportCatNoShotOnWeb = (a versão de navegador não tira imagem)
ReportCatScreenshotHintWeb = O cliente de navegador não captura sua janela, então relatórios enviados aqui nunca incluem screenshot. Esta configuração vale para relatos no cliente desktop.
ReportShotSize = { $width } × { $height }, { $kilobytes } KB
ReportCrashesBox = Enviar relatórios de falha automaticamente
ReportPreviewShow = O que é enviado
ReportPreviewHide = Ocultar prévia
ReportSend = Enviar
ReportClose = Fechar
ReportSending = Enviando…
ReportPreparing = Preparando anexos…
ReportSent = Obrigado. Relatório { $id } recebido.
ReportsUnavailable = Este gateway não está recebendo relatórios agora.
ReportSignInAgain = Sua sessão terminou. Entre novamente e envie o relatório.
ReportTooLarge = O relatório é grande demais. Retire a imagem da janela ou o registro e tente novamente.
ReportTooMany = Muitos relatórios em pouco tempo. Aguarde um pouco e envie novamente.
ReportUnreachable = Não foi possível acessar o gateway. Seu relatório continua aqui.
ReportNotPassedOn = O gateway não conseguiu encaminhar o relatório. Ele continua aqui; tente mais tarde.
ReportFailed = Não foi possível enviar o relatório. Tente mais tarde.
ReportNeedsSession = Entre em um gateway para enviar um relatório. Este cliente não conhece outro endereço para enviá-lo.
ReportGoesDirect = Você não está conectado, então este relatório vai diretamente ao Baylee em { $url }, sem conta.
ReportsDirectUnavailable = Relatórios enviados diretamente de um cliente não estão sendo aceitos lá agora. Entre em um gateway para enviar.
ReportDirectUnreachable = Não foi possível acessar o endereço de relatórios. Seu relatório continua aqui.
ReportRecordBox = Anexar o registro completo deste jogo
ReportRecordHint = Cada jogada do jogo hospedado neste dispositivo, a partir do embaralhamento ({ $kilobytes } KB). Mostra os cards de todos os jogadores, incluindo mãos, grimórios e cards com a face para baixo que estejam ocultos. Não identifica ninguém. Perguntaremos novamente a cada relatório.
ReportRecordNever = Nunca oferecer anexar o registro de um jogo
ReportConfirmTitle = Enviar este relatório?
ReportConfirmTo = Para: { $url }
ReportConfirmText =
    Seu texto ({ $count } { $count ->
        [one] caractere
       *[other] caracteres
    }) e a versão desta compilação
ReportConfirmPart = e: { $label }
ReportConfirmRecord = e o registro completo do jogo hospedado neste dispositivo ({ $kilobytes } KB): cards de todos os jogadores, inclusive os ocultos
ReportConfirmDevice = e um ID aleatório criado neste dispositivo para relatórios, permitindo relacionar relatórios do mesmo dispositivo; nunca seu nome, conta ou endereço
ReportConfirmSend = Enviar agora
ReportConfirmBack = Voltar
ReportRecordLeftOut = O registro do jogo era grande demais para anexar e foi omitido.
ReportLeaked = Não enviado: o relatório contém seu { $secret }. Remova-o e tente novamente.
ReportTrimmed = Para respeitar o limite de tamanho, a imagem da janela ou linhas antigas do registro foram omitidas.
ReportAttachments = Anexos
ReportAttachmentsCount = { $count } de { $total }
ReportSmallLine = { $count } / { $max } caracteres · # um card · @ um jogador
ReportNowhere = Sem destino para envio
ReportWhatIsSent = O que é enviado
ReportRefHand = Mão
ReportRefBattlefield = Campo de batalha
ReportRefStack = Pilha
ReportRefGraveyard = Cemitério
ReportRefExile = Exílio
ReportRefCommand = Comando
ReportRefShown = Exibidos
ReportRefLibraryTop = Topo do grimório
ReportRefLogged = Vistos neste jogo
ReportRefYours = seus
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } referência a card
       *[other] { $count } referências a cards
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } nome de jogador
       *[other] { $count } nomes de jogadores
    }
ReportGoesGateway = Vai para { $gateway } com sua sessão
ReportAccountBug = A Baylee vincula este relatório de erro à sua conta. A partir de 1º de janeiro de 2027 à 00:00 (horário de Berlim), cada novo relatório conta uma única vez.
ReportAiAsk = Verificar com IA
ReportAiConsent = A pedido, a Central envia a descrição e parte do registro a { $provider }. Omita dados pessoais. O parecer é anexado até você removê-lo.
ReportAiDraftConsent = A Central envia apenas a descrição para { $provider }. Omita dados pessoais. A nota da IA será anexada até você removê-la.
ReportAiPending = Analisando… Pode enviar sem esperar.
ReportAiFailed = IA indisponível. Ainda é possível enviar.
ReportAiWarning = Possível confusão de regras · Parecer de IA não verificado em anexo. Ainda é possível enviar.
ReportAiAttached = Parecer de IA anexado · Não verificado
ReportAiRemove = Remover parecer
ReportOpen = Relatar um problema
ReportTopic = Categoria
ReportDescription = Descrição
ReportReview = Revisar
ReportRetry = Reenviar
ReportDelivered = Relatório enviado
ReportCopyId = Copiar ID do relatório
ReportCopyFailed = Não foi possível copiar para a área de transferência.
ReportDeliveryFailed = Relatório não enviado
ReportSavedDraft = Seu rascunho fica salvo durante esta sessão.
