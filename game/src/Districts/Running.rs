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
use crate::agents::{Adopted, Agent};
use crate::server::packets::{agent_packets, misc_packets};
use crate::terrain::pathfind::PathGraphs;
use crate::terrain::{Pos, Walk};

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
    /// There is no way there, or the map has no graph: the body stands still and nothing is sent.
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
}

/// One running copy of a map.
pub struct RunningCopy {
    map_id: u32,
    district: u32,
    bodies: HashMap<u32, Body>,
    /// The bodies no player owns, by agent id: the piping for an NPC and nothing more
    /// (`docs/port/26-simulation-contract.md`, "Where a map's content plugs in"). What such a body
    /// is, where it stands and where it walks is the map's configuration; nothing here states any of
    /// it, and nothing puts one in a copy yet. Ordered, so the same inputs make the same step.
    unowned: std::collections::BTreeMap<u32, Agent>,
    /// When the clock last stepped, as the time it was handed. `None` before the first step.
    last_tick: Option<Instant>,
}

impl RunningCopy {
    /// A copy with nobody in it.
    pub fn new(map_id: u32, district: u32) -> Self {
        Self {
            map_id,
            district,
            bodies: HashMap::new(),
            unowned: std::collections::BTreeMap::new(),
            last_tick: None,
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
            Walk::NoPath | Walk::NoGraph => {
                self.with_agent(player_id, |agent| agent.cancel_movement());
                WalkAsked::Standing { agent_id, from }
            }
        }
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
    /// **No client is told about it**: what creates such an agent on a client is a packet sequence
    /// that has to come from a source (Rule 0; `docs/port/20-open-issues.md`, issue 58).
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
            })
            .told = Some(Told {
            name: view.name,
            equipped: view.equipped,
            displayed_rank: view.displayed_rank,
            standing: view.standing,
            outbox,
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
    pub fn step(&mut self, now: Instant, portals: &crate::maps::Portals) {
        let Some(last) = self.last_tick.replace(now) else {
            return;
        };
        let elapsed = now.saturating_duration_since(last);
        let delta = elapsed.as_secs_f32();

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
    }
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
        copy.step(start + Duration::from_millis(100), &portals);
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
        copy.step(start + Duration::from_millis(100), &portals);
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

        copy.step(start + Duration::from_millis(500), &portals);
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
        copy.step(start + Duration::from_millis(100), &crate::maps::Portals::empty());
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

        copy.step(start + Duration::from_millis(100), &crate::maps::Portals::empty());
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 1), "the tick, and nothing about the body");
        assert!(rx1.try_recv().is_err());
        assert!(copy.with_unowned(10, |agent| agent.position.0).unwrap() > 110.0, "and it did walk");
        assert!(copy.despawn(10) && !copy.despawn(10));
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
                copy.step(now, &portals);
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
        copy.step(start, &portals);
        // Nobody for a minute, and no step in it; then someone finishes loading.
        let later = start + Duration::from_secs(60);
        let (tx1, mut rx1) = unbounded_channel();
        copy.join(view(1), tx1, later);
        copy.step(later + Duration::from_millis(100), &portals);
        assert_eq!(tick_of(rx1.try_recv().unwrap()), (100, 1));
    }
}
