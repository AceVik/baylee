# Checking a payment

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The payment draft and the action behind Pay. **Normative.** **For** players and interaction developers.

**In short.** Check the suggested sources, correct them and choose Pay. In a payment window send the taps and payment together so a correction cannot spend mana.

## A cast paid for while it is cast

A card the pool cannot pay for is no longer paid for first and cast second.
That order put the mana's own triggers on the stack between the taps and the
cast (City of Brass; any painland beside "whenever you're dealt damage"), a
creature could no longer be cast, and the run stopped with the lands tapped
and the mana floating (`PlanSpellRefused`). `fire_cast_payment` starts
`ManaRun::cast_first` for a card in `LegalActions::payable`: the cast is sent
first, the cast's own questions (mode through `take_the_chosen_cast_mode`,
X, targets) are the player's and the run waits through them, and the payment
window the cast opens is planned the way "Pay now" plans it
(`Duel::compute_owed_plan`, against the pool as it stands), staged, and sent
as one `PlayerAction::PayWindow` (§"Paying a window: staged, then sent
whole"). A window nothing plans is left open with the reason said — never
passed on the player's behalf, which would reverse the cast in silence; the
shelf's "Don't pay — the spell goes back" and "Cancel cast" are the player's
ways out. `reachable` still
decides whether the card is lit; the plan that made it reachable is only the
promise that the window can be paid. A card already `castable` (mana floating,
or Phyrexian life alone, §"Colour or 2 life") takes the old run. The house AI still floats first:
it casts only from `castable`.

## A payment window, and the sentence it did not have

A CR 605.3a payment window is **deliberately shaped like nothing**: an
ordinary `Pending::Priority` offering mana abilities and no plays. That shape
is what lets every client draw it and every agent answer it without a new
question — and it is exactly why neither could tell it from a quiet pass over
untapped lands, which is most windows most turns. The house agent said yes to
ward's tax, was handed the window, found nothing castable, passed, and its own
spell was countered. `PlayerView::owed` (`VIEW_VERSION` 24) is the answer, and
it is a field rather than an inference on purpose: reading "I owe something"
off an offer of mana abilities with nothing castable would tap lands in every
other quiet window too.

**The paying was never missing. Only the telling was.** A player in that
window can already tap lands one at a time and watch the mana float — mana
abilities are the documented exemption from the arming contract (one tap,
CR 605.1, because floating mana is the cheap mistake), and a payment window is
made of nothing else. So this is not the arming path pointed at a new cost. It
is three things that say what is happening:

- **The sentence.** `Prompt::headline` takes an `owing` flag and answers
  `Phrase::PayOrPass` instead of "Your move", on either player's turn — a
  payment window on an opponent's turn is still a payment window, so `owing`
  beats `Turn` rather than sitting inside it. It says what the window *is* and
  not what is owed, and stops short of what declining costs, because whether
  it is a countered spell or an unpaid tax is the engine's sentence.
- **The number** uses the same mana symbols as the pools on the
  [seat plates](players.md#two-lines-and-a-plate-at-the-mats-end).
  The pay row shows the **remainder**,
  not the cost: `manaplan::remainder` subtracts the pool by the planner's own
  matching (a hybrid by either half, `{2/C}` the cheaper way, a CR 609.4b
  spending permission counted, restricted mana not, as in the planner), so
  `{2}{G}` owed with a Forest tapped by hand says `Owed {2}`, and paid in full
  `Owed {0}` until the pass settles the window. One matching for the strip and
  the pay button, so the two cannot disagree about what the pool covers
  (`nothing_is_owed_exactly_when_the_pool_pays_without_a_tap`). It is drawn
  only in this seat's own window (`view.awaiting == view.seat`): a seat
  watching an opponent pay a ward tax is owed nothing from its own pool. The
  strip stands exactly while something is owed and folds away when the window
  closes.
- **The lands**, through the planner unchanged. `manaplan::plan` takes a cost
  it did not derive and spends the pool first by its own contract, so passing
  `owed` — which is the *total*, not the remainder — needs no arithmetic here
  at all. `glow::WILL_TAP` lights what it names.

`Duel::proposing` is what keeps those lands honest. It is an enum —
`Nothing` / `Armed` / `Owed` — and not an `Option<&Armed>` beside an
`Option<&Plan>`, because two options are four states of which two are
nonsense, and the third source this grows in a year would arrive as a third
option every reader could go on ignoring. An armed deed wins over an open
window: it is a commitment the player made, and a window opening underneath
it does not relight the board. Nothing is ever *armed* by a window, which is
its own test — arming here would be the contract growing an exception for the
one case it was written to exclude.

The plan is cached on `Duel` and refreshed on **both** edges, because it needs
both: the view carries `owed` and the pool, the pending carries the mana
abilities that could pay it, and the engine sends them in either order. A
refresh on one edge only fails silently — the lands simply never light — so
the order is asserted rather than trusted.

`a_quiet_priority_window_over_untapped_lands_lights_nothing` is the test this
whole field exists for, and it is the house-AI bug written from the client's
side. If it is ever green for the wrong reason the feature is a permanent glow
on every land a player owns, all game.

## Paying a window: staged, then sent whole

Stage the taps for a “pay or …” price too. A mistaken tap can cost
life on a painland. The engine takes a window's whole payment as one all-or-nothing action
(`docs/protocol/payments.md` §"Paying a window in one action
(PlayerAction::PayWindow, protocol 30)"), and the client stages the taps
until the player confirms. One surface for every window that owes a fixed
cost (`Duel::paying`): a spell's own (the `payable` road), an activation's,
a tax, a pact, ward.

- **Staging** is `client-core::paystage::Staging` on `Duel::pay_staged`, in
  the order the player made it, one tap per permanent. This is the
  draft every payment shares (§"One payment draft: correct the taps, then
  Pay" below): a click on a source corrects it, and nothing is sent. A
  mana-bubble pip carries its colour, which is the answer the tap will ask; a
  written row stages only when the planner's reading says its tap asks
  nothing (`staging_step`), and anything else is sent one action at a time as
  before, which the window still accepts. `Esc` (above the cast's own rung)
  or the pay row's reset puts the suggestion back; nothing was sent, so
  nothing else changes. A plan that activates one permanent twice (Druids'
  Repository, a counter each) stages both (`Staging::extend`).
- **What it is planned from** is the shared planner's reading of the window
  (`baylee_ai::spend::inputs_for`, `paystage::WindowMana`): the unrestricted
  pool, every source (each restricted tap the engine names for the window),
  and the restricted mana floating that it names, earmarked for what is owed
  (`Staging::suggest_in`, `covers_in`, `remaining_in`). So the window pays
  what the reach lit: Hymn to Tourach beside Great Hall's black and Study
  Hall, which lit and then stopped (`CardCostsUnavailable`) while the window
  planned no conversion beside restricted mana (Carbon b9, c1).
- **Drawn** as `Proposal::Staged`: the permanent splits from its pile and
  lies turned (`board::card_group` sets the tapped bit on the group, never on
  the view) with `WILL_TAP` on the felt; the suggestion is lit and upright,
  as the owed plan always was (`Proposing::Paying { plan, staged, .. }`).
- **What is owed** is the pay row's pips (§"One payment draft: correct the
  taps, then Pay"), filled where the draft pays a symbol
  (`Duel::draft_remaining`: the pool plus each tap's worth by the planner's
  reading of its source, `paystage::worth`, which never over-counts).
- **The confirm** (`Duel::confirm_payment`, `Space`/`Enter`, the pay row's
  ✓) sends the chosen taps and the suggestion's: it stages the lit plan for
  the rest (`stage_owed_plan`) and pays in the same press. How
  many taps the cost does not need (`Staging::spare_in`, #8) stands in the
  row as `+N`: every chosen tap is made and a spare one's mana floats, so
  the player sees that before pressing rather than after. It sends
  `PayWindow { steps }`: each tap as the engine offers it
  (`paystage::tap_action`), followed by `ChooseColor` exactly where the step
  carries a colour.
- **A refusal** comes back as the engine's sentence with the same window
  re-asked (`reask`, both hosts). `Duel::keep_staging` keeps the staging for
  the same window — same owed cost — and drops only the taps no longer
  offered, so the player corrects it rather than starting again; a closed
  window or a different cost empties it.
- **Declining** is the pass, labelled with what it costs where the client
  knows: a cast goes back, a pact's debt loses the game
  (`Duel::declining_costs`, from the `YesNoPrompt` the seat said yes to).

A spell paid in its own window does not stop there for a third press: the
armed card's draft was the staging, and the click that confirmed it is the
Go (`advance_cast_first`, §"One payment draft: correct the taps, then Pay").
The tap-first runs that are not windows (a cast not in `payable`, an
`unpaid_abilities` activation, a mana bubble outside a window) keep
`ManaRun`; the house AI and the seat bridge keep paying one action at a
time. A granted mana action (a fixed `AddMana` paid with life) is staged
like a tap from its sheet — confirming it again takes it back — and goes out
after the taps as `TakeGrantedAction` inside the same `PayWindow`; one that
costs mana would spend the pool being counted, and is still taken at once.

## One payment draft: correct the taps, then Pay

For a reachable hand spell with one unambiguous cost, inspecting the card can
light the proposed sources before the first click. The preview calls the
same planner without writing a payment comparison or submitting a decision.
An active draft owns the lighting as soon as the player arms a payment.
The spare-source row shows colour alternatives on untapped simple sources.
Follow-up names are estimates under current permissions, excluding the
original floating pool and sources that require a price, conversion or
sacrifice. Choices with multiple modes still open their own UI.

Show the suggested taps before paying. Let the player remove any one,
add other sources, then confirm with Pay. Use mana symbols and compact
controls. Every proposed payment uses one **draft** (`paystage::Staging`,
`Duel::pay_staged`), whether it is for a deed armed before it is cast
(`Deed::Run`: a spell, an ability, suspend, foretell) or for a window the
engine holds open. `Duel::draft_owner` names whose it is (`PayFor`), an
armed deed before a window; another payment starts with an empty draft.

- **Three states of a source.** The planner's *suggestion*
  (`Duel::owed_plan`) is lit and upright. A tap the player *chose* lies
  turned (`Proposal::Staged`). A source the player *struck* is dark: the
  suggestion no longer reaches for it until the draft is reset
  (`Staging::strike`, `free`). An idle usable source keeps its amber
  `ACTIVATABLE`; one that taps drops it, because one card carries one claim
  (`cardmat::Offer::on`). No glow bit is new.
- **A click corrects, never taps** (`input::edit_draft_on_click`, before
  the disarm in `activate_card`; the card cursor's `Enter`/`E` in
  `armed_keys`). On a source that taps it strikes it; on any other source
  of the payment it chooses it. A pile stands for its members: the lit part
  strikes one, the dark part chooses one. The suggestion is planned again
  around the edit and reaches **first for a different kind** than any
  struck (`Duel::suggest_around_struck`): striking one of five Forests
  would otherwise relight its twin and read as a click that did nothing.
  Only where nothing else pays does a twin come back. An untouched armed
  draft is exactly the plan it was armed with (`compute_owed_plan`), so a
  player who never clicks pays as before.
- **What Pay lit is what Pay taps**. A card the lands
  reach is cast first and paid in the window its cast opens, and that
  window planned again and paid at once: the Mana-AI's plan was lit, the
  heuristic's was tapped (0.4.1, before #614 carried the armed plan in),
  and on main still wherever the window owed another price than the plan's.
  The window now pays the corrected draft, or the armed plan (all of it at
  the same price, its first taps at a lower one), and nothing else unseen
  (`Duel::pays_what_was_shown`). Where it owes more (an X announced after
  the click, a kicker said yes to) its plan is the lit taps and the
  planner's for the rest (`carried_and_the_rest`), lit, and the window
  waits for the player's Pay (`paid_as_shown_tests`). A price the client
  read differently from the engine is mended where it is read: a mandatory
  additional cost with no other branch this seat can pay (Eaten Alive with
  no creature to sacrifice) is priced in mana by `mana_run::spell_cost`,
  `reach` and `castmodes`, as the house and the seat already price it.
- **A mana ability the draft cannot stand for opens the sheet** (report
  01a27b92c254). Baldur's Gate's `{2}, {T}: Add X mana of any
  one color` costs mana and makes a number no plan here counts, so the
  draft only ever taps the Gate for its `{C}`; a click on it could strike
  that tap or choose it again and nothing else, and the second ability,
  reachable from its sheet at free priority, was unreachable once a spell
  was armed. Now a click on such a source while an armed deed's draft does
  not tap it (dark, or struck by the click before) opens its sheet
  (`activation::leaves_the_payment`): its pip chooses the `{C}` for the
  payment as the click did, and its written row puts the deed down and arms
  the ability as it is armed outside a payment, so its mana is made first
  and the deed, one click away again, plans against what floats. In a
  window the spell is already cast and the click corrects as before.
- **Colour without a question where one answer will do**
  (`choose_by_hand`, `Staging::colour_for`, `paystage::hand_tap`). Each
  colour a hand-chosen source makes is tried by choosing it in that colour
  and asking the same matching the row and Pay read (`remaining_in`,
  `suggest_in`) — no second arithmetic. A colour is *missing* when it pays
  a symbol that is not generic, *viable* when the rest still plans beside
  it. One viable colour is taken; several open the permanent's own mana
  bubble with those and only those (`Duel::pay_colours`,
  `abilities::only_colours`, read by both the sheet and the keys so a pick
  by position picks the pip drawn there); none missing takes the free
  colour the rest of the hand wants most (`manaplan::colour_the_hand_wants`
  over `manasources::wanted`, the hand without the card being paid for, by
  the scarcity `prioritize` already ranks by). A painland's coloured,
  damaging mode is reached only where its colour is missing.
- **The pay row** (`hud/ledge/payrow.rs`, Fable's design) stands in the
  shelf's middle in place of the armed row and the window's answers: the
  way out (✕; icon alone where it takes back a cast or an armed deed,
  with its words where declining is a loss), a capsule of glass holding
  the cost as mana pips — filled where the draft pays a symbol, a ring in
  the symbol's colour where it does not (`manaui::spawn_pip_open`; shape,
  not hue alone), a generic symbol counting down — then the tap symbol and
  how many permanents Pay taps, `+N` spare in candle ink, the reset (live
  once the draft was touched), the granted actions where offered, and the
  primary ✓ with one word, dead while nothing plans the rest. Its words are
  `Hint`s; the capsule's says how the draft is corrected. The sentence beside it names what is paid for, and stands empty where nothing is named (a miracle's cost, a ward: the long sentence ran over the hand's tools at 1440 px). Below 960 px the
  primary keeps only its ✓ and the pips shrink. The "Owed … left …" strip
  and the labels "Pay now (tap N)", "Pay (tap N, 1 more than needed)" and
  "Untap all" are gone.
- **Pay** sends what the draft taps. In a window that is one `PayWindow`
  (above). An armed deed's draft is read before the deed is taken
  (`Duel::confirmed_draft`, `Confirmed`): a tap-first run taps the
  corrected plan, and a cast-first cast carries it to the window the cast
  opens (`Duel::take_confirmed`): struck stays struck, chosen stays chosen,
  the suggestion's taps the player saw are added only while the window
  still owes anything — a window owing less than the draft was priced at
  taps no land the player did not choose for nothing — and the window's
  own suggestion pays whatever it owes beyond them. An uncorrected draft is
  paid exactly as before.
- **What the player corrected** stays readable after the fact: the
  suggestion as the player saw it before touching the draft
  (`Duel::first_suggestion`, noted on every plan until the first edit and
  carried into a cast-first window as `Confirmed::first`), beside what Pay
  sends (`Duel::drafted_steps`) and what was struck (`Staging::struck`).
  See [the recorded payment](#the-mana-stream-how-the-player-paid-for-the-mana-ai).
- **`Esc`** puts a corrected draft back first (`Duel::unstage_all`), and
  only then disarms or goes on down the window's rungs.

### Colour or 2 life

A Phyrexian symbol is paid with its colour or 2 life (CR 107.4f). The engine
asks per symbol, but only where both ways are open, and takes the only open
one in silence: Gut Shot (`{R/P}`) beside an untapped Mountain is `castable`
for life alone, and a bare `CastSpell` cost 2 life without a word. **Life is
never paid unless the player chose it.**

- **Every deed with such a symbol is a draft** (`crate::phyrexian`): a spell
  or an ability the engine offers as it stands is armed as `Deed::Run` like
  one that waits for mana, with the taps that pay as much of it as the board
  does. An ability that lacks only a colour is offered too
  (`abilities::mana_for` plans round the symbol).
- **The price is the most the engine may charge** (`phyrexian::price_now`).
  An offered ability names no price, and Suppression Field makes `{R/P}` cost
  `{2}{R/P}`: priced as printed, the red that floats went into the tax and the
  symbol into the life total. So the engine's word counts where it gives one,
  an ability offered with nothing floating costs its symbols alone, and one
  offered with mana floating costs what it prints and every tax in sight that
  may mean it: a tax on a named card is that card's alone, and copies, merged
  permanents and granted taxes count like printed ones. A price that has risen
  by the time of Pay puts the deed down. Kopala, Warden of Waves raises the
  price by the target, which is chosen after the symbols; the engine counts
  the raise before them only where every legal target brings it. There
  `phyrexian::settle` does not send the ability if the raised price would take
  a symbol another way than chosen (`phyrexian::raises_by_target`).
- **A symbol nobody settled is never sent** (`Duel::refuses_unsettled`, asked
  by `Duel::submit`): whatever road a cast or an activation took, it goes out
  only right after `phyrexian::settle` let it. The shelf says that the price
  is not clear.
- **Every arming starts afresh** (`Duel::forget_draft`): the way out of a
  deed, by the row's cross, `Esc`, another card or a lost connection, forgets
  the life chosen for it.
- **The symbol is a switch on the pay row** (`payrow::spawn_switch`): on
  mana it is the plain symbol of that mana on a light plate with a faint
  `♥ 2` beside it, on life `♥ −2` alone, so the two are told apart by what
  stands there and not by a colour. Every symbol starts as mana. A press
  turns it, `Q` (`Action::PayLife`) turns one more from the left and then all
  back; the suggestion is planned again round it, and the reset and `Esc`
  take it back with the rest of the draft (`Staging::by_life`). All of the
  switch is pressed, 24 px tall for a mouse and `tokens::HIT` each way for a
  finger. Beside the pips stands the life total, `20 → 18` once a symbol
  takes life, in the warning ink from five down (`phyrexian::Tone`, the seat
  plate's threshold). It counts what the taps cost as well (a Mana
  Confluence, a painland), and where Pay would take the last life the shelf
  says that the game is lost. A switch whose 2 life are not there says so. The room
  is the same whatever is switched.
- **The suggestion pays every symbol the board has mana for.** The Mana-AI
  asks no mana for a Phyrexian symbol, so its own pick for Dismember beside
  three lands was one of them. It is given the life the planner needed and no
  more (`mana_ai::least_life`); a pick that cannot pay with that gives way to
  the planner's.
- **A symbol nothing pays keeps Pay shut**: its ring stays open, everything
  else stays lit (`Duel::suggest_all_but_phyrexian`), and the shelf's
  sentence says what is missing. Two presses of the confirm key spend
  nothing. The sentences fit beside the longest such cost at 1280 px in every
  language (`the_words_about_life_fit_a_1280_shelf_in_every_language`).
- **The engine's own question is answered from the row** and not asked a
  second time. Right before the deed goes out, `phyrexian::settle` works out
  from the mana that floats then which questions will come
  (`baylee_client_core::phyrexian::answers` is the engine's rule); where a
  symbol would be taken another way than chosen, nothing is sent.
  `take_the_chosen_life` answers `YesNoPrompt::PayLife` for that deed only,
  and lets go at the next priority. An answer that a held link swallowed is
  given again, never the next symbol's in its place; where it may have arrived
  or not, the rest is asked. Every other "pay 2 life?" (a shockland, Norn's
  Annex) is asked as before.
- The mana stream keeps the printed cost; its contract has no event for the
  switch, so the life is read from the symbols the taps leave unpaid.

Nothing reaches the engine or the wire that did not before: the draft is
this client's, and what it sends is the actions it always sent. The
choices a player makes here are in every hosted game's record as the
`PayWindow` steps and taps they were.

## The mana stream: how the player paid, for the Mana-AI

At a hosted table the client writes what the record cannot say about each
payment (`docs/protocol/records.md` §"Mana payments for training",
contract `mana_payment_v1`): the suggestion as the draft first showed it,
the sources as this client read them, the hand, every edit (`stage`,
`strike`, `unstage`, the reset, granted mana staged), Pay with the taps
the player had chosen, each action as it leaves, the engine's refusals, a
cast taken back, and the times. Recording is always on for hosted
payments.

- **Where it is told.** `mana_hooks.rs` is the table's side:
  `refresh_owed_plan` opens a payment (`note_mana_shown`), the draft's edits
  and Pay report themselves, `keep_staging` calls off a draft that went
  unpaid, and `flush_outbox` hands it every action it sends, because the
  engine tells a record line for each (`SeatInputs`, `HostMessage::Applied`)
  and a line has to meet its own action. `mana_stream.rs` is a pure state
  machine that builds the lines from that; its tests and
  `mana_hooks_tests.rs` (an armed ability paid against a real engine) hold
  it.
- **How a tap was chosen** is the suggestion's (`plan`), the player's own
  (`hand`, chosen before Pay), the suggestion's source answered another
  colour (`plan_edited`), or a source the draft put in after it was shown,
  sent with the draft at Pay (`replanned`: what pays instead of a struck
  land; a strike says only "not this one", so its refill is not the
  player's pick). The result is `taken_whole`, `taken_changed`,
  `declined` (no tap of the suggestion), `cancelled` or `refused`.
- **One suggestion, one Pay per payment.** The suggestion is the one the
  player saw: shown again unchanged it is no event, and once they touched
  the draft or said Pay it stands. The window a cast-first cast opens is
  paid with what they confirmed (`take_confirmed`), so its own plan is not
  a new suggestion, and the draft paying it is not a second Pay; only a
  refusal, which hands the draft back, opens both again.
- **Only where it can be joined.** A table that tells no record line (the
  client's own game against the house, Tower, an older engine) keeps no
  stream. `mana_sender.rs` in `baylee-client` sends it, one batch at a time,
  to the lobby's gateway with the lobby's session, and hands the gateway's
  count back (`ManaStream::answered`). A `404` (no collection there) stops it
  for that game; another refusal (a record not stored yet, a ranked game
  another host plays) pauses it twenty seconds, and eight in a row stop it.
  Without a session at most 256 finished lines wait; nothing is written to
  disk.
