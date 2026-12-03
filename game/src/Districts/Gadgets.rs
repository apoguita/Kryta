//! The gadgets of one running copy in use: the state each is in, the bundles lying on the ground and
//! the ones the players carry, a use the player is walking to, and the timers, shots and pulses a use
//! started. The reference's `GameObject::Use` (`src/server/game/Entities/GameObject/GameObject.cpp:1479`)
//! and its `GameObject::Update` for the timers, with this game's messages; what each gadget does is the
//! map's `gadgets.json` (`game/src/Maps/Gadgets.rs`).
//!
//! Every message and its order is the retail server's, in `recordings/client/feature/isle/gadgets.jsonl`
//! (test 30, read in `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` section C):
//!
//! ```text
//! a use out of reach   [0x002B] 0x002A, and the use on arrival           seq 182-183, 204
//! a use                the steps of the use its state and bundle name    seq 204-211, 248-249, 316-317, 804-817
//! a bundle picked up   0x009F 8, 0x009F 39, the line [and more lines], 0x0159, 0x0151, 0x006F x2,
//!                      0x00F1, 0x003B, 0x0021, 0x0027                     seq 137-149, 505-519
//! a bundle dropped     the line, 0x0020, 0x0151, 0x006F x2, 0x00F1, 0x003B, 0x0027   seq 690-699
//! a shot               0x00A1, then 0x0047                               seq 342, 400
//! a timer              its steps                                         seq 1029-1032
//! a pulse's strike     0x00CF, 0x009F 10, 0x00A2 17, 0x009F 20           seq 1037-1040
//! ```
//!
//! **Who is told.** Each recording is the user's own client. A gadget's or a map object's change is
//! also told to every other client that was created the agent (the reference's visibility,
//! `Player::m_clientGUIDs`); a walk to a gadget is told to the others as a walk is
//! (`RunningCopy::walk_to`); a bundle on the ground that a drop or a capture made, and what a carrier is
//! sent about its own body, are the user's alone - as `Ground.rs` keeps a dropped item
//! (`docs/port/20-open-issues.md`, issue 67).
//!
//! **What is not done, because no source has it**: the shot's hits are counted and kept
//! (`RunningCopy::shot_hits`, `take_landed_shots`) and nothing is sent for them - the recorded hit
//! kills the practice targets (seq 384-441), and an NPC's death is not built here; the retail walk to a
//! gadget across planes (seq 762, a `0x0029` leg before the `0x002A`) is a straight `0x002A` here; a
//! pulse's "randomly selected" target (`Obelisk_Flag_Stand`) is the first player in range by id.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Pushed, RunningCopy};
use crate::maps::gadgets::{GadgetSetup, Step};
use crate::maps::population::Kind;
use crate::server::packets::{
    agent_packets, chat_packets, effect_packets, gadget_packets, item_packets, misc_packets,
};
use crate::terrain::Pos;

/// A bundle a player carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Carried {
    /// The bundle, by index in the setup.
    pub bundle: usize,
    /// The item it is told by.
    pub item_id: u32,
    /// The body's speed before it was picked up, sent back when it is let go of.
    pub speed_before: f32,
    /// The lead hand's and the offhand's items, drawn again when it is let go of.
    pub weapons: (u32, u32),
}

/// A bundle lying on the copy's ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundBundle {
    /// The bundle, by index in the setup.
    pub bundle: usize,
    /// The item it is told by.
    pub item_id: u32,
    /// Where it lies.
    pub position: (f32, f32),
    /// Its plane.
    pub plane: u16,
}

/// A use the player is walking to.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PendingUse {
    gadget: usize,
    /// An agent id drawn for the use, for a bundle a step puts on the ground.
    spare_agent: u32,
}

/// A shot in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
struct InFlight {
    shot: usize,
    effect_at: Instant,
    landing_at: Instant,
    effect_sent: bool,
}

/// A shot that landed, with the bodies it struck: what an NPC's death will act on.
#[derive(Debug, Clone, PartialEq)]
pub struct Landed {
    /// The shot, by index in the setup.
    pub shot: usize,
    /// The agents it struck.
    pub hits: Vec<u32>,
    /// The share of maximum Health the recorded hit carried (`0x00A2 17`).
    pub health_fraction: f32,
}

/// What a use asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum UseAnswer {
    /// The agent is no gadget the copy's setup states.
    NotAGadget,
    /// The player is out of reach and walks there first: the frames that say so, which the others were
    /// told too.
    Walking(Vec<Vec<u8>>),
    /// The use was made: the user's frames, empty when the gadget answers nothing in its state.
    Used(Vec<Vec<u8>>),
}

/// What a copy's gadgets are doing.
#[derive(Debug, Default)]
pub struct CopyGadgets {
    setup: Option<Arc<GadgetSetup>>,
    states: Vec<String>,
    carrying: HashMap<u32, Carried>,
    ground: BTreeMap<u32, GroundBundle>,
    taken: BTreeSet<u32>,
    pending: HashMap<u32, PendingUse>,
    timers: Vec<(Instant, usize)>,
    shots: Vec<InFlight>,
    pulses: Vec<Option<Instant>>,
    landed: Vec<Landed>,
}

impl CopyGadgets {
    /// Whether one of the map's own agents is still shown: a bundle of the population that was picked
    /// up is not, and the copy's sight takes it off every client that had it.
    pub fn shown(&self, agent_id: u32) -> bool {
        !self.taken.contains(&agent_id)
    }

    /// The bundle a player carries.
    pub fn carried(&self, player_id: u32) -> Option<&Carried> {
        self.carrying.get(&player_id)
    }

    /// The state a gadget is in, by its index in the setup.
    pub fn state(&self, gadget: usize) -> Option<&str> {
        self.states.get(gadget).map(String::as_str)
    }

    /// A player left the copy: what it carried and the use it walked to are forgotten.
    pub fn forget(&mut self, player_id: u32) {
        self.carrying.remove(&player_id);
        self.pending.remove(&player_id);
    }
}

/// What the steps of one use or timer amount to.
#[derive(Default)]
struct Ran {
    /// For the user, in order.
    user: Vec<Vec<u8>>,
    /// For everyone else who knows the agent named, in order.
    seen: Vec<(u32, Vec<u8>)>,
}

impl RunningCopy {
    /// Give the copy its map's gadgets, once, after its population: every gadget in its initial state,
    /// and every bundle of the population lying where its entry puts it.
    pub fn set_gadgets(&mut self, setup: Arc<GadgetSetup>) {
        if self.gadgets.setup.is_some() {
            return;
        }
        let Some(population) = self.population.clone() else {
            return;
        };
        self.gadgets.states = setup
            .gadgets
            .iter()
            .map(|gadget| gadget.initial.clone())
            .collect();
        self.gadgets.pulses = vec![None; setup.pulses.len()];
        for (index, bundle) in setup.bundles.iter().enumerate() {
            let Some(one) = self.spawned.iter().find(|one| one.entry == bundle.entry) else {
                continue;
            };
            let entry = &population.agents[bundle.entry];
            self.gadgets.ground.insert(
                one.agent_id,
                GroundBundle {
                    bundle: index,
                    item_id: one.item_ids.first().copied().unwrap_or(0),
                    position: entry.position,
                    plane: entry.plane,
                },
            );
        }
        self.gadgets.setup = Some(setup);
    }

    /// The copy's gadgets, to read.
    pub fn gadgets(&self) -> &CopyGadgets {
        &self.gadgets
    }

    /// The agent one population entry was given in this copy.
    fn agent_of_entry(&self, entry: usize) -> Option<u32> {
        self.spawned
            .iter()
            .find(|one| one.entry == entry)
            .map(|one| one.agent_id)
    }

    /// Whether an agent is a bundle lying on this copy's ground.
    pub fn is_bundle(&self, agent_id: u32) -> bool {
        self.gadgets.ground.contains_key(&agent_id)
    }

    /// A player picks up a bundle (`GAME_CMSG_INTERACT_ITEM`, `0x803F`): the frames for its client, in
    /// the retail server's order (seq 137-149 for the repair kit, seq 505-519 for the flag), or `None`
    /// when the agent is no bundle on this ground. A player that already carries one is answered with
    /// nothing, as no recording has it. `weapons` are the lead hand's and the offhand's items, drawn
    /// again when the bundle is let go of (seq 206-207). The hold's release a second later is the
    /// caller's to owe, as a pickup's is (`ItemHandler.rs`, `answer_pick_up`).
    pub fn pick_up_bundle(
        &mut self,
        player_id: u32,
        ground_agent: u32,
        weapons: (u32, u32),
    ) -> Option<Vec<Vec<u8>>> {
        let setup = self.gadgets.setup.clone()?;
        let population = self.population.clone()?;
        let lying = *self.gadgets.ground.get(&ground_agent)?;
        if self.gadgets.carrying.contains_key(&player_id) {
            return Some(Vec::new());
        }
        let carrying = setup.carrying;
        let (agent_id, speed_before) = self.with_agent(player_id, |agent| {
            let before = agent.speed_base;
            agent.speed_base = carrying.speed;
            (agent.agent_id, before)
        })?;
        self.gadgets.ground.remove(&ground_agent);
        if self.spawned.iter().any(|one| one.agent_id == ground_agent) {
            self.gadgets.taken.insert(ground_agent);
        }
        // The picker is told the agent is gone by the pickup itself (seq 148); everyone else by the
        // copy's sight, which no longer shows it.
        if let Some(told) = self
            .bodies
            .get_mut(&player_id)
            .and_then(|body| body.told.as_mut())
        {
            told.known.created.remove(&ground_agent);
        }
        self.gadgets.carrying.insert(
            player_id,
            Carried {
                bundle: lying.bundle,
                item_id: lying.item_id,
                speed_before,
                weapons,
            },
        );
        let bundle = &setup.bundles[lying.bundle];
        let name = bundle_name(&population, bundle.entry);
        let mut frames = vec![
            agent_packets::agent_property_update_int(
                item_packets::PICKUP_HOLD_PROPERTY,
                agent_id,
                1,
            ),
            agent_packets::agent_property_update_int(
                item_packets::PICKUP_TARGET_PROPERTY,
                agent_id,
                ground_agent,
            ),
        ];
        frames.extend(line(
            &item_packets::item_line(&item_packets::PICKUP_LINE, &name, 1),
            player_id,
        ));
        for extra in &bundle.lines_after_pick_up {
            frames.extend(line(extra, player_id));
        }
        frames.push(item_packets::item_picked_up(
            lying.item_id,
            u16::try_from(agent_id).unwrap_or(0),
        ));
        frames.push(gadget_packets::bundle_held(
            carrying.hold_word,
            lying.item_id,
        ));
        frames.push(misc_packets::update_agent_visual_equipment_slot(
            agent_id, 1, 0,
        ));
        frames.push(misc_packets::update_agent_visual_equipment_slot(
            agent_id,
            0,
            lying.item_id,
        ));
        frames
            .push(agent_packets::agent_update_effects(agent_id, carrying.status_while_carrying).1);
        frames.push(gadget_packets::agent_0x003b(
            agent_id,
            carrying.attribute,
            carrying.attribute_while_carrying.0,
            carrying.attribute_while_carrying.1,
        ));
        frames.push(agent_packets::world_remove_agent(ground_agent).1);
        frames.push(effect_packets::agent_update_speed_base(
            agent_id,
            carrying.speed,
        ));
        Some(frames)
    }

    /// A player drops the bundle it carries (`0x802E`, no fields): the frames for its client (seq
    /// 690-699), the bundle lying where the body stands as `new_agent`. `None` when it carries nothing,
    /// or a bundle the setup does not let it drop.
    pub fn drop_bundle(&mut self, player_id: u32, new_agent: u32) -> Option<Vec<Vec<u8>>> {
        let setup = self.gadgets.setup.clone()?;
        let population = self.population.clone()?;
        let carried = *self.gadgets.carrying.get(&player_id)?;
        let bundle = &setup.bundles[carried.bundle];
        if !bundle.droppable {
            return None;
        }
        let (position, plane) =
            self.with_agent(player_id, |agent| (agent.position, agent.plane))?;
        let name = bundle_name(&population, bundle.entry);
        let mut frames = line(
            &item_packets::item_line(&item_packets::DROP_LINE, &name, 1),
            player_id,
        );
        frames.push(item_packets::ground_item_agent(
            new_agent,
            carried.item_id,
            position,
            plane,
        ));
        let (release, speed) = self.release(player_id)?;
        frames.extend(release);
        frames.push(speed);
        self.gadgets.ground.insert(
            new_agent,
            GroundBundle {
                bundle: carried.bundle,
                item_id: carried.item_id,
                position,
                plane,
            },
        );
        Some(frames)
    }

    /// Let go of the bundle a player carries: the release frames (seq 205-209) and the speed frame
    /// that follows them later (seq 211), with the body's speed back as it was.
    fn release(&mut self, player_id: u32) -> Option<(Vec<Vec<u8>>, Vec<u8>)> {
        let carrying = self.gadgets.setup.as_ref()?.carrying;
        let carried = self.gadgets.carrying.remove(&player_id)?;
        let agent_id = self.with_agent(player_id, |agent| {
            agent.speed_base = carried.speed_before;
            agent.agent_id
        })?;
        let frames = vec![
            gadget_packets::bundle_held(carrying.hold_word, 0),
            misc_packets::update_agent_visual_equipment_slot(agent_id, 0, carried.weapons.0),
            misc_packets::update_agent_visual_equipment_slot(agent_id, 1, carried.weapons.1),
            agent_packets::agent_update_effects(agent_id, carrying.status_after).1,
            gadget_packets::agent_0x003b(
                agent_id,
                carrying.attribute,
                carrying.attribute_after.0,
                carrying.attribute_after.1,
            ),
        ];
        Some((
            frames,
            effect_packets::agent_update_speed_base(agent_id, carried.speed_before),
        ))
    }

    /// A player uses a gadget (`GAME_CMSG_INTERACT_GADGET`, `0x8051`, `[gadget, 0]`). Within the
    /// setup's reach the use is made now; farther, the player is sent walking to the gadget's point -
    /// `0x002B` when its movement type or speed changes, as `walk_to` sends it, then `0x002A [agent,
    /// point, the point's plane, the body's plane, gadget]` (seq 182-183) - and the use is made when the
    /// copy's clock brings the body there (seq 204). `spare_agent` is an agent id drawn for a bundle a
    /// step may put on the ground.
    pub fn use_gadget(
        &mut self,
        player_id: u32,
        gadget_agent: u32,
        spare_agent: u32,
        now: Instant,
    ) -> UseAnswer {
        let (Some(setup), Some(population)) = (self.gadgets.setup.clone(), self.population.clone())
        else {
            return UseAnswer::NotAGadget;
        };
        let Some(gadget) = setup
            .gadgets
            .iter()
            .position(|gadget| self.agent_of_entry(gadget.entry) == Some(gadget_agent))
        else {
            return UseAnswer::NotAGadget;
        };
        let entry = &population.agents[setup.gadgets[gadget].entry];
        let Some(here) = self.with_agent(player_id, |agent| agent.position) else {
            return UseAnswer::NotAGadget;
        };
        self.gadgets.pending.remove(&player_id);
        if distance(here, entry.position) <= setup.use_reach {
            return UseAnswer::Used(self.perform(player_id, gadget, spare_agent, now));
        }
        let walk = self.with_agent(player_id, |agent| {
            let speed = (agent.move_type != 1 || agent.move_speed != 1.0)
                .then(|| agent_packets::agent_update_speed(agent.agent_id, 1.0, 1).1);
            agent.move_type = 1;
            agent.move_speed = 1.0;
            let from_plane = agent.plane;
            agent.walk_to(Pos {
                x: entry.position.0,
                y: entry.position.1,
                plane: entry.plane,
            });
            let mut frames: Vec<Vec<u8>> = speed.into_iter().collect();
            frames.push(gadget_packets::agent_update_destination(
                agent.agent_id,
                entry.position,
                (entry.plane, from_plane),
                gadget_agent,
            ));
            frames
        });
        let Some(frames) = walk else {
            return UseAnswer::NotAGadget;
        };
        self.broadcast(player_id, &frames);
        self.gadgets.pending.insert(
            player_id,
            PendingUse {
                gadget,
                spare_agent,
            },
        );
        UseAnswer::Walking(frames)
    }

    /// Make a use: the use the gadget's state and the player's bundle name, its steps run, the gadget
    /// left in its next state. The user's frames are answered; the others who know an agent a step
    /// names are told that step. A use the setup does not state answers nothing (seq 76).
    fn perform(
        &mut self,
        player_id: u32,
        gadget: usize,
        spare_agent: u32,
        now: Instant,
    ) -> Vec<Vec<u8>> {
        let Some(setup) = self.gadgets.setup.clone() else {
            return Vec::new();
        };
        let holding = self
            .gadgets
            .carrying
            .get(&player_id)
            .map(|carried| carried.bundle);
        let state = self.gadgets.states[gadget].clone();
        let Some(chosen) = setup.gadgets[gadget]
            .uses
            .iter()
            .find(|one| one.in_state == state && one.holding == holding)
        else {
            return Vec::new();
        };
        self.gadgets.states[gadget] = chosen.then.clone();
        let ran = self.run_steps(Some(player_id), &chosen.steps, spare_agent, now);
        self.tell_seen(Some(player_id), ran.seen);
        ran.user
    }

    /// Run steps for a user, or for nobody (a timer's).
    fn run_steps(
        &mut self,
        user: Option<u32>,
        steps: &[Step],
        spare_agent: u32,
        now: Instant,
    ) -> Ran {
        let mut ran = Ran::default();
        let (Some(setup), Some(population)) = (self.gadgets.setup.clone(), self.population.clone())
        else {
            return ran;
        };
        let mut speed_back: Option<Vec<u8>> = None;
        for step in steps {
            match *step {
                Step::MapObjectState { entry, byte, value } => {
                    if let (Kind::MapObject { object, .. }, Some(agent)) =
                        (&population.agents[entry].kind, self.agent_of_entry(entry))
                    {
                        let frame = agent_packets::manipulate_map_object(*object, byte, value);
                        ran.user.push(frame.clone());
                        ran.seen.push((agent, frame));
                    }
                }
                Step::MapObject0x010f { entry, value } => {
                    if let (Kind::MapObject { object, .. }, Some(agent)) =
                        (&population.agents[entry].kind, self.agent_of_entry(entry))
                    {
                        let frame = agent_packets::map_object_0x010f(*object, value);
                        ran.user.push(frame.clone());
                        ran.seen.push((agent, frame));
                    }
                }
                Step::GadgetFlags { entry, flags } => {
                    if let Some(agent) = self.agent_of_entry(entry) {
                        let frame = agent_packets::gadget_set_flags(agent, flags);
                        ran.user.push(frame.clone());
                        ran.seen.push((agent, frame));
                    }
                }
                Step::Gadget0x0112 { entry, value } => {
                    if let Some(agent) = self.agent_of_entry(entry) {
                        let frame = gadget_packets::gadget_0x0112(agent, value);
                        ran.user.push(frame.clone());
                        ran.seen.push((agent, frame));
                    }
                }
                Step::Release => {
                    if let Some((frames, speed)) = user.and_then(|player| self.release(player)) {
                        ran.user.extend(frames);
                        speed_back = Some(speed);
                    }
                }
                Step::RestoreSpeed => {
                    if let Some(speed) = speed_back.take() {
                        ran.user.push(speed);
                    }
                }
                Step::Respawn { bundle } => {
                    if user.is_none() || spare_agent == 0 {
                        continue;
                    }
                    let entry = &population.agents[setup.bundles[bundle].entry];
                    let Kind::GroundItem { item } = &entry.kind else {
                        continue;
                    };
                    let item_id = crate::districts::sight::held_item_id(spare_agent, 0);
                    ran.user
                        .push(item_packets::create_named_item(&item_packets::NamedItem {
                            id: item_id,
                            ..item.item.clone()
                        }));
                    ran.user.push(item_packets::ground_item_agent(
                        spare_agent,
                        item_id,
                        entry.position,
                        entry.plane,
                    ));
                    self.gadgets.ground.insert(
                        spare_agent,
                        GroundBundle {
                            bundle,
                            item_id,
                            position: entry.position,
                            plane: entry.plane,
                        },
                    );
                }
                Step::Fire { shot } => {
                    let fired = &setup.shots[shot];
                    self.gadgets.shots.push(InFlight {
                        shot,
                        effect_at: now + Duration::from_millis(u64::from(fired.effect_after_ms)),
                        landing_at: now + Duration::from_millis(u64::from(fired.landing_after_ms)),
                        effect_sent: false,
                    });
                }
                Step::StartTimer { timer } => {
                    let after = Duration::from_millis(u64::from(setup.timers[timer].after_ms));
                    self.gadgets.timers.push((now + after, timer));
                }
                Step::StartPulse { pulse } => {
                    let first =
                        Duration::from_millis(u64::from(setup.pulses[pulse].first_after_ms));
                    self.gadgets.pulses[pulse] = Some(now + first);
                }
            }
        }
        ran
    }

    /// Tell every told body but the user each frame whose agent it was created.
    fn tell_seen(&self, user: Option<u32>, seen: Vec<(u32, Vec<u8>)>) {
        for (player_id, told) in self.told() {
            if Some(player_id) == user {
                continue;
            }
            let frames: Vec<Vec<u8>> = seen
                .iter()
                .filter(|(agent, _)| told.known.created.contains(agent))
                .map(|(_, frame)| frame.clone())
                .collect();
            if !frames.is_empty() {
                let _ = told.outbox.send(Pushed::Frames(frames));
            }
        }
    }

    /// The bodies a shot strikes: the setup's recorded list, as this copy's agents
    /// (`gadgets.jsonl` seq 384-399). What a hit does to a body is an NPC's death, which is not built;
    /// this is the one place the list is worked out.
    pub fn shot_hits(&self, shot: usize) -> Vec<u32> {
        let Some(setup) = self.gadgets.setup.as_ref() else {
            return Vec::new();
        };
        setup.shots.get(shot).map_or(Vec::new(), |shot| {
            shot.hits
                .iter()
                .filter_map(|entry| self.agent_of_entry(*entry))
                .collect()
        })
    }

    /// The shots that landed since the last call, with their hits.
    pub fn take_landed_shots(&mut self) -> Vec<Landed> {
        std::mem::take(&mut self.gadgets.landed)
    }

    /// The gadgets' part of a step of the copy's clock: a use the player has walked to, the timers that
    /// fell due, the shots in the air and the pulses' strikes. Every frame goes to its body's own
    /// connection.
    pub(super) fn step_gadgets(&mut self, now: Instant) {
        let Some(setup) = self.gadgets.setup.clone() else {
            return;
        };
        let Some(population) = self.population.clone() else {
            return;
        };

        // A use the body has walked to: made when the walk is over at the gadget, forgotten when the
        // body stopped elsewhere or was sent elsewhere.
        let mut walkers: Vec<u32> = self.gadgets.pending.keys().copied().collect();
        walkers.sort_unstable();
        for player_id in walkers {
            let Some(pending) = self.gadgets.pending.get(&player_id).copied() else {
                continue;
            };
            let point = population.agents[setup.gadgets[pending.gadget].entry].position;
            let Some((position, moving, heading)) = self.with_agent(player_id, |agent| {
                (
                    agent.position,
                    agent.motion.speed != 0.0,
                    (agent.motion.destination.x, agent.motion.destination.y),
                )
            }) else {
                self.gadgets.pending.remove(&player_id);
                continue;
            };
            if moving {
                if heading != point {
                    self.gadgets.pending.remove(&player_id);
                }
                continue;
            }
            self.gadgets.pending.remove(&player_id);
            if distance(position, point) > setup.use_reach {
                continue;
            }
            let frames = self.perform(player_id, pending.gadget, pending.spare_agent, now);
            self.send_to(player_id, frames);
        }

        // The timers that fell due, in the order they fall.
        self.gadgets.timers.sort_by_key(|(due, _)| *due);
        while let Some(&(due, timer)) = self.gadgets.timers.first() {
            if due > now {
                break;
            }
            self.gadgets.timers.remove(0);
            let ran = self.run_steps(None, &setup.timers[timer].steps, 0, due);
            self.gadgets.states[setup.timers[timer].gadget] = setup.timers[timer].then.clone();
            self.tell_seen(None, ran.seen);
        }

        // The shots in the air: the effect at the impact, then the landing.
        let mut shots = std::mem::take(&mut self.gadgets.shots);
        shots.retain_mut(|flight| {
            let shot = &setup.shots[flight.shot];
            if !flight.effect_sent && flight.effect_at <= now {
                flight.effect_sent = true;
                self.send_to_all(vec![gadget_packets::play_effect_at(
                    shot.impact,
                    shot.plane,
                    0,
                    shot.effect,
                )]);
            }
            if flight.landing_at > now {
                return true;
            }
            self.send_to_all(vec![gadget_packets::shot_0x0047(
                shot.landing_0x0047.0,
                shot.landing_0x0047.1,
                shot.impact,
                0,
            )]);
            let hits = self.shot_hits(flight.shot);
            self.gadgets.landed.push(Landed {
                shot: flight.shot,
                hits,
                health_fraction: shot.health_fraction,
            });
            false
        });
        self.gadgets.shots.extend(shots);

        // The pulses' strikes.
        for (index, pulse) in setup.pulses.iter().enumerate() {
            while let Some(next) = self.gadgets.pulses[index] {
                if next > now {
                    break;
                }
                self.gadgets.pulses[index] =
                    Some(next + Duration::from_millis(u64::from(pulse.every_ms)));
                let from = population.agents[pulse.entry].position;
                let mut players: Vec<u32> =
                    self.bodies
                        .iter()
                        .filter(|(_, body)| {
                            body.told.is_some()
                                && body.unit.as_ref().is_some_and(|unit| !unit.is_dead())
                                && body.agent.as_ref().is_some_and(|agent| {
                                    distance(agent.position, from) <= pulse.range
                                })
                        })
                        .map(|(id, _)| *id)
                        .collect();
                players.sort_unstable();
                let Some(&target) = players.first() else {
                    continue;
                };
                let Some(body) = self.bodies.get_mut(&target) else {
                    continue;
                };
                let (Some(agent), Some(unit)) = (body.agent.as_ref(), body.unit.as_mut()) else {
                    continue;
                };
                let agent_id = agent.agent_id;
                let loss = (pulse.health_fraction * unit.max_health() as f32).round() as i32;
                unit.modify_health(loss);
                let frames = vec![
                    gadget_packets::agent_0x00cf(agent_id, pulse.value_0x00cf),
                    agent_packets::agent_property_update_int(
                        gadget_packets::STRIKE_SKILL_PROPERTY,
                        agent_id,
                        pulse.skill,
                    ),
                    agent_packets::agent_property_update_float(
                        gadget_packets::STRIKE_HEALTH_PROPERTY,
                        agent_id,
                        pulse.health_fraction,
                    ),
                    agent_packets::agent_property_update_int(
                        gadget_packets::STRIKE_AFTER_PROPERTY,
                        agent_id,
                        pulse.value_property_20,
                    ),
                ];
                self.send_to(target, frames);
            }
        }
    }

    /// Send frames to one body's connection, when it is told and there is anything.
    fn send_to(&self, player_id: u32, frames: Vec<Vec<u8>>) {
        if frames.is_empty() {
            return;
        }
        if let Some(told) = self
            .bodies
            .get(&player_id)
            .and_then(|body| body.told.as_ref())
        {
            let _ = told.outbox.send(Pushed::Frames(frames));
        }
    }

    /// Send frames to every told body.
    fn send_to_all(&self, frames: Vec<Vec<u8>>) {
        for (_, told) in self.told() {
            let _ = told.outbox.send(Pushed::Frames(frames.clone()));
        }
    }
}

/// The name a bundle's item is told by.
fn bundle_name(population: &crate::maps::population::Population, entry: usize) -> Vec<u16> {
    match &population.agents[entry].kind {
        Kind::GroundItem { item } => item.item.name.clone(),
        _ => Vec::new(),
    }
}

/// A line the server composed, on channel 10, and the `0x005E` tag naming the player it is about
/// (seq 139-140, as `ItemHandler.rs`'s own lines).
fn line(units: &[u16], player_id: u32) -> Vec<Vec<u8>> {
    vec![
        chat_packets::chat_message_core(units),
        chat_packets::chat_message_server(
            u16::try_from(player_id).unwrap_or(0),
            chat_packets::CHANNEL_GLOBAL,
        ),
    ]
}

/// The distance between two points of the map.
fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
}

#[cfg(test)]
// The recorded positions are written as the recording prints them.
#[allow(clippy::excessive_precision)]
mod tests {
    //! Each answer built for the recorded situation and compared, field by field, with what the retail
    //! server sent in it (`recordings/client/feature/isle/gadgets.jsonl`, the client's struct layer:
    //! every field widened to four bytes). Both sides are read into field values by the packet table's
    //! own field lists. Agent ids and item ids are this server's own: they must map one to one onto
    //! retail's.

    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use shared::packets::types::FieldKind;
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    use super::*;
    use crate::agents::{Agent, BodyRules, Unit};
    use crate::districts::{PeerView, Standing};
    use crate::maps::gadgets::GadgetSetup;
    use crate::maps::population::Population;
    use crate::server::protocol::tables;

    const RECORDING: &str = include_str!("../../../recordings/client/feature/isle/gadgets.jsonl");
    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/agents.json");
    const GADGETS: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/gadgets.json");
    const BODY: &str = include_str!("../../../config/flavors/Vanilla/World/body.json");

    /// The player's own agent here; retail's is 25.
    const ME: u32 = 900;
    /// The player's two hands here; retail's are items 248 and 249 (seq 206-207).
    const HANDS: (u32, u32) = (3001, 3002);

    /// One field's value.
    #[derive(Debug, Clone, PartialEq)]
    enum Val {
        N(u64),
        Units(Vec<u16>),
        Nested(u32, Vec<u32>),
    }

    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    /// A frame this server built, read by its table row. `0x005E`'s wire is a word and a byte
    /// (`chat_packets::chat_message_server`), which its row widens to two dwords.
    fn wire_values(frame: &[u8]) -> (u16, Vec<Val>) {
        let header = u16_at(frame, 0);
        if header == 0x005E {
            return (
                header,
                vec![
                    Val::N(u64::from(u16_at(frame, 2))),
                    Val::N(u64::from(frame[4])),
                ],
            );
        }
        let row = tables::lookup(header, false).expect("a server message");
        let mut at = 0;
        let mut values = Vec::new();
        let mut fields = row.fields.iter();
        while let Some(field) = fields.next() {
            match field.kind {
                FieldKind::MsgHeader => at += 2,
                FieldKind::MsgHeaderGame => at += 4,
                FieldKind::AgentId | FieldKind::Dword | FieldKind::Float => {
                    values.push(Val::N(u64::from(u32_at(frame, at))));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    values.push(Val::N(u64::from(u32_at(frame, at))));
                    values.push(Val::N(u64::from(u32_at(frame, at + 4))));
                    at += 8;
                }
                FieldKind::Byte => {
                    values.push(Val::N(u64::from(frame[at])));
                    at += 1;
                }
                FieldKind::Word => {
                    values.push(Val::N(u64::from(u16_at(frame, at))));
                    at += 2;
                }
                FieldKind::String16 => {
                    let count = usize::from(u16_at(frame, at));
                    values.push(Val::Units(
                        (0..count)
                            .map(|unit| u16_at(frame, at + 2 + unit * 2))
                            .collect(),
                    ));
                    at += 2 + count * 2;
                }
                FieldKind::NestedStruct => {
                    let count = usize::from(frame[at]);
                    let dwords: Vec<u32> = (0..count)
                        .map(|unit| u32_at(frame, at + 1 + unit * 4))
                        .collect();
                    values.push(Val::Nested(count as u32, dwords));
                    at += 1 + count * 4;
                    fields.next();
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        assert_eq!(
            at,
            frame.len(),
            "the frame {header:#06x} is exactly its fields"
        );
        (header, values)
    }

    /// A recorded struct, read by the same row.
    fn struct_values(header: u16, data: &[u8]) -> Vec<Val> {
        let row = tables::lookup(header, false).expect("a server message");
        let mut at = 0;
        let mut values = Vec::new();
        let mut fields = row.fields.iter();
        while let Some(field) = fields.next() {
            match field.kind {
                FieldKind::MsgHeader | FieldKind::MsgHeaderGame => at += 4,
                FieldKind::AgentId | FieldKind::Dword | FieldKind::Float => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    at += 4;
                }
                FieldKind::Byte => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFF)));
                    at += 4;
                }
                FieldKind::Word => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFFFF)));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    values.push(Val::N(u64::from(u32_at(data, at + 4))));
                    at += 8;
                }
                FieldKind::String16 => {
                    let capacity = usize::from(field.length);
                    let units: Vec<u16> = (0..capacity)
                        .map(|unit| u16_at(data, at + unit * 2))
                        .take_while(|unit| *unit != 0)
                        .collect();
                    values.push(Val::Units(units));
                    at += capacity * 2;
                }
                FieldKind::NestedStruct => {
                    // The sniffer's struct ends four bytes short (`Sight.rs`'s tests).
                    let count = if data.len() >= at + 4 {
                        u32_at(data, at)
                    } else {
                        0
                    };
                    let held = data.len().saturating_sub(at + 4) / 4;
                    values.push(Val::Nested(
                        count,
                        (0..held)
                            .map(|unit| u32_at(data, at + 4 + unit * 4))
                            .collect(),
                    ));
                    fields.next();
                    at = data.len();
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        values
    }

    /// The fields that name an agent (`false`) or an item (`true`), which are this server's own.
    fn id_positions(header: u16, values: &[Val]) -> Vec<(usize, bool)> {
        match header {
            0x009F if values[0] == Val::N(39) => vec![(1, false), (2, false)],
            0x009F | 0x00A2 => vec![(1, false)],
            0x0159 => vec![(0, true), (1, false)],
            0x0151 => vec![(1, true)],
            0x006F => vec![(0, false), (2, true)],
            0x00F1 | 0x003B | 0x0027 | 0x0021 | 0x002B | 0x00CF | 0x0115 | 0x0112 => {
                vec![(0, false)]
            }
            0x002A => vec![(0, false), (5, false)],
            0x0020 => vec![(0, false), (1, true)],
            0x0161 => vec![(0, true)],
            _ => Vec::new(),
        }
    }

    /// Retail's ids against this server's, one to one.
    #[derive(Default)]
    struct Ids {
        ours: HashMap<u64, u64>,
        theirs: HashMap<u64, u64>,
    }

    impl Ids {
        fn same(&mut self, recorded: u64, built: u64, item: bool) -> bool {
            if recorded == 0 || built == 0 {
                return recorded == built;
            }
            let space = if item { 1 << 40 } else { 0 };
            let (recorded, built) = (recorded | space, built | space);
            let forward = *self.ours.entry(recorded).or_insert(built);
            let back = *self.theirs.entry(built).or_insert(recorded);
            forward == built && back == recorded
        }
    }

    /// The recording's server messages, by seq.
    fn recorded() -> HashMap<u64, (u16, Vec<u8>)> {
        let mut out = HashMap::new();
        for line in RECORDING
            .lines()
            .filter(|line| line.starts_with("{\"seq\""))
        {
            let record: serde_json::Value = serde_json::from_str(line).expect("a record");
            if record["direction"] != "StoC" {
                continue;
            }
            let Some(hex) = record["data"].as_str() else {
                continue;
            };
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect();
            out.insert(
                record["seq"].as_u64().unwrap(),
                (record["header"].as_u64().unwrap() as u16, bytes),
            );
        }
        out
    }

    /// Compare built frames with the recorded seqs, one for one, field by field.
    fn compare(built: &[Vec<u8>], seqs: &[u64], ids: &mut Ids) {
        let recorded = recorded();
        let headers: Vec<String> = built
            .iter()
            .map(|frame| format!("{:#06x}", u16_at(frame, 0)))
            .collect();
        assert_eq!(
            built.len(),
            seqs.len(),
            "seq {seqs:?}: the message count, built {headers:?}"
        );
        for (frame, seq) in built.iter().zip(seqs) {
            let (header, ours) = wire_values(frame);
            let (recorded_header, data) = &recorded[seq];
            assert_eq!(header, *recorded_header, "seq {seq}: the message");
            let theirs = struct_values(header, data);
            assert_eq!(ours.len(), theirs.len(), "seq {seq}: the field count");
            let ids_at = id_positions(header, &theirs);
            for (index, (mine, retail)) in ours.iter().zip(theirs.iter()).enumerate() {
                match (mine, retail) {
                    (Val::N(mine), Val::N(retail)) if ids_at.iter().any(|(at, _)| *at == index) => {
                        let item = ids_at.iter().any(|(at, item)| *at == index && *item);
                        assert!(
                            ids.same(*retail, *mine, item),
                            "seq {seq} {header:#06x} field {index}: id {mine} for retail's {retail}"
                        );
                    }
                    (Val::Nested(count, mine), Val::Nested(recorded_count, retail)) => {
                        assert_eq!(count, recorded_count, "seq {seq}: the modifier count");
                        assert_eq!(
                            &mine[..retail.len()],
                            &retail[..],
                            "seq {seq}: the modifiers"
                        );
                    }
                    _ => assert_eq!(mine, retail, "seq {seq} {header:#06x} field {index}"),
                }
            }
        }
    }

    /// A copy of the isle with its population and gadgets, and the player loaded standing at `at`.
    struct Isle {
        copy: RunningCopy,
        outbox: UnboundedReceiver<Pushed>,
        now: Instant,
        population: Arc<Population>,
        portals: crate::maps::Portals,
    }

    impl Isle {
        fn new(at: (f32, f32)) -> Self {
            let population =
                Arc::new(Population::from_json(ISLE, 280).expect("the isle's population"));
            let setup =
                Arc::new(GadgetSetup::from_json(GADGETS, &population).expect("the isle's gadgets"));
            let rules = BodyRules::from_json(BODY).expect("the body numbers");
            let mut copy = RunningCopy::new(280, 1);
            let mut next = 500;
            copy.populate(
                population.clone(),
                || {
                    next += 1;
                    next
                },
                Some(&rules),
            );
            copy.set_gadgets(setup);
            let mut agent = Agent::new(ME, at, 0, (0.0, 1.0), 288.0);
            // The walk the client cut short before the use (seq 174: `0x002B [25, 1.0, 9]`).
            agent.move_type = 9;
            copy.place(1, agent);
            let (sending, outbox) = unbounded_channel();
            let now = Instant::now();
            copy.join(
                PeerView {
                    player_id: 1,
                    agent_id: ME,
                    name: "visitor".to_string(),
                    standing: Standing {
                        position: at,
                        plane: 0,
                        direction: (0.0, 1.0),
                    },
                    equipped: [0; 9],
                    displayed_rank: 0,
                    map_id: 280,
                    district: 1,
                },
                sending,
                now,
            );
            copy.give_unit(1, Unit::create(&rules, 20));
            let _ = copy.load_content(1);
            let mut isle = Self {
                copy,
                outbox,
                now,
                population,
                portals: crate::maps::Portals::empty(),
            };
            isle.drain();
            isle
        }

        /// This copy's agent for a recorded one.
        fn agent(&self, recorded: u32) -> u32 {
            let entry = self
                .population
                .agents
                .iter()
                .position(|entry| entry.recorded_agent == recorded)
                .expect("a recorded agent");
            self.copy
                .spawned()
                .iter()
                .find(|one| one.entry == entry)
                .unwrap()
                .agent_id
        }

        /// Everything pushed so far, thrown away.
        fn drain(&mut self) {
            while self.outbox.try_recv().is_ok() {}
        }

        /// Step the copy's clock by `ms`, 50 ms at a time, and answer the batches a gadget sent: the
        /// clock's ticks and the sight's creates are left out.
        fn run(&mut self, ms: u64) -> Vec<Vec<Vec<u8>>> {
            let end = self.now + Duration::from_millis(ms);
            let mut batches = Vec::new();
            while self.now < end {
                self.now = (self.now + Duration::from_millis(50)).min(end);
                self.copy.step(self.now, &self.portals, None);
                while let Ok(pushed) = self.outbox.try_recv() {
                    if let Pushed::Frames(frames) = pushed
                        && matches!(
                            u16_at(&frames[0], 0),
                            0x010E | 0x0151 | 0x00A1 | 0x0047 | 0x0115 | 0x00CF
                        )
                    {
                        batches.push(frames);
                    }
                }
            }
            batches
        }

        fn use_gadget(&mut self, recorded: u32, spare: u32) -> UseAnswer {
            let gadget = self.agent(recorded);
            self.copy.use_gadget(1, gadget, spare, self.now)
        }
    }

    /// The lever with the trebuchet broken: the walk to it (seq 33-34 has the same two messages as
    /// seq 182-183), then nothing on arrival; used again within reach, nothing at all (seq 76).
    #[test]
    fn the_lever_answers_nothing_while_the_trebuchet_is_broken() {
        let mut isle = Isle::new((-8666.1064, 4716.0947));
        let UseAnswer::Walking(walk) = isle.use_gadget(21, 950) else {
            panic!("out of reach, the player walks");
        };
        compare(&walk, &[182, 183], &mut Ids::default());
        assert!(isle.run(3000).is_empty(), "nothing on arrival");
        assert_eq!(
            isle.use_gadget(21, 951),
            UseAnswer::Used(Vec::new()),
            "seq 76"
        );
        assert_eq!(isle.copy.gadgets().state(0), Some("broken"));
    }

    /// The repair kit picked up (seq 137-149), carried to the lever (seq 182-183) and used there: the
    /// trebuchet repaired and the kit let go of (seq 204-211). Then loaded (seq 248-249), fired (seq
    /// 316-317), its effect 5.076 s on (seq 342) and its landing 7.1 s on (seq 400), with the sixteen
    /// bodies it struck counted.
    #[test]
    fn the_repair_kit_repairs_the_trebuchet_which_is_loaded_and_fired_as_recorded() {
        let mut isle = Isle::new((-8612.2949, 4610.1284));
        let mut ids = Ids::default();
        let kit = isle.agent(103);
        let picked = isle
            .copy
            .pick_up_bundle(1, kit, HANDS)
            .expect("the kit is a bundle");
        compare(
            &picked,
            &[137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 148, 149],
            &mut ids,
        );
        assert!(!isle.copy.is_bundle(kit), "off the ground");

        isle.copy.with_agent(1, |agent| {
            agent.adopt_exact((-8666.1064, 4716.0947), 0);
            agent.move_type = 9;
        });
        let UseAnswer::Walking(walk) = isle.use_gadget(21, 950) else {
            panic!("out of reach, the player walks");
        };
        compare(&walk, &[182, 183], &mut ids);
        let arrived = isle.run(3000);
        assert_eq!(arrived.len(), 1, "the use on arrival");
        compare(&arrived[0], &[204, 205, 206, 207, 208, 209, 211], &mut ids);
        assert!(isle.copy.gadgets().carried(1).is_none(), "the kit is gone");
        assert_eq!(
            isle.copy.with_agent(1, |agent| agent.speed_base),
            Some(288.0)
        );

        let UseAnswer::Used(load) = isle.use_gadget(21, 951) else {
            panic!("within reach");
        };
        compare(&load, &[248, 249], &mut ids);
        let UseAnswer::Used(fire) = isle.use_gadget(21, 952) else {
            panic!("within reach");
        };
        compare(&fire, &[316, 317], &mut ids);
        let effect = isle.run(5100);
        assert_eq!(effect.len(), 1, "the effect at the impact");
        compare(&effect[0], &[342], &mut ids);
        let landing = isle.run(2050);
        assert_eq!(landing.len(), 1, "the landing");
        compare(&landing[0], &[400], &mut ids);
        let landed = isle.copy.take_landed_shots();
        assert_eq!(landed.len(), 1);
        assert_eq!(landed[0].hits.len(), 16, "seq 384-399");
        assert_eq!(landed[0].health_fraction.to_bits(), 0xBFBC_8889);
        let mut expected: Vec<u32> = [
            33, 34, 35, 36, 37, 39, 40, 41, 43, 66, 67, 68, 70, 71, 72, 88,
        ]
        .iter()
        .map(|recorded| isle.agent(*recorded))
        .collect();
        expected.sort_unstable();
        let mut hits = landed[0].hits.clone();
        hits.sort_unstable();
        assert_eq!(hits, expected);
        assert_eq!(
            isle.use_gadget(21, 953),
            UseAnswer::Used(Vec::new()),
            "no use after the shot is recorded"
        );
    }

    /// The flag picked up (seq 505-519), dropped (seq 690-699) and picked up again (seq 722-736), then
    /// carried to the Obelisk Flag Stand: the capture (seq 804-817), the obelisk turning 30 s later
    /// (seq 1029-1032), and its Obelisk Lightning on the player half a second on and every 2.5 s
    /// (seq 1037-1040, 1057-1060).
    #[test]
    fn the_flag_captures_the_obelisk_which_turns_and_strikes_as_recorded() {
        let mut isle = Isle::new((-8820.8662, 4187.9126));
        let mut ids = Ids::default();
        let flag = isle.agent(24);
        let picked = isle
            .copy
            .pick_up_bundle(1, flag, HANDS)
            .expect("the flag is a bundle");
        compare(
            &picked,
            &[
                505, 506, 507, 508, 509, 510, 511, 512, 513, 514, 515, 516, 518, 519,
            ],
            &mut ids,
        );

        isle.copy
            .with_agent(1, |agent| agent.adopt_exact((-9635.4385, 4020.2383), 0));
        let dropped = isle
            .copy
            .drop_bundle(1, 960)
            .expect("the flag is droppable");
        compare(
            &dropped,
            &[690, 691, 693, 694, 695, 696, 697, 698, 699],
            &mut ids,
        );
        assert!(isle.copy.is_bundle(960));

        let again = isle
            .copy
            .pick_up_bundle(1, 960, HANDS)
            .expect("the dropped flag");
        compare(
            &again,
            &[
                722, 723, 724, 725, 726, 727, 728, 729, 730, 731, 732, 733, 735, 736,
            ],
            &mut ids,
        );

        // The retail walk to the stand is a leg and then 0x002A (seq 762, 778); here a straight 0x002A.
        let UseAnswer::Walking(_) = isle.use_gadget(19, 970) else {
            panic!("out of reach, the player walks");
        };
        // Walked 50 ms at a time until the capture, so the 30 s are counted from it.
        let mut captured = Vec::new();
        for _ in 0..80 {
            captured = isle.run(50);
            if !captured.is_empty() {
                break;
            }
        }
        assert_eq!(captured.len(), 1, "the capture on arrival");
        compare(
            &captured[0],
            &[
                804, 805, 806, 807, 808, 809, 811, 812, 813, 814, 815, 816, 817,
            ],
            &mut ids,
        );
        assert!(isle.copy.is_bundle(970), "a new flag at its spawn point");
        assert_eq!(isle.copy.gadgets().state(1), Some("captured"));

        let turned = isle.run(29_900);
        assert!(turned.is_empty(), "not before 30 s");
        let turned = isle.run(100);
        assert_eq!(turned.len(), 1, "the obelisk turns");
        compare(&turned[0], &[1029, 1030, 1031, 1032], &mut ids);
        assert_eq!(isle.copy.gadgets().state(1), Some("enemy"));

        let before = isle
            .copy
            .with_unit(1, |unit| (unit.health(), unit.max_health()))
            .unwrap();
        let struck = isle.run(600);
        assert_eq!(struck.len(), 1, "the first strike half a second on");
        compare(&struck[0], &[1037, 1038, 1039, 1040], &mut ids);
        let after = isle.copy.with_unit(1, |unit| unit.health()).unwrap();
        let loss = (-0.059_278_35_f32 * before.1 as f32).round() as i32;
        assert_eq!(
            after,
            before.0 + loss,
            "the body loses the recorded share of its maximum"
        );
        let next = isle.run(2500);
        assert_eq!(next.len(), 1, "the next 2.5 s on");
        compare(&next[0], &[1057, 1058, 1059, 1060], &mut ids);
    }

    /// A pickup of a population bundle takes it off the other clients by the copy's sight, and a new
    /// client is not created it.
    #[test]
    fn a_picked_up_bundle_is_no_longer_shown() {
        let mut isle = Isle::new((-8820.8662, 4187.9126));
        let flag = isle.agent(24);
        isle.copy.pick_up_bundle(1, flag, HANDS).expect("the flag");
        assert!(!isle.copy.gadgets().shown(flag));
        let (_, after) = isle.copy.load_content(1);
        let (before, _) = isle.copy.load_content(1);
        for frame in before.iter().chain(after.iter()) {
            if u16_at(frame, 0) == 0x0020 {
                assert_ne!(u32_at(frame, 2), flag, "the flag is not created again");
            }
        }
    }
}
