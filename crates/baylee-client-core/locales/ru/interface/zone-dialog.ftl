GuardAnswerFirst = Сначала ответьте на вопрос: он ждёт вас.
GuardPutAside = Вопрос отложен. Откройте его снова, чтобы ответить.
GuardNotOffered = Сейчас игра этого не предлагает.
GuardBack = Вернуться к выбору
GuardBy = от карты { $card }
GuardAsideTip = Отложить и посмотреть на стол. Ваш выбор сохранится.
GuardNoneSure = Точно ни одной?
BrowseKnown = Известные
BrowseGrow = Увеличить
BrowseShrink = Прежний размер
BrowseTakenNone = Пока ничего не выбрано
BrowsePutBack = Вернуть
BrowseTakeAll = Взять все { $count }
BrowseStillMissing = Ещё { $count }
BrowsePeek = Только для просмотра

BrowseOffered = Можно выбрать

BrowseOthers = Нельзя выбрать

BrowseNothingHere = Здесь нечего выбрать.

ArrangeTop = Сверху

ArrangeBottom = Снизу

BrowseOneMore = На одну больше

BrowseOneFewer = На одну меньше

FlagNew = новая

FlagCastable = можно разыграть

FlagTaken = выбрана

ChipNonbasic = Небазовые

ChipAtMost = Мана-ценность не больше { $value }

ChipsMore = Ещё фильтры

RowCame = Ход { $turn } · { $from }

RowExiledWith = изгнана с помощью { $card }

RowPlayable = можно разыграть отсюда

FiguresCosts = Мана-ценности { $values }

FiguresCreatures =
    { $count ->
        [one] { $count } существо, общая сила { $power }, самое большое { $size } { $card }
        [few] { $count } существа, общая сила { $power }, самое большое { $size } { $card }
       *[other] { $count } существ, общая сила { $power }, самое большое { $size } { $card }
    }

FiguresPrinted = Напечатанные значения

GaugeCards = { $name }: карт { $have } из { $need }

GaugeTypes = { $name }: типов карт { $have } из { $need }

GaugePermanents = { $name }: карт перманентов { $have } из { $need }

GaugeSpells = { $name }: мгновенных заклинаний и волшебства { $have } из { $need }

GaugeFuel = { $name }, { $card }: оплатить можно картами, до { $have }

GaugeOthers = { $name }, { $card }: нужно других { $need }, есть { $have }

OddsLibrary = Ваша библиотека

OddsLands =
    { $count ->
        [one] Осталась { $count } земля, всего карт: { $cards }
        [few] Осталось { $count } земли, всего карт: { $cards }
       *[other] Осталось { $count } земель, всего карт: { $cards }
    }

OddsUnseen =
    { $count ->
        [one] Осталась { $count } земля, невиденных карт: { $cards }
        [few] Осталось { $count } земли, невиденных карт: { $cards }
       *[other] Осталось { $count } земель, невиденных карт: { $cards }
    }

OddsCard = { $card }: осталось { $count }

OddsLand = Шанс на землю

OddsOneCard = Шанс на { $card }

OddsNext = Следующая карта

OddsNextThree = Следующие три карты

OddsByTurn = К ходу { $turn }

OddsPlain = Одна карта за шаг взятия карты, без дополнительных карт.

OddsKnown = Следующая карта известна: { $card }.

OddsNone = В библиотеке больше нет.

OddsForeign = Здесь есть карты не из вашего списка. Шансы были бы догадкой.
