AiDecksTitle = Выберите колоды
AiDecksFixed = Одна колода
AiDecksRandom = Случайно из нескольких
AiDecksFixedHint = ИИ всегда играет этой колодой.
AiDecksRandomHint = В начале партии выпадает одна из этих колод. До этого никто не знает, какая.
AiDecksAllGroups = Все
AiDecksPrecons = Готовые колоды
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] Одна из { $count } колоды
        [few] Одна из { $count } колод
        [many] Одна из { $count } колод
       *[other] Одна из { $count } колод
    }
# Arguments: count, max
AiDecksChosen = Выбрано: { $count } из { $max }
AiDecksUse = Взять эти колоды
AiDecksUseOne = Взять эту колоду
AiDecksPickFirst = Выберите хотя бы одну колоду.
# Arguments: max
AiDecksFull = У ИИ может быть не больше { $max } колод.
AiDecksOwn = Колода по умолчанию
AiDecksFixOne = Играть одной колодой
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Снова играть одной из { $count } сохранённой колоды
        [few] Снова играть одной из { $count } сохранённых колод
        [many] Снова играть одной из { $count } сохранённых колод
       *[other] Снова играть одной из { $count } сохранённых колод
    }
AiDecksRemember = Запомнить для этого ИИ
AiDecksRemembered = Те же колоды, что и в прошлый раз
AiDecksOneHere = Этот сервер принимает одну колоду на ИИ. Если выбрать несколько, одна выпадет сразу.
AiDecksOnlyYours = ИИ не может играть колодами этого сервера. Выберите из своих.
# Arguments: deck
AiDecksDrawnNow = Выпала колода: { $deck }. Этот сервер принимает только одну колоду на ИИ.
AiDecksLoading = Загружаем остальные колоды…
AiDecksNoSideboard = Без сайдборда
