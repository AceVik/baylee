ControlledBy = Под контролем игрока { $player }
ControlHandOf = Рука игрока { $player } · под вашим контролем
ControlChipHint = Нажмите, чтобы играть с места игрока { $player }: его рука, мана и вопросы
ControlChipHintBack = Нажмите, чтобы вернуться к своей руке
ControlTurnOf = Ход игрока { $player } – под контролем игрока { $controller }
RowFollowControl = Следовать за игроком, за которого вы решаете
HelpFollowControl = Пока вы контролируете другого игрока (Mindslaver), стол показывает его руку, ману и вопросы, когда приходит его решение, и снова ваши, когда приходит ваше. Место, выбранное нажатием значка, остаётся до следующего решения. Если настройка выключена, стол остаётся там, где вы его оставили.
RowOneTapLands = Разыгрывать земли одним касанием
HelpOneTapLands = На сенсорном экране первое касание земли в руке только выбирает её, а второе разыгрывает. Если включено, хватает первого.
ActCyclePerspective = Играть со следующего контролируемого места
DamageTurnFaceUp = Перевернуть лицом вверх до нанесения повреждений
GrantedPaymentHint = Получите ману или спасуйте.
PrepareManaPayment = Вы можете получить ману, чтобы предотвратить до { $amount } повреждений. Спасуйте, чтобы выбрать количество.
PrepareVariableMana = Вы можете получить ману. Спасуйте, чтобы выбрать размер оплаты ({ $min }–{ $max }).
SourceHand = рука
SourceLibrary = библиотека
SourceCurrent = текущий
SourceHistorical = предыдущее воплощение
SourceVersion = воплощение { $version }
SourceReferences = В стеке: { $count }
SourceFaceDown = Источник лицом вниз
CardFaceDown = Рубашкой вверх
SourceUnknown = Неизвестный источник
DamageCombat = боевые повреждения
DamageNoncombat = небоевые повреждения
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Предотвратить следующие повреждения; осталось щита: { $remaining }
DamageReplaceAmount = Установить повреждения каждого указанного источника каждому получателю равными { $amount }; это не предотвращение
DamageMultiplyAmount = Умножить каждое указанное количество повреждений на { $factor }; это не предотвращение
DamageAddAmount = Добавить { $extra } к повреждениям каждого указанного источника каждому получателю; это не предотвращение
DamageReflect = Источник этого эффекта также наносит указанные повреждения игроку { $player }
DamageShieldCounter = Удалить один жетон щита и предотвратить повреждения этого события
DamageEventShield = Предотвратить повреждения этого события; осталось: { $remaining }; избыток исчезнет
DamagePreventAll = Предотвратить все указанные повреждения
DamagePreventCombat = Предотвратить все указанные боевые повреждения
DamageProtection = Защита предотвращает указанные повреждения
DamageRedirect = Перенаправить повреждения на { $recipient }
DamageRedirectNext = Перенаправить повреждения на { $recipient }; осталось: { $remaining }
DamageCounter = Удалить один жетон { $counter } и попытаться предотвратить 1 повреждение; жетонов осталось: { $remaining }
DamageSourceShield = Использовать щит против { $source }; оставить { $amount } повреждений непредотвращёнными
DamageShieldLife = ; { $player } получает столько жизней, сколько предотвращено повреждений
PreventionShare = { $part } – предотвратить { $count } из возможных { $max }
RedirectionShare = { $part } – перенаправить { $count } из возможных { $max }
DamageRule = Эффект правила
DamageUnpreventable = ; повреждения нельзя предотвратить
AllocateDamageCounters =
    Распределите { $count } { $count ->
        [one] удаление жетона
        [few] удаления жетона
        [many] удалений жетонов
       *[other] удаления жетона
    } – осталось { $remaining }. Выберите источник и укажите его долю.
DamageCounterShare =
    { $part } – применить { $count } { $count ->
        [one] удаление жетона
        [few] удаления жетона
        [many] удалений жетонов
       *[other] удаления жетона
    } (не более { $max })
AllocatePrevention = Распределите предотвращение { $count } повреждений – осталось { $remaining }. Выберите источник и укажите его долю.
AllocateRedirection = Перенаправьте { $count } повреждений – осталось { $remaining }. Выберите источник и укажите его долю.
OptionalPayment = Необязательная оплата
JustWaiting = Ожидание
MulliganFree = Оставить эту руку? (следующий маллиган бесплатный)
MulliganTaken = Оставить эту руку? (взято маллиганов: { $count })
MulliganKeepBottom =
    { $count ->
        [0] Оставить эту руку? Маллиганов: { $taken } · при сохранении карты вниз не кладутся
        [one] Оставить эту руку? Маллиганов: { $taken } · при сохранении положить вниз { $count } карту
        [few] Оставить эту руку? Маллиганов: { $taken } · при сохранении положить вниз { $count } карты
        [many] Оставить эту руку? Маллиганов: { $taken } · при сохранении положить вниз { $count } карт
       *[other] Оставить эту руку? Маллиганов: { $taken } · при сохранении положить вниз { $count } карты
    }
MulliganNextFree = · следующий маллиган бесплатный
MulliganNextCosts = · следующий маллиган +1 карта
PutOnBottom =
    { $count ->
        [one] Положите вниз { $count } карту
        [few] Положите вниз { $count } карты
        [many] Положите вниз { $count } карт
       *[other] Положите вниз { $count } карты
    }
DeclareAttackers = Объявите атакующих
DeclareBlockers = Объявите блокирующих
DiscardCards =
    { $count ->
        [one] Сбросьте { $count } карту
        [few] Сбросьте { $count } карты
        [many] Сбросьте { $count } карт
       *[other] Сбросьте { $count } карты
    }
LegendRule = Правило легенд: оставьте один перманент
InspectLibrary = Посмотрите карты библиотеки, затем подтвердите, ничего не выбирая.
BeholdInstructions = Выберите подходящий перманент под вашим контролем или покажите подходящую карту из руки.
BeholdOptionalInstructions = Выберите подходящий перманент под вашим контролем или покажите подходящую карту из руки. Подтвердите без выбора, чтобы отказаться.
BeholdOrPayInstructions = Выберите подходящий перманент под вашим контролем или покажите подходящую карту из руки. Подтвердите без выбора, чтобы вместо этого доплатить { $mana }.
InspectHand = Посмотрите руку и подтвердите, когда закончите
RiverLeftRow = Слева: { $cards }
RiverRightRow = Справа: { $cards }
TapToHelpPay = Поверните перманенты для оплаты – каждый оплачивает одну ману
DelveToHelpPay = Изгоните карты с кладбища для оплаты – каждая оплачивает одну ману
CrewWithPower = Экипаж { $power }: поверните любое число других ваших неповёрнутых существ с общей силой { $power } или больше
SaddleWithPower = Оседлать { $power }: поверните любое число других ваших неповёрнутых существ с общей силой { $power } или больше
TapWithPower = Поверните любое число ваших неповёрнутых существ с общей силой { $power } или больше
PowerTally = Выбранная общая сила: { $have } из { $need }
CollectEvidenceWithManaValue = Собрать улики { $mv }: изгоните любое число карт с кладбища с общей мана-ценностью { $mv } или больше
ExileForSymbols =
    { $need ->
        [one] Изгоните с кладбища карты, в стоимости которых вместе не меньше { $need } символа маны (цвет: { $color }; выбрано: { $have } из { $need })
       *[other] Изгоните с кладбища карты, в стоимости которых вместе не меньше { $need } символов маны (цвет: { $color }; выбрано: { $have } из { $need })
    }
SymbolsTally = Символы маны (цвет: { $color }): { $have } из { $need }
SymbolsMissing =
    { $missing ->
        [one] Нужен ещё { $missing } символ
        [few] Нужно ещё { $missing } символа
        [many] Нужно ещё { $missing } символов
       *[other] Нужно ещё { $missing } символа
    }
ManaValueTally = Выбранная общая мана-ценность: { $have } из { $need }
TotalMissing = Нужно ещё { $missing }
RetargetContext = Цель { $position } из { $total }: { $target }. { $question }
TargetForPlayer = { $question } (только у игрока { $player })
RetargetOriginal = Предыдущая цель { $position } из { $total }: { $target }
PreviousTarget = предыдущая цель
KeepCurrentTarget = Оставить текущую цель
ChangeTarget = Изменить цель
RetargetKeepOrChange = Цель { $position } из { $total }: оставьте её или выберите новую
RetargetMustChange = Цель { $position } из { $total }: выберите новую
KeepRemainingTargets = Оставить все оставшиеся ({ $count })
KeepTargetsForAllCopies = Оставить для всех копий
NameChooserHint = Введите название, затем нажмите на него или нажмите Enter.
NameChosenHint = Выбрано «{ $name }»: нажмите Enter или нажмите на название, чтобы назвать его.
DamageShare = Повреждения цели { $position } из { $total }, осталось распределить { $remaining } ({ $min }–{ $max })
DividedShieldShare = Предотвращаемые повреждения цели { $position } из { $total }, осталось распределить { $remaining } ({ $min }–{ $max })
ReplicateHowOften = Репликация { $cost }: сколько раз оплатить? ({ $min }–{ $max })
MultikickerHowOften = Мультиусилитель { $cost }: сколько раз оплатить? ({ $min }–{ $max })
SquadHowOften = Отряд { $price }: сколько раз оплатить? ({ $min }–{ $max })
BuybackAsk = Выкуп: { $price }? Заклинание вернётся в вашу руку при разрешении.
KickerOptionAsk = Оплатить стоимость усилителя { $price }?
BargainAsk = Сделка: пожертвовать артефактом, чарами или фишкой?
OffspringAsk = Потомство: { $price }? При выходе создать копию-фишку 1/1.
CasualtyAsk = Потери { $power }: пожертвовать существом с силой { $power } или больше, чтобы скопировать это заклинание?
ConspireAsk = Сговор: повернуть двух подходящих неповёрнутых существ, чтобы скопировать это заклинание?
TributeAsk = Дань { $count }: положить на него { $count } { $counter } при выходе?
GiftAskCard = Подарить карту: пообещать оппоненту карту?
GiftAskFood = Подарить еду: пообещать оппоненту фишку еды?
GiftAskTappedFish = Подарить повёрнутую рыбу: пообещать оппоненту повёрнутую синюю фишку Рыбы 1/1?
GiftAskTreasure = Подарить сокровище: пообещать оппоненту фишку сокровища?
GiftAskOctopus = Подарить осьминога: пообещать оппоненту синюю фишку Осьминога 8/8?
GiftAskExtraTurn = Подарить дополнительный ход: пообещать оппоненту дополнительный ход?
AssignDamageAsThoughUnblocked = Назначить боевые повреждения, как если бы существо не было заблокировано? Если защищающийся покинул бой, повреждения назначены не будут.
EndureAsk =
    { $count ->
        [one] Выдержать 1: положить жетон +1/+1 вместо создания белой фишки Духа 1/1?
        [few] Выдержать { $count }: положить { $count } жетона +1/+1 вместо создания белой фишки Духа { $count }/{ $count }?
        [many] Выдержать { $count }: положить { $count } жетонов +1/+1 вместо создания белой фишки Духа { $count }/{ $count }?
       *[other] Выдержать { $count }: положить { $count } жетона +1/+1 вместо создания белой фишки Духа { $count }/{ $count }?
    }
