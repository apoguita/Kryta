//! A player's body in a running copy, step by step: the effects the map's areas put on it, what its
//! client is told of its Health, its death and its return at a resurrection point. The reference's
//! `Player::Update` for these parts - `Unit::_UpdateSpells` for the auras' times
//! (`Entities/Unit/Unit.cpp`), `DynamicObject::Update` for the areas, `Player::KillPlayer`
//! (`Player.cpp:4656`) and `Player::RepopAtGraveyard` (`:5024`) with `Player::ResurrectPlayer`
//! (`:4574`) for the death and the return.
//!
//! Every message and its order is a retail recording of 2026-12-02 on map 280
//! (`docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`):
//!
//! - an area: the effect is put on as soon as the player is inside, renewed on every pulse of the area
//!   while the player stays, and taken off one duration after the last renewal; an effect that ends on
//!   the tick of the next pulse is taken off and put on again in one batch (test 25, Burning,
//!   `students.jsonl` seq 1698-1705);
//! - Health: the client is never told Health itself, only the rate it moves at (`0x00A2` 44) when the
//!   rate changes, and `0x009F` 32 when natural regeneration has brought Health to its top (test 25,
//!   "Natural regeneration", seq 402-486 and 574);
//! - the death: the tick of `master-of-hexes-death.jsonl` seq 329-348, and the countdown;
//! - the return: seq 380-408, the countdown's time later, at the map's resurrection point.
//!
//! What is not sent, because no recording has it: anything to the other players in the copy (each
//! recording is the dying player's own client), the area's agents the return re-streams (seq 384-400,
//! which are the agents' creation, another subject), and Weakness's `0x003B` attribute lowering
//! (seq 644-646: this tree does not know a character's attributes).

use std::collections::HashMap;
use std::time::Instant;

use super::Agent;
use super::dynamic_object::EffectArea;
use super::effects::{BodyEffects, EffectIds, EffectRules, Removal};
use super::unit::{BodyRules, Unit};
use crate::misc::ResurrectionPoints;
use crate::server::packets::{agent_packets, death_packets, effect_packets};

/// What a map's setup gives its copies' bodies: its effect areas and its resurrection points.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LifeSetup {
    /// The places that put an effect on a player standing in them.
    pub areas: Vec<EffectArea>,
    /// Where a dead player is brought back, if the map has anywhere.
    pub resurrection: Option<ResurrectionPoints>,
}

/// What a step is run by.
#[derive(Debug, Clone, Copy)]
pub struct LifeRules<'a> {
    /// The body's numbers.
    pub body: &'a BodyRules,
    /// Every effect the world holds.
    pub effects: &'a EffectRules,
    /// The map's setup, if it has one.
    pub setup: Option<&'a LifeSetup>,
}

/// The areas whose pulse fell in a step, with the pulse's own time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pulses {
    /// The copy's clock, in milliseconds since its first step.
    pub now_ms: u64,
    /// For each area by index, the time of the pulse that fell in this step, if one did.
    pub due: Vec<Option<u64>>,
}

/// One player's body, between steps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerLife {
    effects: BodyEffects,
    /// When the body died, on the copy's clock, while it is dead.
    died_ms: Option<u64>,
}

impl PlayerLife {
    /// The effects on the body.
    pub fn effects(&self) -> &BodyEffects {
        &self.effects
    }
}

/// What one player's step did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stepped {
    /// The frames for the player's own client, in order.
    pub frames: Vec<Vec<u8>>,
    /// Where the body was put, when the step returned it to a resurrection point.
    pub moved_to: Option<(f32, f32)>,
}

/// The bodies of one running copy: its clock, its areas' pulses, its effect ids, and each player's
/// body.
#[derive(Debug, Clone, Default)]
pub struct CopyLife {
    last: Option<Instant>,
    clock_ms: u64,
    next_pulse: Vec<u64>,
    ids: EffectIds,
    players: HashMap<u32, PlayerLife>,
    /// The effects a player's skill put on a creature of the copy, by the creature's agent id
    /// (`game/Skills/Spell.rs`).
    creatures: std::collections::BTreeMap<u32, CreatureLife>,
}

/// The effects on one creature, and the player whose client is told of them: the recording is the
/// caster's own client (`own-skill.jsonl` seq 68-71, 220-223); what the copy's other players are
/// told is not recorded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreatureLife {
    effects: BodyEffects,
    told: u32,
}

impl CreatureLife {
    /// The effects on the creature.
    pub fn effects(&self) -> &BodyEffects {
        &self.effects
    }
}

impl CopyLife {
    /// A copy whose effect ids start at `first` (`EffectIds::starting_at`): how a test reproduces a
    /// recording's ids.
    pub fn with_first_effect_id(first: u32) -> Self {
        Self {
            ids: EffectIds::starting_at(first),
            ..Self::default()
        }
    }

    /// A player left the copy.
    pub fn forget(&mut self, player_id: u32) {
        if let Some(life) = self.players.remove(&player_id) {
            for effect in life.effects.effects() {
                self.ids.free(effect.id);
            }
        }
    }

    /// Put an effect on a player's body that no area put on, from the copy's clock now: what a skill
    /// used on the body will do. Answers the frames for its client, or nothing for a skill the world
    /// does not hold.
    #[allow(clippy::too_many_arguments)]
    pub fn put_on(
        &mut self,
        player_id: u32,
        skill: u32,
        rank: u32,
        seconds: f32,
        unit: &mut Unit,
        agent: &mut Agent,
        rules: LifeRules<'_>,
    ) -> Vec<Vec<u8>> {
        let Some(kind) = rules.effects.kind(skill) else {
            return Vec::new();
        };
        let life = self.players.entry(player_id).or_default();
        life.effects.apply(
            rules.effects,
            rules.body,
            &mut self.ids,
            kind,
            rank,
            seconds,
            None,
            self.clock_ms,
            unit,
            agent,
        )
    }

    /// One player's body, if it has been stepped.
    pub fn player(&self, player_id: u32) -> Option<&PlayerLife> {
        self.players.get(&player_id)
    }

    /// The copy's clock, in milliseconds since its first step.
    pub fn now_ms(&self) -> u64 {
        self.clock_ms
    }

    /// Put a skill's effect on a creature, from the copy's clock now, and tell `told_player` of it and
    /// of its end (`BodyEffects::apply_to_creature`). Nothing for a skill the world does not hold.
    #[allow(clippy::too_many_arguments)]
    pub fn put_on_creature(
        &mut self,
        told_player: u32,
        skill: u32,
        rank: u32,
        seconds: f32,
        unit: &mut Unit,
        agent: &mut Agent,
        rules: LifeRules<'_>,
    ) -> Vec<Vec<u8>> {
        let Some(kind) = rules.effects.kind(skill) else {
            return Vec::new();
        };
        let creature = self.creatures.entry(agent.agent_id).or_default();
        creature.told = told_player;
        creature.effects.apply_to_creature(
            rules.effects,
            rules.body,
            &mut self.ids,
            kind,
            rank,
            seconds,
            self.clock_ms,
            unit,
            agent,
        )
    }

    /// One creature's effects, if a skill put any on it.
    pub fn creature(&self, agent_id: u32) -> Option<&CreatureLife> {
        self.creatures.get(&agent_id)
    }

    /// The creatures' effects whose time ran out by `now_ms`, taken off: for each, the player told and
    /// the frames (`own-skill.jsonl` seq 220-223). A creature the copy no longer holds a unit and an
    /// agent for has its effects forgotten.
    pub fn step_creatures(
        &mut self,
        now_ms: u64,
        units: &mut std::collections::BTreeMap<u32, Unit>,
        agents: &mut std::collections::BTreeMap<u32, Agent>,
        rules: LifeRules<'_>,
    ) -> Vec<(u32, Vec<Vec<u8>>)> {
        let mut told = Vec::new();
        let ids = &mut self.ids;
        self.creatures.retain(|agent_id, creature| {
            let (Some(unit), Some(agent)) = (units.get_mut(agent_id), agents.get_mut(agent_id))
            else {
                for effect in creature.effects.effects() {
                    ids.free(effect.id);
                }
                return false;
            };
            let mut frames = Vec::new();
            for effect_id in creature.effects.ended(now_ms) {
                frames.extend(creature.effects.remove_from_creature(
                    rules.effects,
                    rules.body,
                    ids,
                    effect_id,
                    Removal::Ended,
                    unit,
                    agent,
                ));
            }
            if !frames.is_empty() {
                told.push((creature.told, frames));
            }
            !creature.effects.effects().is_empty()
        });
        told
    }

    /// Advance the copy's clock to `now` and say which areas' pulses fell in the step. `None` on the
    /// first call, which only starts the clock.
    pub fn advance(&mut self, now: Instant, setup: Option<&LifeSetup>) -> Option<Pulses> {
        let last = self.last.replace(now)?;
        let elapsed = now.saturating_duration_since(last).as_millis();
        self.clock_ms = self
            .clock_ms
            .saturating_add(u64::try_from(elapsed).unwrap_or(u64::MAX));
        Some(self.pulses(setup))
    }

    /// Advance the clock by a number of milliseconds: `advance` with the time handed in as a number.
    pub fn advance_ms(&mut self, elapsed_ms: u64, setup: Option<&LifeSetup>) -> Pulses {
        self.clock_ms = self.clock_ms.saturating_add(elapsed_ms);
        self.pulses(setup)
    }

    fn pulses(&mut self, setup: Option<&LifeSetup>) -> Pulses {
        let areas = setup.map_or(&[][..], |setup| setup.areas.as_slice());
        let now = self.clock_ms;
        if self.next_pulse.len() != areas.len() {
            self.next_pulse = areas.iter().map(|area| u64::from(area.pulse_ms)).collect();
        }
        let due = areas
            .iter()
            .zip(self.next_pulse.iter_mut())
            .map(|(area, next)| {
                if now < *next {
                    return None;
                }
                let pulse = u64::from(area.pulse_ms);
                let mut fell = *next;
                while *next <= now {
                    fell = *next;
                    *next += pulse;
                }
                Some(fell)
            })
            .collect();
        Pulses { now_ms: now, due }
    }

    /// One player's body for one step: the death and the return first, then the effects whose time ran
    /// out, then the areas, then what its client is told of its regeneration.
    pub fn step_player(
        &mut self,
        player_id: u32,
        pulses: &Pulses,
        unit: &mut Unit,
        agent: &mut Agent,
        rules: LifeRules<'_>,
    ) -> Stepped {
        let life = self.players.entry(player_id).or_default();
        let ids = &mut self.ids;
        let now = pulses.now_ms;
        let mut stepped = Stepped::default();

        if let Some(died) = life.died_ms {
            if let Some(points) = rules.setup.and_then(|setup| setup.resurrection.as_ref())
                && now >= died + u64::from(points.return_after_ms)
                && let Some(point) = points.closest(agent.position)
            {
                stepped.frames = return_at(life, unit, agent, rules, points, point);
                stepped.moved_to = Some(point.position);
            }
            return stepped;
        }
        if unit.is_dead() {
            let (frames, countdown) = death(life, ids, unit, agent, rules);
            stepped.frames = frames;
            stepped.frames.extend(countdown);
            life.died_ms = Some(now);
            return stepped;
        }

        for effect_id in life.effects.ended(now) {
            stepped.frames.extend(life.effects.remove(
                rules.effects,
                rules.body,
                ids,
                effect_id,
                Removal::Ended,
                unit,
                agent,
            ));
        }

        let areas = rules.setup.map_or(&[][..], |setup| setup.areas.as_slice());
        for (index, area) in areas.iter().enumerate() {
            if !area.holds(agent.position) {
                continue;
            }
            let Some(kind) = rules.effects.kind(area.skill) else {
                continue;
            };
            match life.effects.from_area(index).map(|effect| effect.id) {
                Some(effect_id) => {
                    if let Some(pulse) = pulses.due.get(index).copied().flatten() {
                        stepped
                            .frames
                            .extend(life.effects.renew(effect_id, pulse, agent.agent_id));
                    }
                }
                None => {
                    stepped.frames.extend(life.effects.apply(
                        rules.effects,
                        rules.body,
                        ids,
                        kind,
                        area.rank,
                        area.seconds,
                        Some(index),
                        now,
                        unit,
                        agent,
                    ));
                }
            }
        }

        // Natural regeneration moves the rate on its own; when it has brought Health to the top the
        // client is told 32, not a 44 of zero (`students.jsonl` seq 574, 1266, 2474).
        let pips = unit.health_pips(rules.body);
        if pips != life.effects.sent_pips() {
            let sources = unit
                .modifiers()
                .total(super::UnitMod::HealthRegeneration, 0.0, 0);
            let done = pips == 0
                && life.effects.sent_pips() > 0
                && sources == 0.0
                && unit.health() >= unit.max_health();
            if done {
                life.effects.told_pips(0);
                stepped
                    .frames
                    .push(agent_packets::agent_property_update_int(
                        effect_packets::PROPERTY_NATURAL_REGENERATION_DONE,
                        agent.agent_id,
                        0,
                    ));
            } else {
                stepped.frames.extend(life.effects.regeneration(
                    unit,
                    rules.body,
                    agent.agent_id,
                    false,
                ));
            }
        }
        stepped
    }
}

/// The death tick (`master-of-hexes-death.jsonl` seq 329-348, one tick), and the countdown that follows
/// it (seq 348) when the map has somewhere to return to:
///
/// ```text
/// 0x00F1 [agent, status | dead]   0x009C [agent, morale]   0x00EE [10, -15]   0x009F [3, agent, 0]
/// 0x00D0 [agent]   0x0044 (the newest effect)   0x009F 41 [maximum Energy]   0x00A2 43 [0]
/// 0x009F 42 [maximum Health]   0x00A2 44 [0]   0x0044 (each other effect, its marks, the status)
/// 0x002D [agent]   0x0026 [agent, 4]   0x0180 [0x0575, 5, 0, the wait]
/// ```
///
/// Rurik's seven (`rurik.md`, section 3, "Player death tick") are all here in that order. The morale
/// pair and the two maximums are sent only when the death cost morale, which is aeratemark's rule
/// (`research/Kryta-aeratemark/game/src/Skills/Wire.rs:391-433`); the recording has only a death that
/// cost it. Where the maximums go among the effects is recorded for two effects only: after the first
/// taken off (seq 334-338); with none they follow `0x00D0`.
fn death(
    life: &mut PlayerLife,
    ids: &mut EffectIds,
    unit: &mut Unit,
    agent: &mut Agent,
    rules: LifeRules<'_>,
) -> (Vec<Vec<u8>>, Option<Vec<u8>>) {
    let target = agent.agent_id;
    agent.cancel_movement();
    let status = life.effects.status(rules.effects) | death_packets::STATUS_DEAD;
    let morale_before = unit.morale();
    unit.suffer_death_penalty(rules.body);
    let moved = unit.morale() - morale_before;

    let mut frames = vec![agent_packets::agent_update_effects(target, status).1];
    if moved != 0 {
        frames.push(agent_packets::agent_update_morale(
            target,
            (100 + unit.morale()).max(0) as u32,
        ));
        frames.push(death_packets::character_attribute_delta(
            death_packets::ATTRIBUTE_MORALE,
            moved,
        ));
    }
    frames.push(agent_packets::agent_property_update_int(
        death_packets::PROPERTY_DEATH_3,
        target,
        0,
    ));
    frames.push(death_packets::agent_death_0x00d0(target));

    let mut pools = Vec::new();
    if moved != 0 {
        pools.push(agent_packets::agent_property_update_int(
            agent_packets::AGENT_PROPERTY_ENERGY,
            target,
            unit.max_energy().max(0) as u32,
        ));
    }
    pools.push(agent_packets::agent_property_update_float(
        agent_packets::AGENT_PROPERTY_ENERGY_REGEN,
        target,
        0.0,
    ));
    if moved != 0 {
        pools.push(agent_packets::agent_property_update_int(
            agent_packets::AGENT_PROPERTY_HEALTH,
            target,
            unit.max_health().max(0) as u32,
        ));
    }
    pools.push(agent_packets::agent_property_update_float(
        effect_packets::PROPERTY_HEALTH_REGENERATION,
        target,
        0.0,
    ));

    // Newest first: seq 334 takes off Life Transfer (put on at seq 290), seq 340 Faintheartedness (251).
    let newest_first: Vec<u32> = life
        .effects
        .effects()
        .iter()
        .rev()
        .map(|effect| effect.id)
        .collect();
    if newest_first.is_empty() {
        frames.append(&mut pools);
    }
    for (index, effect_id) in newest_first.into_iter().enumerate() {
        frames.extend(life.effects.remove(
            rules.effects,
            rules.body,
            ids,
            effect_id,
            Removal::Death,
            unit,
            agent,
        ));
        if index == 0 {
            frames.append(&mut pools);
        }
    }
    life.effects.told_pips(0);
    frames.push(death_packets::agent_player_die(target));
    frames.push(death_packets::agent_update_flags(
        target,
        death_packets::FLAGS_DEAD_PLAYER,
    ));

    let countdown = rules
        .setup
        .and_then(|setup| setup.resurrection.as_ref())
        .map(|points| {
            death_packets::instance_countdown(
                death_packets::COUNTDOWN_TEXT,
                death_packets::COUNTDOWN_KIND,
                0,
                points.return_after_ms,
            )
        });
    (frames, countdown)
}

/// The return (`master-of-hexes-death.jsonl` seq 380-408), message for message aeratemark's
/// resurrection (`research/Kryta-aeratemark/game/src/Skills/Wire.rs:438-490`) and Rurik's revive with
/// `0x009F` 8 after the Energy rate:
///
/// ```text
/// 0x017E   0x00BA   0x0025 [agent, facing, 1]   0x002C [agent, x, y, plane]   0x00F1 [agent, status]
/// 0x00A2 43 [Energy rate]   0x009F 8 [0]   0x00A2 52 [1.0]   0x009F 54 [Energy]   0x00A2 55 [1.0]
/// 0x0026 [agent, 5]
/// ```
///
/// The agents of the area around the point, which retail streams between `0x0025` and `0x002C` (seq
/// 384-400), are not sent: their creation is another subject. The Energy rate is the body's pips over
/// its maximum by `body.json`'s three seconds a point a pip; retail sends 0.66/21 where that gives
/// 0.6667/21 (test 29, "After").
fn return_at(
    life: &mut PlayerLife,
    unit: &mut Unit,
    agent: &mut Agent,
    rules: LifeRules<'_>,
    points: &ResurrectionPoints,
    point: &crate::misc::ResurrectionPoint,
) -> Vec<Vec<u8>> {
    let target = agent.agent_id;
    unit.resurrect(points.health_percent, points.energy_percent);
    agent.cancel_movement();
    agent.position = point.position;
    agent.plane = point.plane;
    agent.facing = point.direction;
    life.died_ms = None;

    let energy_rate = unit.energy_pips(rules.body) as f32
        / rules.body.energy.seconds_per_point
        / unit.max_energy().max(1) as f32;
    vec![
        death_packets::instance_countdown_stop(),
        death_packets::mission_stream_start(),
        agent_packets::agent_update_direction(target, point.direction, 1).1,
        agent_packets::agent_update_position(target, point.position, point.plane).1,
        agent_packets::agent_update_effects(target, life.effects.status(rules.effects)).1,
        agent_packets::agent_property_update_float(
            agent_packets::AGENT_PROPERTY_ENERGY_REGEN,
            target,
            energy_rate,
        ),
        agent_packets::agent_property_update_int(death_packets::PROPERTY_RETURN_8, target, 0),
        agent_packets::agent_property_update_float(
            death_packets::PROPERTY_ENERGY_GIVEN,
            target,
            points.energy_percent as f32 / 100.0,
        ),
        agent_packets::agent_property_update_int(
            death_packets::PROPERTY_ENERGY_CALLOUT,
            target,
            unit.energy().max(0) as u32,
        ),
        agent_packets::agent_property_update_float(
            death_packets::PROPERTY_HEALTH_GIVEN,
            target,
            points.health_percent as f32 / 100.0,
        ),
        death_packets::agent_update_flags(target, death_packets::FLAGS_LIVING_PLAYER),
    ]
}

#[cfg(test)]
pub(crate) mod tests {
    //! Each test builds the frames this tree sends for a recorded situation and compares them, field by
    //! field, with the retail records (`recordings/client/feature/isle/`, struct layer: every field is
    //! padded to four bytes there, and turned back into the table's wire sizes here).

    use super::*;
    use crate::agents::stat_system::{FlatModifier, UnitMod};

    const STUDENTS: &str = include_str!("../../../recordings/client/feature/isle/students.jsonl");
    const TORCHES: &str = include_str!("../../../recordings/client/feature/isle/torches.jsonl");
    const DEATH: &str =
        include_str!("../../../recordings/client/feature/isle/master-of-hexes-death.jsonl");

    /// The player's base status bits in these recordings' session, which no source names and this tree
    /// does not send (`isle-conditions-torches-death.md`, test 25, open question 1; the other session,
    /// `arrive-and-tour.jsonl` seq 1785, has none).
    const SESSION_STATUS: u32 = 0x60000;

    /// The skill files the isle's effects read, and the pack's `effects.json`.
    pub(crate) fn effect_rules() -> EffectRules {
        let files = [
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/478-Bleeding/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/479-Blind/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/480-Burning/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/481-Crippled/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/482-Deep_Wound/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/483-Disease/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/484-Poison/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/485-Dazed/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/486-Weakness/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/common/2077-Cracked_Armor/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/necromancer/998-Torch_Hex/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/necromancer/999-Torch_Degeneration_Hex/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/other/monk/984-Torch_Enchantment/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/playable/necromancer/2058-Putrid_Bile/skill.json"
            ),
            include_str!(
                "../../../config/flavors/Vanilla/World/skills/playable/warrior/3426-Seven_Weapon_Stance/skill.json"
            ),
        ];
        let catalog = crate::skills::Catalog::of(
            files
                .iter()
                .map(|text| crate::skills::Skill::from_json(text).expect("the skill file reads")),
        );
        EffectRules::from_json(
            include_str!("../../../config/flavors/Vanilla/World/effects.json"),
            &catalog,
        )
        .expect("effects.json reads")
    }

    fn isle() -> LifeSetup {
        LifeSetup {
            areas: crate::agents::dynamic_object::from_json(include_str!(
                "../../../config/flavors/Vanilla/World/maps/unplaced/280/effect_areas.json"
            ))
            .expect("the areas read"),
            resurrection: Some(
                crate::misc::game_graveyard::from_json(include_str!(
                    "../../../config/flavors/Vanilla/World/maps/unplaced/280/resurrection_points.json"
                ))
                .expect("the points read"),
            ),
        }
    }

    /// The wire sizes of each field after the header, as the game table's rows give them
    /// (`game/src/Server/Protocol/Tables.rs`: 248, 249, 254, 255, 247, 276-278, 366, 369, 372, 396, 418,
    /// 448, 451, 592).
    fn sizes(header: u16) -> &'static [usize] {
        match header {
            0x0042 => &[4, 2, 4, 4, 4],
            0x0043 => &[4, 4, 4, 4],
            0x0025 => &[4, 4, 4, 1],
            0x0026 => &[4, 1],
            0x002C => &[4, 4, 4, 2],
            0x002D | 0x00D0 => &[4],
            0x0027 | 0x0044 | 0x009C | 0x00EE | 0x00F1 => &[4, 4],
            0x009F | 0x00A2 => &[4, 4, 4],
            0x00BA | 0x017E => &[],
            other => panic!("no wire sizes written for 0x{other:04X}"),
        }
    }

    /// One recorded record, turned from the struct layer into the wire frame. A status word has the
    /// session's base bits taken off.
    fn recorded(file: &str, seq: u64) -> Vec<u8> {
        let line = file
            .lines()
            .find(|line| line.starts_with(&format!("{{\"seq\":{seq},")))
            .unwrap_or_else(|| panic!("seq {seq} is in the file"));
        let record: serde_json::Value = serde_json::from_str(line).expect("a record");
        let hex = record["data"].as_str().expect("its bytes");
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
            .collect();
        let header = u16::from_le_bytes([bytes[0], bytes[1]]);
        let mut frame = header.to_le_bytes().to_vec();
        for (slot, size) in sizes(header).iter().enumerate() {
            let at = 4 + slot * 4;
            frame.extend_from_slice(&bytes[at..at + size]);
        }
        if header == 0x00F1 {
            let word =
                u32::from_le_bytes(frame[6..10].try_into().expect("a word")) & !SESSION_STATUS;
            frame[6..10].copy_from_slice(&word.to_le_bytes());
        }
        frame
    }

    fn records(file: &str, seqs: &[u64]) -> Vec<Vec<u8>> {
        seqs.iter().map(|seq| recorded(file, *seq)).collect()
    }

    /// A player's agent 25 standing at a point.
    fn agent_at(point: (f32, f32)) -> Agent {
        Agent::new(25, point, 0, (1.0, 0.0), 288.0)
    }

    struct Run {
        life: CopyLife,
        unit: Unit,
        agent: Agent,
        body: BodyRules,
        effects: EffectRules,
        setup: LifeSetup,
    }

    impl Run {
        /// Level 19's 460 maximum Health: the recorded character's, which made one pip 2/460 (test 25).
        fn new(first_id: u32, at: (f32, f32)) -> Self {
            let body = crate::agents::unit::tests::rules();
            Self {
                life: CopyLife::with_first_effect_id(first_id),
                unit: Unit::create(&body, 19),
                agent: agent_at(at),
                body,
                effects: effect_rules(),
                setup: isle(),
            }
        }

        /// One step of `ms`, as the copy runs it: the body regenerates (`RunningCopy::step`), then its
        /// life is stepped (`RunningCopy::step_life`).
        fn step(&mut self, ms: u32) -> Vec<Vec<u8>> {
            self.unit.regenerate(&self.body, ms);
            let pulses = self.life.advance_ms(u64::from(ms), Some(&self.setup));
            let rules = LifeRules {
                body: &self.body,
                effects: &self.effects,
                setup: Some(&self.setup),
            };
            self.life
                .step_player(1, &pulses, &mut self.unit, &mut self.agent, rules)
                .frames
        }

        /// Steps of 100 ms until one sends something; answers it and the milliseconds it took.
        fn until_sent(&mut self, most_ms: u32) -> (u32, Vec<Vec<u8>>) {
            let mut spent = 0;
            while spent < most_ms {
                spent += 100;
                let frames = self.step(100);
                if !frames.is_empty() {
                    return (spent, frames);
                }
            }
            panic!("nothing was sent in {most_ms} ms");
        }
    }

    /// Test 25, Disease: put on as the player stands in the circle (seq 175-178), renewed on the pulse
    /// (seq 191), and taken off one duration after the last renewal (seq 338-341); then natural
    /// regeneration's first pip 5 s later (seq 402).
    #[test]
    fn a_students_condition_is_put_on_renewed_and_taken_off_as_recorded() {
        let mut run = Run::new(127, (-10830.0, 1173.0 + 95.0));
        assert_eq!(run.step(100), records(STUDENTS, &[175, 176, 177, 178]));
        // The area's pulse falls at 3000 ms on the copy's clock: a renewal alone.
        let (_, renewed) = run.until_sent(3_000);
        assert_eq!(renewed, records(STUDENTS, &[191]));
        // The player walks away; the next pulse does not reach it, and the effect ends 5000 ms after
        // the renewal, on the copy's 8000 ms.
        run.agent.position = (-10830.0 + 300.0, 1173.0);
        let (_, removed) = run.until_sent(6_000);
        assert_eq!(removed, records(STUDENTS, &[338, 339, 340, 341]));
        // No pip at once: the degeneration kept the body from being calm, and natural regeneration
        // starts 5 s later (seq 338 -> 402 is 4969 ms on retail's clock).
        let (waited, pip) = run.until_sent(10_000);
        assert_eq!(waited, 5_000);
        assert_eq!(pip, records(STUDENTS, &[402]));
    }

    /// Test 25, Burning: three seconds on a three-second pulse, so the effect runs out on the tick of
    /// the next pulse, and the batch is the whole taking-off and the whole putting-on (seq 1698-1705).
    #[test]
    fn an_effect_that_ends_on_the_pulse_is_taken_off_and_put_on_in_one_batch() {
        let mut run = Run::new(128, (-10876.0, 2686.0 + 50.0));
        assert_eq!(run.step(100), records(STUDENTS, &[1662, 1663, 1664, 1665]));
        let (_, renewed) = run.until_sent(3_000);
        assert_eq!(renewed.len(), 1, "the 3000 ms pulse renews: {renewed:?}");
        let (_, again) = run.until_sent(3_000);
        assert_eq!(
            again,
            records(STUDENTS, &[1698, 1699, 1700, 1701, 1702, 1703, 1704, 1705])
        );
    }

    /// Test 25, Deep Wound: maximum Health 20 percent lower, and the regeneration in force told again
    /// over the new maximum (seq 2264-2267: one natural pip over 368).
    #[test]
    fn deep_wound_lowers_the_maximum_and_tells_the_rate_over_it() {
        let mut run = Run::new(128, (-10848.0 + 400.0, 3193.0));
        run.unit.modify_health(-100);
        let (waited, pip) = run.until_sent(10_000);
        assert_eq!(
            (waited, pip.len()),
            (5_000, 1),
            "the first natural pip, over 460"
        );
        run.agent.position = (-10848.0, 3193.0);
        assert_eq!(run.step(100), records(STUDENTS, &[2264, 2265, 2266, 2267]));
    }

    /// Test 26, the Torch of Hexes: the first hex brings the class's marks 1 and 9 and bit 0x800
    /// (seq 76-79), and they go with it (seq 322-325).
    #[test]
    fn a_torch_hex_brings_and_takes_the_hex_marks() {
        let mut run = Run::new(123, (-4890.0 + 100.0, 2826.0));
        assert_eq!(run.step(100), records(TORCHES, &[76, 77, 78, 79]));
        run.agent.position = (0.0, 0.0);
        let (_, removed) = run.until_sent(31_000);
        assert_eq!(removed, records(TORCHES, &[322, 323, 324, 325]));
    }

    /// Test 29: the player dies under two hexes with degeneration (seq 329-348) and returns at the
    /// isle's point 10 s later (seq 380-408).
    ///
    /// The recorded character had 460 maximum Health and 24 Energy before the death (388 = 480 x 0.85
    /// less 20, 21 = 20 x 0.85 + 4); what took the 20 and gave the 4 is not in the recording, so the body
    /// here is given the same with two flat modifiers. The hexes stand for Life Transfer and
    /// Faintheartedness, whose skill is not in any compared frame: the Torch Degeneration Hex is a hex
    /// with degeneration as they are. Retail's effect ids were 100 and 159; this copy hands out 100 and
    /// 101, so the newer is compared as 101.
    #[test]
    fn a_death_and_the_return_are_the_recorded_ticks() {
        let mut run = Run::new(100, (3478.0, 3917.0));
        run.unit = Unit::create(&run.body, 20);
        run.unit
            .handle_flat(&run.body, UnitMod::Health, FlatModifier::Total, -20.0, true);
        run.unit
            .handle_flat(&run.body, UnitMod::Energy, FlatModifier::Total, 4.0, true);
        assert_eq!((run.unit.max_health(), run.unit.max_energy()), (460, 24));
        run.step(100);
        let rules = LifeRules {
            body: &run.body,
            effects: &run.effects,
            setup: Some(&run.setup),
        };
        for _ in 0..2 {
            run.life
                .put_on(1, 999, 0, 15.0, &mut run.unit, &mut run.agent, rules);
        }
        run.step(100);

        run.unit.modify_health(-1_000);
        let died = run.step(100);
        let mut expected = records(
            DEATH,
            &[
                329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 340, 341, 342, 343, 345, 346,
            ],
        );
        // seq 334 takes off the newer effect, retail's 159, this copy's 101.
        expected[5] = crate::server::packets::effect_packets::effect_removed(25, 101);
        // seq 348, the countdown: 0x0575, kind 5, nothing elapsed, 10000 ms - its wire form is the
        // builder's own test (`DeathPackets.rs`).
        expected.push(death_packets::instance_countdown(0x0575, 5, 0, 10_000));
        assert_eq!(died, expected);

        // Nothing while dead, then the return when the countdown has run.
        let (waited, returned) = run.until_sent(20_000);
        assert_eq!(waited, 10_000);
        let expected = records(
            DEATH,
            &[380, 381, 383, 393, 401, 402, 403, 404, 405, 406, 408],
        );
        assert_eq!(returned.len(), expected.len());
        for (index, (ours, theirs)) in returned.iter().zip(&expected).enumerate() {
            if index == 5 {
                // seq 402, the Energy rate: the same message for the same body, and a value that
                // differs in the third figure - retail 0.66/21, `body.json` 0.6667/21.
                assert_eq!(ours[..10], theirs[..10]);
                let rate =
                    |frame: &[u8]| f32::from_le_bytes(frame[10..14].try_into().expect("a float"));
                assert!(
                    (rate(ours) - rate(theirs)).abs() / rate(theirs) < 0.011,
                    "{} against {}",
                    rate(ours),
                    rate(theirs)
                );
                continue;
            }
            assert_eq!(ours, theirs, "the return's message {index}");
        }
        assert_eq!(
            (run.unit.health(), run.unit.max_health(), run.unit.energy()),
            (388, 388, 21)
        );
        assert_eq!(
            run.agent.position,
            (f32::from_bits(0x44f0_a29b), f32::from_bits(0x45d0_ffc0))
        );
    }
    /// Test 25, natural regeneration: one pip more every 2000 ms after the first, and when Health is at
    /// its top the client is told `0x009F` 32, not a 44 of zero (seq 402-486, then 574).
    #[test]
    fn natural_regeneration_climbs_and_ends_with_32() {
        let mut run = Run::new(127, (0.0, 0.0));
        run.unit.modify_health(-200);
        let (first, pip) = run.until_sent(10_000);
        assert_eq!((first, pip), (5_000, records(STUDENTS, &[402])));
        for seq in [419, 431, 438, 449, 462, 486] {
            let (waited, pip) = run.until_sent(3_000);
            assert_eq!((waited, pip), (2_000, records(STUDENTS, &[seq])));
        }
        let (_, done) = run.until_sent(60_000);
        assert_eq!(done, records(STUDENTS, &[574]));
        assert_eq!(run.unit.health(), run.unit.max_health());
    }

    /// The running copy steps a told body's life and pushes its frames to that body's client alone.
    #[test]
    fn a_running_copy_pushes_a_bodys_effects_to_its_own_client() {
        use crate::districts::{PeerView, Pushed, RunningCopy, Standing};
        let run = Run::new(1, (0.0, 0.0));
        let mut copy = RunningCopy::new(280, 1);
        let view = |player_id: u32| PeerView {
            player_id,
            agent_id: player_id,
            name: format!("player {player_id}"),
            standing: Standing {
                position: (0.0, 0.0),
                plane: 0,
                direction: (1.0, 0.0),
            },
            equipped: [0; 9],
            displayed_rank: 0,
            map_id: 280,
            district: 1,
        };
        copy.place(1, Agent::new(25, (-10830.0, 1173.0), 0, (1.0, 0.0), 288.0));
        copy.give_unit(1, Unit::create(&run.body, 19));
        copy.place(2, Agent::new(26, (0.0, 0.0), 0, (1.0, 0.0), 288.0));
        copy.give_unit(2, Unit::create(&run.body, 19));
        let (tx1, mut rx1) = tokio::sync::mpsc::unbounded_channel();
        let (tx2, mut rx2) = tokio::sync::mpsc::unbounded_channel();
        let start = Instant::now();
        copy.join(view(1), tx1, start);
        copy.join(view(2), tx2, start);
        copy.step_life(start, Some(&run.setup), Some(&run.body), &run.effects);
        copy.step_life(
            start + std::time::Duration::from_millis(100),
            Some(&run.setup),
            Some(&run.body),
            &run.effects,
        );
        match rx1.try_recv() {
            Ok(Pushed::Frames(frames)) => {
                assert_eq!(
                    &frames[0][..2],
                    &[0x42, 0x00],
                    "the Student of Disease's effect"
                );
                assert_eq!(&frames[0][2..6], &25u32.to_le_bytes());
            }
            other => panic!("not the effect: {other:?}"),
        }
        assert!(
            rx2.try_recv().is_err(),
            "the other player, outside every area, is told nothing"
        );
    }
    /// The world reads the shipped pack's effects against its skills, and map 280's areas and point
    /// (`World::load_life`).
    #[test]
    fn the_shipped_pack_is_read_by_the_world() {
        let log = common::logging::Log::new();
        let mut world = crate::world::World::new(1);
        world
            .load_skills("../config/flavors/Vanilla/World/skills", &log)
            .expect("the skills read");
        world
            .load_life("../config/flavors/Vanilla/World", &log)
            .expect("the effects, areas and points read");
        assert_eq!(world.effect_rules().len(), 15);
        let crippled = world.effect_rules().kind(481).expect("Crippled");
        assert_eq!((crippled.speed_percent, crippled.status), (-50, 8));
        let wound = world.effect_rules().kind(482).expect("Deep Wound");
        assert_eq!(
            (wound.max_health_percent, wound.max_health_cap),
            (-20, Some(100))
        );
    }
}
