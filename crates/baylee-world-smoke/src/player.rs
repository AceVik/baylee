//! An ordinary player projection. Keep full personal state private to this
//! socket, and consume movement frames between business acknowledgements.
use crate::{
    local::{Guest, Local, Socket},
    table::{self, Seat},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use baylee_world_protocol::{
    Appearance, ChatChannel, Command, Event, Item, Notice, Outcome, People, Point, Prize, Snapshot,
    Zone,
    decks::{self, expedition},
    near, rpg, wire,
};
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

const WAIT: Duration = Duration::from_secs(25);
pub(super) struct Player {
    socket: Socket,
    pub view: Box<Snapshot>,
}

async fn send(socket: &mut Socket, command: &Command) -> Result<()> {
    let bytes = wire::encode(command).map_err(|_| anyhow!("could not encode a world command"))?;
    socket
        .send(Message::Binary(bytes.into()))
        .await
        .map_err(|_| anyhow!("could not send a world command"))
}

async fn receive(socket: &mut Socket) -> Result<Event> {
    while let Some(frame) = socket.next().await {
        match frame.map_err(|_| anyhow!("world socket failed"))? {
            Message::Binary(payload) => {
                let event: Event =
                    wire::decode(&payload).map_err(|_| anyhow!("invalid world event"))?;
                ensure!(event.valid(), "invalid world event");
                return Ok(event);
            }
            Message::Ping(_) | Message::Pong(_) => {}
            Message::Close(_) => break,
            _ => bail!("expected a binary world message"),
        }
    }
    bail!("world closed the player socket")
}

impl Player {
    pub async fn enter(guest: &Guest<'_>, name: &str, starter: u8, people: People) -> Result<Self> {
        let mut socket = guest.world().await?;
        ensure!(
            matches!(timeout(WAIT, receive(&mut socket)).await??, Event::Create),
            "fresh guest should see the editor"
        );
        let appearance = Appearance {
            people,
            cloak: starter + 1,
            eyes: 2,
            hair: 4,
            skin: 3,
            style: 1,
            ..Appearance::default()
        };
        send(
            &mut socket,
            &Command::CreateNamed {
                name: name.to_owned(),
                appearance,
                starter,
            },
        )
        .await?;
        let Event::View(view) = timeout(WAIT, receive(&mut socket)).await?? else {
            bail!("create did not return a view")
        };
        ensure!(
            view.me.valid()
                && view.me.name == name
                && view.me.zone == Zone::Town
                && Zone::ALL
                    .into_iter()
                    .all(|zone| view.me.has_waypoint(zone) == (zone == Zone::Town))
                && view.me.appearance == appearance
                && view.me.starter == starter
                && !view.battling,
            "new character mismatch"
        );
        ensure!(
            view.me
                .decks
                .iter()
                .all(|deck| expedition::size(deck) == Some(40)),
            "new character did not receive all three 40-card Expedition decks"
        );
        Ok(Self { socket, view })
    }

    pub async fn close(&mut self) -> Result<()> {
        self.socket
            .close(None)
            .await
            .map_err(|_| anyhow!("could not close world socket"))
    }

    // Keep the original in-memory projection for comparison after switching
    // back. The next trade and encounter now run with a multi-hero owner.
    async fn second_character(&mut self, guest: &Guest<'_>) -> Result<()> {
        let name = crate::unique_name("Willow");
        self.command(Command::CreateNamed {
            name: name.clone(),
            appearance: Appearance::default(),
            starter: 2,
        })
        .await?;
        let Event::View(other) = timeout(WAIT, receive(&mut self.socket)).await?? else {
            bail!("missing second character")
        };
        ensure!(
            other.me.id != self.view.me.id
                && other.me.name == name
                && other.me.starter == 2
                && other.me.inventory.is_empty()
                && other.me.active.is_none()
                && other.me.equipped.is_empty()
                && !other.actors.iter().any(|a| a.id == self.view.me.id)
                && other
                    .actors
                    .iter()
                    .any(|a| a.id == other.me.id && a.name == name),
            "second character did not enter independently"
        );
        self.close().await?;
        self.socket = guest.world().await?;
        let Event::Roster(heroes) = timeout(WAIT, receive(&mut self.socket)).await?? else {
            bail!("missing roster after character creation")
        };
        ensure!(
            heroes.len() == 2
                && heroes[0].id == self.view.me.id
                && heroes[1].id == other.me.id
                && heroes[1].name == name,
            "roster did not preserve both characters"
        );
        Ok(())
    }

    pub async fn reconnect(&mut self, guest: &Guest<'_>) -> Result<()> {
        self.socket = guest.world().await?;
        let Event::Roster(heroes) = timeout(WAIT, receive(&mut self.socket)).await?? else {
            bail!("missing character selection on reconnect")
        };
        let id = self.view.me.id;
        ensure!(
            heroes
                .iter()
                .any(|hero| hero.id == id && hero.name == self.view.me.name),
            "saved character absent from roster"
        );
        if let Some(other) = self
            .view
            .actors
            .iter()
            .find(|actor| actor.id != id)
            .map(|actor| actor.id)
        {
            self.reject(Command::Select(other), Notice::Unavailable)
                .await?;
        }
        if heroes.len() == 1 {
            self.reject(
                Command::CreateNamed {
                    name: self.view.me.name.clone(),
                    appearance: self.view.me.appearance,
                    starter: self.view.me.starter,
                },
                Notice::Owned,
            )
            .await?;
            self.second_character(guest).await?;
        }
        self.command(Command::Select(id)).await?;
        let Event::View(view) = timeout(WAIT, receive(&mut self.socket)).await?? else {
            bail!("no character on reconnect")
        };
        let mut previous = self.view.me.clone();
        ensure!(
            view.me.revision >= previous.revision,
            "character revision moved backwards"
        );
        // A position checkpoint can advance only the revision.
        previous.revision = view.me.revision;
        ensure!(
            view.me == previous,
            "durable character state changed on reconnect"
        );
        self.view = view;
        Ok(())
    }

    pub async fn command(&mut self, command: Command) -> Result<()> {
        send(&mut self.socket, &command).await
    }

    pub async fn keep_alive(&mut self) -> Result<()> {
        loop {
            self.event().await?;
        }
    }

    async fn event(&mut self) -> Result<Event> {
        let event = receive(&mut self.socket).await?;
        match &event {
            Event::View(view) => {
                ensure!(
                    view.me.id == self.view.me.id && view.me.valid(),
                    "personal snapshot mismatch"
                );
                self.view.clone_from(view);
            }
            Event::Motion { zone, actors, npcs } if *zone == self.view.me.zone => {
                for pos in actors {
                    if pos.id == self.view.me.id {
                        self.view.me.at = pos.at;
                    }
                    if let Some(actor) = self.view.actors.iter_mut().find(|a| a.id == pos.id) {
                        actor.at = pos.at;
                    }
                }
                for pos in npcs {
                    if let Some(npc) = self.view.npcs.iter_mut().find(|n| n.id == pos.id) {
                        npc.at = pos.at;
                    }
                }
            }
            Event::Create => bail!("unexpected return to editor"),
            _ => {}
        }
        Ok(event)
    }

    pub async fn expect_chat(
        &mut self,
        author: Uuid,
        channel: ChatChannel,
        text: &str,
    ) -> Result<()> {
        let line = self
            .wait("chat delivery", |_, event| match event {
                Event::Chat(line) => Some(line),
                _ => None,
            })
            .await?;
        ensure!(
            line.valid() && line.author == author && line.channel == channel && line.text == text,
            "incorrect chat attribution, audience or content"
        );
        Ok(())
    }

    pub(super) async fn wait<T>(
        &mut self,
        description: &str,
        mut take: impl FnMut(&Snapshot, Event) -> Option<T>,
    ) -> Result<T> {
        timeout(WAIT, async {
            loop {
                let event = self.event().await?;
                let rejection = match event {
                    Event::Notice(
                        Notice::Purchased | Notice::Completed | Notice::Invited | Notice::PickedUp,
                    ) => None,
                    Event::Notice(n) => Some(n),
                    _ => None,
                };
                if let Some(value) = take(&self.view, event) {
                    return Ok(value);
                }
                if let Some(n) = rejection {
                    bail!("{description}: unexpected {n:?}");
                }
            }
        })
        .await
        .with_context(|| format!("timeout waiting for {description}"))?
    }

    pub async fn until(&mut self, label: &str, test: impl Fn(&Snapshot) -> bool) -> Result<()> {
        if test(&self.view) {
            return Ok(());
        }
        self.wait(label, |s, _| test(s).then_some(())).await
    }

    pub async fn sees(&mut self, actor: Uuid, present: bool) -> Result<()> {
        self.until("remote avatar presence", |v| {
            v.actors.iter().any(|a| a.id == actor) == present
        })
        .await
    }

    pub async fn reject(&mut self, command: Command, expected: Notice) -> Result<()> {
        self.command(command).await?;
        self.wait("expected refusal", |_, event| {
            matches!(event, Event::Notice(n) if n == expected).then_some(())
        })
        .await
    }

    pub async fn walk(&mut self, at: Point) -> Result<()> {
        if self.view.me.at != at {
            self.command(Command::Move(at)).await?;
            self.until("arrival at requested position", |s| {
                s.me.at == at && !s.paused
            })
            .await
            .with_context(|| format!("walking from {:?} towards {at:?}", self.view.me.at))?;
        }
        Ok(())
    }

    pub async fn approach(&mut self, npc: u16) -> Result<()> {
        let at = self
            .view
            .npcs
            .iter()
            .find(|n| n.id == npc)
            .context("NPC missing from zone")?
            .at;
        self.walk(at).await
    }

    pub async fn talk(&mut self, npc: u16) -> Result<()> {
        self.command(Command::Talk(npc)).await?;
        self.wait("dialogue", |_, event| {
            matches!(event, Event::Dialogue(id) | Event::Reunion{id,..} if id == npc).then_some(())
        })
        .await
    }

    pub async fn accept(&mut self, id: u16) -> Result<()> {
        self.command(Command::Accept(id)).await?;
        self.until("accepted quest", |v| v.me.active == Some(id))
            .await
    }

    pub async fn complete(&mut self, id: u16) -> Result<()> {
        let quest = self
            .view
            .quest
            .as_ref()
            .filter(|q| q.id == id)
            .context("unexpected current quest")?;
        let gold = self.view.me.gold + self.view.me.quest_gold(quest.gold);
        let xp = self.view.me.rpg.xp + self.view.me.boosted_xp(rpg::quest_xp());
        self.command(Command::Complete(id)).await?;
        self.until("quest turn-in", |v| v.me.completed.contains(&id))
            .await?;
        ensure!(
            self.view.me.gold == gold && self.view.me.rpg.xp == xp && self.view.me.active.is_none(),
            "quest reward mismatch"
        );
        Ok(())
    }

    pub async fn equip(&mut self) -> Result<()> {
        let offer = Command::Buy {
            npc: 3,
            item: Item::Band,
        };
        self.reject(offer.clone(), Notice::TooFar).await?;
        self.approach(3).await?;
        self.talk(3).await?;
        let price = self
            .view
            .npcs
            .iter()
            .find(|n| n.id == 3)
            .and_then(|n| n.offers.iter().find(|o| o.item == Item::Band))
            .context("missing ring offer")?
            .price;
        let expected = self
            .view
            .me
            .gold
            .checked_sub(u32::from(baylee_world_protocol::offer_price(
                &self.view.me,
                Item::Band,
                price,
            )))
            .context("starter cannot afford ring")?;
        self.command(offer.clone()).await?;
        self.until("ring purchase", |s| s.me.inventory.contains(&Item::Band))
            .await?;
        self.reject(offer, Notice::Owned).await?;
        self.command(Command::Equip {
            item: Item::Band,
            equipped: true,
        })
        .await?;
        self.until("equipped ring", |s| s.me.equipped == [Item::Band])
            .await?;
        ensure!(
            self.view.me.gold == expected && self.view.me.inventory == [Item::Band],
            "refused purchase changed the inventory or balance"
        );
        Ok(())
    }

    pub async fn exchanged(&mut self, item: Item) -> Result<()> {
        self.wait("trade receipt", |_, event| {
            matches!(event, Event::Notice(Notice::Exchanged)).then_some(())
        })
        .await?;
        self.until("trade inventory", |v| {
            v.trade.is_none() && v.me.inventory == [item]
        })
        .await
    }

    pub async fn travel(&mut self, zone: Zone) -> Result<()> {
        let origin = self.view.me.zone;
        ensure!(origin != zone, "already at destination");
        let gate = self
            .view
            .exits
            .iter()
            .find(|gate| gate.to == zone)
            .copied()
            .context("no gate to region")?;
        if !near(self.view.me.at, gate.at) {
            self.walk(gate.at).await?;
        }
        let action = if gate.trail_end() == gate.at {
            Command::Travel
        } else {
            Command::Move(gate.edge)
        };
        self.command(action).await?;
        self.until("zone change", |s| s.me.zone == zone && !s.paused)
            .await?;
        ensure!(
            self.view.me.has_waypoint(origin),
            "lost discovery of {origin:?} after leaving for {zone:?}"
        );
        Ok(())
    }

    pub async fn seat(&mut self) -> Result<Seat> {
        self.wait("private seat", |_, event| match event {
            Event::Seat {
                reinforcements,
                game,
                token,
                seat: number,
                rival,
            } => Some(Seat {
                reinforcements,
                game,
                token,
                number,
                rival,
            }),
            _ => None,
        })
        .await
    }

    async fn settlement(&mut self) -> Result<Notice> {
        let revision = self.view.me.revision;
        ensure!(
            self.view.battling
                && self.view.npcs.iter().any(|n| n.id == 9)
                && self.view.arenas.iter().any(|arena| {
                    arena.enemy == Some(9) && arena.players.contains(&self.view.me.id)
                }),
            "missing boss or hero in the active arena"
        );
        let notice = loop {
            match self.event().await? {
                Event::Notice(n @ (Notice::Victory | Notice::Defeat | Notice::Draw)) => break n,
                Event::Notice(n) => bail!("encounter interrupted: {n:?}"),
                Event::Seat { .. } => bail!("received a second private seat"),
                _ => {}
            }
        };
        self.until("settled projection", |s| {
            !s.battling && s.me.revision > revision
        })
        .await?;
        ensure!(
            self.view
                .arenas
                .iter()
                .all(|arena| !arena.players.contains(&self.view.me.id)),
            "settled hero still in an arena"
        );
        Ok(notice)
    }

    pub async fn duel(
        &mut self,
        local: &Local,
        seat: &Seat,
        entries: &[u8],
        concede: bool,
    ) -> Result<Notice> {
        let mut expected = self.view.me.clone();
        let (end, notice) = tokio::try_join!(
            table::play(local, seat, table::Encounter::Boss(entries), concede),
            self.settlement(),
        )?;
        ensure!(end.outcome == notice, "world and seat results differ");
        let result = match notice {
            Notice::Victory => Outcome::Victory,
            Notice::Defeat => Outcome::Defeat,
            Notice::Draw => Outcome::Draw,
            _ => bail!("expected a terminal world outcome"),
        };
        let life = expected.battle_life(result, end.life, expected.risk(2));
        ensure!(life.life > 0, "fresh party should survive one encounter");
        expected.set_life(life.life, life.recovery);
        expected.revision += 1;
        if notice == Notice::Victory {
            expected.victories += 1;
            expected.gold += expected.victory_gold(14);
            expected.rpg.xp += expected.encounter_xp(rpg::victory_xp(2), 10, end.eliminated);
            expected.earned = true;
            expected.drops.clone_from(&self.view.me.drops);
            ensure!(
                expected
                    .drops
                    .iter()
                    .any(|d| d.prize == Prize::Gear(Item::Hood)),
                "missing hood drop"
            );
            let size = expedition::size(&expected.decks[usize::from(expected.starter)])
                .context("missing reserved Expedition deck size")?;
            let foe = decks::enemy_starter(2, expected.starter).context("missing house slot")?;
            let library = expedition::starter(foe, size).context("missing house deck")?;
            let commander = u16::from(expedition::commander(foe).context("missing house leader")?);
            let basic = u16::from(expedition::basic(foe).context("missing house basic")?);
            let mut cards = 0;
            for drop in &expected.drops {
                if let Prize::Card(index) = drop.prize {
                    ensure!(
                        usize::from(index) < decks::CARDS.len()
                            && index != commander
                            && index != basic
                            && library[usize::from(index)] > 0,
                        "unexpected card drop {index}"
                    );
                    cards += 1;
                }
            }
            ensure!((1..=2).contains(&cards), "expected one or two card drops");
            expected.won = true;
        }
        ensure!(
            self.view.npcs.iter().any(|n| n.id == 9) == (notice != Notice::Victory),
            "incorrect boss availability after settlement"
        );
        ensure!(self.view.me == expected, "incorrect settlement");
        if notice == Notice::Victory {
            for drop in expected.drops.clone() {
                ensure!(self.view.can_reach(drop.at), "drop out of reach");
                let granted = match drop.prize {
                    Prize::Gear(item) => expected.grant(item),
                    Prize::Card(index) => expected.grant_card(index),
                };
                ensure!(granted, "unexpected capacity limit on fresh hero");
                expected.drops.retain(|d| d.id != drop.id);
                expected.revision += 1;
                self.command(Command::Pickup(drop.id)).await?;
                self.until("drop consumed", |s| {
                    s.me.drops.iter().all(|d| d.id != drop.id)
                })
                .await?;
                self.reject(Command::Pickup(drop.id), Notice::Unavailable)
                    .await?;
                ensure!(self.view.me == expected, "pickup changed unexpected fields");
            }
            ensure!(
                self.view.me.inventory.contains(&Item::Hood) && !self.view.me.cards.is_empty(),
                "missing collected prize"
            );
        }
        Ok(notice)
    }
}
