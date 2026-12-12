EchoesCradleTier = Puedes pagar { $mana } manás de cualquier tipo para crear una Planta verde 1/1.
EchoesCradleTwoTier = Puedes pagar { $mana } manás de cualquier tipo para crear dos Plantas verdes 1/1.
EchoesBannerTier = Las fichas de criatura que controlas obtienen +{ $power }/+{ $toughness }.
EchoesBannerTrample = También tienen la habilidad de arrollar.
EchoesHarvestEvent = Cada ficha de criatura que controlas que muera guarda una carga aquí. Otras muertes y el exilio no cuentan.
EchoesRootsEvent = Cada ficha de criatura que entre bajo tu control guarda una carga aquí. Las criaturas que no son fichas no cuentan.
EchoesStoredManaTier =
    { $count ->
        [one] Gira y gasta una carga: agrega { $mana } manás { $color }.
       *[other] Gira y gasta { $count } cargas: agrega { $mana } manás { $color }.
    }
EchoesStoredManaFreeTier =
    { $count ->
        [one] Gasta una carga: agrega { $mana } manás { $color }. Sin girar.
       *[other] Gasta { $count } cargas: agrega { $mana } manás { $color }. Sin girar.
    }
EchoesColorlessMana = incoloros
EchoesGreenMana = verdes
EchoesSatchel = Bolsa del erudito
EchoesCompass = Brújula del explorador
EchoesGrove = Arboleda viviente
EchoesHealing = Poción de curación
EchoesMana = Poción de maná
EchoesMythic = Poción mítica
EchoesUnknownCard = Carta no disponible en este cliente
EchoesCardEffect = Añade una copia a tu colección. Edita tu deck para incluirla.
EchoesHealingEffect = Un uso: gana 5 vidas mediante una habilidad activada.
EchoesManaEffect = Un uso: agrega un maná de cualquier color mediante una habilidad de maná.
EchoesMythicEffect = Material de fabricación: combínalo con una reliquia rara para crear su forma rara mítica. No se puede usar en la mesa.
EchoesLifeEffect = +{ $life } vidas iniciales mientras esté equipado.
EchoesCardsEffect = +{ $cards } cartas iniciales · +{ $maximum } al tamaño máximo de mano mientras esté equipado.
EchoesMulliganEffect = +{ $number } mulligans gratuitos mientras esté equipado.
EchoesGroveEffect =
    { $count ->
        [one] Empieza con un artefacto removible que crea una Planta verde 1/1 al comienzo de cada uno de tus mantenimientos.
       *[other] Empieza con un artefacto removible que crea { $count } Plantas verdes 1/1 al comienzo de cada uno de tus mantenimientos.
    }
EchoesDeckCount = Tu deck · { $number } / 40–60 cartas
EchoesDeckRules = Las tierras básicas son gratis. Usa tus cartas, hasta cuatro copias de cada una. Los cambios del borrador permanecen locales hasta que guardes.
EchoesSaveDeck = Guardar deck
EchoesResetDeck = Descartar cambios
EchoesAdd = Añadir
EchoesRemove = Quitar
EchoesConfirmBuy = ¿Comprar { $goods } por { $price } de oro? Destino: { $destination }. La oferta solo se consume cuando el servidor confirma la compra.
EchoesConfirmSell = ¿Vender { $goods } por { $price } de oro? Esto consume ese ejemplar de tu propiedad.
EchoesConfirmMove = ¿Mover { $goods } a { $destination }? Si hay un ocupante, se intercambia a la ranura anterior.
EchoesConfirmFuse = Consumir estos ingredientes: { $ingredients }. La reliquia más fuerte va a { $destination }. Los ingredientes consumidos no se pueden recuperar.
EchoesConfirmDeck = ¿Guardar este deck de { $number } cartas para tu próximo duelo?
EchoesConfirmPin = ¿{ $action }: { $goods }?
EchoesFreezeConfirm = ¿Congelar el estante? Los objetos sin vender permanecen para tu próxima visita. Las ranuras vacías se rellenan.
EchoesThawConfirm = ¿Descongelar el estante? Todos los objetos volverán a sortearse en tu próxima actualización o visita.
EchoesRewardReady = Elige tu botín
EchoesConfirmReward = ¿Tomar estas { $count } cartas? Las cartas que ya posees dan en su lugar el oro indicado.
EchoesRewardCount = { $selected } de { $required } seleccionadas
EchoesRewardLead = Una parte de la configuración de tu oponente, ganada en batalla. Elige cartas para esta expedición; añádelas a tu deck en la tienda. Las cartas que ya tengas en tu colección dan en su lugar el oro indicado.
EchoesRewardDuplicate = Ya poseída · +{ $gold } de oro
EchoesRewardInspect = Leer carta
EchoesRewardSelected = Seleccionada
EchoesRewardSelect = Elegir
EchoesRewardEmpty = Este oponente no tenía cartas no básicas válidas. Aun así recibes el oro del duelo.
EchoesRewardClaim = Recoger botín y continuar
EchoesFreezeShelf = Congelar estante
EchoesShelfFrozen = Estante congelado
EchoesConfirmRefresh = ¿Gastar { $price } de oro para reemplazar todas las ofertas no fijadas? Tus fijaciones permanecen.
EchoesConfirmMythic = ¿Reemplazar la oferta de utilidad { $number } por una poción mítica de 24 de oro? Se soltará cualquier fijación existente en esa oferta. Esto no compra la poción.
EchoesSellCardBtn = Vender +{ $gold } oro
EchoesSellCardTip = Vender carta sin usar por { $gold } de oro
EchoesSellSaveFirstTip = Guarda primero los cambios del deck para vender las cartas retiradas
EchoesCardSold = Vendida { $card } por +{ $gold } de oro
EchoesRunSortNewestTip = Ordenar por más recientes
EchoesRunSortNameTip = Ordenar por nombre (A–Z)
EchoesRunSortValueTip = Ordenar por valor en oro
EchoesRunSortFamilyTip = Ordenar por familia de objetos
EchoesRunSortRarityTip = Ordenar por rareza
EchoesRunGroupsTip = Agrupar objetos
EchoesFreezeShelfTip = Congelar estante – conserva los objetos sin vender para tu próxima visita
EchoesThawShelfTip = Estante congelado – haz clic para descongelar
EchoesDeckButtonTip = Editar deck ({ $count } cartas)
EchoesRetireTip = Retirar – abandonar esta expedición
EchoesNotEnoughGold = Oro insuficiente
EchoesSpareCardsToggle = Cartas sobrantes ({ $count })
EchoesSpareCardsTitle = Vender cartas sobrantes
EchoesSpareCardsLead = Las cartas no básicas que posees fuera de tu deck activo y sideboard pueden venderse por oro.
EchoesSpareCardsNoneTip = No hay cartas no básicas sin usar fuera de tu deck
EchoesConfirmSellCard = ¿Vender { $card } por { $price } de oro? Se elimina una copia sin usar de tu colección de expedición.
EchoesRewardClaimProgress = Recoger botín ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
        [one] Elige 1 carta más para continuar
       *[other] Elige { $count } cartas más para continuar
    }
EchoesRewardMaxSelected = Selección completa – haz clic en una carta seleccionada para deseleccionarla primero
EchoesRewardEarnedGold = +{ $gold } de oro
EchoesRewardGoldBreakdownTip = Mostrar desglose de oro
EchoesRewardSourceDuel = Duelo completado
EchoesRewardSourceRelics = Reliquias equipadas
EchoesRewardSourceDuplicates = Conversión de duplicados (al recoger)
EchoesRewardDuplicateShort = Poseída · +{ $gold } oro
EchoesRewardViewDeck = Ver deck ({ $count })
EchoesRewardCurveLabel = Curva de maná
AdventCalendar = Taberna de invierno · Calendario de Adviento
AdventTavern = Taberna de invierno
AdventName = Calendario de Adviento
AdventGallery = Mi colección
AdventDoors = Calendario
AdventUnavailable = Central no pudo completar la solicitud.
AdventRetry = Reintentar
AdventLoading = Cargando desde Central…
AdventImageLoading = Cargando tu ilustración privada…
AdventImageFailed = No se pudo cargar la ilustración.
AdventApplyDeck = Aplicar a un deck
AdventEmpty = Las recompensas de Adviento que consigas aparecerán aquí.
AdventDoor = Puerta { $door }
AdventLocked = Aún no abierta
AdventAvailable = Acertijo disponible
AdventSolved = Resuelto
