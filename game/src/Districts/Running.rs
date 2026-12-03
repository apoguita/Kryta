//! One running copy of a map: the bodies in it, who is told about them, and its one clock.
//!
//! Ported from `ASURA/crates/asura-world/src/instance.rs:93-403` - `Slot`, `Instance`, `step` - the
//! owner of a map's population that this tree had divided between a world-wide peer table and each
//! connection's own state. The reference's `Map` owns its objects the same way
//! (`src/server/game/Maps/Map.cpp:436-538`, `Map::Update`).
//!
//! A copy is plain data behind its own lock: the directory (`game/Districts/mod.rs`) holds one for each
//! copy it opened, a connection reaches the copy it entered and no other, and the world's update steps
//! the ones that are due (`World::update`). Time is handed in - nothing here reads a clock - so a copy
//! can be stepped by a test with no socket and no thread.
//!
//! Frames travel **plaintext** out of it: every session scrambles what it writes with its own cipher,
//! so only the session that owns a socket can put bytes on it.

use std::collections::HashMap;
use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use super::peers::{PeerView, Standing};
use crate::agents::{Adopted, Agent, BodyRules, Unit};
use crate::server::packets::{agent_packets, misc_packets};
use crate::terrain::pathfind::PathGraphs;
use crate::terrain::{Pos, Walk};

/// What the copy's gadgets are doing: their states, the bundles, and what a use started
/// (`game/src/Districts/Gadgets.rs`). A child of this module, because it runs against the copy's
/// bodies and sight.
#[path = "Gadgets.rs"]
pub mod gadgets;

// The copy's fights (`game/Combat/Fight.rs`): a child module, so it reaches the copy's bodies.
#[path = "Fighting.rs"]
mod fighting;

/// A straight piece of movement: where it began and where it ended.
pub type Segment = ((f32, f32), (f32, f32));

/// What a client's position report says (`GAME_CMSG_POSITION_UPDATE`, `0x803D`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Report {
    /// Where the client says its body is.
    pub position: (f32, f32),
    /// The plane it says it is on.
    pub plane: u16,
    /// The offset it is walking in.
    pub offset: (f32, f32),
    /// The movement type, 1 to 8.
    pub move_type: u8,
}

/// What a copy hands a connection to write, in the order it happened.
#[derive(Debug, Clone, PartialEq)]
pub enum Pushed {
    /// What another body did: an introduction, a farewell, a walk, a spoken line.
    Frames(Vec<Vec<u8>>),
    /// The clock's own frames: the elapsed time, then every waypoint a body crossed in that step. They
    /// are routine, which is why a connection reports them at trace level.
    Tick(Vec<Vec<u8>>),
    /// This connection's own body walked across a doorway in a step: the segment it walked. ASURA sends
    /// it on a channel of its own (`instance.rs:101`, `portal_outbox`); here it follows the tick that
    /// found it, which is the order this tree already wrote them in.
    Crossed(Segment),
}

/// What everyone else is told about a body, and the channel its own connection reads.
struct Told {
    name: String,
    equipped: [u32; 9],
    displayed_rank: u32,
    /// Where the body was said to stand when it joined: what an introduction names for a body that
    /// was never placed.
    standing: Standing,
    outbox: UnboundedSender<Pushed>,
    /// What this connection was told of the map's own agents (`Sight.rs`, the reference's
    /// `m_clientGUIDs`).
    known: super::sight::Known,
}

/// The last client-reported position checked for a doorway, and the segment between two finite
/// reports.
///
/// `ASURA/crates/asura-world/src/player.rs:43-74`: `portal_position` and `last_step`. The doorway test
/// is the wall the step crosses, so the pair is what a crossing needs - not the agent's position, which
/// a step of the clock may already have advanced. Steps of the clock never move it: a step can cross a
/// wall between reports, and that movement must remain in the next check.
#[derive(Debug, Clone, Copy, Default)]
struct PortalStep {
    position: (f32, f32),
    last_step: Option<Segment>,
}

/// What a walk request did (`RunningCopy::walk_to`).
#[derive(Debug, Clone, PartialEq)]
pub enum WalkAsked {
    /// The player has no body in this copy.
    NoBody,
    /// The body is walking: the frames that say so, which the others were told and the walker is to
    /// be. Empty when the finder's path had no point, which sends nothing.
    Walking(Vec<Vec<u8>>),
    /// There is no way there and no ground at all on the straight line toward it: the body stands
    /// still and is told so with a bare stop, which the others were told and the walker is to be
    /// (`recordings/client/feature/movement/click-unwalkable.jsonl` seq 528-533).
    Stopped(Vec<u8>),
    /// The map has no graph: the body stands still and nothing is sent.
    Standing {
        /// The agent that was asked to walk.
        agent_id: u32,
        /// Where it stands.
        from: Pos,
    },
}

/// What a position report did (`RunningCopy::report_position`).
#[derive(Debug, Clone, PartialEq)]
pub struct Reported {
    /// What the body's state did with the reported point.
    pub adopted: Adopted,
    /// Whether a walk of the server's own was running when the report arrived.
    pub walk_was_running: bool,
    /// The frames that answer it, which the others were told and the walker is to be.
    pub reply: Vec<Vec<u8>>,
}

/// One body in a copy (`instance.rs:93`, `Slot`).
struct Body {
    /// The agent the player drives, once the entry-point answer placed it.
    agent: Option<Agent>,
    /// The step its client's reports last made, for the doorway test.
    portal: PortalStep,
    /// `None` while its client is still loading: the clock does not walk it, nobody is told about it and
    /// it is sent nothing (`instance.rs:104-107`, `loading`).
    told: Option<Told>,
    /// What the body holds - its Health, Energy and what moves them (`game/Agents/Unit.rs`) - once the
    /// load gave it one. The clock runs it with the time that passed, as it walks the agent.
    unit: Option<Unit>,
}

/// One running copy of a map.
pub struct RunningCopy {
    map_id: u32,
    district: u32,
    bodies: HashMap<u32, Body>,
    /// The bodies no player owns, by agent id: the piping for an NPC and nothing more
    /// (`docs/port/26-simulation-contract.md`, "Where a map's content plugs in"). What such a body
    /// is, where it stands and where it walks is the map's configuration; nothing here states any of
    /// it; the map's population is put here by `populate`. Ordered, so the same inputs make the same step.
    unowned: std::collections::BTreeMap<u32, Agent>,
    /// The map's population, once the copy was given it (`game/Maps/Population.rs`).
    population: Option<std::sync::Arc<crate::maps::population::Population>>,
    /// Every agent of the population put in this copy, in creation order.
    spawned: Vec<super::sight::Spawned>,
    /// What each living one of them holds (`game/Agents/Unit.rs`), by agent id.
    units: std::collections::BTreeMap<u32, Unit>,
    /// When the clock last stepped, as the time it was handed. `None` before the first step.
    last_tick: Option<Instant>,
    /// What lies on this copy's ground, and the frames it owes a body later (`Ground.rs`).
    ground: super::ground::Ground,
    /// What the players' bodies carry between steps - their effects, their death - and the clock the
    /// map's effect areas pulse by (`game/Agents/Life.rs`).
    life: crate::agents::CopyLife,
    /// The skills its players use: their bars, casts and recharges (`game/Skills/Spell.rs`).
    casts: crate::skills::spell::Casts,
    /// What the map's gadgets are doing in this copy (`Gadgets.rs`).
    gadgets: gadgets::CopyGadgets,
    /// The players' attacks on the map's NPCs and what the NPCs go through in them (`game/Combat/Fight.rs`).
    fight: crate::combat::Fight,
}

impl RunningCopy {
    /// A copy with nobody in it.
    pub fn new(map_id: u32, district: u32) -> Self {
        Self {
            map_id,
            district,
            bodies: HashMap::new(),
            unowned: std::collections::BTreeMap::new(),
            population: None,
            spawned: Vec::new(),
            units: std::collections::BTreeMap::new(),
            last_tick: None,
            ground: super::ground::Ground::default(),
            life: crate::agents::CopyLife::default(),
            casts: crate::skills::spell::Casts::default(),
            gadgets: gadgets::CopyGadgets::default(),
            fight: crate::combat::Fight::default(),
        }
    }

    /// The map this copy runs.
    pub fn map_id(&self) -> u32 {
        self.map_id
    }

    /// Which district of it.
    pub fn district(&self) -> u32 {
        self.district
    }

    /// Stand a player's body in the copy: the body the entry-point answer names. Its client is still
    /// loading, so nobody is told yet.
    ///
    /// The first report is measured from here, not from nowhere: `portal_position` starts at the
    /// standing position the load put the agent on, so a step across a doorway at the entry point is a
    /// step (`ASURA/crates/asura-world/src/connection.rs:318-319`).
    pub fn place(&mut self, player_id: u32, agent: Agent) {
        let body = self.bodies.entry(player_id).or_insert(Body {
            agent: None,
            portal: PortalStep::default(),
            told: None,
            unit: None,
        });
        body.portal = PortalStep {
            position: agent.position,
            last_step: None,
        };
        body.agent = Some(agent);
    }

    /// Preserve the full reported movement even when steps of the clock advanced the agent meanwhile
    /// (`ASURA/crates/asura-world/src/player.rs:60-74`, `record_portal_step`): the segment between two
    /// finite client reports, and nothing at all when the client reported the same point again.
    pub fn record_portal_step(&mut self, player_id: u32, position: (f32, f32)) {
        if let Some(body) = self.bodies.get_mut(&player_id) {
            body.portal.last_step =
                (body.portal.position != position).then_some((body.portal.position, position));
            body.portal.position = position;
        }
    }

    /// Take the segment the doorway test consumes, if a report left one.
    pub fn take_portal_step(&mut self, player_id: u32) -> Option<Segment> {
        self.bodies.get_mut(&player_id)?.portal.last_step.take()
    }

    /// A body is asked to walk to a point (`GAME_CMSG_MOVE_TO_COORD`, `0x803E`).
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:710` (`handle_move_to_coord`), ported whole: the finder
    /// is asked for a path from where the agent stands; an empty path sends **nothing** (GWPS checks
    /// `0 < agent->waypoints.len`), and the answer is the finder's first waypoint - not the asked
    /// destination - because the client predicts a straight line and a straight line through a wall is
    /// what this message corrects. Everyone else is told where the agent is walking: GWPS broadcasts
    /// the same message (`agent.rs:849-855`, `GameSrv_BroadcastAgentMoveToPoint`), and a client that is
    /// not told keeps drawing the walker where it last stood.
    pub fn walk_to(&mut self, player_id: u32, to: Pos, graphs: &PathGraphs) -> WalkAsked {
        let map_id = self.map_id;
        let Some((agent_id, from)) = self.with_agent(player_id, |agent| (agent.agent_id, agent.here()))
        else {
            return WalkAsked::NoBody;
        };
        match graphs.walk(map_id as i32, from, to) {
            Walk::Found(waypoints) => {
                let waypoints = crate::agents::densify(waypoints, from, crate::agents::LIVE_CADENCE_STEP);
                let begun = self.with_agent(player_id, |agent| {
                    let speed = (agent.move_type != 1 || agent.move_speed != 1.0)
                        .then(|| agent_packets::agent_update_speed(agent_id, 1.0, 1));
                    agent.move_type = 1;
                    agent.move_speed = 1.0;
                    let first = agent.begin_walk(waypoints)?;
                    Some((
                        agent_packets::agent_move_to_point(
                            agent_id,
                            (first.pos.x, first.pos.y),
                            first.pos.plane,
                            agent.plane,
                        ),
                        speed,
                    ))
                });
                let Some((walk, speed)) = begun.flatten() else {
                    return WalkAsked::Walking(Vec::new());
                };
                let mut reply: Vec<Vec<u8>> = speed.into_iter().map(|(_, frame)| frame).collect();
                reply.push(walk.1);
                self.broadcast(player_id, &reply);
                WalkAsked::Walking(reply)
            }
            // A click the finder refuses is retail's, not ASURA's (which answers nothing): one leg on
            // the straight line toward the click, cut where the ground ends, and a stop when it is
            // walked (`click-unwalkable.jsonl` seq 407-469: `0x0029` to (-2523.2, -9014.5), 0.341 of
            // the way to the click, then `0x0028`); or, when that line has no ground at all, the stop
            // alone (seq 528-533). The leg is one `0x0029`, not divided into the cadence's points (seq
            // 413 is the only one before the stop), preceded by the speed only when it changed, as a
            // found walk is (`0x002B` [1, 1] at seq 142 for click A, none for click B).
            Walk::NoPath => match graphs.walk_straight(map_id as i32, from, to) {
                Walk::Found(leg) if !leg.is_empty() => {
                    let begun = self.with_agent(player_id, |agent| {
                        let speed = (agent.move_type != 1 || agent.move_speed != 1.0)
                            .then(|| agent_packets::agent_update_speed(agent_id, 1.0, 1));
                        agent.move_type = 1;
                        agent.move_speed = 1.0;
                        let first = agent.begin_walk(leg)?;
                        agent.motion.stop_on_arrival = true;
                        Some((
                            agent_packets::agent_move_to_point(
                                agent_id,
                                (first.pos.x, first.pos.y),
                                first.pos.plane,
                                agent.plane,
                            ),
                            speed,
                        ))
                    });
                    let Some((walk, speed)) = begun.flatten() else {
                        return WalkAsked::Walking(Vec::new());
                    };
                    let mut reply: Vec<Vec<u8>> = speed.into_iter().map(|(_, frame)| frame).collect();
                    reply.push(walk.1);
                    self.broadcast(player_id, &reply);
                    WalkAsked::Walking(reply)
                }
                _ => {
                    self.with_agent(player_id, |agent| agent.cancel_movement());
                    let stop = agent_packets::agent_stop_moving(agent_id).1;
                    self.broadcast(player_id, std::slice::from_ref(&stop));
                    WalkAsked::Stopped(stop)
                }
            },
            Walk::NoGraph => {
                self.with_agent(player_id, |agent| agent.cancel_movement());
                WalkAsked::Standing { agent_id, from }
            }
        }
    }

    /// A body turns by key (`GAME_CMSG_ROTATE_PLAYER`, `0x8040`, `[angle, amount]`, both floats carried
    /// as dwords): the copy keeps the facing, and the walker is answered `0x002E` with the angle it sent,
    /// bit for bit (`recordings/client/feature/movement/strafe-and-turn.jsonl` seq 1548-1555: `+inf`
    /// while turning, echoed as `+inf`; seq 1667: the final angle 2.2281, echoed). A finite angle is
    /// the new facing, as the unit vector a spawn angle is (`game/src/Maps/mod.rs:65`); `+inf` and
    /// `-inf` say only that the body is turning (Rurik, `authsrv.py:13654-13663`) and change nothing.
    ///
    /// Only the walker is answered: what the others are sent for a player's turn needs a recording
    /// with two clients (`docs/evidence/recordings-2026-12-02/items-and-movement.md`, question 17).
    pub fn turn(&mut self, player_id: u32, angle_bits: u32) -> Option<Vec<u8>> {
        self.with_agent(player_id, |agent| {
            agent.face_angle(f32::from_bits(angle_bits));
            agent_packets::agent_update_rotation(agent.agent_id, angle_bits).1
        })
    }

    /// A client says where its body is, and the offset it is walking in (`GAME_CMSG_POSITION_UPDATE`,
    /// `0x803D`).
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:887` (`handle_position_update`), ported whole: the report
    /// is adopted under its elapsed-time budget, a manual walk follows the offset through the map's
    /// connected cells (`walk_direction`), and the answer is the direction, the movement type and the
    /// destination - the live capture's own order (`agent.rs:1000-1029`). The step the report moved the
    /// body along is kept for the doorway test (`agent.rs:1038-1041`), and everyone else is told what
    /// the report made the agent do before the walker itself is (`agent.rs:1041-1042`).
    ///
    /// `now` is the time the report arrived, handed in: the budget is measured against it.
    pub fn report_position(
        &mut self,
        player_id: u32,
        report: Report,
        now: Instant,
        graphs: &PathGraphs,
    ) -> Option<Reported> {
        let Report {
            position,
            plane,
            offset,
            move_type,
        } = report;
        let map_id = self.map_id;
        let (adopted, walk_was_running, reply) = self.with_agent(player_id, |agent| {
            let walk_was_running = 0.0 < agent.motion.speed;
            let adopted = agent.adopt_report(position, plane, now);
            let reply = if adopted != Adopted::Refused {
                let from = agent.here();
                let walked = graphs.walk_direction(
                    map_id as i32,
                    from,
                    offset,
                    crate::terrain::pathfind::directional::DirectionalSettings::default(),
                );
                let waypoints = match walked {
                    Walk::Found(waypoints) => waypoints,
                    Walk::NoPath | Walk::NoGraph => Vec::new(),
                };
                let norm = (offset.0 * offset.0 + offset.1 * offset.1).sqrt();
                let direction = if norm > 0.0 {
                    (offset.0 / norm, offset.1 / norm)
                } else {
                    (0.0, 0.0)
                };
                agent.begin_manual_walk(waypoints, direction, move_type)
            } else {
                Vec::new()
            };
            (adopted, walk_was_running, reply)
        })?;
        let reply: Vec<Vec<u8>> = reply.into_iter().map(|(_, frame)| frame).collect();
        self.record_portal_step(player_id, position);
        if !reply.is_empty() {
            self.broadcast(player_id, &reply);
        }
        Some(Reported {
            adopted,
            walk_was_running,
            reply,
        })
    }

    /// A body stops walking (`GAME_CMSG_CANCEL_MOVEMENT`, `0x8028`).
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:1062` (`handle_cancel_movement`): the agent's own walk is
    /// cancelled - destination to where it stands, speed to zero - and every client is told it stopped
    /// with `0x0028`, the others before the walker (`agent.rs:1103-1104`). Answers the stop frame and
    /// whether a walk of the server's own was running.
    pub fn cancel_walk(&mut self, player_id: u32) -> Option<(Vec<u8>, bool)> {
        let (stop, was_walking) = self.with_agent(player_id, |agent| {
            let was_walking = 0.0 < agent.motion.speed;
            agent.cancel_movement();
            (agent_packets::agent_stop_moving(agent.agent_id), was_walking)
        })?;
        self.broadcast(player_id, std::slice::from_ref(&stop.1));
        Some((stop.1, was_walking))
    }

    /// The stopping point a cancel carries (`GAME_CMSG_LAST_POS_BEFORE_MOVE_CANCELED`, `0x8047`).
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:1117` (`handle_last_position`), ported whole: a
    /// correction within `ceiling` and on the same plane is taken, and the answer is the movement type
    /// 9 followed by a destination at that point; a refused correction sends **nothing at all**
    /// (`agent.rs:1108-1116`). The server's own copy stops walking either way. A correction is a
    /// movement the reports lagged behind, so it is kept for the doorway test the way a report is
    /// (`agent.rs:1175-1179`); a point that is not finite leaves no segment at all.
    ///
    /// Answers whether the correction was taken, and the frames that say so.
    pub fn stopping_point(
        &mut self,
        player_id: u32,
        position: (f32, f32),
        plane: u16,
        ceiling: f32,
    ) -> Option<(bool, Vec<Vec<u8>>)> {
        let (taken, reply) = self.with_agent(player_id, |agent| {
            let taken = agent.adopt_correction(position, plane, ceiling);
            let reply = if taken {
                agent.stop_manual_walk()
            } else {
                agent.stand_still();
                Vec::new()
            };
            (taken, reply)
        })?;
        if position.0.is_finite() && position.1.is_finite() {
            self.record_portal_step(player_id, position);
        } else if let Some(body) = self.bodies.get_mut(&player_id) {
            body.portal.last_step = None;
        }
        let reply: Vec<Vec<u8>> = reply.into_iter().map(|(_, frame)| frame).collect();
        if !reply.is_empty() {
            self.broadcast(player_id, &reply);
        }
        Some((taken, reply))
    }

    /// Put a body no player owns in the copy, keyed by its agent's id. The id is the caller's to
    /// draw, from the counter the players' ids come from (`World::allocate_player_id`), so no two
    /// bodies in a copy share one.
    ///
    /// Spawning alone tells no client: a body of the map's population is told by range
    /// (`RunningCopy::load_content`, `update_sight`), with retail's messages (`Sight.rs`).
    pub fn spawn(&mut self, agent: Agent) {
        self.unowned.insert(agent.agent_id, agent);
    }

    /// Take a body no player owns back out, answering whether it was there.
    pub fn despawn(&mut self, agent_id: u32) -> bool {
        self.unowned.remove(&agent_id).is_some()
    }

    /// Run something against a body no player owns: how it is given somewhere to walk.
    pub fn with_unowned<T>(&mut self, agent_id: u32, work: impl FnOnce(&mut Agent) -> T) -> Option<T> {
        self.unowned.get_mut(&agent_id).map(work)
    }

    /// Put a map's population in the copy, once: every entry gets an agent id from `allocate`, in the
    /// file's order - which is retail's creation order - and each living one a body no player owns
    /// ([`RunningCopy::spawn`]) with what it holds: its definition's level and, where a source states
    /// them, its Health and Energy (`Unit::create_creature`). `body` is `None` in a world that read no
    /// body numbers, and then no unit is made. A copy already populated is left as it is.
    pub fn populate(
        &mut self,
        population: std::sync::Arc<crate::maps::population::Population>,
        mut allocate: impl FnMut() -> u32,
        body: Option<&BodyRules>,
    ) {
        if self.population.is_some() {
            return;
        }
        for (index, entry) in population.agents.iter().enumerate() {
            let agent_id = allocate();
            let item_ids = match &entry.kind {
                crate::maps::population::Kind::Living { items, .. } => (0..items.len())
                    .map(|slot| super::sight::held_item_id(agent_id, slot))
                    .collect(),
                crate::maps::population::Kind::GroundItem { .. } => {
                    vec![super::sight::held_item_id(agent_id, 0)]
                }
                _ => Vec::new(),
            };
            if let crate::maps::population::Kind::Living {
                definition,
                level,
                speed,
                ..
            } = &entry.kind
            {
                self.spawn(Agent::new(
                    agent_id,
                    entry.position,
                    entry.plane,
                    entry.direction,
                    *speed,
                ));
                if let (Some(rules), Some(stated)) = (body, population.definition(*definition)) {
                    let level = level.unwrap_or(u32::from(stated.level));
                    self.units.insert(
                        agent_id,
                        Unit::create_creature(rules, level, stated.health, stated.energy),
                    );
                }
            }
            self.spawned.push(super::sight::Spawned {
                agent_id,
                entry: index,
                item_ids,
            });
        }
        self.population = Some(population);
    }

    /// The agents of the population put in this copy, in creation order.
    pub fn spawned(&self) -> &[super::sight::Spawned] {
        &self.spawned
    }

    /// What one of the copy's own living agents holds.
    pub fn unit_of(&self, agent_id: u32) -> Option<&Unit> {
        self.units.get(&agent_id)
    }

    /// The map's own agents a loading player is created with: those within their kind's range of where
    /// its body stands, split as a load sends them - the ones created before the player's own
    /// `0x0059`, and the ones after the load's `0x018E` (`isle-arrival-dialogue-gadgets.md` A.3:
    /// seq 1088-1116 and 1155-1375). The connection is from here told them; call it after
    /// [`RunningCopy::join`].
    pub fn load_content(&mut self, player_id: u32) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let mut before = Vec::new();
        let mut after = Vec::new();
        let Some(population) = self.population.clone() else {
            return (before, after);
        };
        let Some(here) = self
            .bodies
            .get(&player_id)
            .and_then(|body| body.agent.as_ref())
            .map(|agent| agent.position)
        else {
            return (before, after);
        };
        let Self {
            bodies,
            spawned,
            unowned,
            gadgets,
            ..
        } = self;
        let Some(told) = bodies.get_mut(&player_id).and_then(|body| body.told.as_mut()) else {
            return (before, after);
        };
        for one in spawned.iter() {
            let entry = &population.agents[one.entry];
            let standing = standing_of(entry, unowned.get(&one.agent_id));
            if distance(here, standing.position) > super::sight::range_of(&population, entry)
                || !gadgets.shown(one.agent_id)
            {
                continue;
            }
            let frames = super::sight::create_frames(&population, one, standing, &mut told.known);
            match entry.load_phase {
                crate::maps::population::LoadPhase::BeforePlayer => before.extend(frames),
                crate::maps::population::LoadPhase::AfterLoadFinish => after.extend(frames),
            }
        }
        (before, after)
    }

    /// Tell every loaded connection of the map's own agents that came into range of its body or went
    /// out of it since: an agent within its kind's range is created, and one beyond it removed with a
    /// lone `0x0021` (`isle-arrival-dialogue-gadgets.md` A.5; the reference's
    /// `Player::UpdateVisibilityOf`). Answers nothing: the frames go to each connection's outbox.
    pub fn update_sight(&mut self) {
        let Some(population) = self.population.clone() else {
            return;
        };
        let Self {
            bodies,
            spawned,
            unowned,
            gadgets,
            ..
        } = self;
        for body in bodies.values_mut() {
            let (Some(agent), Some(told)) = (body.agent.as_ref(), body.told.as_mut()) else {
                continue;
            };
            let here = agent.position;
            let mut frames = Vec::new();
            for one in spawned.iter() {
                let entry = &population.agents[one.entry];
                let standing = standing_of(entry, unowned.get(&one.agent_id));
                let within = distance(here, standing.position)
                    <= super::sight::range_of(&population, entry)
                    && gadgets.shown(one.agent_id);
                let created = told.known.created.contains(&one.agent_id);
                if within && !created {
                    frames.extend(super::sight::create_frames(
                        &population,
                        one,
                        standing,
                        &mut told.known,
                    ));
                } else if !within && created {
                    told.known.created.remove(&one.agent_id);
                    frames.push(agent_packets::world_remove_agent(one.agent_id).1);
                }
            }
            if !frames.is_empty() {
                let _ = told.outbox.send(Pushed::Frames(frames));
            }
        }
    }

    /// Give a player's body what it holds: its Health and Energy (`game/Agents/Unit.rs`).
    pub fn give_unit(&mut self, player_id: u32, unit: Unit) {
        if let Some(body) = self.bodies.get_mut(&player_id) {
            body.unit = Some(unit);
        }
    }

    /// Run something against what one player's body holds, when it holds anything.
    pub fn with_unit<T>(&mut self, player_id: u32, work: impl FnOnce(&mut Unit) -> T) -> Option<T> {
        self.bodies
            .get_mut(&player_id)
            .and_then(|body| body.unit.as_mut())
            .map(work)
    }

    /// Run something against one player's agent, when it has one (`instance.rs:233`, `with_slot`).
    pub fn with_agent<T>(&mut self, player_id: u32, work: impl FnOnce(&mut Agent) -> T) -> Option<T> {
        self.bodies
            .get_mut(&player_id)
            .and_then(|body| body.agent.as_mut())
            .map(work)
    }

    /// A player's client has its load block: the body is now told to the others, walked by the clock and
    /// sent what happens. Answers **everyone else already told**, which is who it has to be introduced
    /// to (`instance.rs:257-264`, `others`).
    ///
    /// `now` restarts the clock when this is the first told body, so the first tick it is sent carries
    /// one interval and not however long the copy stood empty.
    pub fn join(&mut self, view: PeerView, outbox: UnboundedSender<Pushed>, now: Instant) -> Vec<PeerView> {
        let others = self.others(view.player_id);
        if !self.bodies.values().any(|body| body.told.is_some()) {
            self.last_tick = Some(now);
        }
        self.bodies
            .entry(view.player_id)
            .or_insert(Body {
                agent: None,
                portal: PortalStep::default(),
                told: None,
                unit: None,
            })
            .told = Some(Told {
            name: view.name,
            equipped: view.equipped,
            displayed_rank: view.displayed_rank,
            standing: view.standing,
            outbox,
            known: super::sight::Known::default(),
        });
        others
    }

    /// Everyone told in this copy except one player, as plain data.
    pub fn others(&self, player_id: u32) -> Vec<PeerView> {
        let mut found: Vec<PeerView> = self
            .bodies
            .iter()
            .filter(|(id, _)| **id != player_id)
            .filter_map(|(id, body)| self.view(*id, body))
            .collect();
        found.sort_by_key(|peer| peer.player_id);
        found
    }

    /// A body as a joining player is told it: where its agent stands **now**, not where it entered
    /// (`instance.rs:249-255`, `standing`, and `PeerView::from`, which reads the live agent).
    fn view(&self, player_id: u32, body: &Body) -> Option<PeerView> {
        let told = body.told.as_ref()?;
        let standing = match body.agent.as_ref() {
            Some(agent) => Standing {
                position: agent.position,
                plane: agent.plane,
                direction: agent.facing,
            },
            None => told.standing,
        };
        Some(PeerView {
            player_id,
            agent_id: body.agent.as_ref().map_or(player_id, |agent| agent.agent_id),
            name: told.name.clone(),
            standing,
            equipped: told.equipped,
            displayed_rank: told.displayed_rank,
            map_id: self.map_id,
            district: self.district,
        })
    }

    /// Take a player back out, answering its view when the others had been told about it.
    pub fn leave(&mut self, player_id: u32) -> Option<PeerView> {
        let body = self.bodies.remove(&player_id)?;
        self.life.forget(player_id);
        self.casts.forget(player_id);
        self.gadgets.forget(player_id);
        self.fight.forget(player_id);
        self.view(player_id, &body)
    }

    /// Remember a new displayed title for players who join this copy later.
    pub fn set_displayed_rank(&mut self, player_id: u32, rank: u32) {
        if let Some(told) = self
            .bodies
            .get_mut(&player_id)
            .and_then(|body| body.told.as_mut())
        {
            told.displayed_rank = rank;
        }
    }

    /// Push frames to everyone told in this copy except one player (`instance.rs:266-276`,
    /// `broadcast`). A closed channel is a session that has gone: its own task takes its body out, so a
    /// failed send is not an error here.
    pub fn broadcast(&self, except: u32, frames: &[Vec<u8>]) {
        for (_, told) in self.told().filter(|(id, _)| *id != except) {
            let _ = told.outbox.send(Pushed::Frames(frames.to_vec()));
        }
    }

    /// How many bodies are in the copy, loading ones included.
    pub fn len(&self) -> usize {
        self.bodies.len()
    }

    /// Whether nobody is in the copy.
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }

    fn told(&self) -> impl Iterator<Item = (u32, &Told)> {
        self.bodies
            .iter()
            .filter_map(|(id, body)| body.told.as_ref().map(|told| (*id, told)))
    }

    /// One step of the copy's clock (`instance.rs:290-388`, `Instance::step`; `GameSrv_WorldTick`):
    /// every told body is walked by the time that passed, each is told that time, and a waypoint a
    /// body crossed is told to **every** told player, the walker included (`instance.rs:373-386`: "a
    /// crossed waypoint is a new destination, and every client is drawing this agent from the last
    /// destination it was told"). It is what a live server does for a body an observer watches
    /// (`recordings/client/feature/movement/alternating-live.jsonl`, agent 382, seq 26-241: one
    /// `0x0029` for each leg), and it is the owner's rule that the others see the walk the walker
    /// sees (`docs/game-rules.md`, R96).
    ///
    /// The announced number is the **real** time since the previous step, not a counter: a client
    /// advances its own copy of every agent by it (`instance.rs:369`).
    ///
    /// **The doorway is tested on the segment the advance walked** - `before` to `after`, both this
    /// server's own copy - and a crossing goes to the connection whose body it is, after the tick that
    /// found it.
    ///
    /// **What a body holds runs by the same time**: each told body's Health and Energy regenerate by
    /// their pips (`Unit::regenerate`, the reference's `Player::RegenerateAll` called from its
    /// `Player::Update`). What a client is told as these change is `step_life`, which the world runs
    /// after this step (`game/Agents/Life.rs`). `body` is `None` in a world that read no
    /// body numbers, and then nothing regenerates.
    pub fn step(&mut self, now: Instant, portals: &crate::maps::Portals, body: Option<&BodyRules>) {
        let Some(last) = self.last_tick.replace(now) else {
            return;
        };
        let elapsed = now.saturating_duration_since(last);
        let delta = elapsed.as_secs_f32();

        if let Some(rules) = body {
            let elapsed_ms = u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX);
            for told in self.bodies.values_mut().filter(|told| told.told.is_some()) {
                if let Some(unit) = told.unit.as_mut() {
                    unit.regenerate(rules, elapsed_ms);
                }
            }
        }

        // The bodies no player owns are walked by the same clock, and nothing is said of them.
        for agent in self.unowned.values_mut() {
            agent.advance(delta);
        }

        // Advance every agent first, so the announcements below carry where each one is now. In id
        // order, so the same inputs make the same step.
        let mut walking: Vec<u32> = self
            .bodies
            .iter()
            .filter(|(_, body)| body.told.is_some() && body.agent.is_some())
            .map(|(id, _)| *id)
            .collect();
        walking.sort_unstable();
        let mut walks: Vec<Vec<u8>> = Vec::new();
        let mut crossings: Vec<(u32, Segment)> = Vec::new();
        for player_id in walking {
            let Some(agent) = self
                .bodies
                .get_mut(&player_id)
                .and_then(|body| body.agent.as_mut())
            else {
                continue;
            };
            let before = agent.position;
            let waypoint = agent.advance(delta);
            let after = agent.position;
            if before != after && portals.crossed(self.map_id, before, after).is_some() {
                crossings.push((player_id, (before, after)));
            }
            if let Some(waypoint) = waypoint {
                walks.push(
                    agent_packets::agent_move_to_point(
                        agent.agent_id,
                        (waypoint.pos.x, waypoint.pos.y),
                        waypoint.pos.plane,
                        agent.plane,
                    )
                    .1,
                );
            }
            // A click cut short where the ground ends is stopped when its leg is walked
            // (`click-unwalkable.jsonl` seq 469), and every told player hears it as it heard the leg.
            if agent.motion.stop_on_arrival && agent.motion.speed == 0.0 {
                agent.motion.stop_on_arrival = false;
                walks.push(agent_packets::agent_stop_moving(agent.agent_id).1);
            }
        }

        let tick = misc_packets::world_simulation_tick(u32::try_from(elapsed.as_millis()).unwrap_or(u32::MAX));
        for (_, told) in self.told() {
            let mut frames = vec![tick.clone()];
            frames.extend(walks.iter().cloned());
            let _ = told.outbox.send(Pushed::Tick(frames));
        }
        for (player_id, segment) in crossings {
            if let Some(told) = self
                .bodies
                .get(&player_id)
                .and_then(|body| body.told.as_ref())
            {
                let _ = told.outbox.send(Pushed::Crossed(segment));
            }
        }
        self.deliver_owed(now);
        // The gadgets: a use walked to, the timers, the shots and the pulses (`Gadgets.rs`).
        self.step_gadgets(now);

        // What each connection is told of the map's own agents follows where its body now stands.
        self.update_sight();
    }
}

/// The ground of a copy: what a drop leaves and a pickup takes (`game/src/Districts/Ground.rs`).
impl RunningCopy {
    /// Put an item on this copy's ground.
    pub fn put_ground_item(&mut self, item: super::ground::GroundItem) {
        self.ground.put(item);
    }

    /// Take an item off this copy's ground, when the agent is one lying on it.
    pub fn take_ground_item(&mut self, agent_id: u32) -> Option<super::ground::GroundItem> {
        self.ground.take(agent_id)
    }

    /// The item an agent is, when it lies on this copy's ground.
    pub fn ground_item(&self, agent_id: u32) -> Option<&super::ground::GroundItem> {
        self.ground.get(agent_id)
    }

    /// Owe one player's connection these frames at `due`: the copy's clock hands them over at the
    /// first step that reaches it.
    pub fn owe(&mut self, due: Instant, player_id: u32, frames: Vec<Vec<u8>>) {
        self.ground.owe(due, player_id, frames);
    }

    /// Hand every owed frame that has fallen due to its body's connection. A body that has left is
    /// owed nothing any more.
    fn deliver_owed(&mut self, now: Instant) {
        for (player_id, frames) in self.ground.due(now) {
            if let Some(told) = self
                .bodies
                .get(&player_id)
                .and_then(|body| body.told.as_ref())
            {
                let _ = told.outbox.send(Pushed::Frames(frames));
            }
        }
    }

    /// What the players' bodies go through in a step, after the clock's own (`step`): the map's effect
    /// areas, the effects whose time ran out, what each client is told of its Health, a death and a
    /// return (`game/Agents/Life.rs`, the reference's `Player::Update` for these parts). Each told body
    /// that holds a `Unit` is stepped, in id order; its frames go to its own client only, as the
    /// recordings are each the body's own client (`docs/evidence/recordings-2026-12-02/
    /// isle-conditions-torches-death.md`). A body put at a resurrection point has its doorway step
    /// forgotten, so the jump is not a walk across a wall.
    ///
    /// `setup` is the map's effect areas and resurrection points, `None` for a map with neither; `body`
    /// is `None` in a world that read no body numbers, and then nothing is done.
    pub fn step_life(
        &mut self,
        now: Instant,
        setup: Option<&crate::agents::LifeSetup>,
        body: Option<&BodyRules>,
        effects: &crate::agents::EffectRules,
    ) {
        let Some(body) = body else {
            return;
        };
        let Some(pulses) = self.life.advance(now, setup) else {
            return;
        };
        self.step_life_by(&pulses, setup, body, effects);
    }

    /// `step_life` with the copy's clock already advanced: what a test drives by milliseconds.
    pub fn step_life_by(
        &mut self,
        pulses: &crate::agents::life::Pulses,
        setup: Option<&crate::agents::LifeSetup>,
        body: &BodyRules,
        effects: &crate::agents::EffectRules,
    ) {
        let rules = crate::agents::LifeRules { body, effects, setup };
        let mut players: Vec<u32> = self
            .bodies
            .iter()
            .filter(|(_, body)| body.told.is_some() && body.agent.is_some() && body.unit.is_some())
            .map(|(id, _)| *id)
            .collect();
        players.sort_unstable();
        for player_id in players {
            let Some(held) = self.bodies.get_mut(&player_id) else {
                continue;
            };
            let (Some(unit), Some(agent)) = (held.unit.as_mut(), held.agent.as_mut()) else {
                continue;
            };
            let stepped = self.life.step_player(player_id, pulses, unit, agent, rules);
            if let Some(position) = stepped.moved_to {
                held.portal = PortalStep {
                    position,
                    last_step: None,
                };
            }
            if let Some(told) = held.told.as_ref()
                && !stepped.frames.is_empty()
            {
                let _ = told.outbox.send(Pushed::Frames(stepped.frames));
            }
        }
        self.step_casts(pulses.now_ms, rules);
    }

    /// The bodies' clock, to advance by hand in a test.
    pub fn life_mut(&mut self) -> &mut crate::agents::CopyLife {
        &mut self.life
    }
}

/// What a use of a skill did: the order's frames for the caster's client, and what of the skill was
/// left out, for the log.
#[derive(Debug, Clone, PartialEq)]
pub struct Used {
    /// The frames of the order (`0x00E4` ...; for an instant skill the whole batch).
    pub frames: Vec<Vec<u8>>,
    /// What the use does not carry out, in words, when it leaves anything out.
    pub left_out: Vec<String>,
}

/// The skills a copy's players use (`game/Skills/Spell.rs`): the reference's `Spell` runs against the
/// map's own units in the same way (`Map::Update` -> `Unit::Update` -> `Spell::update`).
impl RunningCopy {
    /// Give a player's body a bar to use skills from; until then the bar is the load's
    /// (`spell::LOAD_SKILLBAR`).
    pub fn set_skillbar(&mut self, player_id: u32, bar: [u32; 8]) {
        self.casts.set_bar(player_id, bar);
    }

    /// Put a body no player owns in the copy with what it holds: a creature a skill can land on.
    pub fn give_creature(&mut self, agent: Agent, unit: Unit) {
        self.units.insert(agent.agent_id, unit);
        self.spawn(agent);
    }

    /// A player uses one of its skills (`GAME_CMSG_USE_SKILL`, `0x8046`; `Spell::prepare`): checked,
    /// and begun on the copy's clock. The order's frames are the answer, for the caster's own client;
    /// the steps after it go to that client's outbox as the clock reaches them (`step_casts`).
    pub fn use_skill(
        &mut self,
        player_id: u32,
        used: crate::skills::spell::UseSkill,
        skills: &crate::skills::Catalog,
        rules: crate::agents::LifeRules<'_>,
    ) -> Result<Used, crate::skills::spell::Refusal> {
        use crate::skills::spell::{EffectOn, Refusal};
        let now = self.life.now_ms();
        let skill = skills.get(used.skill).ok_or(Refusal::UnknownSkill)?;
        let target_alive = if used.target == 0 {
            None
        } else if let Some(unit) = self.units.get(&used.target) {
            Some(!unit.is_dead())
        } else {
            self.bodies
                .values()
                .find(|body| body.agent.as_ref().is_some_and(|agent| agent.agent_id == used.target))
                .and_then(|body| body.unit.as_ref())
                .map(|unit| !unit.is_dead())
        };
        let Self { bodies, casts, .. } = self;
        let body = bodies.get_mut(&player_id).ok_or(Refusal::NoBody)?;
        let (Some(agent), Some(unit)) = (body.agent.as_ref(), body.unit.as_mut()) else {
            return Err(Refusal::NoBody);
        };
        let (mut frames, cast) = casts.begin(
            player_id,
            agent.agent_id,
            used,
            &skill.client,
            unit,
            target_alive,
            now,
        )?;

        let mut left_out = Vec::new();
        match rules.effects.kind(used.skill) {
            None => left_out.push(
                "its effect is not applied: the world's effects.json holds no row for it".to_string(),
            ),
            Some(kind) => {
                if cast.duration.is_none() {
                    left_out.push(
                        "its effect is not applied: its record states no duration in seconds"
                            .to_string(),
                    );
                } else if let EffectOn::Target(target) = cast.effect_on
                    && !self.units.contains_key(&target)
                {
                    left_out.push(format!(
                        "its effect is not applied: agent {target} is a player, and an effect from another's skill is not built"
                    ));
                }
                if !kind.unheld.is_empty() {
                    left_out.push(format!(
                        "its effect leaves out what the body does not hold: {}",
                        kind.unheld.join(", ")
                    ));
                }
            }
        }
        if let Some(does) = skill.does.as_ref() {
            let other: Vec<&str> = does
                .clauses
                .iter()
                .map(|clause| clause.does.is.as_str())
                .filter(|does| *does != "put_lasting_effect")
                .collect();
            if !other.is_empty() {
                left_out.push(format!(
                    "its other clauses are not run: {}",
                    other.join(", ")
                ));
            }
        }

        if cast.instant
            && let Some(cast) = self.casts.land_at_once(player_id)
        {
            frames.extend(self.landing(player_id, &cast, rules));
        }
        Ok(Used { frames, left_out })
    }

    /// A cast lands: what comes before its effect, the effect on the body it goes on, and what comes
    /// after (`spell::landing_head`, `spell::landing_tail`).
    fn landing(
        &mut self,
        player_id: u32,
        cast: &crate::skills::spell::Cast,
        rules: crate::agents::LifeRules<'_>,
    ) -> Vec<Vec<u8>> {
        use crate::skills::spell::{self, EffectOn};
        let mut frames = spell::landing_head(cast);
        if let Some(seconds) = cast.duration {
            let Self {
                bodies,
                life,
                units,
                unowned,
                ..
            } = self;
            match cast.effect_on {
                EffectOn::Caster => {
                    if let Some(body) = bodies.get_mut(&player_id)
                        && let (Some(unit), Some(agent)) = (body.unit.as_mut(), body.agent.as_mut())
                    {
                        frames.extend(life.put_on(
                            player_id,
                            cast.skill,
                            cast.rank,
                            seconds as f32,
                            unit,
                            agent,
                            rules,
                        ));
                    }
                }
                EffectOn::Target(target) => {
                    if let (Some(unit), Some(agent)) = (units.get_mut(&target), unowned.get_mut(&target)) {
                        frames.extend(life.put_on_creature(
                            player_id,
                            cast.skill,
                            cast.rank,
                            seconds as f32,
                            unit,
                            agent,
                            rules,
                        ));
                    }
                }
            }
        }
        frames.extend(spell::landing_tail(cast));
        frames
    }

    /// The casts' steps the clock reached (`Spell::update`), and the creatures' effects that ran out,
    /// each to the client of the player it belongs to.
    fn step_casts(&mut self, now_ms: u64, rules: crate::agents::LifeRules<'_>) {
        use crate::skills::spell::{self, Due};
        for (player_id, due) in self.casts.due(now_ms) {
            let frames = match due {
                Due::Land(cast) => self.landing(player_id, &cast, rules),
                Due::Complete(cast) => spell::complete(&cast),
                Due::Recharged(agent, skill, copy) => vec![spell::recharged(agent, skill, copy)],
            };
            self.tell(player_id, frames);
        }
        let Self {
            life,
            units,
            unowned,
            ..
        } = self;
        for (player_id, frames) in life.step_creatures(now_ms, units, unowned, rules) {
            self.tell(player_id, frames);
        }
    }

    /// Push frames to one player's client, when it is told anything.
    fn tell(&self, player_id: u32, frames: Vec<Vec<u8>>) {
        if frames.is_empty() {
            return;
        }
        if let Some(told) = self.bodies.get(&player_id).and_then(|body| body.told.as_ref()) {
            let _ = told.outbox.send(Pushed::Frames(frames));
        }
    }
}

/// Where one of the copy's own agents stands: a living one where its body is now, every other kind
/// where its entry puts it.
fn standing_of(
    entry: &crate::maps::population::Entry,
    body: Option<&Agent>,
) -> super::sight::Standing {
    match body {
        Some(agent) => super::sight::Standing {
            position: agent.position,
            plane: agent.plane,
            direction: agent.facing,
        },
        None => super::sight::Standing {
            position: entry.position,
            plane: entry.plane,
            direction: entry.direction,
        },
    }
}

/// The distance between two points of the map.
fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::sync::mpsc::unbounded_channel;

    fn view(player_id: u32) -> PeerView {
        PeerView {
            player_id,
            agent_id: player_id,
            name: format!("player {player_id}"),
            standing: Standing {
                position: (1.0, 2.0),
                plane: 0,
                direction: (0.0, 1.0),
            },
            equipped: [0u32; 9],
            displayed_rank: 0,
            map_id: 148,
            district: 1,
        }
    }

    fn tick_of(pushed: Pushed) -> (u32, usize) {
        match pushed {
            Pushed::Tick(frames) => {
                let tick = &frames[0];
                assert_eq!(&tick[..2], &[0x1E, 0x00], "a world simulation tick");
                (
                    u32::from_le_bytes([tick[2], tick[3], tick[4], tick[5]]),
                    frames.len(),
                )
            }
            other => panic!("not a tick: {other:?}"),
        }
    }

    #[test]
    fn joining_answers_the_others_and_each_is_told_only_its_copys_news() {
        let now = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let (tx1, mut rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        assert!(copy.join(view(1), tx1, now).is_empty(), "nobody was here first");
        let seen: Vec<u32> = copy.join(view(2), tx2, now).iter().map(|peer| peer.player_id).collect();
        assert_eq!(seen, vec![1]);

        copy.broadcast(1, &[vec![0x3C, 0x00]]);
        assert!(rx1.try_recv().is_err(), "the sender is not told its own news");
        assert_eq!(rx2.try_recv(), Ok(Pushed::Frames(vec![vec![0x3C, 0x00]])));

        assert_eq!(copy.leave(1).map(|peer| peer.player_id), Some(1));
        assert!(copy.others(2).is_empty());
    }

    #[test]
    fn a_body_still_loading_is_neither_introduced_nor_walked_nor_ticked() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let mut agent = Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0);
        agent.set_destination(Pos {
            x: 1000.0,
            y: 0.0,
            plane: 0,
        });
        copy.place(1, agent);
        let (tx2, mut rx2) = unbounded_channel();
        assert!(copy.join(view(2), tx2, start).is_empty(), "a loading body is not introduced");

        let portals = crate::maps::Portals::empty();
        copy.step(start + Duration::from_millis(100), &portals, None);
        assert_eq!(tick_of(rx2.try_recv().expect("the told body is ticked")), (100, 1));
        assert_eq!(
            copy.with_agent(1, |agent| agent.position),
            Some((0.0, 0.0)),
            "the loading body did not move"
        );
    }

    #[test]
    fn a_step_walks_every_told_body_and_tells_everyone_the_waypoint_it_crossed() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let mut agent = Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0);
        let waypoint = |x: f32| crate::terrain::Waypoint {
            pos: crate::terrain::Pos { x, y: 0.0, plane: 0 },
            trap_id: 0,
        };
        agent.begin_walk(vec![waypoint(10.0), waypoint(500.0)]);
        copy.place(1, agent);
        let (tx1, mut rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        copy.join(view(1), tx1, start);
        copy.join(view(2), tx2, start);

        let portals = crate::maps::Portals::empty();
        copy.step(start + Duration::from_millis(100), &portals, None);
        // 28.8 units in 100 ms: past the first point, so the second is announced - to the walker and
        // to the player watching it (R96).
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 2));
        assert_eq!(tick_of(rx2.try_recv().unwrap()), (100, 2));
        let at = copy.with_agent(1, |agent| agent.position).unwrap();
        assert!((at.0 - 28.8).abs() < 0.01, "the body walked its speed: {at:?}");
    }

    /// The copy's clock decides a doorway: `instance.rs:290-308` advances the agent and tests the
    /// segment **the advance walked**, so a walk that carries the character into an arch is crossed by
    /// the server's own copy - no client report has to straddle the wall.
    #[test]
    fn a_step_crosses_a_doorway_its_own_walk_reached() {
        let arch = crate::maps::Arch {
            from_map: 148,
            idx: 0,
            to_map: Some(146),
            // The wall map 148 states, as `data/sql/base/db_world/0012-map-content.sql` holds it.
            from: (7523.469, 5129.551),
            to: (7055.75, 5592.349),
        };
        let portals = crate::maps::Portals::new(vec![arch], 250.0);
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let mut agent = Agent::new(1, (7277.4, 5417.9), 0, (1.0, 0.0), 288.0);
        agent.begin_walk(vec![crate::terrain::Waypoint {
            pos: crate::terrain::Pos {
                x: 7184.3,
                y: 5307.3,
                plane: 0,
            },
            trap_id: 0,
        }]);
        copy.place(1, agent);
        let (tx1, mut rx1) = unbounded_channel();
        copy.join(view(1), tx1, start);

        copy.step(start + Duration::from_millis(500), &portals, None);
        tick_of(rx1.try_recv().expect("the tick comes first"));
        match rx1.try_recv().expect("then the crossing") {
            Pushed::Crossed((from, to)) => {
                assert!(from != to, "the segment is the advance's own");
                assert!(
                    portals
                        .crossed(148, from, to)
                        .is_some_and(|crossed| crossed.to_map == Some(146)),
                    "and it is the arch that leads to 146"
                );
            }
            other => panic!("not a crossing: {other:?}"),
        }
    }

    /// `ASURA/crates/asura-world/src/player.rs:60-74`: the doorway test consumes the segment between two
    /// finite reports, once, and a point reported twice is not a step at all. A step of the clock
    /// between the reports must not shorten it, which is why the segment is kept beside the agent.
    #[test]
    fn a_reported_step_is_the_segment_between_two_reports_and_is_consumed_once() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let mut agent = Agent::new(1, (7277.4, 5417.9), 0, (1.0, 0.0), 288.0);
        agent.set_destination(Pos {
            x: 7000.0,
            y: 5417.9,
            plane: 0,
        });
        copy.place(1, agent);
        let (tx1, _rx1) = unbounded_channel();
        copy.join(view(1), tx1, start);

        copy.record_portal_step(1, (7277.4, 5417.9));
        assert!(copy.take_portal_step(1).is_none(), "the same point is not a step");

        // The clock walks the agent between the two reports; the reported segment is untouched.
        copy.step(start + Duration::from_millis(100), &crate::maps::Portals::empty(), None);
        copy.record_portal_step(1, (7184.3, 5307.3));
        assert_eq!(
            copy.take_portal_step(1),
            Some(((7277.4, 5417.9), (7184.3, 5307.3)))
        );
        assert!(copy.take_portal_step(1).is_none(), "the segment is consumed once");

        copy.record_portal_step(1, (7184.3, 5307.3));
        assert!(copy.take_portal_step(1).is_none(), "a repeated point leaves no segment");
    }

    #[test]
    fn a_walk_with_no_graph_stands_still_and_tells_nobody() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        copy.place(1, Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0));
        let (tx1, _rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        copy.join(view(1), tx1, start);
        copy.join(view(2), tx2, start);
        let asked = copy.walk_to(
            1,
            Pos {
                x: 100.0,
                y: 0.0,
                plane: 0,
            },
            &PathGraphs::empty(),
        );
        assert!(matches!(asked, WalkAsked::Standing { agent_id: 1, .. }), "{asked:?}");
        assert!(rx2.try_recv().is_err(), "nothing is sent for a walk that cannot be made");
        assert_eq!(
            copy.walk_to(9, Pos::default(), &PathGraphs::empty()),
            WalkAsked::NoBody
        );
    }

    #[test]
    fn a_stop_is_told_to_the_others_and_answered_to_the_walker() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let mut agent = Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0);
        agent.set_destination(Pos {
            x: 100.0,
            y: 0.0,
            plane: 0,
        });
        copy.place(1, agent);
        let (tx1, mut rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        copy.join(view(1), tx1, start);
        copy.join(view(2), tx2, start);

        let (stop, was_walking) = copy.cancel_walk(1).expect("the body is here");
        assert!(was_walking);
        assert_eq!(rx2.try_recv(), Ok(Pushed::Frames(vec![stop])));
        assert!(rx1.try_recv().is_err(), "the walker is answered, not pushed");
        assert_eq!(copy.with_agent(1, |agent| agent.motion.speed), Some(0.0));

        // A stopping point past the ceiling is refused, sends nothing, and leaves the body standing.
        let (taken, reply) = copy.stopping_point(1, (5000.0, 0.0), 0, 250.0).unwrap();
        assert!(!taken && reply.is_empty());
        assert!(rx2.try_recv().is_err());
        // One inside it is taken: type 9 and a destination at that point, to the others too.
        let (taken, reply) = copy.stopping_point(1, (10.0, 0.0), 0, 250.0).unwrap();
        assert!(taken);
        assert_eq!(reply.len(), 2);
        assert_eq!(rx2.try_recv(), Ok(Pushed::Frames(reply)));
    }

    /// A body no player owns is held, walked by the copy's clock, told to nobody, and taken out.
    #[test]
    fn a_body_no_player_owns_is_walked_and_not_announced() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(5, 1);
        copy.place(1, Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0));
        let (tx1, mut rx1) = unbounded_channel();
        copy.join(view(1), tx1, start);
        let mut body = Agent::new(10, (100.0, 0.0), 0, (1.0, 0.0), 288.0);
        let waypoint = |x: f32| crate::terrain::Waypoint {
            pos: Pos { x, y: 0.0, plane: 0 },
            trap_id: 0,
        };
        body.begin_walk(vec![waypoint(110.0), waypoint(900.0)]);
        copy.spawn(body);

        copy.step(start + Duration::from_millis(100), &crate::maps::Portals::empty(), None);
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 1), "the tick, and nothing about the body");
        assert!(rx1.try_recv().is_err());
        assert!(copy.with_unowned(10, |agent| agent.position.0).unwrap() > 110.0, "and it did walk");
        assert!(copy.despawn(10) && !copy.despawn(10));
    }

    /// What a body holds runs by the copy's clock once its client is told: a loading body does not
    /// regenerate, a told one does, and nothing is pushed for it.
    #[test]
    fn a_told_bodys_energy_regenerates_by_the_copys_clock() {
        let rules = crate::agents::unit::tests::rules();
        let start = Instant::now();
        let mut copy = RunningCopy::new(5, 1);
        copy.place(1, Agent::new(1, (0.0, 0.0), 0, (1.0, 0.0), 288.0));
        copy.give_unit(1, Unit::create(&rules, 20));
        copy.with_unit(1, |unit| unit.modify_energy(-10));
        let (tx1, mut rx1) = unbounded_channel();
        copy.join(view(1), tx1, start);
        let mut now = start;
        for _ in 0..30 {
            now += Duration::from_millis(100);
            copy.step(now, &crate::maps::Portals::empty(), Some(&rules));
        }
        assert_eq!(copy.with_unit(1, |unit| unit.energy()), Some(12), "2 pips for 3 seconds: 2 points");
        let pushed: Vec<Pushed> = std::iter::from_fn(|| rx1.try_recv().ok()).collect();
        assert_eq!(pushed.len(), 30, "one tick a step and nothing else");
    }

    /// The sizing case of `docs/port/25-world-simulation.md`, for the part that exists: 100 copies of
    /// 100 walking bodies each, stepped with no socket and no thread. It prints what one step of one
    /// copy costs; it asserts only that every body walked.
    ///
    /// `cargo test -p game --release a_hundred_copies -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn a_hundred_copies_of_a_hundred_walking_bodies_are_stepped() {
        const COPIES: u32 = 100;
        const BODIES: u32 = 100;
        const STEPS: u32 = 50;
        let start = Instant::now();
        let portals = crate::maps::Portals::empty();
        let mut receivers = Vec::new();
        let mut copies: Vec<RunningCopy> = (0..COPIES)
            .map(|district| {
                let mut copy = RunningCopy::new(148, district + 1);
                for player_id in 1..=BODIES {
                    let mut agent = Agent::new(player_id, (0.0, player_id as f32), 0, (1.0, 0.0), 288.0);
                    agent.set_destination(Pos {
                        x: 100_000.0,
                        y: player_id as f32,
                        plane: 0,
                    });
                    copy.place(player_id, agent);
                    let (sending, receiving) = unbounded_channel();
                    copy.join(view(player_id), sending, start);
                    receivers.push(receiving);
                }
                copy
            })
            .collect();

        let began = Instant::now();
        for step in 1..=STEPS {
            let now = start + Duration::from_millis(100 * u64::from(step));
            for copy in &mut copies {
                copy.step(now, &portals, None);
            }
            // What a connection would have written is taken off, as its session would.
            for receiver in &mut receivers {
                while receiver.try_recv().is_ok() {}
            }
        }
        let spent = began.elapsed();
        let per_copy = spent / (COPIES * STEPS);
        println!(
            "{COPIES} copies x {BODIES} bodies x {STEPS} steps: {spent:?} in all, {per_copy:?} for one step of one copy, {:?} for one body",
            per_copy / BODIES
        );
        let walked = copies[0].with_agent(1, |agent| agent.position.0).unwrap();
        assert!((walked - 288.0 * 5.0).abs() < 1.0, "five seconds at 288 units a second: {walked}");
    }

    #[test]
    fn the_first_tick_after_an_empty_spell_carries_one_interval() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        let portals = crate::maps::Portals::empty();
        copy.step(start, &portals, None);
        // Nobody for a minute, and no step in it; then someone finishes loading.
        let later = start + Duration::from_secs(60);
        let (tx1, mut rx1) = unbounded_channel();
        copy.join(view(1), tx1, later);
        copy.step(later + Duration::from_millis(100), &portals, None);
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 1));
    }

    /// A recorded message in the capture's struct layer (every field padded to a dword) put back on
    /// the wire, given each field's wire width in the table's order (the header first).
    fn wire_of(struct_hex: &str, widths: &[usize]) -> Vec<u8> {
        let bytes: Vec<u8> = (0..struct_hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&struct_hex[at..at + 2], 16).unwrap())
            .collect();
        let mut wire = Vec::new();
        for (field, width) in widths.iter().enumerate() {
            wire.extend_from_slice(&bytes[field * 4..field * 4 + width]);
        }
        wire
    }

    /// Test 13 of the recordings of 2026-12-02, clicks B and C
    /// (`recordings/client/feature/movement/click-unwalkable.jsonl`): a click the finder cannot reach
    /// is one `0x0029` on the straight line toward it, ending where the ground ends (seq 413), then
    /// `0x0028` once the leg is walked (seq 469); a second click from that edge, with no ground on its
    /// line, is `0x0028` alone (seq 533). Agent 54 is the recording's player. The map is a ledge and an
    /// island (`terrain::pathfind::a_ledge_and_an_island`): the recording does not name its map, so the
    /// point where the ground ends is this graph's, and every other field is the recording's.
    #[test]
    fn a_click_with_no_path_walks_to_the_edge_and_stops_or_stops_at_once() {
        let graphs = crate::terrain::pathfind::PathGraphs::holding(
            148,
            crate::terrain::pathfind::a_ledge_and_an_island(),
        );
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        copy.place(54, Agent::new(54, (5.0, 2.0), 0, (1.0, 0.0), 288.0));
        let (tx1, mut rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        copy.join(view(54), tx1, start);
        copy.join(view(2), tx2, start);

        // Click B (seq 407): the island, beyond the ledge's edge.
        let click = Pos { x: 5.0, y: 25.0, plane: 0 };
        let WalkAsked::Walking(reply) = copy.walk_to(54, click, &graphs) else {
            panic!("the ledge is walked toward the click");
        };
        // One frame: the speed was already [1, 1], as it was for click B (no `0x002B` before seq 413).
        assert_eq!(reply.len(), 1, "one leg, not divided: {reply:?}");
        let recorded = wire_of(
            "2900000036000000c7b21dc5d9d90cc60000000000000000",
            &[2, 4, 4, 4, 2, 2],
        );
        let mut expected = recorded.clone();
        expected[6..10].copy_from_slice(&5.0f32.to_le_bytes());
        expected[10..14].copy_from_slice(&5.0f32.to_le_bytes());
        assert_eq!(reply[0], expected, "seq 413's fields, with this graph's edge as the point");
        assert_eq!(rx2.try_recv(), Ok(Pushed::Frames(reply.clone())), "the other player sees the leg");

        // The leg is 3 units: one 100 ms step walks it, and the stop is told with that step.
        let stop = wire_of("2800000036000000", &[2, 4]);
        copy.step(start + Duration::from_millis(100), &crate::maps::Portals::empty(), None);
        for rx in [&mut rx1, &mut rx2] {
            match rx.try_recv().expect("the step") {
                Pushed::Tick(frames) => assert_eq!(&frames[1..], std::slice::from_ref(&stop), "seq 469"),
                other => panic!("not a tick: {other:?}"),
            }
        }
        assert_eq!(copy.with_agent(54, |agent| agent.position), Some((5.0, 5.0)));
        // The stop is told once.
        copy.step(start + Duration::from_millis(200), &crate::maps::Portals::empty(), None);
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 1));
        let _ = rx2.try_recv();

        // Click C (seq 528), from the edge: nothing to walk, so the stop alone.
        assert_eq!(copy.walk_to(54, click, &graphs), WalkAsked::Stopped(stop.clone()), "seq 533");
        assert_eq!(rx2.try_recv(), Ok(Pushed::Frames(vec![stop])));
        assert_eq!(copy.with_agent(54, |agent| agent.motion.speed), Some(0.0));
    }

    /// Test 14 step 4 (`recordings/client/feature/movement/strafe-and-turn.jsonl`): a turn by key is
    /// echoed as `0x002E` [agent, the same angle, 2.0944], for the `+inf` start (seq 1548 -> 1555) and
    /// the final angle (seq 1661 -> 1667); the final angle becomes the facing the copy keeps, and the
    /// `+inf` one leaves it.
    #[test]
    fn a_turn_is_echoed_as_recorded_and_kept_as_the_facing() {
        let start = Instant::now();
        let mut copy = RunningCopy::new(148, 1);
        copy.place(54, Agent::new(54, (0.0, 0.0), 0, (1.0, 0.0), 288.0));
        let (tx1, _rx1) = unbounded_channel();
        let (tx2, mut rx2) = unbounded_channel();
        copy.join(view(54), tx1, start);
        copy.join(view(2), tx2, start);

        let turning = wire_of("400000000000807f0000803f", &[2, 4, 4]);
        let angle = u32::from_le_bytes(turning[2..6].try_into().unwrap());
        assert_eq!(
            copy.turn(54, angle),
            Some(wire_of("2e000000360000000000807f920a0640", &[2, 4, 4, 4])),
            "seq 1555"
        );
        assert_eq!(copy.with_agent(54, |agent| agent.facing), Some((1.0, 0.0)));

        let turned = wire_of("400000004e990e400000803f", &[2, 4, 4]);
        let angle = u32::from_le_bytes(turned[2..6].try_into().unwrap());
        assert_eq!(
            copy.turn(54, angle),
            Some(wire_of("2e000000360000004e990e40920a0640", &[2, 4, 4, 4])),
            "seq 1667"
        );
        let facing = copy.with_agent(54, |agent| agent.facing).unwrap();
        let radians = f32::from_bits(angle);
        assert!((facing.0 - radians.cos()).abs() < 1e-6 && (facing.1 - radians.sin()).abs() < 1e-6);
        assert!(rx2.try_recv().is_err(), "the others are not told: no recording shows what they get");
        assert_eq!(copy.turn(9, angle), None, "no body, no answer");
    }
}
