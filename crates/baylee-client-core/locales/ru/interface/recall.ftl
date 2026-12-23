RunDont = Не делать
RunDontAll = Ни одну из { $count }
RunDontRest = Для остальных ({ $count }) не делать
RunAllAt = Все { $count }: { $target }
RunSend = Отправить { $chosen } из { $count }
RunSendAll = Отправить все { $count }
RunCounter = Выбрано { $chosen } из { $count }
RunHint = Ждут одинаковые способности: { $count }. Выберите цель для каждой или одну для всех.
RunClickSends = Выбранная цель отправляется сразу.
RunOwnSide = Это ваша сторона. Подтвердите, если так и нужно.
RunLoses =
    { $amount ->
        [one] Теряет { $amount } жизнь
        [few] Теряет { $amount } жизни
        [many] Теряет { $amount } жизней
       *[other] Теряет { $amount } жизни
    }
RunNoAll = Нет для всех { $count }
RecallChip = Запомнить
RecallChipHint = Теперь клиент будет отвечать так за вас. Нажмите ещё раз, чтобы запомнить на дольше. Если что-то изменится, он спросит.
RecallTurn = Этот ход
RecallGame = Эта партия
RecallDeck = Эта колода
RecallAlways = Всегда
RecallYes = Да
RecallNo = Нет
RecallNoTarget = Без цели
RecallPass = Пас
RecallMyself = Вы
RecallOpponent = Ваш противник
RecallMine = Ваш объект: { $name }
RecallTheirs = У противника: { $name }
RecallSameTarget = Та же цель
RecallOneDeck = Одна колода
RecallTargetGone = Цели больше нет
RecallAnswering = Ответ из памяти: { $answer }
RecallAnswered = { $name }: { $answer }
RecallLearned = Запомнено · { $span } · { $answer }
RecallAsBefore = Как раньше: { $answer }
RecallStop = Остановить
RecallStopHint = До конца этого хода вы отвечаете сами.
RecallResume = Снова включить
RecallPaused = Запомненные ответы остановлены до конца хода.
RecallGone = Запомненной цели нет.
RecallSeveral = Под запомненное подходит больше одной цели.
RecallSpent = Предыдущая способность уже уничтожает её.
RecallOwnSide = На этот раз цель на вашей стороне.
RecallOtherController = Теперь цель контролирует другой игрок.
RecallKills = На этот раз это смертельно.
RecallKillsNoMore = На этот раз это не смертельно.
RecallCostsYou = Это стоило бы вам партии.
RecallUncounted = Сейчас клиент не может рассчитать, что это сделает.
RecallResponse = У противника есть что-то в стеке.
RecallResponded = Противник ответил.
RecallOtherChooser = Вы решаете за другого игрока.
RecallTitle = Запомненные ответы
RecallEmpty = Пока ничего. Нажмите «Запомнить» рядом с ответом, и он появится здесь.
RecallHow = Клиент даёт эти ответы за вас и спрашивает, если что-то изменилось.
RecallForgetAll = Забыть всё
RecallForgetSure = Точно забыть всё?
OftenSearchedWith = Часто ищете с помощью { $card }
ForgetDeckSearches = Забыть все поиски этой колоды
