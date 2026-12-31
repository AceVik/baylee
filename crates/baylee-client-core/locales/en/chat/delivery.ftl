### What became of a message, and of the chat itself: sent, waiting, not sent,
### not opened, and what helps.

# A contact never verified by hand has new keys: one quiet line.
# Arguments: player
NewKey = { $player } uses a new key

# A contact verified by hand has new keys and a message waits: asked in the conversation, under the line that waits, with both answers beside it.
# Arguments: player
NewKeyAsk = { $player } uses a new key that you haven't compared. Send with it?

# The button that sends with the new key without comparing it.
UseNewKey = Send

# The button that opens the safety numbers.
CompareKeys = Compare

# Beside a message read under a new key of a contact verified by hand.
NotCompared = Written with a new key you haven't compared

# The chat window head while the chat is being opened.
HeadOpening = Chat is being opened

# The head: this account signed in on another computer, or its session ended.
HeadSignedOut = Chat stopped: this account signed in elsewhere. Sign in again to use it here.

# The head: Baylee Central did not take this computer for chat.
HeadRefused = Baylee Central did not accept this computer for chat. It is tried again.

# The head: the account has no display name, and Central carries no message of such an account.
HeadNoName = Choose a display name in your account to use chat

# The head: Baylee Central's terms wait to be accepted.
HeadTerms = Chat waits until you accept Baylee Central's terms

# The head: Baylee Central answers something this build cannot read.
HeadUpdate = Part of the chat needs a newer version of Baylee

# The head: Baylee Central does not answer.
HeadUnreachable = Baylee Central cannot be reached. Messages wait here.

# The head: the saved chat could not be read or written.
HeadArchive = The saved chat could not be read or saved. It is tried again.

# The head at a table: the game server does not take this computer’s chat.
HeadTable = The game server does not connect the table chat. It is tried again.

# The button under a message that was not sent.
SendAgain = Send again

# An own message waits: the server does not answer.
WaitsForServer = The server doesn't answer · trying again

# An own message waits: the terms have to be accepted first.
WaitsForTerms = Goes out once you accept Baylee's terms

# An own message the last run did not get out.
SendInterrupted = Not sent · Baylee was closed first

# An own message refused because this client is too old.
SendUpdate = Not sent · update Baylee, then send it again

# In place of a message whose sender's key is not known.
# Arguments: player
UnopenedKey = A message from { $player } can't be opened yet: its key isn't known. Baylee keeps asking for it.

# In place of a message that does not open with its sender's keys.
# Arguments: player
UnopenedDamaged = A message from { $player } can't be opened: it is damaged or was meant for an earlier key of yours. Ask them to send it again.

# In place of a message this version cannot show.
# Arguments: player
UnopenedNewer = A message from { $player } can't be shown: a newer version of Baylee wrote it. Update Baylee to read it.

# The cross on a person's chat tab; it comes back with the next message.
CloseTab = Close this conversation

# The button at the end of the chat's tabs, and the title of the list it opens: every tab, those without room included.
AllConversations = All conversations

# A person's own chat tab before anything was said.
# Arguments: name
EmptyPerson = Nothing has been said with { $name } yet.

# The box on the All tab, which writes to nobody by itself.
WriteInATab = Choose a conversation, or type /w Name#tag…

# The button that runs the check of every step a private message takes, and the title of its window.
CheckChat = Check chat

# Runs the check of the chat once more.
CheckAgain = Check again

# Under the check's title.
CheckHint = Goes through every step a message takes. A problem report you send carries the result, never names or messages.

# Over the friends to choose from, in the check of the chat.
CheckWith = Check with

# A step of the check: the account is signed in where private messages are carried.
CheckService = Signed in to the chat

# A step of the check: the service names this computer among the account's devices.
CheckDevice = This computer is known

# A step of the check: what was sent to the account can be fetched.
CheckInbox = New messages can be fetched

# A step of the check: whether a message to the chosen person can go.
# Arguments: name
CheckKeys = { $name } can be written to

# A step of the check: when the last own message to the chosen person went.
# Arguments: name
CheckSent = Your last message to { $name }

# A step of the check: when the last message of the chosen person came.
# Arguments: name
CheckReceived = The last message from { $name }

# A step of the check: a message sealed for this computer opens on it.
CheckSealing = A test message to yourself opens

# A step of the check, at a table: the game server carries the table's chat.
CheckTable = Chat at the table

# A step of the check whose answer is awaited.
CheckAsking = checking…

# A step of the check that works.
CheckWorks = in order

# The last message in one direction, when there was none.
CheckNever = none yet

# A step of the check nobody answered, and what helps.
CheckNoAnswer = No answer. Check your internet connection; Baylee keeps trying by itself.

# The service does not name this computer as the account's only one, and what helps.
CheckDeviceMissing = The chat doesn't know this computer. Sign out and sign in again.

# The chosen person, verified by hand, has a new key that waits for the player's answer.
CheckAsksYou = Waits for your answer about their new key: write to them, and the conversation asks.

# A message this computer sealed for itself does not open on it.
CheckKeysBroken = This computer's chat keys don't work. Sign out and sign in again.

# A received message that is dated in the future, which happens where a computer's clock is wrong.
# Arguments: player
UnopenedAhead = A message from { $player } can't be shown yet: it is dated in the future. Check this computer's clock.
StartConversation = Start a conversation
NewMessagesBelow = New messages
