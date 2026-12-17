# The builder's and the deck list's button that opens the import dialog.
ImportDeck = Import

# The builder's button that opens the export dialog.
ExportDeck = Export

# Heading of the import dialog.
ImportTitle = Import a deck

# Heading of the export dialog.
ExportTitle = Export this deck

# Puts the clipboard's text into the import box.
PasteFromClipboard = Paste

# Empties the import box.
ImportClear = Clear

# Takes the read deck into the builder.
ImportTake = Import deck

# Closes the import or export dialog.
TransferClose = Close

# What the import box shows while empty.
ImportBoxEmpty = Nothing pasted yet

# The name an imported deck gets when its file names none.
ImportedDeckName = Imported deck

# The import dialog's instructions before anything is pasted.
ImportHowTo = Copy a deck list, a Baylee, JSON or YAML export, or a Moxfield export (More → Export → Copy for Moxfield). Paste it here with Paste or Ctrl/Cmd+V. The format is detected automatically.

# A paste read as a deck. `$format` the format, `$count` rows, `$copies` cards.
# Arguments: format, count, copies
ImportReadAs = Read as { $format }. Rows: { $count } · Cards: { $copies }

# Warns that importing replaces what is in the builder.
ImportReplaces = Importing replaces the deck in the builder with a new, unsaved deck. The saved deck stays as it is.

# A pasted Moxfield deck link. `$site` is the site's name.
# Arguments: site
ImportMoxfieldLink = That is a link to a deck on { $site }, which Baylee cannot read directly. Open the deck on { $site } → More → Export → Copy for Moxfield, then paste it here.

# A link to a site with an API this build does not fetch yet. `$site` the site.
# Arguments: site
ImportNotFetched = Decks linked from { $site } cannot be fetched by this version yet. Export the deck there as text and paste it here.

# A link to a site no source knows. `$host` the host.
# Arguments: host
ImportUnknownLink = Baylee cannot read decks from { $host }. Export the deck there as a text list and paste the list here.

# A deck taken. `$count` rows, `$copies` cards, `$format` the format.
# Arguments: count, copies, format
ImportTook = Imported from { $format }. Rows: { $count } · Cards: { $copies }

# The pool has not arrived, so names are not resolved yet.
ImportWaitingForPool = Waiting for the card pool to check the names…

# Cards the pool does not have. `$count` how many.
# Arguments: count
ImportUnknownCards = Not in this gateway's card pool: { $count }. Remove them before saving:

# Lines that were not rows. `$count` how many.
# Arguments: count
ImportSkipped = Lines that are not deck rows: { $count }

# One such line. `$line` its number, `$text` its text.
# Arguments: line, text
ImportSkippedLine = {"  "}line { $line }: { $text }

# Maybeboard rows, not kept. `$count` how many.
# Arguments: count
ImportMaybeNotKept = Maybeboard rows not kept, as Baylee stores no maybeboard: { $count }

# A commander the rules will not seat. `$card` its name.
# Arguments: card
ImportNotALeader = { $card } cannot lead a deck, so it is not marked as commander.

# The file named no deck. `$deck` the name given.
# Arguments: deck
ImportNamedForYou = The file names no deck, so it is called “{ $deck }”.

# Rows with no printing. `$count` how many.
# Arguments: count
ImportDefaultPrinting = Rows without a printing play the default printing: { $count }

# Rows with no language. `$count` how many.
# Arguments: count
ImportDefaultLanguage = Rows without a language are English: { $count }

# A hundred-card main deck without a commander.
ImportNoCommander = The file names no commander. For a Commander deck, set one in the deck list's card menu.

# A paste over the document limit.
ImportTooLarge = That text is too large for a deck: at most 256 KiB.

# A document with too many rows. `$count` how many.
# Arguments: count
ImportTooManyRows = A deck file holds at most 1000 rows; this one holds { $count }.

# Nothing but blank lines and comments.
ImportNothing = No recognized deck list format.

# Not one line was a row. `$line` the first line's number, `$text` its text.
# Arguments: line, text
ImportUnreadable = No deck rows found. Line { $line } reads: { $text }

# JSON or YAML that did not parse. `$error` the parser's words.
# Arguments: error
ImportSyntax = The file could not be read: { $error }

# A document version this build does not read. `$version` the version.
# Arguments: version
ImportVersion = This is a deck document of version { $version }; this build reads version 1. Update Baylee to import it.

# A deck name that is too long or holds a line break.
ImportDeckName = The deck's name is too long or holds a line break.

# One card refused. `$position` its position, `$reason` why.
# Arguments: position, reason
ImportCardRefused = Card { $position } cannot be imported: { $reason }

# Why: no name.
ImportCardName = it has no name.

# Why: a bad count.
ImportCardCount = its count must be from 1 to 1000000.

# Why: a long note.
ImportCardNote = its note is longer than 500 characters.

# Why: a field a stored row could not say back.
ImportCardUnstorable = its name or printing cannot be stored as written.

# The export says everything.
ExportComplete = This format keeps everything about the deck.

# The export leaves things out. `$format` the format.
# Arguments: format
ExportLeavesOut = { $format } cannot say everything; left out:

# Loss: the deck's name.
LossName = the deck's name

# Loss: languages. `$count` rows.
# Arguments: count
LossLang = languages, rows: { $count }

# Loss: printing ids. `$count` rows.
# Arguments: count
LossScryfallId = exact printing ids, rows: { $count }

# Loss: notes. `$count` rows.
# Arguments: count
LossNote = notes, rows: { $count }

# Loss: a finish written as non-foil. `$count` rows.
# Arguments: count
LossFinish = holographic, glitter and galaxy finishes, written as non-foil, rows: { $count }

# Loss: collector numbers without a set. `$count` rows.
# Arguments: count
LossCollectorNumber = collector numbers without a set, rows: { $count }

# Loss: the maybeboard. `$count` rows.
# Arguments: count
LossMaybeboard = the maybeboard, rows: { $count }

# The export is on the clipboard.
ExportCopied = Copied to the clipboard.

# The clipboard refused.
ExportCopyFailed = The clipboard could not be written. Save it as a file instead.

# Saved. `$path` the path.
# Arguments: path
ExportSavedTo = Saved as { $path }

# Handed to the browser. `$file` the file name.
# Arguments: file
ExportDownloaded = Downloading { $file }

# Not saved. `$error` the system's words.
# Arguments: error
ExportSaveFailed = Could not save the file: { $error }

# The import dialog's keys.
ImportKeys = Ctrl/Cmd+V pastes · Enter imports · Esc closes

# The import dialog's keys while its search has the caret.
ImportSearchKeys = Enter takes the first card · Esc back to the list

# The rows of an import were added to the deck in the builder. `$count` rows,
# `$copies` cards, `$deck` that deck's name.
# Arguments: count, copies, deck
ImportAdded = Added to “{ $deck }”. Rows: { $count } · Cards: { $copies }

# Names the player chose to leave out of an imported deck. `$count` how many.
# Arguments: count
ImportLeftOut = Left out, not in this gateway's card pool: { $count }

# Heading of the import dialog once the deck is in the builder.
ImportDone = Deck imported

# Starts the import dialog over, for another deck.
ImportAnother = Import another

# Shows or hides the text as it was pasted.
ImportRawText = Pasted text

# Tooltip of that button.
ImportRawTextTip = Show the text exactly as it was pasted

# Label of the deck-name box in the import dialog.
ImportDeckNameLabel = DECK NAME

# The import's row filter: every row. `$count` how many.
# Arguments: count
ImportShowAll = All { $count }

# The import's row filter: names the pool does not know. `$count` how many.
# Arguments: count
ImportShowUnknown = Unknown { $count }

# The import's row filter: cards the engine does not play yet. `$count` how many.
# Arguments: count
ImportShowStubs = Placeholders { $count }

# Tooltip of the placeholder filter.
ImportShowStubsTip = Cards Baylee cannot play as printed yet

# Placeholder of the import's card search.
ImportSearchHint = Add a card: name, type, text…

# Placeholder of the import's card search while a name is replaced.
ImportReplaceHint = Search for the card that was meant…

# Above the search results while a name is replaced. `$name` the name as written.
# Arguments: name
ImportReplacing = Replacing “{ $name }”: pick the card that was meant.

# Above the search results while a card is added.
ImportAdding = Pick a card to add it to the list.

# Leaves the import's search and shows the list again.
ImportBackToList = Back to the list

# The import's lists, as headings. `$count` cards in the list.
# Arguments: count
ImportZoneCommander = COMMANDER · { $count }

# Arguments: count
ImportZoneMain = MAIN DECK · { $count }

# Arguments: count
ImportZoneSide = SIDEBOARD · { $count }

# Arguments: count
ImportZoneMaybe = MAYBEBOARD · { $count } · not imported

# Under an import row whose name the pool does not know.
ImportUnknownCard = Not in the card pool

# Offers the near spelling of an unknown name. `$name` the card.
# Arguments: name
ImportDidYouMean = Did you mean { $name }?

# Tooltip: answers an unknown name with the offered card.
ImportTakeGuess = Use this card

# Opens the search to replace an unknown name.
ImportReplace = Replace with another card

# Tooltips of an import row's buttons.
ImportRowRemove = Remove from the import

ImportRowToSide = Move to the sideboard

ImportRowToMain = Move to the main deck

ImportRowLead = Make commander

ImportRowUnlead = No longer commander

# Tooltips of a search result's buttons in the import dialog.
ImportAddMain = Add to the main deck

ImportAddSide = Add to the sideboard

# Copies of a found card the import list already holds. `$count` how many.
# Arguments: count
ImportInList = { $count } in the list

# The import's search found nothing.
ImportNoResults = No card matches.

# No pool card is spelled like the unknown name.
ImportNoNear = No similar name found. Type to search.

# The import's filter shows no row.
ImportNoneUnknown = Every name is in the card pool.

ImportNoneStubs = Every card here is playable.

# Every row of the import was removed.
ImportListEmpty = The list is empty. Add a card with the search, or paste a deck.

# The import button. `$count` cards it takes.
# Arguments: count
ImportTakeCount =
    { $count ->
        [one] Import { $count } card
       *[other] Import { $count } cards
    }

# Undoes every change to the import list.
ImportReset = Reset

# Tooltip of that button.
ImportResetTip = Undo every change to this list

# The import's two ways to take a deck.
ImportAsNew = As a new deck

ImportIntoDeck = Add to this deck

# Tooltip of the second.
ImportIntoDeckTip = The cards are added to the deck in the builder. Its name, format and commander stay.

# What the import dialog reads, in its empty state.
ImportFormats = Text list · Baylee · JSON · YAML · Moxfield

# A deck file can be dropped onto the import dialog.
ImportDropHint = Or drop a deck file onto the window.

# A file dropped onto the import dialog that is no text (a picture, an archive).
ImportNotText = That file is not text. Baylee reads a deck from a text list or a JSON or YAML export.

# The question before an import that loses something.
ImportAskTitle = Import this deck?

# Arguments: count
ImportAskUnknown =
    { $count ->
        [one] { $count } name is not in the card pool and is left out of the deck.
       *[other] { $count } names are not in the card pool and are left out of the deck.
    }

ImportAskUnsaved = The deck in the builder has unsaved changes. They are lost when the new deck replaces it.

# Why the import's Reset is off.
ImportResetNothing = Nothing has been changed yet.

# Why the import button is off: no row of the list would be taken.
ImportNothingToTake = No card of this list can be imported.

# Stands in the deck-name box's place while the rows are added to the deck in
# the builder. `$deck` that deck's name.
# Arguments: deck
ImportAddingTo = Adding to “{ $deck }”

# Tooltip of the import's Paste button while a list is open: it is replaced.
ImportPasteOver = Read the clipboard again; it replaces this list.

# Tooltip of the import's Clear button.
ImportClearTip = Empty the dialog and start over.

# The export dialog's keys.
ExportKeys = ← → format · Ctrl/Cmd+C copies · Ctrl/Cmd+S saves · Esc closes

# The import's filter for placeholders is empty, but some of the cards play
# with a gap or untested: the same cards the deck check names.
# Arguments: names, count
ImportNoneStubsShaky =
    { $count ->
        [one] No placeholders. { $count } card is not fully implemented yet: { $names }.
       *[other] No placeholders. { $count } cards are not fully implemented yet: { $names }.
    }

# Arguments: site
ImportPublicFile = Request this public file directly from { $site }. Only the file is downloaded. Sending its text to AI is a separate choice.
ImportFetch = Load file
ImportUndoAssistant = Discard AI reading
ImportFetching = Loading public file…
ImportFetchFailed = File unavailable. Use a public UTF-8 deck file up to 256 KiB or paste its text.
ImportFileHint = Paste a list, a description or a public GitHub file link (e.g. .txt).
# Arguments: prints, foils, etched
ImportPrintSummary = Printing specified · { $prints }    Foil · { $foils }    Etched · { $etched }

# A pasted name more than one card prints as its flavor name (the in-world name on a Universes Beyond or Secret Lair print), which names neither: under its import row.
ImportSharedFlavorName = A flavor name of more than one card

# Names left out of an imported deck because more than one card prints them as a flavor name. `$count` how many.
# Arguments: count
ImportLeftOutShared = Left out, a flavor name of more than one card: { $count }

# A pasted row named its card by a flavor name (the in-world name on a Universes Beyond or Secret Lair print) and was read as the card itself. `$flavor` the name pasted, `$name` the card's own.
# Arguments: flavor, name
ImportFlavorRead = Read as a flavor name: { $flavor } → { $name }
