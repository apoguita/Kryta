//! One running copy of a map: the players inside it, their bodies, and its own clock.
//!
//! The reference's `Map` (`src/server/game/Maps/Map.h`): a map owns the players in it
//! (`Map::AddPlayerToMap`, `Map::RemovePlayerFromMap`, `Maps/Map.cpp`) and is advanced by the time
//! the world hands it (`Map::Update(const uint32 t_diff)`), from the world's own update
//! (`MapMgr::Update`, `Maps/MapMgr.cpp:251`). Guild Wars instances every map, so a copy here is one
//! outpost district or one party's explorable (R3, R4), opened and disposed by `Districts`.
//!
//! The copy holds each player's body from the moment the player enters it to the moment it leaves, as
//! the reference's map holds its players in its grid (`Map::AddPlayerToMap`, `Map.cpp:258-285`;
//! `Map::RemovePlayerFromMap`, `Map.cpp:719-737`): before it enters, the body is its session's, as a
//! `Player` is its session's between `HandlePlayerLogin` and `AddPlayerToMap`.
//!
//! The players and their messages are what the world-wide registry held before
//! (`ASURA/crates/asura-world/src/instance.rs:249-276`: `others`, `standing`, `broadcast`), now held by
//! the copy they are in, so a copy only ever reaches its own players. Frames travel **plaintext**: every
//! session scrambles what it writes with its own cipher.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use super::peers::{PeerView, Standing};
use crate::agents::Agent;
use crate::server::world_socket::SessionQueues;

/// One player inside the copy: the view others are told, its session's outgoing queue, and its body.
struct Member {
    view: PeerView,
    outbox: Arc<SessionQueues>,
    body: Option<Agent>,
}

impl Member {
    /// The view states where the body stands.
    fn stand(&mut self) {
        if let Some(body) = self.body.as_ref() {
            self.view.standing = Standing {
                position: body.position,
                plane: body.plane,
                direction: body.facing,
            };
        }
    }
}

/// A running copy of a map.
pub struct RunningCopy {
    map_id: u32,
    district: u32,
    members: BTreeMap<u32, Member>,
    /// How long this copy has run: the sum of every step the world handed it.
    elapsed: Duration,
    /// The last player number this copy handed out.
    last_player: u32,
    /// The last agent id this copy handed out.
    last_agent: u32,
    /// TEMPORARY - the map's population and the agents it was given here, a proof of work
    /// (`docs/port/34-world-simulation.md`, "A temporary demonstration").
    population: Option<(Arc<crate::maps::population::Population>, Vec<super::sight::Spawned>)>,
}

impl RunningCopy {
    /// A copy with nobody inside and no time run.
    pub fn new(map_id: u32, district: u32) -> Self {
        Self {
            map_id,
            district,
            members: BTreeMap::new(),
            elapsed: Duration::ZERO,
            last_player: 0,
            last_agent: 0,
            population: None,
        }
    }

    /// TEMPORARY - put the map's population in the copy, each agent with the next agent id
    /// (`docs/port/34-world-simulation.md`, "A temporary demonstration").
    pub fn populate(&mut self, population: Arc<crate::maps::population::Population>) {
        let spawned = super::sight::spawn_all(&population, || self.allocate_agent());
        self.population = Some((population, spawned));
    }

    /// TEMPORARY - every agent of the population, as a load creates them: the frames before the
    /// player's own `0x0059` and the ones after the load's `0x018E` (`Sight.rs`).
    pub fn population_load_frames(&self) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        match self.population.as_ref() {
            Some((population, spawned)) => super::sight::load_frames(population, spawned),
            None => (Vec::new(), Vec::new()),
        }
    }

    /// The next player number in this copy, counted from 1.
    ///
    /// Every id is the copy's own: AzerothCore's map keeps one generator per kind of object
    /// (`Map::GenerateLowGuid`, `_guidGenerators`, `Maps/Map.h:530`, `:691-698`), and the client keeps
    /// its lists per instance - the agent array is a slot per agent id, the world context's player
    /// array a slot per player number (`Py4GW_Stealth/py4gw/context/agent_array.py`,
    /// `AgentArrayStruct`; `world_context.py`, `PlayerStruct`). Retail's numbers are per instance:
    /// player 1 on one map and 3 on the next, agents `0x1F` and `0x5C`
    /// (`recordings/client/feature/vitals/retail-map-change.jsonl` seq 953, 938; 2267, 2252).
    pub fn allocate_player(&mut self) -> u32 {
        self.last_player += 1;
        self.last_player
    }

    /// The next agent id in this copy, counted from 1, apart from the player numbers
    /// (`allocate_player`).
    pub fn allocate_agent(&mut self) -> u32 {
        self.last_agent += 1;
        self.last_agent
    }

    /// Which map this is a copy of.
    pub fn map_id(&self) -> u32 {
        self.map_id
    }

    /// Which district of the map it is.
    pub fn district(&self) -> u32 {
        self.district
    }

    /// One step of the copy's clock, by the time the world hands it (`Map::Update`).
    pub fn step(&mut self, diff: Duration) {
        self.elapsed += diff;
    }

    /// How long this copy has run.
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// A loaded player enters with its body, and is answered with everyone already inside, in player
    /// order, which is who it has to be told about (`ASURA/crates/asura-world/src/instance.rs:257-264`,
    /// `others`).
    pub fn join(
        &mut self,
        view: PeerView,
        outbox: Arc<SessionQueues>,
        body: Option<Agent>,
    ) -> Vec<PeerView> {
        let others = self.others(view.player_id);
        let mut member = Member { view, outbox, body };
        member.stand();
        self.members.insert(member.view.player_id, member);
        others
    }

    /// The ids of the players inside, in player order.
    pub fn player_ids(&self) -> Vec<u32> {
        self.members.keys().copied().collect()
    }

    /// The outgoing queues of the players inside, in player order: whose sessions the copy's update
    /// reaches (`Map::Update`, `Map.cpp:442-456`). A player number is the copy's own, so a session is
    /// found by its queue, never by the number.
    pub fn outboxes(&self) -> Vec<Arc<SessionQueues>> {
        self.members.values().map(|member| Arc::clone(&member.outbox)).collect()
    }

    /// Everyone inside except one player.
    pub fn others(&self, player_id: u32) -> Vec<PeerView> {
        self.members
            .values()
            .filter(|member| member.view.player_id != player_id)
            .map(|member| member.view.clone())
            .collect()
    }

    /// A player leaves, answering its view when it was inside.
    pub fn leave(&mut self, player_id: u32) -> Option<PeerView> {
        self.members.remove(&player_id).map(|member| member.view)
    }

    /// Run something against a player's body, when the player is inside with one. Where the body stands
    /// afterwards is what a later introduction names, so it is the truth
    /// (`ASURA/crates/asura-world/src/instance.rs:249-255`, `standing`).
    pub fn with_body<T>(&mut self, player_id: u32, work: impl FnOnce(&mut Agent) -> T) -> Option<T> {
        let member = self.members.get_mut(&player_id)?;
        let answer = work(member.body.as_mut()?);
        member.stand();
        Some(answer)
    }

    /// Remember a new displayed title for players who enter later.
    pub fn set_displayed_rank(&mut self, player_id: u32, rank: u32) {
        if let Some(member) = self.members.get_mut(&player_id) {
            member.view.displayed_rank = rank;
        }
    }

    /// Push frames to everyone inside except one player
    /// (`ASURA/crates/asura-world/src/instance.rs:266-276`, `broadcast`). A closed channel is a session
    /// that has gone is unloaded by the world's next update, so a send to it is not an error here.
    pub fn broadcast(&self, except: u32, frames: &[Vec<u8>]) {
        for member in self.members.values().filter(|member| member.view.player_id != except) {
            member.outbox.send(frames);
        }
    }

    /// How many players are inside.
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether nobody is inside: such a copy is not stepped.
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_join_answers_everyone_already_inside() {
        let mut copy = RunningCopy::new(148, 1);
        let queues = Arc::new(SessionQueues::new());
        assert!(copy.join(view(1), Arc::clone(&queues), None).is_empty(), "the first player has nobody to meet");
        assert_eq!(copy.join(view(3), queues, None), vec![view(1)], "the second meets the first");
        assert_eq!(copy.player_ids(), vec![1, 3]);
        assert_eq!(copy.len(), 2);
    }

    #[test]
    fn every_copy_counts_its_own_players_and_agents_from_one() {
        let mut first = RunningCopy::new(148, 1);
        let mut second = RunningCopy::new(146, 1);
        assert_eq!((first.allocate_player(), first.allocate_agent()), (1, 1));
        assert_eq!((first.allocate_player(), first.allocate_agent()), (2, 2));
        assert_eq!(first.allocate_agent(), 3, "agents are counted apart from players");
        assert_eq!(first.allocate_player(), 3);
        assert_eq!((second.allocate_player(), second.allocate_agent()), (1, 1), "another copy starts again");
    }

    #[test]
    fn a_leave_names_what_left_and_takes_it_out() {
        let mut copy = RunningCopy::new(148, 1);
        copy.join(view(7), Arc::new(SessionQueues::new()), None);
        assert_eq!(copy.leave(7).map(|peer| peer.player_id), Some(7));
        assert!(copy.is_empty());
        assert_eq!(copy.leave(7), None, "leaving twice is not an error, and not a second farewell");
    }

    #[test]
    fn a_broadcast_reaches_the_others_and_never_the_sender() {
        let mut copy = RunningCopy::new(148, 1);
        let first = Arc::new(SessionQueues::new());
        let second = Arc::new(SessionQueues::new());
        copy.join(view(1), Arc::clone(&first), None);
        copy.join(view(2), Arc::clone(&second), None);
        copy.broadcast(1, &[vec![0x3C, 0x00]]);
        assert!(first.take_outgoing().is_empty(), "the sender is not told its own news");
        assert_eq!(second.take_outgoing(), vec![vec![0x3C, 0x00]], "the other player is");
    }

    /// The copy holds the body that entered with the player: work on it goes through the copy, and
    /// where it stands afterwards is what the player is introduced at.
    #[test]
    fn the_copy_holds_the_body_and_introduces_it_where_it_stands() {
        let mut copy = RunningCopy::new(148, 1);
        let body = Agent::new(5, (10.0, 20.0), 0, (1.0, 0.0), 288.0);
        copy.join(view(5), Arc::new(SessionQueues::new()), Some(body));
        assert_eq!(copy.others(0)[0].standing.position, (10.0, 20.0), "it enters where its body stands");
        let moved = copy.with_body(5, |body| {
            body.position = (30.0, 40.0);
            body.agent_id
        });
        assert_eq!(moved, Some(5));
        assert_eq!(copy.others(0)[0].standing.position, (30.0, 40.0), "and is introduced where it is now");
        assert_eq!(copy.with_body(9, |body| body.agent_id), None, "a player not inside has no body here");
    }

    #[test]
    fn a_step_advances_the_copy_s_own_clock() {
        let mut copy = RunningCopy::new(148, 1);
        copy.step(Duration::from_millis(100));
        copy.step(Duration::from_millis(50));
        assert_eq!(copy.elapsed(), Duration::from_millis(150));
    }
}
