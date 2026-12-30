LogCountersOther =
    { $count ->
        [one] жетон
        [few] жетона
        [many] жетонов
       *[other] жетона
    }
LogAttackedYou = { $attacker } атаковал { $you_object }
LogAttacked = { $attacker } атаковал { $defender }
LogBlocked = { $blocker } заблокировал { $attacker }
LogBanded = { $attacker } атакует в группе с { $leader }
LogControlYou = { $you_subject } получили контроль над { $object }
LogControl = { $player } получил контроль над { $object }
LogTurnedFaceUp = { $object } перевёрнут лицом вверх
LogTransformed = { $object } трансформировался
LogCardsKeptYou = { $you_subject } решили оставить { $cards }
LogCardsKept = { $player } решил оставить { $cards }
LogCardsChosenSacrificeYou = { $you_subject } выбрали для жертвы: { $cards }
LogCardsChosenSacrifice = { $player } выбрал для жертвы: { $cards }
LogCardsChosenDiscardYou = { $you_subject } выбрали для сброса: { $cards }
LogCardsChosenDiscard = { $player } выбрал для сброса: { $cards }
LogCardsChosenDestroyYou = { $you_subject } выбрали для уничтожения: { $cards }
LogCardsChosenDestroy = { $player } выбрал для уничтожения: { $cards }
LogCardsChosenReturnYou = { $you_subject } выбрали для возврата в руку: { $cards }
LogCardsChosenReturn = { $player } выбрал для возврата в руку: { $cards }
LogVotedYou = { $you_subject } проголосовали за { $object }
LogVoted = { $player } проголосовал за { $object }
LogRevealedYou = { $you_subject } показали { $cards }
LogRevealed = { $player } показал { $cards }
LogShuffledYou = { $you_subject } перетасовали свою библиотеку
LogShuffled = { $player } перетасовал свою библиотеку
LogRolledYou = { $you_subject } бросили d{ $sides } и получили { $result }
LogRolled = { $player } бросил d{ $sides } и получил { $result }
LogFlipWonYou = { $you_subject } подбросили монету и выиграли бросок
LogFlipLostYou = { $you_subject } подбросили монету и проиграли бросок
LogFlipWon = { $player } подбросил монету и выиграл бросок
LogFlipLost = { $player } подбросил монету и проиграл бросок
LogWonYou = { $you_subject } выиграли игру
LogWonOne = { $player } выиграл игру
LogWonMany = { $players } выиграли игру
LogDrawn = Игра закончилась вничью
LogLoopBroken = Обнаружен и прерван цикл
LogLoop = Обнаружен цикл
LogDay = Наступил день
LogNight = Наступила ночь
LogMonarchYou = { $you_subject } стали монархом
LogMonarch = { $player } стал монархом
LogInitiativeYou = { $you_subject } получили инициативу
LogInitiative = { $player } получил инициативу
LogAimedMode = режим: { $modes }
LogAimedModes = режимы: { $modes }
LogAimedTarget = цели: { $targets }
LogAimedTargets = цели: { $targets }
LogAimedSpell = { $source }: { $details }
LogAimedAbility = Способность { $source }: { $details }
LogQuoted = «{ $text }»
LogPhaseBeginning = Начало
LogPhaseFirstMain = Главная фаза
LogPhaseCombat = Бой
LogPhaseSecondMain = Вторая главная фаза
LogPhaseEnding = Конец хода
HandOrderDraw = Порядок взятия
HandOrderType = Тип
HandOrderColor = Цвет
HandShareWithTeammate = Показывать руку игроку { $player } (всю игру)
HandShareOnceWithTeammate = Показать текущую руку игроку { $player } (один раз)
HandStopSharingWithTeammate = Перестать показывать руку игроку { $player }
HandRequestFromTeammate = Попросить показать руку игрока { $player }
HandDeclineRequestFromTeammate = Отклонить запрос игрока { $player } показать руку
HandRequestedByTeammate = { $player } просит показать вашу руку
HandSharingActiveWithTeammate = Рука видна игроку { $player }
HandShareAllContinuous = Показывать руку всем союзникам (всю игру)
HandShareAllOnce = Показать текущую руку всем союзникам (один раз)

LogCardsChosenControlYou = { $you_subject } выбрали { $cards } для передачи контроля
LogCardsChosenControl = { $player } выбирает { $cards } для передачи контроля
