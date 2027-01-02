//! Building a menu: one entry per thing a seat may answer, each said in
//! words the model can pick from.

use super::*;

impl Builder<'_, '_> {
    pub(super) fn line(&mut self, line: impl AsRef<str>) {
        self.text.push_str(line.as_ref());
        self.text.push('\n');
    }

    pub(super) fn option(&mut self, id: impl Into<String>, label: impl Into<String>, act: Act) {
        self.options.push(Choice {
            id: id.into(),
            alias: None,
            label: label.into(),
            act,
            card: None,
            way: None,
        });
    }

    /// Keeps what the text lists for the model to answer with, `id` and the
    /// words beside it, as written ([`Menu::offered`]); an id once.
    pub(super) fn listed(&mut self, id: impl Into<String>, text: impl Into<String>) {
        let id = id.into();
        if self.offered.iter().all(|o| o.id != id) {
            self.offered.push(Offered {
                id,
                text: text.into(),
            });
        }
    }

    /// Writes an object's line, `  {line}`, and keeps it as listed: its id,
    /// and the line without the id it starts with.
    pub(super) fn object_line(&mut self, id: ObjectId, line: &str) {
        let handle = tag(id);
        let text = line
            .strip_prefix(handle.as_str())
            .map_or(line, str::trim_start)
            .to_string();
        self.listed(handle, text);
        self.line(format!("  {line}"));
    }

    /// Writes a player's line, `  P2 = label`, and keeps it as listed.
    pub(super) fn player_line(&mut self, p: PlayerId) {
        let (id, label) = (Table::player_id(p), self.player_label(p));
        self.line(format!("  {id} = {label}"));
        self.listed(id, label);
    }

    /// Lists the options as `  a1  label`.
    pub(super) fn list_options(&mut self) {
        let width = self.options.iter().map(|c| c.id.len()).max().unwrap_or(1);
        let lines: Vec<(String, String, String)> = self
            .options
            .iter()
            .map(|c| {
                (
                    format!("  {:width$}  {}", c.id, c.label),
                    c.id.clone(),
                    c.label.clone(),
                )
            })
            .collect();
        for (line, id, label) in lines {
            self.line(line);
            self.listed(id, label);
        }
    }

    /// The shape of the answer, where the question carries one (how many
    /// ids, which field): said to every model.
    pub(super) fn answer(&mut self, shape: &str) {
        if self.style.spell_answer {
            let ask = self.request.question;
            self.line(format!("Answer: ask=\"q{ask}\", {shape}"));
        } else {
            self.line(format!("Answer: {shape}"));
        }
    }

    /// The shape of an answer that picks one of the options listed: said
    /// only to a model no schema holds ([`Style::spell_answer`]); the
    /// schema and the instructions say it to the others.
    pub(super) fn answer_pick(&mut self, shape: &str) {
        if self.style.spell_answer {
            let ask = self.request.question;
            self.line(format!("Answer: ask=\"q{ask}\", {shape}"));
        }
    }

    /// The shape of an answer that picks `min` to `max` ids from a list.
    pub(super) fn answer_ids(&mut self, min: usize, max: usize) {
        if (min, max) == (1, 1) {
            self.answer_pick(&pick_shape(min, max));
        } else {
            self.answer(&pick_shape(min, max));
        }
    }

    #[allow(clippy::too_many_lines)] // one arm per question, and no `_`
    pub(super) fn write(&mut self) {
        // A decision for a controlled player says so under the header
        // (`Table::controlled_line`); here its sentences name that player.
        let pending = self.request.pending.clone();
        match &pending {
            Pending::ChooseManaAbility {
                choice,
                options,
                player,
            } => {
                self.line(format!(
                    "QUESTION: {} must activate a land mana ability. No pass is legal.",
                    self.table.player(*player)
                ));
                for (index, option) in options.iter().enumerate() {
                    self.option(
                        format!("mana{index}"),
                        option.ability_index.map_or_else(
                            || format!("Tap {} for mana", self.table.named(option.source.object)),
                            |index| self.ability_label(option.source.object, index),
                        ),
                        Act::Now(PlayerAction::ChooseManaAbility {
                            choice: *choice,
                            source: option.source,
                            ability_index: option.ability_index,
                        }),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one mana ability id]");
            }
            Pending::ChooseDamageSource {
                choice, options, ..
            } => {
                self.line("QUESTION: Choose one exact damage source. This does not target it.");
                for &source in options {
                    self.option(
                        format!(
                            "source{}-{}-{}",
                            choice.get(),
                            source.object,
                            source.version
                        ),
                        baylee_client_core::source_choice::label_named(
                            baylee_client_core::Lang::En,
                            source,
                            Some(self.table.view),
                            &|player| self.table.player(player),
                        ),
                        Act::Now(PlayerAction::ChooseDamageSource {
                            choice: *choice,
                            source,
                        }),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one source id]");
            }
            Pending::ChooseDamageEffect {
                choice,
                damage,
                options,
                ..
            } => {
                self.line("QUESTION: Choose which replacement or prevention effect applies next.");
                for effect in options {
                    self.option(
                        format!("damage{}-{}-{}", choice.batch, choice.step, effect.id),
                        self.damage_effect(effect, damage),
                        Act::Now(PlayerAction::ChooseDamageEffect {
                            choice: *choice,
                            effect: effect.id,
                        }),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one damage effect id]");
            }
            Pending::AllocatePrevention {
                effect,
                damage,
                total,
                ..
            } => {
                let what = match effect.kind {
                    baylee_engine::choice::DamageEffectKind::RemoveCounter { .. } => {
                        "counter removals"
                    }
                    baylee_engine::choice::DamageEffectKind::RedirectNext { .. } => {
                        "points of redirected damage"
                    }
                    _ => "points of prevention",
                };
                self.line(format!("QUESTION: Allocate exactly {total} {what} among the damage parts. Each share is 0 through that part's amount. Omitted parts receive zero."));
                self.line(self.damage_effect(effect, &[]));
                for part in damage {
                    let label = baylee_client_core::damage::part_label(
                        baylee_client_core::Lang::En,
                        part,
                        &|target| self.damage_target(target),
                    );
                    self.line(format!("  d{}: {label}", part.id));
                    self.listed(format!("d{}", part.id), label);
                }
                self.ask = Ask::Prevention {
                    pending: Box::new(pending.clone()),
                };
                self.answer("prevention=[{part: \"d<id>\", amount: <integer>}, ...]");
            }
            Pending::Priority { legal, .. } => self.priority(legal),
            Pending::Mulligan {
                taken,
                next_is_free,
                can_take,
                ..
            } => self.mulligan(*taken, *next_is_free, *can_take),
            Pending::MulliganBottom { count, .. } => {
                self.line(format!(
                    "QUESTION: You kept. Put {} from your hand on the bottom of your library.",
                    words::count(usize::from(*count), "card")
                ));
                self.hand_objects(usize::from(*count));
            }
            Pending::DiscardChoice { count, .. } => {
                self.line(format!(
                    "QUESTION: {} hand is over its maximum size. Discard {}.",
                    self.table.decider_whose_cap(),
                    words::count(usize::from(*count), "card")
                ));
                self.hand_objects(usize::from(*count));
            }
            Pending::LegendChoice { options, .. } => {
                self.line(self.table.for_decider(
                    "QUESTION: Legend rule (CR 704.5j): you control legendary permanents with \
                     the same name. Choose the one to keep; the rest go to the graveyard.",
                ));
                self.objects(options, 1, 1);
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                prompt,
                total,
            } => {
                let reselects = baylee_client_core::interaction::reselects(
                    &self.request.pending,
                    self.table.view,
                );
                let question = match prompt {
                    _ if let Some(about) = reselects => {
                        self.table.for_decider(words::reselect_prompt(about))
                    }
                    baylee_engine::choice::ChoicePrompt::FirstPile
                        if baylee_client_core::interaction::first_pile_lies_face_down(
                            self.table.view,
                        ) =>
                    {
                        "Separate the cards into two piles: choose the cards of the face-down \
                         pile (the rest form the face-up pile, which everybody sees)"
                            .into()
                    }
                    baylee_engine::choice::ChoicePrompt::Generic
                        if baylee_client_core::interaction::asks_what_it_attacks(
                            &self.request.pending,
                            self.table.view,
                        ) =>
                    {
                        "The creature enters attacking: choose the planeswalker or battle it \
                         attacks, or none to attack the player"
                            .into()
                    }
                    baylee_engine::choice::ChoicePrompt::SacrificeFor { player } => format!(
                        "Choose the permanents that {} sacrifices",
                        self.table.player(*player)
                    ),
                    baylee_engine::choice::ChoicePrompt::LookAtHand => {
                        self.table.for_decider(words::hand_choice_prompt(*max))
                    }
                    baylee_engine::choice::ChoicePrompt::Behold if *min == 0 => {
                        self.table.for_decider(&format!(
                            "{}; choose none to decline",
                            words::choice_prompt(*prompt)
                        ))
                    }
                    baylee_engine::choice::ChoicePrompt::BeholdOrPay { mana } if *min == 0 => {
                        self.table.for_decider(&format!(
                            "{}; choose none to pay an additional {mana} instead",
                            words::choice_prompt(*prompt)
                        ))
                    }
                    baylee_engine::choice::ChoicePrompt::PutIntoHand
                        if baylee_client_core::interaction::rest_to_graveyard(
                            &self.request.pending,
                            self.table.view,
                        ) =>
                    {
                        self.table.for_decider(&format!(
                            "{}; what is not chosen goes to your graveyard",
                            words::choice_prompt(*prompt)
                        ))
                    }
                    baylee_engine::choice::ChoicePrompt::Delve => self.delve_prompt(),
                    // Whose library a search or a put-back is about: the
                    // cards' owner's (Bribery searches an opponent's). A
                    // search that offers nothing still shows the library
                    // it went through.
                    library @ (baylee_engine::choice::ChoicePrompt::SearchLibrary
                    | baylee_engine::choice::ChoicePrompt::SearchLibraryOrGraveyard
                    | baylee_engine::choice::ChoicePrompt::SearchLibraryTappedAndHand
                    | baylee_engine::choice::ChoicePrompt::PutBackOnTop
                    | baylee_engine::choice::ChoicePrompt::PutOnBottom
                    | baylee_engine::choice::ChoicePrompt::PutIntoHand) => {
                        let shown: Vec<ObjectId> = options
                            .iter()
                            .copied()
                            .chain(self.table.view.looking_at.iter().map(|o| o.id))
                            .collect();
                        words::library_choice_prompt(*library, &self.table.whose_cards(&shown))
                    }
                    // A band holds any number with banding and one without
                    // (CR 702.22c): said where both kinds are offered, which
                    // the bound alone cannot say.
                    baylee_engine::choice::ChoicePrompt::Band { with }
                        if self.has_banding(*with)
                            && options.iter().any(|&option| !self.has_banding(option)) =>
                    {
                        self.table
                            .for_decider(&words::band_prompt_with_one_unbanded())
                    }
                    // Teamwork's reason is the plain tap: the total it asks
                    // for is the question's own.
                    baylee_engine::choice::ChoicePrompt::CostTap
                        if let Some(power) = words::power_asked_for(total.as_ref()) =>
                    {
                        self.table.for_decider(&words::tap_for_power(power))
                    }
                    // One of several questions of one cost part's kind:
                    // Gush's two Islands are asked one at a time, and
                    // "exactly 1" alone read as one Island (report
                    // 01a23835).
                    cost @ (baylee_engine::choice::ChoicePrompt::CostReturn
                    | baylee_engine::choice::ChoicePrompt::CostSacrifice
                    | baylee_engine::choice::ChoicePrompt::CostExile
                    | baylee_engine::choice::ChoicePrompt::CostTap)
                        if *min == 1 && *max == 1 =>
                    {
                        let asked = self.table.for_decider(&words::choice_prompt(*cost));
                        match self.cost_place(*cost, options) {
                            Some(place) => format!("{asked}: {place}"),
                            None => asked,
                        }
                    }
                    _ => self.table.for_decider(&words::choice_prompt(*prompt)),
                };
                self.line(format!("QUESTION: {question}."));
                if let Some(wanted) = self.symbols_wanted(*player, *prompt, options) {
                    self.line(wanted);
                }
                if options.is_empty() || *max == 0 {
                    self.line("No matching cards are available; submit pick=[].");
                }
                if let Some(total) = total {
                    self.card_total(total);
                }
                self.objects_weighted(
                    options,
                    usize::from(*min),
                    usize::from(*max),
                    total.as_ref(),
                );
                if let baylee_engine::choice::ChoicePrompt::CostTapExactlyOrNone { count } = prompt
                    && let Ask::Objects {
                        exactly_or_none, ..
                    } = &mut self.ask
                {
                    *exactly_or_none = Some(*count);
                }
            }
            Pending::ChooseTargets {
                options,
                player_options,
                min,
                max,
                reason,
                ..
            } => self.targets(
                options,
                player_options,
                usize::try_from(*min).unwrap_or(usize::MAX),
                usize::try_from(*max).unwrap_or(usize::MAX),
                reason,
                baylee_client_core::targeting::asked_for(self.table.view, &pending),
            ),
            Pending::ChooseSubtype { options, .. } => self.subtype(options),
            Pending::ChooseCardType { options, .. } => {
                self.line("QUESTION: Choose a card type.");
                for (index, card_type) in options.iter().enumerate() {
                    self.option(
                        format!("cardtype{index}"),
                        card_type.words().collect::<Vec<_>>().join(" "),
                        Act::Now(PlayerAction::ChooseCardType(*card_type)),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one card type id]");
            }
            Pending::ChooseCounterKind { choices, .. } => {
                self.line("QUESTION: Choose a counter kind.");
                for (index, kind) in choices.iter().enumerate() {
                    self.option(
                        format!("counter{index}"),
                        baylee_client_core::interaction::counter_label(
                            *kind,
                            baylee_client_core::i18n::Lang::En,
                        ),
                        Act::Now(PlayerAction::ChooseCounterKind(*kind)),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one counter kind id]");
            }
            Pending::ChooseCardName {
                types,
                excluded_types,
                excluded_supertypes,
                ..
            } => {
                if !types.is_empty() {
                    self.line("Only a card name with the required printed card types is eligible.");
                }
                if !excluded_types.is_empty() {
                    let words: Vec<&str> = excluded_types.words().collect();
                    self.line(format!(
                        "A card with these printed types is not eligible: {}.",
                        words.join(", ")
                    ));
                }
                if !excluded_supertypes.is_empty() {
                    let words: Vec<&str> = excluded_supertypes.words().collect();
                    self.line(format!(
                        "A card with these printed supertypes is not eligible: {}.",
                        words.join(", ")
                    ));
                }
                self.line(
                    "QUESTION: Choose a card name: any card this game has, as in its deckbuilder, \
                     by its English name (a single face's name is fine). Naming one nobody can \
                     hold simply misses.",
                );
                self.ask = Ask::CardName {
                    types: *types,
                    excluded_types: *excluded_types,
                    excluded_supertypes: *excluded_supertypes,
                };
                self.answer("name=\"<the card's name>\"");
            }
            Pending::ChooseColor { options, .. } => self.color(options),
            Pending::YesNo { prompt, source, .. } => self.yes_no(prompt, *source),
            Pending::ChooseCastMode {
                object, options, ..
            } => self.cast_mode(*object, options),
            Pending::ChooseNumber {
                min, max, reason, ..
            } => self.number(*min, *max, reason),
            Pending::ChoosePlayer { options, .. } => {
                let question = match self.choose_player_context() {
                    Some((what, Some(sentence))) => {
                        format!("QUESTION: Choose a player for {what}: \"{sentence}\"")
                    }
                    Some((what, None)) => format!("QUESTION: Choose a player for {what}."),
                    None if self
                        .table
                        .view
                        .table
                        .and_then(|t| t.emperor)
                        .is_some_and(|ring| ring.choosing_defender) =>
                    {
                        "QUESTION: Choose one adjacent opponent to attack this combat.".into()
                    }
                    None => "QUESTION: Choose a player.".into(),
                };
                self.line(question);
                for &p in options {
                    let label = self.player_label(p);
                    self.option(
                        Table::player_id(p),
                        label,
                        Act::Now(PlayerAction::ChoosePlayer(p)),
                    );
                    if p == self.table.me() {
                        self.options.last_mut().expect("just pushed").alias = Some("you".into());
                    }
                }
                self.list_options();
                self.answer_pick("pick=[one player id]");
            }
            Pending::Arrange {
                cards,
                piles,
                prompt,
                ..
            } => self.arrange(cards, piles, *prompt),
            Pending::ChoosePile { piles, label, .. } => {
                if let Some(attacker) = label {
                    let attacker = self.table.named(*attacker);
                    self.line(self.table.for_decider(&format!(
                        "QUESTION: Raging River: choose \"left\" (pile1) or \"right\" \
                             (pile2) for your attacking {attacker}. This combat only \
                             creatures with flying and creatures in the chosen pile may \
                             block it."
                    )));
                } else {
                    let used = baylee_client_core::interaction::pile_use(
                        &self.request.pending,
                        self.table.view,
                    );
                    let becomes = words::pile_use(used, |player| self.table.player(player));
                    self.line(
                        self.table
                            .for_decider(&format!("QUESTION: Choose one pile: {becomes}")),
                    );
                }
                let face_down = label.is_none()
                    && baylee_client_core::interaction::first_pile_lies_face_down(self.table.view);
                for (i, pile) in piles.iter().enumerate() {
                    let label = if face_down && i == 0 {
                        format!(
                            "the face-down pile, {} that only the player who made it saw",
                            words::count(pile.len(), "card")
                        )
                    } else {
                        let names: Vec<String> =
                            pile.iter().map(|&o| self.table.named(o)).collect();
                        let cards = if names.is_empty() {
                            "(an empty pile)".into()
                        } else {
                            names.join(", ")
                        };
                        if face_down {
                            format!("the face-up pile: {cards}")
                        } else {
                            cards
                        }
                    };
                    self.option(
                        format!("pile{}", i + 1),
                        label,
                        Act::Now(PlayerAction::ChooseMode(i)),
                    );
                }
                self.list_options();
                self.answer_pick("pick=[one pile id]");
            }
            Pending::ChooseAttackers {
                attackers,
                defenders,
                ..
            } => self.attackers(attackers, defenders),
            Pending::ChooseBlockers {
                attacker,
                blockers,
                bounds,
                capacity,
                ..
            } => self.blockers(*attacker, blockers, bounds, capacity),
            Pending::GameOver(_) => {
                self.line("The game is over.");
                self.ask = Ask::Nothing;
            }
        }
    }

    /// Card identity and ability/spell sentence from `self.request.note`, when visible.
    fn choose_player_context(&self) -> Option<(String, Option<String>)> {
        let note = self.request.note.as_ref()?;
        let view = self.table.view;
        let card_face = note.printed.or_else(|| {
            let obj = view.object(note.source?)?;
            let rules = obj.rules.or_else(|| obj.card.map(Into::into))?;
            Some((rules.card, rules.face))
        });
        let face_name = card_face.and_then(|(card, face)| {
            baylee_cards::by_index(card).map(|def| {
                def.faces
                    .get(usize::from(face))
                    .map_or_else(|| def.name(), |f| f.name)
            })
        });
        let what = match note.source {
            Some(id) => self
                .table
                .name(id)
                .or_else(|| face_name.map(str::to_string))
                .map(|name| format!("{name} {}", tag(id)))?,
            None => face_name?.to_string(),
        };
        let sentence = card_face.and_then(|(card, face)| {
            let f = usize::from(face);
            note.ability
                .and_then(|idx| baylee_cards::lines::ability_line(card, f, idx))
                .and_then(|at| baylee_cards::oracle::sentence(card, f, at.line))
                .map(str::to_string)
                .or_else(|| {
                    note.whole_spell.then(|| {
                        baylee_cards::oracle::face(card, f).map(|t| t.replace('\n', " "))
                    })?
                })
        });
        Some((what, sentence))
    }

    /// Adds the next `a` option: `a1`, `a2`, … in the order offered.
    pub(super) fn offer(&mut self, label: String, act: Act, card: Option<CardIndex>) {
        let id = format!("a{}", self.options.len() + 1);
        self.option(id, label, act);
        self.options.last_mut().expect("just pushed").card = card;
    }

    /// Writes the number a plan names an ability by (`activate #84:2`) beside
    /// each ability of an object that offers several. It counts what is
    /// offered, not the ability's index: a model sees no index, and a granted
    /// ability's is far beyond any number it could guess.
    fn number_abilities(&mut self) {
        let view = self.table.view;
        let numbers: Vec<Option<usize>> = self
            .options
            .iter()
            .map(|choice| {
                let (source, index) = activation(&choice.act)?;
                let ordinals = ability_ordinals(view, &self.options, source);
                if ordinals.len() <= 1 {
                    return None;
                }
                ordinals
                    .iter()
                    .find(|&&(_, of)| of == index)
                    .map(|&(number, _)| number)
            })
            .collect();
        for (choice, number) in self.options.iter_mut().zip(numbers) {
            if let Some(number) = number {
                choice.label = format!("{} (number {number})", choice.label);
            }
        }
    }

    /// The payment the seat agreed to, as options: the taps that pay it and
    /// the pass that spends them (CR 605.3a), the planner's plan first and
    /// then up to [`payment::OTHERS`] other ways (other colours, another
    /// land), each one answer.
    ///
    /// A pool that pays it alone is the one option, asked of the pool with
    /// no source beside it: the matcher, handed the lands as well, can end
    /// on a tap where the pool was enough (`{1}{W}` over a floating {W}{U}
    /// tapped a Tundra for {W}).
    pub(super) fn pay_owed(&mut self, owed: ManaCost, pool: &ManaPoolView, legal: &LegalActions) {
        let view = self.table.view;
        if manaplan::plan(&owed, pool, &[]).is_some() {
            self.offer(
                format!(
                    "Pay {owed} from {} pool",
                    self.table.whose(self.table.decider())
                ),
                Act::Now(PlayerAction::PassPriority),
                None,
            );
            return;
        }
        let mut sources = baylee_ai::seat_mana_sources(view, legal);
        if let Some(note) = &self.request.note
            && note.cost.is_none()
            && let (Some(source), Some(ability)) = (note.source, note.ability)
            && baylee_ai::ability_taps_its_source(view, source, ability)
        {
            sources.retain(|s| s.id != source);
        }
        match manaplan::plan(&owed, pool, &sources) {
            Some(plan) => {
                let others = payment::others(view, &owed, pool, &sources, &plan);
                for plan in std::iter::once(plan).chain(others) {
                    let label = format!("Pay {owed} ({})", self.taps(&plan.steps));
                    let act = Act::Taps {
                        steps: plan.steps,
                        then: PlayerAction::PassPriority,
                    };
                    self.offer(label, act, None);
                }
            }
            None => self.line(match self.table.controlled() {
                Some(p) => {
                    let p = Table::player_id(p);
                    format!("It cannot be paid from what {p} has untapped.")
                }
                None => "You cannot pay it from what you have untapped.".into(),
            }),
        }
    }

    /// Every play a priority offers but the pass: lands, spells paid from
    /// the pool, spells the untapped sources reach, suspends, activations.
    pub(super) fn plays(&mut self, legal: &LegalActions) {
        let table = self.table;
        let view = table.view;
        for &land in &legal.lands {
            let label = format!("Play land {}{}", table.named(land), self.from(land));
            self.offer(label, Act::Now(PlayerAction::PlayLand { card: land }), None);
        }
        let reached = reachable(view, legal);
        for &card in &legal.castable {
            // A named library route carries its exact face, modes and kicker.
            // Do not put a generic cast beside it that would discard that choice.
            if reached.iter().any(|reach| {
                reach.object == card
                    && matches!(
                        reach.way,
                        Some(Way::Mode(CastModeKind::LibraryTopLife { .. }))
                    )
            }) {
                continue;
            }
            let non_mana_flashback = view
                .graveyards
                .iter()
                .flatten()
                .find(|o| o.id == card)
                .and_then(|o| o.flashback.zip(o.card))
                .is_some_and(|(cost, id)| {
                    cost == ManaCost::ZERO
                        && baylee_cards::by_index(id.index)
                            .and_then(|def| def.faces.get(usize::from(id.face)))
                            .is_some_and(|face| !face.flashback_parts.is_empty())
                });
            let label = if non_mana_flashback {
                format!("Cast {}{}", table.named(card), self.from(card))
            } else if let Some((total, min_delve)) = self.castable_delve_note(card, legal) {
                let whose = table.whose(table.decider());
                format!(
                    "Cast {}{} {total} (paid from {whose} pool + exiling at least {} from {whose} graveyard with delve)",
                    table.named(card),
                    self.from(card),
                    words::count(usize::try_from(min_delve).unwrap_or(usize::MAX), "card")
                )
            } else {
                format!(
                    "Cast {}{} (paid from {} pool)",
                    table.named(card),
                    self.from(card),
                    table.whose(table.decider())
                )
            };
            let index = self.card_of(card);
            self.offer(label, Act::Now(PlayerAction::CastSpell { card }), index);
        }
        for reach in reached {
            let others = payment::cast_others(view, legal, &reach);
            let way = reach.way.map(|way| (reach.object, way));
            let card_index = reach.card.index;
            let object = reach.object;
            let from = reach.from;
            for plan in std::iter::once(reach.plan.clone()).chain(others) {
                let candidate = Reach {
                    plan,
                    ..reach.clone()
                };
                let label = self.reach_label(&candidate);
                let action = PlayerAction::CastSpell { card: object };
                let act = if from == ReachFrom::LibraryTop && candidate.plan.steps.is_empty() {
                    Act::Now(action)
                } else {
                    Act::Taps {
                        steps: candidate.plan.steps,
                        then: action,
                    }
                };
                self.offer(label, act, Some(card_index));
                self.options.last_mut().expect("just pushed").way = way;
            }
        }
        self.suspends_and_foretells(legal);
        self.non_mana_abilities(legal);
    }

    fn suspends_and_foretells(&mut self, legal: &LegalActions) {
        let table = self.table;
        let view = table.view;
        for &card in &legal.suspendable {
            let label = match self.suspend_terms(card) {
                Some((counters, cost)) => format!(
                    "Suspend {} for {cost} (exile it with {} on it; paid from {} pool)",
                    table.named(card),
                    time_counters(counters),
                    table.whose(table.decider())
                ),
                None => format!("Suspend {}", table.named(card)),
            };
            self.offer(label, Act::Now(PlayerAction::Suspend { card }), None);
        }
        // The suspend cost still in the lands (`LegalActions::unpaid_suspend`):
        // tapped first, then suspended (CR 116.2f, 702.62a).
        for (card, cost, plan) in reachable_suspend(view, legal) {
            let counters = self
                .suspend_terms(card)
                .map_or_else(|| "time counters".to_string(), |(n, _)| time_counters(n));
            let label = format!(
                "Suspend {} for {cost} (exile it with {counters} on it) ({})",
                table.named(card),
                self.taps(&plan.steps)
            );
            let act = Act::Taps {
                steps: plan.steps,
                then: PlayerAction::Suspend { card },
            };
            self.offer(label, act, None);
        }
        for &card in &legal.foretellable {
            let label = format!("Foretell {} for {{2}} (exile face down)", table.named(card));
            self.offer(label, Act::Now(PlayerAction::Foretell { card }), None);
        }
        // The {2} still in the lands: tapped first, then foretold.
        for (card, plan) in reachable_foretell(view, legal) {
            let label = format!(
                "Foretell {} for {{2}} (exile face down) ({})",
                table.named(card),
                self.taps(&plan.steps)
            );
            let act = Act::Taps {
                steps: plan.steps,
                then: PlayerAction::Foretell { card },
            };
            self.offer(label, act, None);
        }
    }

    fn non_mana_abilities(&mut self, legal: &LegalActions) {
        let view = self.table.view;
        let standalone = crate::wake::standalone_mana_abilities(view, legal);
        let reached = reachable_abilities(view, legal);
        for &(source, index) in &legal.abilities {
            let is_standalone_mana = standalone.contains(&(source, Some(index)));
            if baylee_ai::only_makes_mana(view, source, index) && !is_standalone_mana {
                continue;
            }
            // When an untap ability has both a pool-paid activation and a
            // tap-paid loop activation (e.g. Basalt Monolith `{3}: Untap` with
            // 3{C} floating while untapped), emit the tap-paid option first so
            // repeated `activate #id:n` plans net mana without draining pool.
            for reach in reached
                .iter()
                .filter(|r| r.source == source && r.ability_index == index)
            {
                let label = format!(
                    "{} ({})",
                    self.ability_label(reach.source, reach.ability_index),
                    self.taps(&reach.plan.steps)
                );
                let act = Act::Taps {
                    steps: reach.plan.steps.clone(),
                    then: PlayerAction::ActivateAbility {
                        source: reach.source,
                        ability_index: reach.ability_index,
                    },
                };
                self.offer(label, act, reach.card);
            }
            // Paid from the pool: an untap of what stands untapped, or a
            // loop that no longer pays, is left out (`untap_worth_offering`).
            if !crate::wake::untap_worth_offering(view, legal, source, index, &[]) {
                continue;
            }
            let label = self.ability_label(source, index);
            let act = Act::Now(PlayerAction::ActivateAbility {
                source,
                ability_index: index,
            });
            let card = self.card_of(source);
            self.offer(label, act, card);
        }
        for (source, maybe_index) in standalone {
            if maybe_index.is_none() {
                let label = format!("Generate mana with {}", self.table.named(source));
                let act = Act::Now(PlayerAction::ActivateManaAbility { source });
                let card = self.card_of(source);
                self.offer(label, act, card);
            }
        }
        for reach in reached {
            if legal
                .abilities
                .contains(&(reach.source, reach.ability_index))
            {
                continue;
            }
            let label = format!(
                "{} ({})",
                self.ability_label(reach.source, reach.ability_index),
                self.taps(&reach.plan.steps)
            );
            let act = Act::Taps {
                steps: reach.plan.steps,
                then: PlayerAction::ActivateAbility {
                    source: reach.source,
                    ability_index: reach.ability_index,
                },
            };
            self.offer(label, act, reach.card);
        }
    }

    pub(super) fn granted_actions(&mut self, legal: &LegalActions) {
        use baylee_cards_dsl::SpecialActionCost;
        use baylee_engine::choice::GrantedActionKind;
        for offer in &legal.granted_actions {
            if let GrantedActionKind::ForcedTraitor { choice, counter } = offer.effect {
                let verb = if counter { "Counter" } else { "Destroy" };
                self.offer(
                    format!("{verb} {}. Your forced reveal grants one action. Passing priority forfeits it. Nobody can respond.", self.table.named(choice.object)),
                    Act::Now(PlayerAction::TakeGrantedAction { id: offer.id }),
                    None,
                );
                continue;
            }
            if let GrantedActionKind::RevealTraitor { choice, counter } = offer.effect {
                let effect = choice.map_or_else(String::new, |object| {
                    let verb = if counter { "counter" } else { "destroy" };
                    format!(" and {verb} {}", self.table.named(object.object))
                });
                self.offer(
                    format!("Reveal yourself as the Traitor{effect}. Nobody can respond."),
                    Act::Now(PlayerAction::TakeGrantedAction { id: offer.id }),
                    None,
                );
                continue;
            }
            let cost = match offer.cost {
                SpecialActionCost::Life(amount) => format!("pay {amount} life"),
                SpecialActionCost::Mana(mana) => format!("pay {mana}"),
            };
            let deadline = match offer.effect {
                GrantedActionKind::CancelDelayedLifeLoss { .. } => "Before your next draw step",
                GrantedActionKind::EndContinuousEffects { .. } => "Any time with priority",
                GrantedActionKind::RollPlanarDie => "This main phase",
                _ => "Until end of turn",
            };
            let effect = match offer.effect {
                GrantedActionKind::AddMana { color, amount } => {
                    format!("add {amount} {color:?} mana")
                }
                GrantedActionKind::CancelDelayedLifeLoss { amount } => {
                    format!("cancel this pending {amount} life loss")
                }
                GrantedActionKind::PreventNextDamage { target, amount } => {
                    let recipient = match target {
                        baylee_core::ids::TargetRef::Object(source) => {
                            self.table.named_target(source)
                        }
                        baylee_core::ids::TargetRef::Player(player) => self.table.player(player),
                    };
                    format!("prevent the next {amount} damage to {recipient}")
                }
                GrantedActionKind::EndContinuousEffects { target } => {
                    let subject = self.table.named_target(target);
                    format!("end effect on {subject}")
                }
                GrantedActionKind::RollPlanarDie => {
                    let SpecialActionCost::Mana(price) = offer.cost else {
                        continue;
                    };
                    let view = self.table.view;
                    let action = PlayerAction::TakeGrantedAction { id: offer.id };
                    let mut label = if price.cmc() == 0 {
                        "Roll the planar die for free".to_owned()
                    } else {
                        format!("Roll the planar die for {price}")
                    };
                    let plan = view
                        .seat(baylee_client_core::decision::resource_player(view))
                        .filter(|_| price.cmc() != 0)
                        .and_then(|seat| {
                            baylee_client_core::manaplan::plan_frozen(
                                &price,
                                &seat.mana_pool,
                                &baylee_ai::seat_mana_sources(view, legal),
                            )
                        })
                        .filter(|plan| !plan.steps.is_empty());
                    let act = if let Some(plan) = plan {
                        label = format!("{label} ({})", self.taps(&plan.steps));
                        Act::Taps {
                            steps: plan.steps,
                            then: action,
                        }
                    } else {
                        Act::Now(action)
                    };
                    label.push_str(". Four blanks, one chaos trigger, one planeswalk trigger. Your next roll this turn costs {1} more.");
                    self.offer(label, act, None);
                    continue;
                }
                GrantedActionKind::RevealTraitor { .. }
                | GrantedActionKind::ForcedTraitor { .. } => unreachable!("handled above"),
            };
            self.offer(
                format!("{deadline} — {cost}: {effect} (one use)"),
                Act::Now(PlayerAction::TakeGrantedAction { id: offer.id }),
                offer.ability.map(|a| a.card),
            );
        }
    }

    pub(super) fn priority(&mut self, legal: &LegalActions) {
        let table = self.table;
        let view = table.view;
        // A priority the seat is woken for because the mana it made this
        // step still floats (`wake::Verdict::Continue`) pays for nothing yet:
        // the pool's line says what floats, and a payment owed says itself.
        // "You are in the middle of paying for something" stood here, at
        // windows after the pump or the Egg had resolved (Carbon b1, b6).
        let intro = match table.controlled() {
            Some(p) => {
                let p = Table::player_id(p);
                format!("QUESTION: {p} has priority, and you decide for {p}.")
            }
            None => String::from("QUESTION: You have priority."),
        };
        self.line(intro);
        let pool = view.seat(table.decider()).map_or_default(|s| s.mana_pool);
        let owed = view.owed.filter(|_| view.awaiting == Some(view.seat));
        let casting = self.casting_card();
        if let Some(payment) = owed {
            match payment {
                ManaPayment::Fixed(cost) => {
                    let mut line = match (casting, table.controlled()) {
                        (Some(card), _) => self.cast_owed(card, &cost, legal),
                        (None, Some(p)) => format!(
                            "{} owes {cost}: a payment you agreed to for that player. Pay it, or \
                             pass and leave it unpaid (what it was for is lost).",
                            Table::player_id(p)
                        ),
                        (None, None) => format!(
                            "You owe {cost}: a payment you agreed to. Pay it, or pass and leave \
                             it unpaid (what it was for is lost)."
                        ),
                    };
                    if !pool.is_empty() {
                        line.push_str(&table.for_decider(
                            " Mana already in your pool is applied toward this payment when you pass.",
                        ));
                    }
                    self.line(line);
                }
                ManaPayment::AnyAmount { preventable_damage } => self.line(format!(
                    "You may generate mana to prevent up to {preventable_damage} damage. \
                     Pass to choose how much mana to pay, including zero."
                )),
                ManaPayment::Variable { min, max } => self.line(format!(
                    "You may generate mana. Pass to choose how much to pay ({min}–{max})."
                )),
            }
        } else if !pool.is_empty() {
            self.line(table.for_decider(priority_pool_note(&pool)));
        }
        if let Some(payment) = owed {
            match payment {
                ManaPayment::Fixed(cost) => self.pay_owed(cost, &pool, legal),
                ManaPayment::AnyAmount { .. } | ManaPayment::Variable { .. } => {
                    self.optional_payment_sources(legal);
                }
            }
        }
        self.granted_actions(legal);
        self.plays(legal);
        self.number_abilities();
        if owed.is_none() && legal.can_pass {
            self.tap_against_untapped_counts(legal);
        }
        if legal.can_pass {
            let label = match (owed, casting) {
                (Some(ManaPayment::AnyAmount { .. } | ManaPayment::Variable { .. }), _) => {
                    "Finish generating mana and choose the payment amount".into()
                }
                (Some(ManaPayment::Fixed(cost)), Some(card)) => {
                    self.cast_pass_label(card, &cost, &pool, legal)
                }
                _ => self.pass_label(owed.is_some()),
            };
            self.option("p", label, Act::Now(PlayerAction::PassPriority));
            self.options.last_mut().expect("just pushed").alias = Some("pass".into());
        }
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }

    /// Tapping the seat's untapped lands for mana it then loses, as one
    /// option, while a permanent counts the lands a player has untapped as
    /// a turn begins (Power Surge, `Amount::UntappedLandsAtTurnStart`). A
    /// mana ability may be activated at any priority (CR 605.3a), and a land
    /// tapped now is still tapped when the seat's next turn begins; the menu
    /// otherwise offers a tap only as part of something it pays for, so the
    /// play against Power Surge was missing (G001-C, codex attempt 184,
    /// q286). A land whose tap hurts or sets off a trigger (`priced`) is
    /// left out.
    pub(super) fn tap_against_untapped_counts(&mut self, legal: &LegalActions) {
        let view = self.table.view;
        let Some((counter, when)) = view
            .battlefield
            .iter()
            .find_map(|o| Some((o, counts_untapped_lands(o)?)))
        else {
            return;
        };
        let me = baylee_client_core::decision::resource_player(view);
        let steps: Vec<manaplan::Step> = baylee_ai::mana_sources(view, legal)
            .iter()
            .filter(|source| !source.priced && !source.colors.is_empty())
            .filter(|source| {
                view.object(source.id).is_some_and(|o| {
                    o.controller == me && o.types.contains(baylee_core::types::TypeSet::LAND)
                })
            })
            .map(|source| manaplan::Step {
                source: source.id,
                tap: source.tap,
                color: (!source.bundle && source.colors.len() > 1).then(|| source.colors[0]),
                second: None,
            })
            .collect();
        if steps.is_empty() {
            return;
        }
        let label = format!(
            "Tap {} untapped lands for mana and pass; the mana is lost, and {} counts the \
             lands a player controls untapped {when} ({})",
            self.table.whose(me),
            self.table.named(counter.id),
            self.taps(&steps)
        );
        let act = Act::Taps {
            steps,
            then: PlayerAction::PassPriority,
        };
        self.offer(label, act, None);
    }

    /// A variable payment has no fixed plan: every legal mana ability is usable.
    pub(super) fn optional_payment_sources(&mut self, legal: &LegalActions) {
        for &source in &legal.mana_abilities {
            self.offer(
                format!("Generate mana with {}", self.table.named(source)),
                Act::Now(PlayerAction::ActivateManaAbility { source }),
                self.card_of(source),
            );
        }
        for &(source, ability_index) in &legal.abilities {
            if baylee_ai::only_makes_mana(self.table.view, source, ability_index) {
                self.offer(
                    self.ability_label(source, ability_index),
                    Act::Now(PlayerAction::ActivateAbility {
                        source,
                        ability_index,
                    }),
                    self.card_of(source),
                );
            }
        }
    }

    /// The taps of a plan: "taps Forest #22, Mountain #23", and what a tap
    /// costs beyond the tap where it costs more: "Lazotep Quarry #34 for {R}
    /// (its cost: {T}, Sacrifice a creature)". The sacrifice was never said,
    /// so a model that took the option was asked for it as if out of nowhere
    /// (Carbon c2, 11.11.2026).
    pub(super) fn taps(&self, steps: &[manaplan::Step]) -> String {
        let named: Vec<String> = steps
            .iter()
            .map(|step| {
                let mut name = self.table.named(step.source);
                if let Some(color) = step.color {
                    let _ = write!(name, " for {{{}}}", words::color_letter(color));
                }
                if let Some(cost) = self.dear_tap(step) {
                    let _ = write!(name, " (its cost: {cost})");
                }
                name
            })
            .collect();
        format!("taps {}", named.join(", "))
    }

    /// The printed cost of a step's mana ability where it is more than the
    /// tap (a sacrifice, life, mana, a counter), as the card words it.
    fn dear_tap(&self, step: &manaplan::Step) -> Option<&'static str> {
        let manaplan::Tap::Ability(index) = step.tap else {
            return None;
        };
        let (AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. }) =
            ability_def(self.table, step.source, index)?
        else {
            return None;
        };
        if cost.mana.is_empty()
            && cost
                .parts
                .iter()
                .all(|part| *part == baylee_cards_dsl::CostPart::TapSelf)
        {
            return None;
        }
        let sentence = ability_sentence(self.table, step.source, index)?;
        let (cost, _) = sentence.split_once(':')?;
        Some(cost.trim())
    }

    /// What a price counted in mana symbols wants of the cards, and how many
    /// each of them has: the question itself states no sum.
    fn symbols_wanted(
        &self,
        player: PlayerId,
        prompt: baylee_engine::choice::ChoicePrompt,
        options: &[ObjectId],
    ) -> Option<String> {
        if prompt != baylee_engine::choice::ChoicePrompt::CostExile {
            return None;
        }
        let note = self.request.note.as_ref()?;
        let (color, least) = baylee_client_core::decision::symbols_wanted(note)?;
        let word = words::color_name(ManaColor::from_color(color));
        let each: Vec<String> = options
            .iter()
            .filter_map(|&id| {
                let card = self.table.view.object(id)?;
                let symbols = baylee_client_core::decision::symbols_in_cost(card, color);
                Some(format!("{} {symbols}", self.table.named(id)))
            })
            .collect();
        let before = match baylee_client_core::decision::symbols_given(
            self.table.view,
            player,
            options,
            color,
        ) {
            0 => String::new(),
            given => format!(
                " The cards you chose for it before have {given} of them, count and are not \
                 offered again."
            ),
        };
        Some(format!(
            "The cards exiled for this cost must have {least} or more {word} mana symbols among \
             their mana costs in all; more is allowed.{before} If the sum is still short, you are \
             asked for more. {word} symbols: {}.",
            each.join(", ")
        ))
    }

    /// Which of several questions a cost asks of one kind this one is, where
    /// it asks more than one: "the first of the 2 Islands Gush #12's cost
    /// returns, asked one at a time (the next is asked after this one)". The
    /// engine asks for each permanent of "return two Islands you control" on
    /// its own, and a question that said only "exactly 1" was read as Gush
    /// returning one Island (report 01a23835). The cost is the cast's, by
    /// the route the note names; which one this is, the board says
    /// (`baylee_ai::spend::cost_place`), and where it cannot, the line says
    /// how many there are and no more.
    ///
    /// A cast's alone: an activated ability's cost questions carry no note
    /// naming the ability (the engine's decision context has no source for
    /// them), so Clock of Omens' "Tap two untapped artifacts" still asks
    /// "exactly 1" twice without saying which.
    fn cost_place(
        &self,
        prompt: baylee_engine::choice::ChoicePrompt,
        options: &[ObjectId],
    ) -> Option<String> {
        use baylee_engine::choice::{CastModeKind, ChoicePrompt};
        let view = self.table.view;
        let note = self.request.note.as_ref();
        let spell = view
            .casting
            .or_else(|| note.and_then(|note| note.cost.and(note.source)))?;
        let way = note
            .and_then(|note| note.alternative_cost.or(note.cast_mode))
            .unwrap_or(CastModeKind::Normal);
        let parts = baylee_ai::spend::spell_cost_parts(view, spell, way)?;
        let place = baylee_ai::spend::cost_place(view, &parts, spell, prompt, options)?;
        let verb = match prompt {
            ChoicePrompt::CostReturn => "returns",
            ChoicePrompt::CostSacrifice => "sacrifices",
            ChoicePrompt::CostExile => "exiles",
            ChoicePrompt::CostTap => "taps",
            _ => return None,
        };
        let what = format!(
            "{} {}'s cost {verb}",
            describe_permanent_noun(place.filter, place.of),
            self.table.named(spell)
        );
        Some(match place.at {
            Some(1) => format!(
                "the first of the {what}, asked one at a time (the next is asked after this one)"
            ),
            Some(at) if at == place.of => format!(
                "the {} of the {what}, asked one at a time (the ones before it are already \
                 chosen, and are not offered again)",
                ordinal_word(at)
            ),
            Some(at) => format!(
                "the {} of the {what}, asked one at a time (the ones before it are already \
                 chosen; the next is asked after this one)",
                ordinal_word(at)
            ),
            None => format!("one of the {what}, asked one at a time"),
        })
    }

    pub(super) fn reach_label(&self, reach: &Reach) -> String {
        let table = self.table;
        let library_life = matches!(
            reach.way,
            Some(Way::Mode(CastModeKind::LibraryTopLife { .. }))
        );
        // Gwenom's replacement cost fixes X at zero; there is no later X
        // choice to announce. Other routes retain the ordinary X explanation.
        let x = !library_life
            && (self.way_x_cost(reach).is_some()
                || baylee_cards::by_index(reach.card.index)
                    .and_then(|def| def.faces.get(usize::from(reach.card.face)))
                    .is_some_and(|face| face.mana_cost.to_string().contains("{X}")));
        let display_cost = reach.plan.cost.with_more_generic(reach.delve);
        let mut label = match reach.from {
            _ if reach.way.is_some() => self.way_label(reach),
            ReachFrom::Hand if reach.face_down => format!(
                "Cast {} face down with {} for {}",
                table.named(reach.object),
                crate::wake::face_down_keyword(reach.card).unwrap_or("disguise"),
                display_cost
            ),
            ReachFrom::Hand => format!("Cast {} {}", table.named(reach.object), display_cost),
            ReachFrom::CommandZone => format!(
                "Cast {} commander {} from the command zone for {} (tax included)",
                table.whose(table.decider()),
                table.named(reach.object),
                display_cost
            ),
            ReachFrom::Graveyard => format!(
                "Cast {} from a graveyard for {}",
                table.named(reach.object),
                display_cost
            ),
            ReachFrom::Exile => format!(
                "Cast {} from exile for {}",
                table.named(reach.object),
                display_cost
            ),
            ReachFrom::LibraryTop => format!(
                "Cast {} from the top of your library",
                table.named(reach.object)
            ),
            ReachFrom::OutsideGame => format!(
                "Cast {} from outside the game for {}",
                table.named(reach.object),
                display_cost
            ),
        };
        if !reach.plan.steps.is_empty() || reach.delve > 0 || x {
            let mut notes = Vec::new();
            if !reach.plan.steps.is_empty() || (reach.delve == 0 && x) {
                notes.push(self.taps(&reach.plan.steps));
            }
            if reach.delve > 0 {
                notes.push(format!(
                    "plans {} mana + exiling {} from {} graveyard with delve",
                    reach.plan.cost,
                    words::count(usize::try_from(reach.delve).unwrap_or(usize::MAX), "card"),
                    table.whose(table.decider())
                ));
            }
            if x {
                notes.push("X is 0 in this count, and you choose X when you cast it".into());
            }
            let _ = write!(label, " ({})", notes.join("; "));
        }
        label
    }

    /// The whole cost of a reach's way where it has an X the cast will ask
    /// for (CR 107.3, 601.2b): a foretold Starnheim Unleashed's `{X}{X}{W}`,
    /// which the reach is planned at with X = 0 and its printed `{2}{W}{W}`
    /// does not show. Read off the engine's list of ways
    /// (`LegalActions::cast_ways`). The option read "with foretell for
    /// {0}{W}" and never said that X is chosen in the cast.
    fn way_x_cost(&self, reach: &Reach) -> Option<ManaCost> {
        let Some(Way::Mode(kind)) = reach.way else {
            return None;
        };
        let Pending::Priority { legal, .. } = &self.request.pending else {
            return None;
        };
        legal
            .cast_ways
            .iter()
            .find(|(id, desc)| *id == reach.object && desc.kind == kind)
            .map(|(_, desc)| desc.cost)
            .filter(ManaCost::has_variable)
    }

    /// A reach at a price of its own, which the label names whole, with the
    /// way it is cast in the mode question's own words.
    /// For a delve spell already in `legal.castable`, returns `(total_cost,
    /// min_delve)` when the current floating pool alone cannot pay `total_cost`
    /// without exiling graveyard cards for delve (CR 702.66a).
    fn castable_delve_note(&self, card: ObjectId, legal: &LegalActions) -> Option<(ManaCost, u32)> {
        let view = self.table.view;
        let me = baylee_client_core::decision::resource_player(view);
        let identity = baylee_client_core::decision::known_cards(view)
            .find(|c| c.id == card)
            .map(|c| c.card)
            .or_else(|| view.object(card).and_then(|o| o.card))?;
        let face = baylee_cards::by_index(identity.index)?
            .faces
            .get(usize::from(identity.face))?;
        if !face.delve {
            return None;
        }
        let in_gy = view.graveyards.iter().flatten().find(|o| o.id == card);
        let (mut base, mode) = if let Some(fb) = in_gy.and_then(|o| o.flashback) {
            (fb, CastModeKind::Flashback)
        } else {
            (face.mana_cost, CastModeKind::Normal)
        };
        let in_command = view
            .command
            .get(usize::from(me.get()))
            .is_some_and(|zone| zone.iter().any(|o| o.id == card));
        if in_command
            && let Some(casts) = view
                .seat(me)
                .and_then(|seat| seat.commanders.iter().find(|c| c.object == card))
                .map(|c| c.casts)
        {
            base = base.with_more_generic(casts.saturating_mul(2));
        }
        let total = baylee_ai::spell_price(view, card, Some(identity), legal, mode, base.with_x(0));
        let raw_pool = view.seat(me)?.mana_pool;
        let pool = baylee_ai::spend::pool_for(
            &raw_pool,
            legal,
            baylee_engine::choice::Spend::cast(card, mode),
        );
        if manaplan::plan(&total, &pool, &[]).is_some() {
            return None;
        }
        let min_delve = (1..=total.generic_total())
            .find(|&d| manaplan::plan(&total.with_less_generic(d), &pool, &[]).is_some())?;
        Some((total, min_delve))
    }

    fn delve_prompt(&self) -> String {
        let spell_cost = self.request.note.as_ref().and_then(|n| n.cost).or_else(|| {
            self.table
                .view
                .stack
                .last()
                .and_then(|o| o.card)
                .and_then(|c| {
                    baylee_cards::by_index(c.index)?
                        .faces
                        .get(usize::from(c.face))
                        .map(|f| f.mana_cost)
                })
        });
        // The fewest cards the mana the seat has now leaves room for:
        // Dig Through Time's lands were tapped for {3}{U}{U}, and choosing
        // none left {6}{U}{U} against five floating, so the cast was taken
        // back (report 01a23104).
        let at_least = spell_cost.and_then(|cost| {
            let view = self.table.view;
            let pool = view
                .seat(baylee_client_core::decision::resource_player(view))?
                .mana_pool;
            let sources = baylee_ai::mana_sources_in_view(view);
            (0..=cost.generic_total())
                .find(|&d| manaplan::plan(&cost.with_less_generic(d), &pool, &sources).is_some())
                .filter(|&d| d > 0)
        });
        let raw = match (spell_cost, at_least) {
            (Some(cost), Some(least)) => format!(
                "Choose cards to exile from your graveyard for delve (spell cost {cost}; each exiled card pays {{1}} of the generic cost; exile at least {least}: with fewer, your pool and untapped mana sources cannot pay the rest and the cast is cancelled)"
            ),
            (Some(cost), None) => format!(
                "Choose cards to exile from your graveyard for delve (spell cost {cost}; each exiled card pays {{1}} of the generic cost; if your pool and untapped mana sources cannot pay the remaining cost, the cast is cancelled)"
            ),
            (None, _) => "Choose cards to exile from your graveyard for delve (each exiled card pays {1} of the spell's generic cost; if your pool and untapped mana sources cannot pay the remaining cost, the cast is cancelled)"
                .to_string(),
        };
        self.table.for_decider(&raw)
    }

    fn way_label(&self, reach: &Reach) -> String {
        let named = self.table.named(reach.object);
        let cost = self
            .way_x_cost(reach)
            .unwrap_or_else(|| reach.plan.cost.with_more_generic(reach.delve));
        match reach.way {
            Some(Way::Kicker) => format!("Cast {named} with its kicker for {cost}"),
            Some(Way::KickerMask(mask)) => {
                let parts: Vec<String> = baylee_cards::by_index(reach.card.index)
                    .and_then(|def| def.faces.get(usize::from(reach.card.face)))
                    .map_or_default(|face| {
                        face.additional_costs
                            .iter()
                            .enumerate()
                            .filter(|(idx, _)| *idx < 8 && (mask & (1_u8 << idx)) != 0)
                            .map(|(_, extra)| extra.mana.to_string())
                            .collect()
                    });
                if parts.len() > 1 {
                    format!(
                        "Cast {named} with kickers {} for {cost}",
                        parts.join(" and ")
                    )
                } else if let Some(single) = parts.first() {
                    format!("Cast {named} with kicker {single} for {cost}")
                } else {
                    format!("Cast {named} with its kicker for {cost}")
                }
            }
            Some(Way::Buyback) => {
                format!("Cast {named} with its buyback for {cost}, and have the spell back")
            }
            Some(Way::Multikicked(1)) => format!("Cast {named} kicked once for {cost}"),
            Some(Way::Multikicked(times)) => {
                format!("Cast {named} kicked up to {times} times for {cost}")
            }
            Some(Way::Replicated(1)) => format!("Cast {named} replicated once for {cost}"),
            Some(Way::Replicated(times)) => {
                format!("Cast {named} replicated up to {times} times for {cost}")
            }
            Some(Way::Mode(kind)) => {
                let option = CastModeDesc {
                    index: 0,
                    kind,
                    cost,
                };
                let words = cast_mode_label(Some(reach.card), &option);
                words.strip_prefix("Cast it ").map_or_else(
                    || format!("Cast {named}: {words}"),
                    |rest| format!("Cast {named} {rest}"),
                )
            }
            None => format!("Cast {named} {cost}"),
        }
    }

    /// A hand card's "Suspend N—[cost]" as its card prints it (CR 702.62a):
    /// the time counters and the cost. `None` for a card the seat cannot
    /// name or one without suspend.
    pub(super) fn suspend_terms(&self, card: ObjectId) -> Option<(u8, ManaCost)> {
        let identity = baylee_client_core::decision::known_cards(self.table.view)
            .find(|c| c.id == card)?
            .card;
        baylee_cards::by_index(identity.index)?
            .abilities_for_face(usize::from(identity.face))
            .iter()
            .find_map(|ability| match ability {
                AbilityDef::Suspend { counters, cost } => Some((*counters, *cost)),
                _ => None,
            })
    }

    /// Where a castable card is cast from, when not from the hand of the
    /// player decided for.
    pub(super) fn from(&self, card: ObjectId) -> String {
        let view = self.table.view;
        if baylee_client_core::decision::hand(view)
            .iter()
            .any(|c| c.id == card)
        {
            return String::new();
        }
        if view.graveyards.iter().flatten().any(|o| o.id == card) {
            let flashback = view
                .object(card)
                .and_then(|o| {
                    o.flashback
                        .map(|cost| format!(", {}", board::flashback_note(o.card, cost)))
                })
                .unwrap_or_default();
            return format!(" from a graveyard{flashback}");
        }
        if view.exile.iter().flatten().any(|o| o.id == card) {
            return " from exile".into();
        }
        if view.command.iter().flatten().any(|o| o.id == card) {
            return " from the command zone".into();
        }
        // What it may cast of the cards shown to it (The Holodeck).
        if view.looking_at.iter().any(|o| o.id == card) {
            return " from outside the game".into();
        }
        String::new()
    }

    /// The card behind an object the seat may cast or activate.
    pub(super) fn card_of(&self, id: ObjectId) -> Option<CardIndex> {
        let view = self.table.view;
        view.object(id)
            .and_then(|o| o.card)
            .or_else(|| {
                baylee_client_core::decision::known_cards(view)
                    .find(|c| c.id == id)
                    .map(|c| c.card)
            })
            .map(|c| c.index)
    }

    pub(super) fn ability_label(&self, source: ObjectId, index: u32) -> String {
        use baylee_engine::choice::{
            PLOT_CARD, PREPARED_CAST, TURN_FACE_UP, door_to_unlock, granted_slot,
        };
        if index == baylee_engine::choice::DEPLOY_CREATURE {
            return "Deploy — tap to give this creature to a target teammate".into();
        }
        let table = self.table;
        let named = table.named(source);
        if let Some(slot) = granted_slot(index) {
            if let Some(sentence) = ability_sentence(table, source, index) {
                return format!("Activate {named}: \"{sentence}\"");
            }
            let makes_mana = table
                .view
                .object(source)
                .and_then(|o| o.grant(slot))
                .is_some_and(|grant| grant.mana_ability);
            let what = if makes_mana {
                "a mana ability"
            } else {
                "an ability"
            };
            return match granting_sentence(table, source, index) {
                Some(granting) => {
                    format!("Activate {named}: {what} it was granted by \"{granting}\"")
                }
                None => format!("Activate {named}: {what} it was granted"),
            };
        }
        if index == PREPARED_CAST {
            return format!("Cast the spell {named} prepared");
        }
        if index == TURN_FACE_UP {
            return format!("Turn {named} face up");
        }
        if index == PLOT_CARD {
            return format!("Plot {named} from your hand");
        }
        if let Some(half) = door_to_unlock(index) {
            let side = if half == 0 { "left" } else { "right" };
            return format!("Unlock the {side} door of {named}");
        }
        let place = board::hand_owner(table, source).map_or_else(String::new, |owner| {
            format!(" (from {} hand)", table.whose(owner))
        });
        let mana = ability_def(table, source, index).is_some_and(|def| {
            matches!(
                def,
                AbilityDef::Activated {
                    mana_ability: true,
                    ..
                } | AbilityDef::ActivatedConditional {
                    mana_ability: true,
                    ..
                } | AbilityDef::ModalActivated {
                    mana_ability: true,
                    ..
                }
            )
        });
        if let Some(sentence) = ability_sentence(table, source, index) {
            // A plan of Argon's passed after one, as after an ability on the
            // stack, and the mana emptied with the step (CR 605.3b, CR 500.5).
            let at_once = if mana {
                " (a mana ability: the mana is there at once, no pass needed)"
            } else {
                ""
            };
            return format!("Activate {named}{place}: \"{sentence}\"{at_once}");
        }
        let what = if mana {
            "its mana ability"
        } else {
            "its ability"
        };
        format!("Activate {named}{place}: {what}")
    }

    /// The payment window of a cast (`PlayerView::casting`): the spell, its
    /// X where the price says it, what is owed, and what passing does. The
    /// card is not on the stack yet and nothing in the window named it, and
    /// "pass and leave it unpaid (what it was for is lost)" read as a payment
    /// forfeited, where the engine reverses the cast (CR 601.2h, 734.1): the
    /// card stays where it was, and what the window tapped for it untaps
    /// (`Engine::give_back_window`, which gives back nothing when a mana
    /// ability did more than tap). Carbon d1 game-0008 q164, d2 game-0007
    /// q114.
    fn cast_owed(&self, card: ObjectId, cost: &ManaCost, legal: &LegalActions) -> String {
        let table = self.table;
        let spell = self.cast_named(card, cost, legal);
        let subject = match table.controlled() {
            Some(p) => format!("{} is casting {spell} and owes", Table::player_id(p)),
            None => format!("You are casting {spell} and owe"),
        };
        let stays = if baylee_client_core::decision::hand(table.view)
            .iter()
            .any(|c| c.id == card)
        {
            format!("in {} hand", table.whose(table.decider()))
        } else {
            "where it was".into()
        };
        format!(
            "{subject} {cost} for it: make the mana and pass, and it is cast. Passing without all \
             of it cancels the cast (CR 601.2h, 734.1): the card stays {stays}, and what you \
             tapped for it in this window untaps (unless a mana ability did more than tap)."
        )
    }

    /// The pass of a cast's payment window, as what it does: casts the spell
    /// when the pool pays it (the restricted mana the engine names for the
    /// window counted), else cancels the cast.
    fn cast_pass_label(
        &self,
        card: ObjectId,
        cost: &ManaCost,
        pool: &baylee_view::ManaPoolView,
        legal: &LegalActions,
    ) -> String {
        let spell = self.cast_named(card, cost, legal);
        let pool = baylee_ai::spend::pool_for(pool, legal, baylee_engine::choice::Spend::Owed);
        if manaplan::plan(cost, &pool, &[]).is_some() {
            format!("Pass priority: the mana in your pool pays {cost}, and {spell} is cast")
        } else {
            format!(
                "Pass priority without the rest of {cost}: cancel the cast of {spell}; what you \
                 tapped for it here untaps"
            )
        }
    }

    /// The spell a payment window is for, with its X: "Sphinx's Revelation
    /// #50 (X is 2)".
    fn cast_named(&self, card: ObjectId, cost: &ManaCost, legal: &LegalActions) -> String {
        let named = self.table.named(card);
        match self.window_x(card, cost, legal) {
            Some(x) => format!("{named} (X is {x})"),
            None => named,
        }
    }

    /// The X a cast's payment window is for. The view carries no X while
    /// the card waits for its mana (it is not on the stack yet), so it is
    /// read back from the price: the X at which the card's printed cost,
    /// priced as every planner prices it (`baylee_ai::spell_price`), is what
    /// is owed. `None` where no X, or more than the plain cast, explains the
    /// price (a kicker, an alternative cost): then no X is said.
    fn casting_card(&self) -> Option<ObjectId> {
        self.table.view.casting.or_else(|| {
            let note = self.request.note.as_ref()?;
            note.cost.and(note.source)
        })
    }

    fn window_x(&self, card: ObjectId, cost: &ManaCost, legal: &LegalActions) -> Option<u32> {
        if let Some(note) = self.request.note.as_ref()
            && note.source == Some(card)
            && note.cost.as_ref().is_some_and(ManaCost::has_variable)
        {
            return Some(note.x);
        }
        let view = self.table.view;
        let identity = baylee_client_core::decision::known_cards(view)
            .find(|c| c.id == card)?
            .card;
        let printed = baylee_cards::by_index(identity.index)?
            .faces
            .get(usize::from(identity.face))?
            .mana_cost;
        if !printed.has_variable() {
            return None;
        }
        (0..=cost.cmc()).find(|&x| {
            baylee_ai::spell_price(
                view,
                card,
                Some(identity),
                legal,
                baylee_engine::choice::CastModeKind::Normal,
                printed.with_x(x),
            ) == *cost
        })
    }

    pub(super) fn pass_label(&self, owed: bool) -> String {
        let table = self.table;
        let view = table.view;
        if owed {
            return "Pass priority without paying the rest".into();
        }
        if let Some(top) = view.top_of_stack() {
            return format!(
                "Pass priority (if every other player passes too, {} resolves)",
                board::stack_line(table, top)
                    .split(" · ")
                    .next()
                    .unwrap_or_default()
            );
        }
        // "Mine" is the turn of the player decided for: a controlled
        // player's own turn is told as that player's.
        if view.two_headed_giant() {
            return "Pass priority (the team passes when both teammates pass in succession)".into();
        }
        let mine = view.is_active(table.decider());
        let next = match (view.phase, view.step) {
            (baylee_view::Phase::FirstMain, _) if mine => {
                "moves on to combat, where you declare attackers"
            }
            (baylee_view::Phase::SecondMain, _) if mine => "moves on to your end step",
            (_, baylee_view::Step::End) if mine => "your turn ends",
            (_, baylee_view::Step::Cleanup) => "the turn ends",
            _ if mine => "your turn goes on",
            _ => "the game goes on",
        };
        let next = match table.controlled().map(Table::player_id) {
            Some(p) if next.contains("declare attackers") => {
                format!("moves on to combat, where you declare {p}'s attackers")
            }
            _ => table.for_decider(next),
        };
        format!("Pass priority ({next})")
    }

    pub(super) fn mulligan(&mut self, taken: u8, free: bool, can_take: bool) {
        let mut intro = format!(
            "QUESTION: Keep this opening hand, or take a mulligan? You have taken {}",
            words::count(usize::from(taken), "mulligan")
        );
        let known_free = if taken == 0 && !free {
            Some(0)
        } else {
            self.free_mulligans
        };
        if free {
            let standard_free = taken == 0
                && (self.table.context.seats > 2
                    || self.table.context.format == baylee_core::preset::FormatId::Commander);
            if standard_free {
                intro.push_str("; the next one is free");
            } else {
                intro.push_str("; the next one is free by this table's house rule");
            }
            if can_take {
                intro.push_str(
                    ". Keeping now or after the free mulligan puts no cards on the bottom of \
                     your library (CR 103.5).",
                );
            } else {
                intro.push_str(
                    ". Keeping now puts no cards on the bottom of your library (CR 103.5).",
                );
            }
        } else if let Some(free_count) = known_free {
            use std::fmt::Write as _;
            if free_count == 0 {
                intro.push_str("; no mulligans are free at this table");
            } else {
                let _ = write!(
                    intro,
                    "; {} {} free at this table",
                    words::count(usize::from(free_count), "mulligan"),
                    if free_count == 1 { "was" } else { "were" }
                );
            }
            let keep_bottom = usize::from(taken.saturating_sub(free_count));
            let next_bottom = keep_bottom + 1;
            let keep_phrase = if keep_bottom == 0 {
                "no cards".to_string()
            } else {
                words::count(keep_bottom, "card")
            };
            if can_take {
                let _ = write!(
                    intro,
                    ". Keeping now puts {keep_phrase} on the bottom of your library; if you \
                     take {}, keeping the next hand will put {} on the bottom (CR 103.5).",
                    if taken == 0 { "one" } else { "another" },
                    words::count(next_bottom, "card"),
                );
            } else {
                let _ = write!(
                    intro,
                    ". Keeping now puts {keep_phrase} on the bottom of your library (CR 103.5)."
                );
            }
        } else {
            intro.push_str(
                ". When you keep, you put one card on the bottom of your library for each \
                 mulligan that was not free (CR 103.5).",
            );
        }
        self.line(intro);
        self.option(
            "keep",
            "Keep this hand",
            Act::Now(PlayerAction::MulliganKeep),
        );
        if can_take {
            self.option(
                "mulligan",
                "Shuffle this hand away and draw a new one",
                Act::Now(PlayerAction::MulliganTake),
            );
        }
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }

    /// A choice of `count` cards from the hand of the player decided for.
    pub(super) fn hand_objects(&mut self, count: usize) {
        let table = self.table;
        let cards = baylee_client_core::decision::hand(table.view);
        let hand: Vec<ObjectId> = cards.iter().map(|c| c.id).collect();
        self.line(format!(
            "Choose from {} hand:",
            table.whose(table.decider())
        ));
        let lines: Vec<(ObjectId, String)> = cards
            .iter()
            .map(|card| (card.id, board::hand_line(table, card, table.decider())))
            .collect();
        for (id, line) in lines {
            self.object_line(id, &line);
        }
        self.ask = Ask::Objects {
            from: hand,
            min: count,
            max: count,
            exactly_or_none: None,
        };
        self.answer_ids(count, count);
    }

    pub(super) fn objects(&mut self, options: &[ObjectId], min: usize, max: usize) {
        self.objects_weighted(options, min, max, None);
    }

    pub(super) fn objects_weighted(
        &mut self,
        options: &[ObjectId],
        min: usize,
        max: usize,
        total: Option<&CardTotal>,
    ) {
        self.line("Choose from:");
        for (i, &id) in options.iter().enumerate() {
            let mut line = self.describe(id);
            if let Some(weight) = total.and_then(|t| t.weights.get(i)) {
                let _ = write!(
                    line,
                    " [{} {weight}]",
                    words::measure(total.map_or(baylee_engine::choice::Measure::Power, |t| t.of,))
                );
            }
            self.object_line(id, &line);
        }
        self.ask = Ask::Objects {
            from: options.to_vec(),
            min,
            max,
            exactly_or_none: None,
        };
        self.answer_ids(min, max);
    }

    pub(super) fn card_total(&mut self, total: &CardTotal) {
        let of = words::measure(total.of);
        match (total.at_least, total.at_most) {
            (Some(least), Some(most)) => self.line(format!(
                "The chosen cards' total {of} must be from {least} to {most}."
            )),
            (Some(least), None) => {
                self.line(format!(
                    "The chosen cards' total {of} must be {least} or more."
                ));
            }
            (None, Some(most)) => {
                self.line(format!(
                    "The chosen cards' total {of} must be {most} or less."
                ));
            }
            (None, None) => {}
        }
    }

    /// One object as a choice line: the board's line for a permanent, the
    /// stack's for a spell, else its name and where it is.
    pub(super) fn describe(&self, id: ObjectId) -> String {
        let table = self.table;
        let view = table.view;
        if let Some(object) = view.battlefield.iter().find(|o| o.id == id) {
            return format!(
                "{} ({})",
                board::permanent(table, object),
                if object.controller == view.seat {
                    "yours".to_string()
                } else {
                    table.whose(object.controller)
                }
            );
        }
        if let Some(object) = view.stack.iter().find(|o| o.id == id) {
            return board::stack_line(table, object);
        }
        if let Some(owner) = board::hand_owner(table, id)
            && let Some(card) = baylee_client_core::decision::known_cards(view).find(|c| c.id == id)
        {
            return format!(
                "{} (in {} hand)",
                board::hand_line(table, card, owner),
                table.whose(owner)
            );
        }
        match view.object(id) {
            Some(object) => format!(
                "{} {} ({})",
                tag(id),
                plain(object),
                board::zone(table, id, self.shown_from(object.owner))
            ),
            None => format!("{} a card you cannot see", tag(id)),
        }
    }

    /// Where a card this question shows the seat out of a hidden zone is,
    /// when the question says: the library a search or a look goes through
    /// (CR 701.23a), the hand it looks at, each the card's owner's
    /// (CR 400.3), or outside the game for a wish. A search's candidates
    /// read "(somewhere you cannot see)" before (hc-expert-a, game-0023,
    /// question 90).
    fn shown_from(&self, owner: PlayerId) -> Option<String> {
        let Pending::ChooseCards { prompt, .. } = &self.request.pending else {
            return None;
        };
        let whose = || self.table.whose(owner);
        match prompt {
            baylee_engine::choice::ChoicePrompt::SearchLibrary
            | baylee_engine::choice::ChoicePrompt::SearchLibraryOrGraveyard
            | baylee_engine::choice::ChoicePrompt::SearchLibraryTappedAndHand
            | baylee_engine::choice::ChoicePrompt::LookAtLibrary => {
                Some(format!("in {} library", whose()))
            }
            baylee_engine::choice::ChoicePrompt::LookAtHand => Some(format!("in {} hand", whose())),
            baylee_engine::choice::ChoicePrompt::Wish => Some("outside the game".into()),
            _ => None,
        }
    }

    pub(super) fn player_label(&self, p: PlayerId) -> String {
        let table = self.table;
        let life = table
            .view
            .seat(p)
            .map_or_else(String::new, |s| format!(", {} life", s.life));
        // The player decided for may be chosen, attacked or targeted like
        // any other, its own face included (CR 724.5).
        let deciding = if table.controlled() == Some(p) {
            " (you decide for this player)"
        } else {
            ""
        };
        if p == table.me() {
            format!("you{life}")
        } else if table.ally(p) {
            format!("your teammate{deciding}{life}")
        } else {
            format!("opponent{deciding}{life}")
        }
    }

    /// The targets of the group being asked for that are named already, where
    /// they stand in a relation and are named one at a time ("two target
    /// creatures controlled by different players").
    fn already_named(&mut self) {
        let named: Vec<String> = self
            .request
            .note
            .iter()
            .filter(|note| !note.second_instance)
            .flat_map(|note| &note.first_targets)
            .map(|&id| self.describe(id))
            .collect();
        if !named.is_empty() {
            self.line(format!(
                "These targets are named one at a time. Named so far: {}.",
                named.join("; ")
            ));
        }
    }

    pub(super) fn targets(
        &mut self,
        options: &[ObjectId],
        players: &[PlayerId],
        min: usize,
        max: usize,
        reason: &TargetPrompt,
        asked: Option<PlayerId>,
    ) {
        let table = self.table;
        let view = table.view;
        let source = view.targeting.as_ref();
        let what = source.map_or_else(
            || "the spell or ability".to_string(),
            |t| {
                format!(
                    "{} {}",
                    super::super::object_name(&t.source),
                    tag(t.source.id)
                )
            },
        );
        match reason {
            TargetPrompt::Retarget { current, index, of } => {
                let current = match current {
                    baylee_engine::choice::TargetRef::Object(source) => table.named_target(*source),
                    baylee_engine::choice::TargetRef::Player(id) => table.player(*id),
                };
                let keep = if min == 0 { " Choose no targets to keep this target." } else { "" };
                self.line(format!("QUESTION: Target {} of {of} for {what} is {current}. Choose a new target.{keep}", u64::from(*index) + 1));
            },
            TargetPrompt::CopyOf if let Some(offer) = self.token_offer() => {
                self.line(format!("QUESTION: {offer}"));
            }
            TargetPrompt::CopyOf => self.line(format!(
                "QUESTION: Choose what {what} enters as a copy of (a choice, not a target), or none."
            )),
            // Convoke, improvise and a paid waterbend all ask this, and the
            // question does not say which (improvise may come from another
            // card's effect), so it names none of them, as the client's
            // `TapToHelpPay` does, and says what each lets a tap pay
            // (CR 702.51a, 702.126a, 701.67a-b). The options are what may tap.
            TargetPrompt::Convoke => self.line(format!(
                "QUESTION: Tap permanents to help pay for {what}; each one pays for one mana \
                 (convoke: a creature pays {{1}} or one mana of its colour; improvise: an \
                 artifact pays {{1}}; waterbend: an artifact or creature pays {{1}} of the \
                 waterbend cost only)."
            )),
            TargetPrompt::DistinctManaValues(_) => self.line(format!("QUESTION: Choose targets with different mana values for {what}.")),
            TargetPrompt::Targets => {
                let mut line = format!("QUESTION: Choose targets for {what}");
                if source.is_some_and(|t| t.second) {
                    line.push_str(" (the second group of targets)");
                }
                match source.and_then(targeting_sentence) {
                    Some(sentence) => {
                        let _ = write!(line, ": \"{sentence}\"");
                        if baylee_cards::oracle::limits_target_total(&sentence) {
                            line.push_str(
                                " Targets are asked for one at a time: only what still fits \
                                 the total is offered, and choosing none ends the group.",
                            );
                        }
                    }
                    None => line.push('.'),
                }
                if min > 0
                    && source.is_some_and(baylee_client_core::targeting::decided_as_it_resolves)
                {
                    line.push_str(
                        " Targets are named now whether you want it or not; the \"may\" is \
                         asked as it resolves, and you can say no then.",
                    );
                }
                self.line(line);
                if let Some(player) = asked {
                    self.line(format!(
                        "It asks once for each player it speaks of. This is the question \
                         about {}: only their objects are choices now.",
                        table.player(player)
                    ));
                }
                self.already_named();
            }
        }
        if let Some(t) = source.filter(|t| t.batch_count > 1) {
            self.line(format!(
                "{} copies of this trigger are waiting; this answers the first.",
                t.batch_count
            ));
        }
        self.line(format!(
            "Choose {} (objects by #id, players by P-id):",
            how_many(min, max)
        ));
        for &id in options {
            let line = self.describe(id);
            self.object_line(id, &line);
        }
        for &p in players {
            self.player_line(p);
        }
        self.ask = Ask::Targets {
            objects: options.to_vec(),
            players: players.to_vec(),
            min,
            max,
        };
        self.answer_ids(min, max);
    }

    pub(super) fn subtype(&mut self, options: &[SubtypeId]) {
        let names: Vec<&str> = options
            .iter()
            .filter_map(|&s| baylee_core::generated::subtypes::name(s))
            .collect();
        if names.len() <= 40 {
            self.line(format!("QUESTION: Choose a type: {}.", names.join(", ")));
        } else {
            let mine = own_subtypes(self.table, options);
            let mut line = format!(
                "QUESTION: Choose a type, by name: any of {} types is allowed.",
                names.len()
            );
            if !mine.is_empty() {
                let _ = write!(line, " Types among your cards: {}.", mine.join(", "));
            }
            self.line(line);
        }
        self.ask = Ask::Subtype {
            options: options.to_vec(),
        };
        self.answer("name=\"<the type>\"");
    }

    pub(super) fn color(&mut self, options: &[ManaColor]) {
        let intro = if self.request.continuing {
            "QUESTION: Choose the color of the mana you are making."
        } else {
            "QUESTION: Choose a color."
        };
        self.line(intro);
        for &color in options {
            self.option(
                words::color_letter(color),
                words::color_name(color),
                Act::Now(PlayerAction::ChooseColor(color)),
            );
            self.options.last_mut().expect("just pushed").alias =
                Some(words::color_name(color).into());
        }
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }

    /// An offer of other tokens than those about to be created, asked as a
    /// yes or no or as the permanent to copy, in the client's words: which
    /// permanent makes it and every token of a yes and of a no. The plain
    /// question says none of that.
    fn token_offer(&self) -> Option<String> {
        let note = self.request.note.as_ref()?;
        let line = baylee_client_core::interaction::token_offer_line(
            &self.request.pending,
            note.tokens_instead.as_ref()?,
            baylee_client_core::Lang::En,
            TokensInsteadNote::MAX_KINDS,
            &offered_token_name,
        )?;
        Some(match note.source {
            Some(source) => format!("{} offers: {line}", self.table.named(source)),
            None => line,
        })
    }

    /// [`Self::token_offer`] with what each answer creates.
    fn token_offer_answers(&self) -> Option<(String, String, String)> {
        let question = self.token_offer()?;
        let offer = self.request.note.as_ref()?.tokens_instead.as_ref()?;
        let (accepted, declined) = baylee_client_core::interaction::token_offer_words(
            offer,
            baylee_client_core::Lang::En,
            TokensInsteadNote::MAX_KINDS,
            &offered_token_name,
        )?;
        Some((
            question,
            format!("create {accepted}"),
            format!("create {declined}"),
        ))
    }

    pub(super) fn yes_no(&mut self, prompt: &YesNoPrompt, source: Option<AbilityRef>) {
        let table = self.table;
        let about = source.and_then(ability_ref_sentence);
        let (question, yes, no) = self
            .token_offer_answers()
            .unwrap_or_else(|| yes_no_words(table, prompt, source));
        self.line(format!("QUESTION: {question}"));
        let kicker = matches!(
            prompt,
            YesNoPrompt::Kicker
                | YesNoPrompt::Bargain
                | YesNoPrompt::Offspring { .. }
                | YesNoPrompt::Casualty { .. }
                | YesNoPrompt::Conspire
                | YesNoPrompt::Gift { .. }
                | YesNoPrompt::KickerOption { .. }
                | YesNoPrompt::Buyback { .. }
        );
        if let Some(about) = about {
            self.line(format!("The ability asking: \"{about}\""));
        } else if (kicker || matches!(prompt, YesNoPrompt::ChooseFirstCostBranch { .. }))
            && let Some((name, sentence)) = source.and_then(additional_cost)
        {
            self.line(format!("The spell: {name}: \"{sentence}\""));
        } else if matches!(
            prompt,
            YesNoPrompt::OpeningHandBattlefield | YesNoPrompt::OpeningHandReveal
        ) && let Some(s) = source
            && let Some(def) = baylee_cards::by_index(s.card)
            && let Some(text) = baylee_cards::oracle::face(s.card, 0)
        {
            let compact = text.replace('\n', " ");
            self.line(format!("The card: {}: \"{compact}\"", def.name()));
        }
        if kicker {
            // Said here because the table does not say it later: a cast
            // it cannot finish is taken back without a word, and the
            // same question comes again.
            self.line(
                "Say yes only if you can pay the whole cost with it now: a cast whose cost \
                 cannot be paid is taken back, and you get priority again (CR 601.2h, 734.1, \
                 734.2).",
            );
            let spell_cost = self.request.note.as_ref().and_then(|note| {
                note.cost.or_else(|| {
                    let (card, face) = note.printed?;
                    baylee_cards::by_index(card)?
                        .faces
                        .get(usize::from(face))
                        .map(|face| face.mana_cost)
                })
            });
            if let Some(line) = with_extra_out_of_reach(table.view, prompt, spell_cost) {
                self.line(line);
            }
        }
        // A price no untapped source can reach is no option: a cost cannot
        // be paid without the resources to pay it fully (CR 118.3), and an
        // impossible option cannot be chosen (CR 608.2d). The engine asks
        // either way, so the seat leaves the yes out. Circular Logic's
        // {21} beside seven Swamps was offered (Carbon block 3).
        let unreachable = match prompt {
            YesNoPrompt::PayTax { mana } => {
                let cost = ManaCost::parse(&format!("{{{mana}}}"));
                out_of_reach(table.view, &cost).map(|most| (cost, most))
            }
            YesNoPrompt::PayMana { cost } | YesNoPrompt::PayManaAndLife { cost, .. } => {
                out_of_reach(table.view, cost).map(|most| (*cost, most))
            }
            _ => None,
        };
        if let Some((cost, most)) = unreachable {
            let whose = match table.controlled() {
                Some(p) => format!("{} has", Table::player_id(p)),
                None => "you have".to_string(),
            };
            self.line(format!(
                "You cannot pay {cost}: what floats and what {whose} untapped make at most \
                 {most} mana (CR 118.3), so the only answer is not to pay."
            ));
        } else {
            self.option(
                "y",
                format!("Yes: {yes}"),
                Act::Now(PlayerAction::YesNo(true)),
            );
            self.options.last_mut().expect("just pushed").alias = Some("yes".into());
        }
        self.option(
            "n",
            format!("No: {no}"),
            Act::Now(PlayerAction::YesNo(false)),
        );
        self.options.last_mut().expect("just pushed").alias = Some("no".into());
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }
}

impl Builder<'_, '_> {
    /// A colour (or a combination of colours) chosen as an ability resolves
    /// (CR 608.2d, 105.1): Wild Mongrel's "becomes the color of your
    /// choice". The engine asks it through the cast-mode question; it was
    /// worded "How do you cast Wild Mongrel?", and a plan's `color B` step
    /// stopped on it (Carbon block 3, attempt 32, q136). Each option is
    /// named by its colours, as a colour question's are, so the plan's
    /// colour step and a model's `B` both answer it.
    fn colour_choice(&mut self, object: ObjectId, options: &[CastModeDesc]) {
        let table = self.table;
        let single = options
            .iter()
            .all(|option| matches!(option.kind, CastModeKind::Colors(c) if c.len() == 1));
        self.line(format!(
            "QUESTION: Choose {} for {} (its ability is resolving):",
            if single { "a colour" } else { "colours" },
            table.named(object)
        ));
        for (at, option) in options.iter().enumerate() {
            let CastModeKind::Colors(colors) = option.kind else {
                continue;
            };
            let (letters, names) = colour_words(colors);
            self.option(
                letters,
                names.clone(),
                Act::Now(PlayerAction::ChooseMode(at)),
            );
            self.options.last_mut().expect("just pushed").alias = Some(names);
        }
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }

    pub(super) fn cast_mode(&mut self, object: ObjectId, options: &[CastModeDesc]) {
        if super::plan::colours_only(options) {
            self.colour_choice(object, options);
            return;
        }
        let table = self.table;
        let card = table.view.object(object).and_then(|o| o.card).or_else(|| {
            baylee_client_core::decision::known_cards(table.view)
                .find(|c| c.id == object)
                .map(|c| c.card)
        });
        // A choice made while something resolves or enters is asked as modes
        // are, and no sentence is printed per option.
        let words = baylee_client_core::choicewords::option_words(
            baylee_client_core::Lang::En,
            table.view,
            object,
            options,
            self.request.note.as_ref(),
        );
        if options
            .iter()
            .any(|option| matches!(option.kind, CastModeKind::SpellEnding(_)))
        {
            self.line(format!(
                "QUESTION: {} has resolved, and more than one effect wants it instead of the \
                 graveyard. You choose which applies; the others then do nothing.",
                table.named(object)
            ));
        } else if options
            .iter()
            .any(|option| matches!(option.kind, CastModeKind::VoteOption(_)))
        {
            self.line(format!(
                "QUESTION: Cast your vote for {}:",
                table.named(object)
            ));
        } else if words.is_some() || chooses_on_the_table(table.view, object, options) {
            self.line(format!("QUESTION: Choose one for {}:", table.named(object)));
        } else {
            self.line(format!(
                "QUESTION: How do you cast {}?",
                table.named(object)
            ));
        }
        // A printed mode keeps its printed number whatever else is on offer:
        // a first mode with no legal target is missing from this list, and
        // `m2` still names the second. Ways that are not a printed mode
        // (entwine, a cost) count on from the last mode's number, so no two
        // options share an id.
        let after_modes = options
            .iter()
            .filter_map(|option| match option.kind {
                CastModeKind::Mode(i) => Some(i + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let mut others = after_modes;
        let asking = self.request.note.as_ref().and_then(|note| note.ability);
        for (at, option) in options.iter().enumerate() {
            let label = words
                .as_ref()
                .and_then(|words| words.get(at).cloned())
                .unwrap_or_else(|| mode_label(card, option, asking));
            let number = match option.kind {
                // A secret number is its own option: `m3` beside "3".
                CastModeKind::Mode(i) if label == i.to_string() => i,
                CastModeKind::Mode(i) => i + 1,
                _ => {
                    others += 1;
                    others
                }
            };
            self.option(
                format!("m{number}"),
                label,
                Act::Now(PlayerAction::ChooseMode(at)),
            );
        }
        self.line("Options:");
        self.list_options();
        self.answer_pick("pick=[one option id]");
    }

    pub(super) fn number(&mut self, min: u32, max: u32, reason: &NumberPrompt) {
        let table = self.table;
        let question = match reason {
            NumberPrompt::TextReplacement { kind, target } => {
                let words =
                    baylee_client_core::text_choice::words(*kind, baylee_client_core::Lang::En);
                let pairs = (0..20)
                    .filter_map(|n| {
                        let pair =
                            baylee_engine::text_changes::TextReplacement::from_choice(*kind, n)?;
                        Some(format!(
                            "{n}: {} → {}",
                            words[usize::from(pair.from)],
                            words[usize::from(pair.to)]
                        ))
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                format!(
                    "Change words on {}. Choose one ordered pair: {pairs}",
                    table.named_target(*target)
                )
            }
            NumberPrompt::Counters { target, kind } => format!(
                "How many {} on {}?",
                baylee_client_core::interaction::counter_label(
                    *kind,
                    baylee_client_core::i18n::Lang::En
                ),
                table.named(*target),
            ),
            NumberPrompt::EnergyPayment { candidates } => format!(
                "How much energy will you pay? Choose zero to decline. Up to {candidates} permanents tapped this way can receive counters; overpayment is legal"
            ),
            NumberPrompt::Sacrifices => "How many permanents will you sacrifice?".to_string(),
            NumberPrompt::Choice => table.view.top_of_stack().map_or_else(
                || "Choose a number".to_string(),
                |top| format!("Choose a number for {}", table.named(top.id)),
            ),
            NumberPrompt::X => "Choose the value of X".to_string(),
            NumberPrompt::ManaPayment { preventable_damage } => format!(
                "How much mana will you pay? Each mana prevents one of up to \
                 {preventable_damage} damage; paying more is allowed but prevents no more"
            ),
            NumberPrompt::VariableManaPayment => "How much mana will you pay?".to_string(),
            NumberPrompt::VariableEnergyPayment => "How much energy will you pay?".to_string(),
            NumberPrompt::VariableLifePayment => "How much life will you pay?".to_string(),
            NumberPrompt::Assist => {
                "How much generic mana will you pay to assist this spell?".to_string()
            }
            NumberPrompt::Replicate { cost } => {
                format!("How many times do you replicate it? Each copy costs {cost} more")
            }
            NumberPrompt::Multikicker { cost } => format!(
                "How many times do you pay its multikicker? Each time costs {cost} more, and \
                 zero is not kicked at all. Fewer than the mana you floated is a legal answer"
            ),
            NumberPrompt::Squad { cost, parts } => {
                let price = baylee_client_core::interaction::buyback_price(
                    baylee_client_core::Lang::En,
                    *cost,
                    *parts,
                );
                format!(
                    "How many times do you pay its squad cost ({price} each)? It creates a token \
                     copy when it enters for each time paid"
                )
            }
            NumberPrompt::ReadAhead { saga } => format!(
                "Choose the starting chapter for {} (read ahead)",
                table.named(*saga)
            ),
            NumberPrompt::CombatDamage { .. }
            | NumberPrompt::DivideDamage { .. }
            | NumberPrompt::DivideCounters { .. } => self.division_words(table, reason),
        };
        // The engine leaves a multikicker open while a land is untapped; a
        // count past what is floating has to be tapped for in a window this
        // seat answers blind, so the number is the one the mana already pays.
        // An X is announced before it is paid (CR 601.2b), and the engine
        // leaves its range open; the number is the one the mana pays.
        let max = match reason {
            NumberPrompt::Multikicker { cost } => self
                .kicks_floating(cost)
                .map_or(max, |pays| pays.clamp(min, max)),
            NumberPrompt::Squad { cost, .. } if *cost != baylee_core::mana::ManaCost::ZERO => self
                .kicks_floating(cost)
                .map_or(max, |pays| pays.clamp(min, max)),
            NumberPrompt::X => self.payable_x().map_or(max, |pays| pays.clamp(min, max)),
            _ => max,
        };
        self.line(format!("QUESTION: {question} (from {min} to {max})."));
        self.ask = Ask::Number { min, max };
        self.answer(&format!("number=<an integer from {min} to {max}>"));
    }

    fn division_words(&self, table: &Table<'_>, reason: &NumberPrompt) -> String {
        match reason {
            NumberPrompt::CombatDamage { .. } => combat_division_words(table, reason),
            NumberPrompt::DivideDamage {
                target,
                index,
                of,
                left,
            } if baylee_client_core::division::asked(table.view)
                == Some(baylee_client_core::division::Divided::Prevention) =>
            {
                format!(
                    "Divide the prevention: how much damage is prevented for {} (target {} of \
                     {of})? {left} is left to divide",
                    self.division_target_label(table, *target),
                    u16::from(*index) + 1
                )
            }
            NumberPrompt::DivideDamage {
                target,
                index,
                of,
                left,
            } => format!(
                "Divide the damage: how much goes to {} (target {} of {of})? {left} is left to divide",
                self.division_target_label(table, *target),
                u16::from(*index) + 1
            ),
            NumberPrompt::DivideCounters {
                kind,
                target,
                index,
                of,
                left,
            } => format!(
                "Distribute {}: how many go to {} (target {} of {of})? {left} left to distribute",
                baylee_client_core::interaction::counter_label(
                    *kind,
                    baylee_client_core::i18n::Lang::En
                ),
                self.division_target_label(table, *target),
                u16::from(*index) + 1
            ),
            _ => String::new(),
        }
    }

    fn division_target_label(
        &self,
        table: &Table<'_>,
        target: baylee_core::ids::TargetRef,
    ) -> String {
        match target {
            baylee_core::ids::TargetRef::Object(reference) => table.named(reference.object),
            baylee_core::ids::TargetRef::Player(player) => self.player_label(player),
        }
    }

    /// The greatest X the pool and the untapped sources pay for the cast or
    /// activation being announced, its cost as the question's note names it
    /// (`DecisionNote::cost`, the cost before X: a foretold Starnheim
    /// Unleashed's `{X}{X}{W}`, not its printed `{2}{W}{W}`), bounded by
    /// the targets an X needs (`x_targets`). The engine's own range is open
    /// (CR 601.2b: any X may be announced, and one the mana cannot pay
    /// reverses the cast, CR 601.2h), and the seat asked "from 0 to
    /// 4294967295". `None` where no cost with X is named, or nothing plans
    /// (sources this reading does not know): then the engine's range stands,
    /// as the client's X question and the house's own X answer read it
    /// (`manaplan::greatest_x`, `HeuristicAgent::largest_x`).
    ///
    /// A spell with convoke, improvise or delve is paid by its creatures,
    /// artifacts and graveyard as well (`manaplan::Assist`): Chord of Calling
    /// beside five Forests and three green creatures was asked "from 0 to
    /// 3", what the Forests and Leaf Gilder's mana pay alone, where X = 5 is
    /// paid (Carbon b4, attempt 8, q158; CR 702.51a).
    ///
    /// A restricted mana ability counts where its restriction admits the
    /// spell, as the view reads it (`baylee_ai::mana_sources_in_view_for`,
    /// CR 106.6), its mana earmarked for the spell (`manaplan::Earmarked`):
    /// Invoke the Firemind (`{X}{U}{U}{R}`) over a floating `{U}{U}{R}`, two
    /// untapped lands and Vodalian Arcanist ("spend this mana only to cast
    /// an instant or sorcery spell") was asked "from 0 to 2" where X = 3 is
    /// paid (Carbon b7, segment 3, attempt 22, q214).
    ///
    /// Restricted mana already floating counts as mana that may pay the
    /// spell. The view says its colour and not what it may pay for, which
    /// only an offer states (`LegalActions::restricted_floating`), and an X
    /// question carries none. X is announced before mana abilities are
    /// activated (CR 601.2b, 601.2g), so what floats was made before the cast
    /// began, nearly always by the seat's own taps for this spell. Mana that
    /// may not pay it makes the bound too high, which risks no more than a
    /// cast reversed for want of mana (CR 601.2h, 734.1); the engine's open
    /// range ("from 0 to 4294967295") risked that for any number.
    fn payable_x(&self) -> Option<u32> {
        let note = self.request.note.as_ref()?;
        let mut cost = note.cost.filter(ManaCost::has_variable)?;
        let face = self.casting_face();
        if let (Some(face), Some(way)) = (face, self.prior.way) {
            match way {
                Way::Buyback => {
                    if let Some(buyback) = face.buyback {
                        let less = self.prior.legal.map_or(0, |l| l.buyback_less);
                        cost = cost.combine(&buyback.mana.with_less_generic(less));
                    }
                }
                Way::Kicker => {
                    for extra in face.additional_costs {
                        cost = cost.combine(&extra.mana);
                    }
                }
                Way::KickerMask(mask) => {
                    for (idx, extra) in face.additional_costs.iter().enumerate() {
                        if idx < 8 && (mask & (1_u8 << idx)) != 0 {
                            cost = cost.combine(&extra.mana);
                        }
                    }
                }
                Way::Multikicked(times) => {
                    if let Some(each) = face.multikicker {
                        cost = cost.combine_n(&each, times);
                    }
                }
                Way::Replicated(times) => {
                    if let Some(each) = face.replicate {
                        cost = cost.combine_n(&each, times);
                    }
                }
                Way::Mode(_) => {}
            }
        }
        let view = self.table.view;
        let caster = baylee_client_core::decision::resource_player(view);
        let pool = view.seat(caster)?.mana_pool;
        let casting = self.casting_card();
        let (sources, taps) = casting.map_or_else(
            || (baylee_ai::mana_sources_in_view(view), Vec::new()),
            |spell| baylee_ai::mana_sources_in_view_for(view, spell),
        );
        let assist = face.map_or_else(manaplan::Assist::default, |face| {
            manaplan::Assist::read(view, caster, face, &sources)
        });
        let mode = note
            .alternative_cost
            .or(note.cast_mode)
            .unwrap_or(CastModeKind::Normal);
        let floating = match (casting, self.prior.legal) {
            (Some(spell), Some(legal)) => {
                let allowed =
                    legal.restricted_floating_for(baylee_engine::choice::Spend::cast(spell, mode));
                std::array::from_fn(|i| {
                    let in_pool = u32::try_from(pool.restricted[i]).unwrap_or(u32::MAX);
                    allowed[i].min(in_pool)
                })
            }
            _ => pool
                .restricted
                .map(|amount| u32::try_from(amount).unwrap_or(u32::MAX)),
        };
        let earmarked = manaplan::Earmarked {
            floating,
            taps: &taps,
        };
        let pays = manaplan::greatest_x_earmarked(&cost, &pool, earmarked, &sources, &assist)?;
        Some(note.x_targets.map_or(pays, |targets| pays.min(targets)))
    }

    /// Whether the view shows `id` with banding (CR 702.22).
    fn has_banding(&self, id: ObjectId) -> bool {
        self.table.view.object(id).is_some_and(|object| {
            object.keywords & baylee_cards_dsl::KeywordSet::BANDING.bits() != 0
        })
    }

    /// The printed face of the spell being cast (`PlayerView::casting`): in
    /// the hand it was cast from, or wherever the view shows it now.
    fn casting_face(&self) -> Option<&'static baylee_cards_dsl::FaceDef> {
        let view = self.table.view;
        let casting = self.casting_card()?;
        let card = baylee_client_core::decision::hand(view)
            .iter()
            .find(|held| held.id == casting)
            .map(|held| held.card)
            .or_else(|| view.object(casting).and_then(|object| object.card))?;
        baylee_cards::by_index(card.index)?
            .faces
            .get(usize::from(card.face))
    }

    /// How many times the floating pool pays `each` beside the spell being
    /// cast, read off the printed cost; `None` when the pool does not reach
    /// that, which is the engine's range to answer.
    fn kicks_floating(&self, each: &ManaCost) -> Option<u32> {
        let view = self.table.view;
        let face = self.casting_face()?;
        let pool = view
            .seat(baylee_client_core::decision::resource_player(view))?
            .mana_pool;
        baylee_client_core::manaplan::greatest_repeat(&face.mana_cost.with_x(0), each, &pool, &[])
    }

    pub(super) fn arrange(
        &mut self,
        cards: &[ObjectId],
        piles: &[ArrangePile],
        prompt: ArrangePrompt,
    ) {
        let table = self.table;
        let n = cards.len();
        // Whose library and graveyard the piles are: the cards' owner's
        // (CR 400.3), which is not the decider's when the cards came from
        // another player's library (Architects of Will, Jace's +2). Said
        // as it is, and not through `for_decider`, which would make the
        // seat's own library the controlled player's.
        let whose = table.whose_cards(cards);
        let theirs = baylee_client_core::decision::cards_owner(table.view, cards)
            .is_some_and(|owner| owner != table.decider());
        let intro = match prompt {
            // A look at another player's library is no scry (CR 701.22a
            // is "your library"); Jace's +2 asks it in the scry's shape.
            ArrangePrompt::Scry if theirs && n == 1 => format!(
                "QUESTION: This is the top card of {whose} library: put it on the bottom of \
                 {whose} library, or leave it on top."
            ),
            ArrangePrompt::Scry if theirs => format!(
                "QUESTION: These are the top {n} cards of {whose} library: put any number of \
                 them on the bottom of {whose} library and the rest on top, in any order."
            ),
            ArrangePrompt::Scry => format!(
                "QUESTION: Scry {n} (CR 701.22a): put any number of these cards on the bottom \
                 of {whose} library and the rest on top, in any order."
            ),
            ArrangePrompt::Surveil => format!(
                "QUESTION: Put any number of these cards into {whose} graveyard and the rest \
                 on top of {whose} library, in any order."
            ),
            ArrangePrompt::Order if matches!(piles, [top,bottom] if top.place==ArrangePlace::LibraryTop && bottom.place==ArrangePlace::LibraryBottom && top.min==0 && bottom.min==0) =>
            {
                format!(
                    "QUESTION: Put each card on the top or bottom of {whose} library. Order each pile from the top down."
                )
            }
            ArrangePrompt::Order => "QUESTION: Put these cards in order.".into(),
            ArrangePrompt::DiscardToLibrary => format!(
                "QUESTION: You are discarding {n} card(s). Library of Leng lets you put any \
                 of them on top of {whose} library instead of into {whose} graveyard, in any \
                 order; each is still discarded."
            ),
            ArrangePrompt::TriggerOrder => return self.trigger_order(cards, piles),
        };
        self.line(intro);
        let named: Vec<String> = cards.iter().map(|&c| table.named(c)).collect();
        self.line(format!("Cards: {}", named.join(", ")));
        for &card in cards {
            self.listed(tag(card), table.name(card).unwrap_or_default());
        }
        self.line("Piles:");
        for (i, pile) in piles.iter().enumerate() {
            let place = match pile.place {
                ArrangePlace::LibraryTop => format!("the top of {whose} library"),
                ArrangePlace::LibraryBottom => format!("the bottom of {whose} library"),
                ArrangePlace::Graveyard => format!("{whose} graveyard"),
                ArrangePlace::Stack => "the stack".into(),
            };
            let order = if pile.ordered {
                "; list them from the top down"
            } else {
                ""
            };
            self.line(format!(
                "  pile {}: {place} ({} cards{order})",
                i + 1,
                how_many(pile.min as usize, pile.max as usize)
            ));
        }
        self.ask = Ask::Arrange {
            cards: cards.to_vec(),
            piles: piles.to_vec(),
        };
        let shape: Vec<String> = (1..=piles.len())
            .map(|i| format!("[ids of pile {i}]"))
            .collect();
        self.answer(&format!(
            "piles=[{}], every card in exactly one pile",
            shape.join(", ")
        ));
    }

    /// Triggered abilities going on the stack at once (CR 603.3b): one list,
    /// each ability said as itself, since none is a card the table shows.
    fn trigger_order(&mut self, cards: &[ObjectId], piles: &[ArrangePile]) {
        let table = self.table;
        if table.view.two_headed_giant() {
            self.line("QUESTION: Order this team's triggered abilities. List the first to resolve first. Each controller chooses their own modes and targets afterward.");
        } else {
            self.line(table.for_decider(
                "QUESTION: These triggered abilities of yours go on the stack at once \
             (CR 603.3b). List them in the order they are to RESOLVE: the first id you list \
             resolves FIRST, the last one resolves last. Their targets and modes are chosen \
             after this, as each goes on the stack.",
            ));
        }
        let rows = &table.view.trigger_order;
        for &handle in cards {
            let line = rows
                .iter()
                .find(|row| row.handle == handle)
                .map_or_else(|| tag(handle), |row| board::trigger_line(table, row, rows));
            self.object_line(handle, &line);
        }
        self.ask = Ask::Arrange {
            cards: cards.to_vec(),
            piles: piles.to_vec(),
        };
        self.answer("piles=[[each #T id exactly once, the first to resolve first]]");
    }

    pub(super) fn attackers(&mut self, attackers: &[ObjectId], defenders: &[Defender]) {
        let table = self.table;
        self.line(match table.controlled() {
            _ if table.view.two_headed_giant() => "QUESTION: Declare attackers for both teammates. Either opponent's creatures may block.".into(),
            Some(p) => {
                let you = if defenders.contains(&Defender::Player(table.me())) {
                    ", you included"
                } else {
                    ""
                };
                format!(
                    "QUESTION: Declare {}'s attackers. Any defender listed may be attacked{you}.",
                    Table::player_id(p)
                )
            }
            None => "QUESTION: Declare attackers.".into(),
        });
        let pending = self.request.pending.clone();
        if let Pending::ChooseAttackers {
            required,
            alone,
            minimum_required,
            limits,
            ..
        } = &pending
        {
            let minimum = minimum_required.map_or(required.len(), |n| n as usize);
            if minimum > 0 {
                self.line(format!(
                    "At least {minimum} of these creatures must attack: {}.",
                    required
                        .iter()
                        .map(|id| tag(*id))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            if !alone.is_empty() {
                self.line(format!(
                    "These creatures can attack only as the sole attacker: {}.",
                    alone
                        .iter()
                        .map(|id| tag(*id))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            for limit in limits {
                self.line(format!(
                    "{} may attack only: {}.",
                    tag(limit.creature),
                    limit
                        .defenders
                        .iter()
                        .map(|d| defender_id(*d))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
        self.line("Creatures that can attack:");
        for &id in attackers {
            let line = self.describe(id);
            self.object_line(id, &line);
        }
        self.line("Defenders:");
        for &defender in defenders {
            match defender {
                Defender::Player(p) => self.player_line(p),
                Defender::Planeswalker(id) | Defender::Battle(id) => {
                    let line = self.describe(id);
                    self.object_line(id, &line);
                }
            }
        }
        let _ = table;
        self.ask = Ask::Attack {
            attackers: attackers.to_vec(),
            defenders: defenders.to_vec(),
            pending: Box::new(self.request.pending.clone()),
        };
        self.answer(
            "attacks=[{\"attacker\": id, \"at\": defender id}, …]; attacks=[] attacks with nothing",
        );
    }

    pub(super) fn blockers(
        &mut self,
        attacker: PlayerId,
        options: &[BlockOption],
        bounds: &[AttackerBound],
        capacity: &[BlockCapacity],
    ) {
        let table = self.table;
        if table.view.two_headed_giant() {
            self.line("QUESTION: Declare blockers for both teammates against the opposing team's attack. Damage to either head reduces shared life.");
        } else {
            self.line(format!(
                "QUESTION: Declare blockers against {} attack.",
                table.whose(attacker)
            ));
        }
        self.line("Attacking:");
        let attacks: Vec<String> = table
            .view
            .combat
            .attackers
            .iter()
            .map(|a| {
                let object = table.view.object(a.creature);
                let line = object.map_or_else(|| tag(a.creature), |o| board::permanent(table, o));
                format!("  {line}")
            })
            .collect();
        for line in attacks {
            self.line(line);
        }
        if table.view.two_headed_giant() {
            self.line("Available blockers from both teammates and what each may block:");
        } else {
            self.line(format!(
                "{} creatures that can block, and what each may block:",
                table.decider_whose_cap()
            ));
        }
        for option in options {
            let blocker = table.view.object(option.blocker);
            let head = blocker.map_or_else(
                || tag(option.blocker),
                |o| {
                    let stats = board::stats(o).map_or_default(|s| format!(" {s}"));
                    format!("{} {}{stats}", tag(o.id), super::super::object_name(o))
                },
            );
            let may: Vec<String> = option.attackers.iter().map(|&a| tag(a)).collect();
            let room = capacity.iter().find(|c| c.blocker == option.blocker);
            let more = match room.map(|c| c.most) {
                None => String::new(),
                Some(None) => ", any number of them".to_owned(),
                Some(Some(most)) => format!(", up to {most} of them"),
            };
            self.object_line(
                option.blocker,
                &format!("{head} can block {}{more}", may.join(", ")),
            );
        }
        for bound in bounds {
            let name = table.named(bound.attacker);
            if bound.min_blockers > 1 {
                self.line(format!(
                    "  {name} can't be blocked except by {} or more creatures (CR 702.111b for menace).",
                    bound.min_blockers
                ));
            }
            if bound.max_blockers < u32::MAX {
                self.line(format!(
                    "  {name} can be blocked by at most {}.",
                    words::count(bound.max_blockers as usize, "creature")
                ));
            }
        }
        self.ask = Ask::Block {
            options: options.to_vec(),
            pending: Box::new(self.request.pending.clone()),
        };
        let each = if capacity.is_empty() {
            "Each blocker blocks one attacker"
        } else {
            "Each blocker blocks one attacker unless its line says more; then name it once for \
             each attacker it blocks"
        };
        self.answer(&format!(
            "blocks=[{{\"blocker\": id, \"attacker\": id}}, …]; blocks=[] blocks nothing. {each}"
        ));
    }
}

impl Builder<'_, '_> {
    pub(super) fn damage_target(&self, target: baylee_engine::event::DamageTarget) -> String {
        match target {
            baylee_engine::event::DamageTarget::Object(id) => self.table.named(id),
            baylee_engine::event::DamageTarget::Player(id) => self.table.player(id),
        }
    }

    pub(super) fn damage_effect(
        &self,
        effect: &baylee_engine::choice::DamageEffectOption,
        damage: &[baylee_engine::choice::DamagePartView],
    ) -> String {
        let origin = effect
            .source
            .map(|id| self.table.named(id))
            .or_else(|| {
                effect.ability.and_then(|a| {
                    baylee_cards::by_index(a.card).map(|c| c.faces[0].name.to_string())
                })
            })
            .unwrap_or_else(|| "Rule effect".into());
        baylee_client_core::damage::effect_label(
            baylee_client_core::Lang::En,
            effect,
            damage,
            &origin,
            &|target| self.damage_target(target),
        )
    }
}

/// Whether a question of modes is about something already on the table and
/// not a cast: an effect's "of your choice" as it resolves (CR 608.2d), a
/// modal trigger or a modal activation. The engine asks them all as a mode,
/// and only a cast has `casting`.
fn chooses_on_the_table(
    view: &baylee_view::PlayerView,
    object: ObjectId,
    options: &[CastModeDesc],
) -> bool {
    view.casting != Some(object)
        && options
            .iter()
            .all(|option| matches!(option.kind, CastModeKind::Mode(_)))
        && (view.battlefield.iter().any(|o| o.id == object)
            || view.stack.iter().any(|o| o.id == object))
}

fn filter_mentions_untapped_lands(filter: &baylee_cards_dsl::Filter) -> bool {
    use baylee_cards_dsl::Filter;
    fn walk(f: &Filter, land: &mut bool, untapped: &mut bool) {
        match f {
            Filter::HasType(types) if types.contains(baylee_core::types::TypeSet::LAND) => {
                *land = true;
            }
            Filter::Untapped => *untapped = true,
            Filter::And(parts) | Filter::Or(parts) => {
                for part in *parts {
                    walk(part, land, untapped);
                }
            }
            _ => {}
        }
    }
    let (mut land, mut untapped) = (false, false);
    walk(filter, &mut land, &mut untapped);
    land && untapped
}

/// Whether `object`'s card has a triggered ability that counts the lands a
/// player controls untapped (`Power Surge`, `Citadel of Pain`), returning the
/// phrase describing when it counts them.
fn counts_untapped_lands(object: &PublicObject) -> Option<&'static str> {
    use baylee_cards_dsl::{Amount, Effect, Trigger, ZoneSel};
    let rules = object.rules.or_else(|| object.card.map(Into::into))?;
    let def = baylee_cards::by_index(rules.card)?;
    for ability in def.abilities_for_face(usize::from(rules.face)) {
        let AbilityDef::Triggered {
            trigger, effects, ..
        } = ability
        else {
            continue;
        };
        let mut turn_start = false;
        let mut live_untapped = false;
        Effect::walk(effects, &mut 0, &mut |effect| match effect {
            Effect::DealDamage {
                amount: Amount::UntappedLandsAtTurnStart,
                ..
            } => turn_start = true,
            Effect::DealDamage {
                amount:
                    Amount::CountOf {
                        filter,
                        zone: ZoneSel::Battlefield,
                    },
                ..
            }
            | Effect::LoseLife {
                amount:
                    Amount::CountOf {
                        filter,
                        zone: ZoneSel::Battlefield,
                    },
                ..
            } if filter_mentions_untapped_lands(filter) => {
                live_untapped = true;
            }
            _ => {}
        });
        if turn_start {
            return Some("as a turn begins");
        }
        if live_untapped {
            return Some(match trigger {
                Trigger::StepBegin {
                    step: baylee_cards_dsl::StepKind::End,
                    ..
                } => "at the beginning of an end step",
                Trigger::StepBegin {
                    step: baylee_cards_dsl::StepKind::Upkeep,
                    ..
                } => "at the beginning of an upkeep",
                _ => "when its ability triggers",
            });
        }
    }
    None
}

/// "4 time counters", "1 time counter": what a suspend exiles a card with
/// (CR 702.62a).
fn time_counters(counters: u8) -> String {
    if counters == 1 {
        "1 time counter".to_string()
    } else {
        format!("{counters} time counters")
    }
}

/// The most mana the decider could make now, when that is less than `cost`
/// (its mana value) and the planner cannot pay it either: what floats and
/// every source the view shows untapped (`baylee_ai::mana_sources_in_view`,
/// with the mana a Mana Flare adds), the count the house reads a price
/// against. `None` while the price may be within reach, and whenever an
/// untapped permanent shows mana the count does not know (a creature
/// still summoning sick, a granted ability): then the question stays the
/// player's.
fn out_of_reach(view: &baylee_view::PlayerView, cost: &ManaCost) -> Option<u64> {
    let decider = baylee_client_core::decision::resource_player(view);
    let pool = view.seat(decider)?.mana_pool;
    let sources = baylee_ai::mana_sources_in_view(view);
    let unknown = view.battlefield_of(decider).any(|o| {
        !o.status.is_phased_out()
            && !sources.iter().any(|s| s.id == o.id)
            && ((!o.status.is_tapped()
                && (o.board_mana.is_some()
                    || o.granted_mana.is_some()
                    || printed_mana(o, |_| true)))
                || printed_mana(o, |cost| {
                    !cost.parts.contains(&baylee_cards_dsl::CostPart::TapSelf)
                }))
    });
    if unknown {
        return None;
    }
    let most = pool.total() + sources.iter().map(|s| u64::from(s.amount)).sum::<u64>();
    (most < u64::from(cost.cmc()) && manaplan::plan(cost, &pool, &sources).is_none())
        .then_some(most)
}

/// The cast's whole price with an optional extra (offspring, a kicker with
/// a price, buyback), when that is more than the decider can make now: the
/// cast's mana cost (`DecisionNote::cost`, its X as 0) plus the extra's mana. Coruscation Mage's
/// offspring was answered yes with mana for the Mage alone, and the cast
/// was taken back (report 01a239aa). Said, not enforced: a spell cast for
/// an alternative cost (Omniscience, a free cast) costs less than its
/// printed cost, and the extra is still a yes there.
fn with_extra_out_of_reach(
    view: &baylee_view::PlayerView,
    prompt: &YesNoPrompt,
    spell_cost: Option<ManaCost>,
) -> Option<String> {
    let extra = match prompt {
        YesNoPrompt::Offspring { cost, .. }
        | YesNoPrompt::KickerOption { cost, .. }
        | YesNoPrompt::Buyback { cost, .. } => *cost,
        _ => return None,
    };
    let printed = spell_cost?.with_x(0);
    let total = printed.combine(&extra);
    let most = out_of_reach(view, &total)?;
    Some(format!(
        "With it this cast costs {total} in all (its {printed} and {extra}), and what floats \
         and your untapped sources make at most {most} mana: say no unless it is cast for \
         less than its mana cost."
    ))
}

/// Whether `object`'s card prints a mana ability whose cost `takes` accepts:
/// a source the view-only count ([`out_of_reach`]) may miss. Mox Opal's is
/// conditional (metalcraft), which the count leaves out, and Urza, Lord High
/// Artificer's taps another artifact, not Urza, so it pays while Urza is
/// tapped or summoning sick: both were counted as nothing, and a payment
/// they made affordable was refused before the player could make it
/// (reports 01a23fe2, 01a23853).
fn printed_mana(
    object: &baylee_view::PublicObject,
    takes: impl Fn(&baylee_cards_dsl::Cost) -> bool,
) -> bool {
    use baylee_cards_dsl::AbilityDef;
    if object.status.has_no_abilities() {
        return false;
    }
    object
        .card
        .and_then(|card| baylee_cards::by_index(card.index))
        .is_some_and(|def| {
            def.abilities.iter().any(|ability| match ability {
                AbilityDef::Activated {
                    mana_ability: true,
                    cost,
                    ..
                }
                | AbilityDef::ActivatedConditional {
                    mana_ability: true,
                    cost,
                    ..
                }
                | AbilityDef::ModalActivated {
                    mana_ability: true,
                    cost,
                    ..
                } => takes(cost),
                _ => false,
            })
        })
}

/// A combination of colours as an option says it: its letters in WUBRG
/// order (`B`, `WU`), the id a colour question uses, and its names
/// (`black`, `white + blue`).
fn colour_words(colors: baylee_core::color::ColorSet) -> (String, String) {
    use baylee_core::color::Color;
    let named: Vec<(&str, &str)> = [
        (Color::White, "W", "white"),
        (Color::Blue, "U", "blue"),
        (Color::Black, "B", "black"),
        (Color::Red, "R", "red"),
        (Color::Green, "G", "green"),
    ]
    .into_iter()
    .filter(|(color, _, _)| colors.contains(*color))
    .map(|(_, letter, name)| (letter, name))
    .collect();
    (
        named.iter().map(|(letter, _)| *letter).collect(),
        named
            .iter()
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(" + "),
    )
}

/// A division of combat damage in words (`NumberPrompt::CombatDamage`): whose
/// damage, which creature this share goes to, what is left, and a trampler's
/// lethal mark. Said as the damage step it belongs to (CR 510.1): the engine
/// asks it before that step begins, so the step the view still stands in
/// ("blockers") does not read as the step the damage is dealt in (Carbon
/// block 3, attempt 32, q105).
fn combat_division_words(table: &Table<'_>, reason: &NumberPrompt) -> String {
    let NumberPrompt::CombatDamage {
        source,
        recipient,
        index,
        of,
        left,
        lethal,
    } = reason
    else {
        return String::new();
    };
    let trample = lethal.map_or_else(String::new, |lethal| {
        format!(
            ". It has trample: {lethal} is lethal damage to {}, and once every blocker has \
             been assigned lethal damage, whatever you leave after the last blocker tramples \
             over to what it is attacking",
            table.named(*recipient),
        )
    });
    format!(
        "As the {} begins, before any damage is dealt (CR 510.1): divide {}'s combat damage: \
         how much goes to {} (creature {} of {of})? {left} is left to divide{trample}",
        words::step_name(
            table.view.phase,
            super::super::damage_step_ahead(table.view)
        ),
        table.named(*source),
        table.named(*recipient),
        u16::from(*index) + 1
    )
}

fn priority_pool_note(pool: &baylee_view::ManaPoolView) -> &'static str {
    let turn_kept = pool.until_end_of_turn_total();
    let combat_kept = pool.until_end_of_combat_total();
    let total = pool.total();
    match (turn_kept > 0, combat_kept > 0) {
        (true, false) if turn_kept >= total => {
            "Mana is in your pool (see your seat line); this mana stays in your pool until \
             end of turn and does not empty at the end of this step (CR 500.5)."
        }
        (true, false) => {
            "Mana is in your pool (see your seat line); ordinary unspent mana empties at the \
             end of this step, while mana marked as staying until end of turn remains \
             (CR 500.5)."
        }
        (false, true) if combat_kept >= total => {
            "Mana is in your pool (see your seat line); this mana stays in your pool until \
             end of combat and empties when the combat phase ends (CR 500.5, 702.189a)."
        }
        (false, true) => {
            "Mana is in your pool (see your seat line); ordinary unspent mana empties at the \
             end of this step, while mana marked as staying until end of combat remains \
             until the combat phase ends (CR 500.5, 702.189a)."
        }
        (true, true) if turn_kept.saturating_add(combat_kept) >= total => {
            "Mana is in your pool (see your seat line); mana marked as staying until end of \
             combat remains until the combat phase ends, and mana marked as staying until \
             end of turn remains until the turn ends (CR 500.5)."
        }
        (true, true) => {
            "Mana is in your pool (see your seat line); ordinary unspent mana empties at the \
             end of this step, while mana marked as staying until end of combat or end of \
             turn remains until then (CR 500.5)."
        }
        (false, false) => {
            "Mana is in your pool (see your seat line); unspent mana empties at the end of \
             this step (CR 500.5)."
        }
    }
}

/// "first", "second", …: a question's place among the questions of one cost
/// part's kind ([`Builder::cost_place`]).
fn ordinal_word(n: usize) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        4 => "fourth".into(),
        5 => "fifth".into(),
        n => format!("{n}th"),
    }
}
