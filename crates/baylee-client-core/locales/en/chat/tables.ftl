# The chat head's button and the heading of the list behind it: chats of tables sat at before.
OlderTables = Older tables

# Under that heading: how long they are kept.
# Arguments: days
OlderTablesKept = Kept for up to { $days } days

# The line under that, once there are more chats than the account takes.
OlderTablesStayHere = The oldest of these chats are kept on this device only

# The same with the chat history switched off.
OlderTablesUnkept = Chat history is off: gone when you close Baylee

# The list is empty.
NoOlderTables = No older table chats

# From the list back to the chat it was opened from.
BackToChat = Back to the chat

# How many messages an older table's chat holds.
# Arguments: count
OlderTableMessages =
    { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

# An older table of which nobody's name is known.
TableWithNobody = Table

# Joins the names of the people at a table, one after the other.
# Arguments: names, next
AndTheNext = { $names }, { $next }

# Deletes one older table's chat (a tooltip).
DeleteTableChat = Delete this chat

# Deletes the chats of every older table.
DeleteTableChats = Delete all

# The same button once pressed: the next press deletes.
DeleteForGood = Delete for good?

# Folds the chat at the foot of the table away (a tooltip).
FoldTableChat = Fold the chat away

# Opens the table's chat as the large window (a tooltip).
LargerTableChat = Larger chat
