# Arguments: mana
EchoesCradleTier = You may pay { $mana } mana of any type to create one green 1/1 Plant.
# Arguments: mana
EchoesCradleTwoTier = You may pay { $mana } mana of any type to create two green 1/1 Plants.
# Arguments: power, toughness
EchoesBannerTier = Creature tokens you control get +{ $power }/+{ $toughness }.
EchoesBannerTrample = They also have trample.
EchoesHarvestEvent = Each creature token you control that dies stores one charge here. Other deaths and exile do not count.
EchoesRootsEvent = Each creature token entering under your control stores one charge here. Nontoken creatures do not count.
# Arguments: mana, color, count
EchoesStoredManaTier = { $count ->
    [one] Tap and spend one charge: add { $mana } { $color } mana.
   *[other] Tap and spend { $count } charges: add { $mana } { $color } mana.
    }
# Arguments: mana, color, count
EchoesStoredManaFreeTier = { $count ->
    [one] Spend one charge: add { $mana } { $color } mana. No tapping.
   *[other] Spend { $count } charges: add { $mana } { $color } mana. No tapping.
    }
EchoesColorlessMana = colorless
EchoesGreenMana = green
EchoesSatchel = Scholar's satchel
EchoesCompass = Wayfinder's compass
EchoesGrove = Living grove
EchoesHealing = Healing potion
EchoesMana = Mana potion
EchoesMythic = Mythic Potion
EchoesUnknownCard = Card unavailable in this client
EchoesCardEffect = Adds one copy to your collection. Edit your deck to include it.
EchoesHealingEffect = One use: gain 5 life through an activated ability.
EchoesManaEffect = One use: add one mana of any color through a mana ability.
EchoesMythicEffect = Crafting material: combine with one Rare relic to create its Mythic Rare form. Cannot be used at the table.
# Arguments: life
EchoesLifeEffect = +{ $life } starting life while equipped.
# Arguments: cards, maximum
EchoesCardsEffect = +{ $cards } opening cards · +{ $maximum } maximum hand size while equipped.
# Arguments: number
EchoesMulliganEffect = +{ $number } free mulligans while equipped.
# Arguments: count
EchoesGroveEffect = { $count ->
    [one] Begin with a removable artifact that creates one green 1/1 Plant at the beginning of each of your upkeeps.
   *[other] Begin with a removable artifact that creates { $count } green 1/1 Plants at the beginning of each of your upkeeps.
    }
# Arguments: number
EchoesDeckCount = Your deck · { $number } / 40–60 cards
EchoesDeckRules = Basic lands are free. Use your owned cards, up to four copies each. Draft changes remain local until you save.
EchoesSaveDeck = Save deck
EchoesResetDeck = Discard changes
EchoesAdd = Add
EchoesRemove = Remove
# Arguments: goods, price, destination
EchoesConfirmBuy = Buy { $goods } for { $price } gold? Destination: { $destination }. The offer is consumed only after the server confirms the purchase.
# Arguments: goods, price
EchoesConfirmSell = Sell { $goods } for { $price } gold? This consumes that owned instance.
# Arguments: goods, destination
EchoesConfirmMove = Move { $goods } to { $destination }? An occupant swaps to the previous slot.
# Arguments: ingredients, destination
EchoesConfirmFuse = Consume these ingredients: { $ingredients }. The stronger relic goes to { $destination }. Consumed ingredients cannot be recovered.
# Arguments: number
EchoesConfirmDeck = Save this { $number }-card deck for your next duel?
# Arguments: goods, action
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Freeze the shelf? Unsold items stay for your next visit. Empty slots refill.
EchoesThawConfirm = Unfreeze the shelf? All items will roll again on your next refresh or visit.
EchoesRewardReady = Choose your spoils
# Arguments: count
EchoesConfirmReward = Take these { $count } cards? Already owned cards give the displayed gold instead.
# Arguments: selected, required
EchoesRewardCount = { $selected } of { $required } selected
EchoesRewardLead = A piece of your opponent's build, earned in battle. Choose cards for this run; add them to your deck in the shop. Cards already in your collection give the displayed gold instead.
# Arguments: gold
EchoesRewardDuplicate = Already owned · +{ $gold } gold
EchoesRewardInspect = Read card
EchoesRewardSelected = Selected
EchoesRewardSelect = Choose
EchoesRewardEmpty = This opponent had no eligible nonbasic cards. You still receive your duel gold.
EchoesRewardClaim = Claim spoils & continue
EchoesFreezeShelf = Freeze shelf
EchoesShelfFrozen = Shelf frozen
# Arguments: price
EchoesConfirmRefresh = Spend { $price } gold to replace every unpinned offer? Your pins remain in place.
# Arguments: number
EchoesConfirmMythic = Replace utility offer { $number } with a Mythic Potion priced at 24 gold? An existing pin on that offer will be released. This does not buy the potion.

# Arguments: gold
EchoesSellCardBtn = Sell +{ $gold }g
# Arguments: gold
EchoesSellCardTip = Sell unused card for { $gold } gold
EchoesSellSaveFirstTip = Save deck changes first to sell removed cards
# Arguments: card, gold
EchoesCardSold = Sold { $card } for +{ $gold } gold

## Tower Run v2 UI polish: icon controls, spare cards & spoils breakdown.
EchoesRunSortNewestTip = Sort by newest
EchoesRunSortNameTip = Sort by name (A–Z)
EchoesRunSortValueTip = Sort by gold value
EchoesRunSortFamilyTip = Sort by item family
EchoesRunSortRarityTip = Sort by rarity
EchoesRunGroupsTip = Group items
EchoesFreezeShelfTip = Freeze shelf — keep unsold items for your next visit
EchoesThawShelfTip = Shelf frozen — click to unfreeze
# Arguments: count
EchoesDeckButtonTip = Edit deck ({ $count } cards)
EchoesRetireTip = Retire — abandon this expedition
EchoesNotEnoughGold = Not enough gold
# Arguments: count
EchoesSpareCardsToggle = Spare cards ({ $count })
EchoesSpareCardsTitle = Sell spare cards
EchoesSpareCardsLead = Owned nonbasic cards outside your active deck and sideboard can be sold for gold.
EchoesSpareCardsNoneTip = No unused nonbasic cards outside your deck
# Arguments: card, price
EchoesConfirmSellCard = Sell { $card } for { $price } gold? One unused copy is removed from your run collection.
# Arguments: selected, required
EchoesRewardClaimProgress = Claim spoils ({ $selected } / { $required })
# Arguments: count
EchoesRewardNeedMore = { $count ->
    [one] Choose 1 more card to continue
   *[other] Choose { $count } more cards to continue
    }
EchoesRewardMaxSelected = Selection full — click a selected card to deselect it first
# Arguments: gold
EchoesRewardEarnedGold = +{ $gold } gold
EchoesRewardGoldBreakdownTip = Show gold breakdown
EchoesRewardSourceDuel = Duel completion
EchoesRewardSourceRelics = Equipped relics
EchoesRewardSourceDuplicates = Duplicate conversion (on claim)
# Arguments: gold
EchoesRewardDuplicateShort = Owned · +{ $gold }g
# Arguments: count
EchoesRewardViewDeck = View deck ({ $count })
EchoesRewardCurveLabel = Mana curve

AdventCalendar = Winter Tavern · Advent calendar
AdventTavern = Winter Tavern
AdventName = Advent calendar
AdventGallery = My collection
AdventDoors = Calendar
AdventUnavailable = Central couldn’t complete the request.
AdventRetry = Try again
AdventLoading = Loading from Central…
AdventImageLoading = Loading your private artwork…
AdventImageFailed = The artwork could not be loaded.
AdventApplyDeck = Apply to a deck
AdventEmpty = The Advent rewards you collect will appear here.
# Arguments: door
AdventDoor = Door { $door }
AdventLocked = Not open yet
AdventAvailable = Puzzle available
AdventSolved = Solved
