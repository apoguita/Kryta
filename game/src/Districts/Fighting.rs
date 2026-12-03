//! A running copy's fights: the copy's side of `game/Combat/Fight.rs` - which of its NPCs a player
//! attacks, what each NPC is, and which connection each batch of frames goes to.
//!
//! A child of `Running.rs`, so it reaches the copy's own bodies, units and population; the fight itself
//! holds no body. Frames go out as the copy's other news does (`Pushed::Frames`): what a swing does to
//! the attacker's own client, and an NPC's death and return to every connection that was told the NPC
//! (the reference's `Unit::setDeathState` and `Creature::Respawn` are sent to every player that sees the
//! creature).

use std::time::Instant;

use super::{Pushed, RunningCopy};
use crate::agents::BodyRules;
use crate::combat::{
    Attacker, Audience, CombatRules, Delivery, Missing, NpcCombat, NpcInfo, Refused, Swing,
    SwingAsk,
};
use crate::maps::population::Kind;

impl RunningCopy {
    /// What one of the copy's own agents is, when it is a living one.
    fn npc_info(&self, agent_id: u32) -> Option<NpcInfo> {
        npc_info(self.population.as_deref(), &self.spawned, agent_id)
    }

    /// The agent a player's body is, when it has one.
    pub fn agent_of(&self, player_id: u32) -> Option<u32> {
        self.bodies
            .get(&player_id)
            .and_then(|body| body.agent.as_ref())
            .map(|agent| agent.agent_id)
    }

    /// A player orders an attack on one of the copy's NPCs (`0x8026`). Answers the frames for its own
    /// client, or why nothing is started. `who` names the player's agent already.
    pub fn attack(
        &mut self,
        now: Instant,
        who: Attacker,
        target: u32,
        rules: &CombatRules,
    ) -> Result<Vec<Vec<u8>>, Refused> {
        let npc = self.npc_info(target);
        let unit = self.units.get(&target);
        self.fight.start(now, who, target, npc, unit, rules)
    }

    /// The player's attack is stopped: the frames for its own client, none when it was not attacking.
    pub fn stop_attack(&mut self, player_id: u32) -> Vec<Vec<u8>> {
        self.fight.stop(player_id)
    }

    /// A player played an emote with an NPC as its target: whether it closed a judge's test.
    pub fn emote_at_npc(
        &mut self,
        now: Instant,
        player_id: u32,
        target: u32,
        command: &str,
        map: Option<&NpcCombat>,
    ) -> bool {
        let npc = self.npc_info(target);
        self.fight
            .emote_at(now, player_id, target, command, npc, map)
    }

    /// One step of the copy's fights, after the clock's own (`step`): each batch goes to its
    /// connections. `rules` is `None` in a world that read no attack numbers, and `body` in one that
    /// read no body numbers; then nothing is done. Answers what a swing's number lacked, if one did.
    pub fn step_combat(
        &mut self,
        now: Instant,
        rules: Option<&CombatRules>,
        map: Option<&NpcCombat>,
        body: Option<&BodyRules>,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) -> Option<Missing> {
        let (Some(rules), Some(body)) = (rules, body) else {
            return None;
        };
        let Self {
            fight,
            units,
            population,
            spawned,
            ..
        } = self;
        let population = population.clone();
        let info = |agent: u32| npc_info(population.as_deref(), spawned, agent);
        let deliveries = fight.step(now, units, &info, rules, map, body, damage);
        self.deliver(deliveries);
        self.fight.take_missing()
    }

    /// [`RunningCopy::step_combat`] by a number of milliseconds: what a test drives.
    pub fn step_combat_ms(
        &mut self,
        elapsed_ms: u64,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) {
        let Self {
            fight,
            units,
            population,
            spawned,
            ..
        } = self;
        let population = population.clone();
        let info = |agent: u32| npc_info(population.as_deref(), spawned, agent);
        let deliveries = fight.step_ms(elapsed_ms, units, &info, rules, map, body, damage);
        self.deliver(deliveries);
    }

    /// The fight, to drive by hand in a test.
    pub fn fight_mut(&mut self) -> &mut crate::combat::Fight {
        &mut self.fight
    }

    /// An attack started at the fight's own clock: what a test drives with `step_combat_ms`.
    pub fn attack_now(
        &mut self,
        who: Attacker,
        target: u32,
        rules: &CombatRules,
    ) -> Result<Vec<Vec<u8>>, Refused> {
        let npc = self.npc_info(target);
        let unit = self.units.get(&target);
        self.fight.start_now(who, target, npc, unit, rules)
    }

    /// An emote at the fight's own clock: what a test drives with `step_combat_ms`.
    pub fn emote_at_npc_now(
        &mut self,
        player_id: u32,
        target: u32,
        command: &str,
        map: Option<&NpcCombat>,
    ) -> bool {
        let npc = self.npc_info(target);
        self.fight.emote_now(player_id, target, command, npc, map)
    }

    fn deliver(&self, deliveries: Vec<Delivery>) {
        for delivery in deliveries {
            match delivery.audience {
                Audience::Player(player_id) => {
                    if let Some(told) = self
                        .bodies
                        .get(&player_id)
                        .and_then(|body| body.told.as_ref())
                    {
                        let _ = told.outbox.send(Pushed::Frames(delivery.frames));
                    }
                }
                Audience::Knowing(npc) => {
                    for (_, told) in self
                        .told()
                        .filter(|(_, told)| told.known.created.contains(&npc))
                    {
                        let _ = told.outbox.send(Pushed::Frames(delivery.frames.clone()));
                    }
                }
            }
        }
    }
}

/// What one of a copy's agents is, from its population: a living one's definition and team.
fn npc_info(
    population: Option<&crate::maps::population::Population>,
    spawned: &[super::super::sight::Spawned],
    agent_id: u32,
) -> Option<NpcInfo> {
    let population = population?;
    let one = spawned.iter().find(|one| one.agent_id == agent_id)?;
    match &population.agents.get(one.entry)?.kind {
        Kind::Living {
            definition, team, ..
        } => Some(NpcInfo {
            definition: *definition,
            team: *team,
        }),
        _ => None,
    }
}
