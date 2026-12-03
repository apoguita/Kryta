//! One running copy's fights: each player's attack on an NPC, swing by swing; what the attacked NPC
//! goes through - its damage, its death, its return, its regeneration; and the Master of Damage's test.
//! The reference's attack loop (`Unit::AttackerStateUpdate` called from `Unit::Update` when
//! `isAttackReady`, `src/server/game/Entities/Unit/Unit.cpp`; `Creature::Respawn`,
//! `Creature.cpp`) with this game's messages and order.
//!
//! Every message and its order is a retail recording of 2026-12-02 on the Isle of the Nameless
//! (`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`):
//!
//! ```text
//! the order      [0x0035 [me, base, modifier]]   0x00A0 [4, me, target, 0]   0x009F [8, me, 1]
//! each swing     0x00A0 [4, me, target, 0], then at the hit:
//!                0x009F [1, me, 0]   0x00CF [me, 25]   [0x009F [42, target, max]]   0x00A3 [16|17, target, me, -points/max]
//! target dead    at the next swing: 0x009F [8, me, 0]
//! stopped        0x009F [8, me, 0]   [0x009F [3, me, 0] when a swing had begun and not landed]
//! NPC death      250 ms after the hit: 0x00F1 [npc, 0x10]   0x0026 [npc, 8]
//! NPC return     the map's time later: 0x00F1 [npc, 0]   0x00A2 [55, npc, 1.0]   0x0026 [npc, 9]
//! ```
//!
//! (`practice-target.jsonl` seq 124-131, 140-307, 311-313, 315, 554-557; `armour-suits.jsonl` seq 68-75,
//! 151-152, 255-257; `own-skill.jsonl` seq 10-20.) Maximum Health is sent with the first hit an NPC ever
//! takes on a connection and never again (`armour-suits.jsonl` seq 75, after a return). An NPC's natural
//! regeneration is told as `0x00A2 [44]`, from 5 s after its last hit and one quantum more every 2 s
//! (`armour-suits.jsonl` seq 217-349), and a hit on a regenerating NPC tells the rate of zero after the
//! damage (`master-of-damage.jsonl` seq 193-194).
//!
//! The damage number is not this file's: [`Fight::step`] is handed the one function that makes it
//! (`Damage.rs`), and a swing whose number cannot be made lands nothing.
//!
//! Time is handed in - nothing here reads a clock - so a test can step a fight by milliseconds.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::damage::{Missing, Swing, SwingAsk};
use super::rules::{CombatRules, DamageJudge, NpcCombat, WeaponKind};
use crate::agents::{BodyRules, Unit};
use crate::server::packets::{agent_packets, chat_packets, combat_packets, death_packets};

/// What the copy knows of one of its NPCs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NpcInfo {
    /// Its definition.
    pub definition: u32,
    /// Its team, as the wire's dword.
    pub team: u32,
}

/// Who a batch of frames is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    /// One player's connection.
    Player(u32),
    /// Every connection that was told the NPC exists.
    Knowing(u32),
}

/// A batch of frames and who it is for.
#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    /// Who.
    pub audience: Audience,
    /// The frames, in order.
    pub frames: Vec<Vec<u8>>,
}

/// The player who attacks and what it attacks with.
#[derive(Debug, Clone, PartialEq)]
pub struct Attacker {
    /// The player.
    pub player_id: u32,
    /// Its agent.
    pub agent: u32,
    /// Its level.
    pub level: u32,
    /// The weapon in its lead hand.
    pub weapon: WeaponKind,
    /// That item's modifier words.
    pub modifiers: Vec<u32>,
    /// The rank of the weapon's attribute, when this tree holds it (it holds none yet: `Damage.rs`).
    pub rank: Option<u32>,
    /// The modifier on the weapon's attack duration: 1.0 with no effect that changes it.
    pub speed_modifier: f32,
}

/// Why an attack was not started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The target is none of the copy's living NPCs.
    NoBody,
    /// Its team is not one the world attacks.
    NotAFoe,
    /// It is dead.
    Dead,
    /// No recording measured when a swing of this interval lands.
    NoSwingTiming(u32),
}

/// One player's attack.
#[derive(Debug, Clone)]
struct Attack {
    agent: u32,
    target: u32,
    interval_ms: u64,
    hit_after_ms: u64,
    next_swing_ms: u64,
    hit_due_ms: Option<u64>,
    ask: SwingAsk,
}

/// One player's test with a judge.
#[derive(Debug, Clone)]
struct Test {
    start_ms: u64,
    /// Damage counted, by the judge's second since `start_ms`.
    seconds: Vec<u32>,
    /// The average reports already said.
    reported: u32,
    bowed_ms: Option<u64>,
    /// When the best-second line is due, once the total line was said.
    best_due_ms: Option<u64>,
}

/// What a copy's fights hold between steps.
#[derive(Debug, Clone, Default)]
pub struct Fight {
    last: Option<Instant>,
    clock_ms: u64,
    attacks: BTreeMap<u32, Attack>,
    /// The attack speed each player's client was last told, as the two floats' bits.
    told_speed: BTreeMap<u32, (u32, u32)>,
    /// Who was told each NPC's maximum Health.
    health_told: BTreeMap<u32, BTreeSet<u32>>,
    /// The regeneration pips each NPC was last told at.
    told_pips: BTreeMap<u32, i32>,
    /// NPC deaths and returns to tell, by when: `(due, npc, a return)`.
    pending: Vec<(u64, u32, bool)>,
    /// The judges' tests, by `(judge, player)`.
    tests: BTreeMap<(u32, u32), Test>,
    /// A team an NPC has for now in place of its own.
    teams: BTreeMap<u32, u32>,
    /// The last thing a swing's number lacked, for the log.
    missing: Option<Missing>,
}

/// The first of the coded string's numeric parameters: `0x0101`, `0x0102`, `0x0103` name the first,
/// second and third (`docs/evidence/recordings-2026-12-02/chat.md`, "How the records are read";
/// OpenTyria `GmText.c`; `master-of-damage.jsonl` seq 349).
const FIRST_PARAMETER: u16 = 0x0101;

impl Fight {
    /// The fight's clock at `now`, in milliseconds since it started.
    fn at(&self, now: Instant) -> u64 {
        match self.last {
            Some(last) => self
                .clock_ms
                .saturating_add(now.saturating_duration_since(last).as_millis() as u64),
            None => self.clock_ms,
        }
    }

    /// What the last swing's number lacked, once, for the log.
    pub fn take_missing(&mut self) -> Option<Missing> {
        self.missing.take()
    }

    /// Whether a player is attacking.
    pub fn attacking(&self, player_id: u32) -> Option<u32> {
        self.attacks.get(&player_id).map(|attack| attack.target)
    }

    /// The team an NPC has now.
    pub fn team_of(&self, npc: u32, own: u32) -> u32 {
        self.teams.get(&npc).copied().unwrap_or(own)
    }

    /// A player orders an attack (`GAME_CMSG_ATTACK_AGENT`, `0x8026 [target, 0]`): answers the frames
    /// that start it - the attack speed when it is not the one the client was last told
    /// (`armour-suits.jsonl` seq 68 and 99; none at seq 204), the first swing and the acting flag
    /// (`practice-target.jsonl` seq 129-131) - or why it was not started.
    pub fn start(
        &mut self,
        now: Instant,
        who: Attacker,
        target: u32,
        npc: Option<NpcInfo>,
        unit: Option<&Unit>,
        rules: &CombatRules,
    ) -> Result<Vec<Vec<u8>>, Refused> {
        let (Some(npc), Some(unit)) = (npc, unit) else {
            return Err(Refused::NoBody);
        };
        if !rules.foe_teams.contains(&self.team_of(target, npc.team)) {
            return Err(Refused::NotAFoe);
        }
        if unit.is_dead() {
            return Err(Refused::Dead);
        }
        let interval_ms = (who.weapon.attack_seconds * who.speed_modifier * 1000.0).round() as u32;
        let timing = rules
            .swing(interval_ms)
            .ok_or(Refused::NoSwingTiming(interval_ms))?;
        let t = self.at(now);
        let mut frames = Vec::new();
        let speed = (
            who.weapon.attack_seconds.to_bits(),
            who.speed_modifier.to_bits(),
        );
        if self.told_speed.insert(who.player_id, speed) != Some(speed) {
            frames.push(combat_packets::agent_update_attack_speed(
                who.agent,
                who.weapon.attack_seconds,
                who.speed_modifier,
            ));
        }
        frames.push(combat_packets::swing_begins(who.agent, target));
        frames.push(agent_packets::agent_property_update_int(
            combat_packets::PROPERTY_ACTING,
            who.agent,
            1,
        ));
        self.attacks.insert(
            who.player_id,
            Attack {
                agent: who.agent,
                target,
                interval_ms: u64::from(timing.interval_ms),
                hit_after_ms: u64::from(timing.hit_after_ms),
                next_swing_ms: t + u64::from(timing.interval_ms),
                hit_due_ms: Some(t + u64::from(timing.hit_after_ms)),
                ask: SwingAsk {
                    level: who.level,
                    weapon: who.weapon,
                    modifiers: who.modifiers,
                    rank: who.rank,
                    armour: None,
                },
            },
        );
        Ok(frames)
    }

    /// The player's attack is stopped - it moved, or played an emote: `0x009F [8, me, 0]`, and
    /// `0x009F [3, me, 0]` when a swing had begun and not landed (`armour-suits.jsonl` seq 152 after a
    /// landed swing, seq 256-257 inside one; `own-skill.jsonl` seq 19-20). Nothing when it was not
    /// attacking.
    pub fn stop(&mut self, player_id: u32) -> Vec<Vec<u8>> {
        let Some(attack) = self.attacks.remove(&player_id) else {
            return Vec::new();
        };
        let mut frames = vec![agent_packets::agent_property_update_int(
            combat_packets::PROPERTY_ACTING,
            attack.agent,
            0,
        )];
        if attack.hit_due_ms.is_some() {
            frames.push(agent_packets::agent_property_update_int(
                combat_packets::PROPERTY_SWING_CUT,
                attack.agent,
                0,
            ));
        }
        frames
    }

    /// A player left the copy.
    pub fn forget(&mut self, player_id: u32) {
        self.attacks.remove(&player_id);
        self.told_speed.remove(&player_id);
        for told in self.health_told.values_mut() {
            told.remove(&player_id);
        }
        self.tests.retain(|(_, player), _| *player != player_id);
    }

    /// A player played an emote aimed at an NPC: a judge whose test it is running and whose ending
    /// emote this is closes the test at its next second (`master-of-damage.jsonl` seq 338, 348).
    /// Answers whether it did.
    pub fn emote_at(
        &mut self,
        now: Instant,
        player_id: u32,
        target: u32,
        command: &str,
        npc: Option<NpcInfo>,
        map: Option<&NpcCombat>,
    ) -> bool {
        let Some(judge) = npc.and_then(|npc| map.and_then(|map| map.judge(npc.definition))) else {
            return false;
        };
        if !judge.ended_by_emote.eq_ignore_ascii_case(command) {
            return false;
        }
        let t = self.at(now);
        match self.tests.get_mut(&(target, player_id)) {
            Some(test) if test.bowed_ms.is_none() => {
                test.bowed_ms = Some(t);
                true
            }
            _ => false,
        }
    }

    /// One step of the copy's fights to `now`: the NPCs' regeneration by the time that passed, each
    /// attack's swings and hits that fell due in order, the deaths and returns that fell due, the
    /// judges' lines, and the regeneration rates that changed. `damage` makes a swing's number.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now: Instant,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) -> Vec<Delivery> {
        let t = self.at(now);
        let elapsed = t - self.clock_ms;
        self.clock_ms = t;
        self.last = Some(now);
        self.step_to(t, elapsed, units, info, rules, map, body, damage)
    }

    /// [`Fight::step`] by a number of milliseconds: what a test drives.
    #[allow(clippy::too_many_arguments)]
    pub fn step_ms(
        &mut self,
        elapsed_ms: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) -> Vec<Delivery> {
        self.clock_ms += elapsed_ms;
        let t = self.clock_ms;
        self.step_to(t, elapsed_ms, units, info, rules, map, body, damage)
    }

    /// Start an attack at the fight's own clock: what a test drives with [`Fight::step_ms`].
    pub fn start_now(
        &mut self,
        who: Attacker,
        target: u32,
        npc: Option<NpcInfo>,
        unit: Option<&Unit>,
        rules: &CombatRules,
    ) -> Result<Vec<Vec<u8>>, Refused> {
        self.last = None;
        self.start(Instant::now(), who, target, npc, unit, rules)
    }

    /// An emote at the fight's own clock: what a test drives with [`Fight::step_ms`].
    pub fn emote_now(
        &mut self,
        player_id: u32,
        target: u32,
        command: &str,
        npc: Option<NpcInfo>,
        map: Option<&NpcCombat>,
    ) -> bool {
        self.last = None;
        self.emote_at(Instant::now(), player_id, target, command, npc, map)
    }

    #[allow(clippy::too_many_arguments)]
    fn step_to(
        &mut self,
        t: u64,
        elapsed: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) -> Vec<Delivery> {
        let mut out = Vec::new();
        // The NPCs' own Health runs by the time that passed (`Unit::regenerate`), before this step's
        // hits, so a hit's interruption is what the next step's regeneration starts from.
        let elapsed = u32::try_from(elapsed).unwrap_or(u32::MAX);
        for unit in units.values_mut() {
            unit.regenerate(body, elapsed);
        }

        let players: Vec<u32> = self.attacks.keys().copied().collect();
        for player_id in players {
            let Some(mut attack) = self.attacks.remove(&player_id) else {
                continue;
            };
            let mut going = true;
            loop {
                let hit = attack.hit_due_ms.filter(|due| *due <= t);
                let swing = Some(attack.next_swing_ms).filter(|due| *due <= t);
                match (hit, swing) {
                    (Some(hit), swing) if swing.is_none_or(|swing| hit <= swing) => {
                        attack.hit_due_ms = None;
                        let frames = self.land(
                            player_id, &attack, hit, units, info, rules, map, body, damage,
                        );
                        if !frames.is_empty() {
                            out.push(Delivery {
                                audience: Audience::Player(player_id),
                                frames,
                            });
                        }
                    }
                    (_, Some(swing)) => {
                        let alive = units
                            .get(&attack.target)
                            .is_some_and(|unit| !unit.is_dead());
                        let foe = info(attack.target).is_some_and(|npc| {
                            rules
                                .foe_teams
                                .contains(&self.team_of(attack.target, npc.team))
                        });
                        if !alive || !foe {
                            // The target died: the attack ends at the swing that would have come
                            // (`practice-target.jsonl` seq 315, 547 ms after the last hit, the
                            // swing's own time).
                            out.push(Delivery {
                                audience: Audience::Player(player_id),
                                frames: vec![agent_packets::agent_property_update_int(
                                    combat_packets::PROPERTY_ACTING,
                                    attack.agent,
                                    0,
                                )],
                            });
                            going = false;
                            break;
                        }
                        out.push(Delivery {
                            audience: Audience::Player(player_id),
                            frames: vec![combat_packets::swing_begins(attack.agent, attack.target)],
                        });
                        attack.hit_due_ms = Some(swing + attack.hit_after_ms);
                        attack.next_swing_ms = swing + attack.interval_ms;
                    }
                    _ => break,
                }
            }
            if going {
                self.attacks.insert(player_id, attack);
            }
        }

        // Deaths and returns that fell due, in their order.
        self.pending.sort_by_key(|(due, npc, _)| (*due, *npc));
        let due: Vec<(u64, u32, bool)> = self
            .pending
            .iter()
            .copied()
            .filter(|(at, _, _)| *at <= t)
            .collect();
        self.pending.retain(|(at, _, _)| *at > t);
        for (at, npc, returning) in due {
            if returning {
                if let Some(unit) = units.get_mut(&npc) {
                    unit.resurrect(100, 100);
                }
                out.push(Delivery {
                    audience: Audience::Knowing(npc),
                    frames: vec![
                        agent_packets::agent_update_effects(npc, 0).1,
                        agent_packets::agent_property_update_float(
                            combat_packets::PROPERTY_HEALTH_GIVEN,
                            npc,
                            1.0,
                        ),
                        death_packets::agent_update_flags(npc, combat_packets::FLAGS_LIVING_NPC),
                    ],
                });
            } else {
                self.told_pips.remove(&npc);
                out.push(Delivery {
                    audience: Audience::Knowing(npc),
                    frames: vec![
                        agent_packets::agent_update_effects(npc, death_packets::STATUS_DEAD).1,
                        death_packets::agent_update_flags(npc, combat_packets::FLAGS_DEAD_NPC),
                    ],
                });
                let respawn = info(npc)
                    .and_then(|npc| map.and_then(|map| map.body(npc.definition)))
                    .and_then(|body| body.respawn_after_ms);
                if let Some(after) = respawn {
                    self.pending.push((at + u64::from(after), npc, true));
                }
            }
        }

        out.extend(self.judge(t, units, info, map));

        // Regeneration rates that changed, told to whoever was told the NPC's Health. A body that
        // regenerated to its top is told nothing: no recording shows what an NPC is then sent.
        for (npc, told) in &self.health_told {
            let Some(unit) = units.get(npc) else {
                continue;
            };
            let pips = unit.health_pips(body);
            let was = self.told_pips.get(npc).copied().unwrap_or(0);
            if pips == was || (pips == 0 && unit.health() >= unit.max_health()) || unit.is_dead() {
                continue;
            }
            self.told_pips.insert(*npc, pips);
            let frame = crate::agents::effects::regeneration_frame(unit, body, *npc, pips);
            for player in told {
                out.push(Delivery {
                    audience: Audience::Player(*player),
                    frames: vec![frame.clone()],
                });
            }
        }
        out
    }

    /// A swing lands at `at`: its number, the frames, and what it does to the NPC.
    #[allow(clippy::too_many_arguments)]
    fn land(
        &mut self,
        player_id: u32,
        attack: &Attack,
        at: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
    ) -> Vec<Vec<u8>> {
        let npc = attack.target;
        if units.get(&npc).is_none_or(Unit::is_dead) {
            return Vec::new();
        }
        let known = info(npc);
        let stated = known.and_then(|known| map.and_then(|map| map.body(known.definition)));
        let ask = SwingAsk {
            armour: stated.and_then(|body| body.armour),
            ..attack.ask.clone()
        };
        let swing = match damage(&ask) {
            Ok(swing) => swing,
            Err(missing) => {
                self.missing = Some(missing);
                return Vec::new();
            }
        };
        let mut frames = vec![
            agent_packets::agent_property_update_int(
                combat_packets::PROPERTY_SWING_LANDED,
                attack.agent,
                0,
            ),
            combat_packets::adrenaline_gained(attack.agent, rules.adrenaline_per_hit),
        ];
        frames.extend(self.hit(
            player_id,
            attack.agent,
            npc,
            swing,
            at,
            units,
            info,
            rules,
            map,
            body,
        ));
        frames
    }

    /// Damage dealt by a player's agent at the fight's own clock: what is not a swing - a skill's - and
    /// what a test drives. Answers the frames for the dealer's own client.
    #[allow(clippy::too_many_arguments)]
    pub fn strike_now(
        &mut self,
        player_id: u32,
        dealer: u32,
        npc: u32,
        swing: Swing,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
    ) -> Vec<Vec<u8>> {
        let at = self.clock_ms;
        self.hit(
            player_id, dealer, npc, swing, at, units, info, rules, map, body,
        )
    }

    /// Damage on an NPC at `at`: maximum Health with the first hit a connection sees, the damage, and
    /// what it does - a death, a judge's heal, a stopped regeneration, a judge's count.
    #[allow(clippy::too_many_arguments)]
    fn hit(
        &mut self,
        player_id: u32,
        dealer: u32,
        npc: u32,
        swing: Swing,
        at: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        rules: &CombatRules,
        map: Option<&NpcCombat>,
        body: &BodyRules,
    ) -> Vec<Vec<u8>> {
        let Some(unit) = units.get_mut(&npc).filter(|unit| !unit.is_dead()) else {
            return Vec::new();
        };
        let known = info(npc);
        let max = unit.max_health().max(1) as u32;
        let mut frames = Vec::new();
        if self.health_told.entry(npc).or_default().insert(player_id) {
            frames.push(agent_packets::agent_property_update_int(
                agent_packets::AGENT_PROPERTY_HEALTH,
                npc,
                max,
            ));
        }
        frames.push(combat_packets::damage(
            npc,
            dealer,
            swing.points,
            max,
            swing.critical,
        ));

        let judge = known.and_then(|known| map.and_then(|map| map.judge(known.definition)));
        let points = i32::try_from(swing.points).unwrap_or(i32::MAX);
        unit.interrupt_natural_regeneration();
        if judge.is_some_and(|judge| judge.heals_before_lethal) && points >= unit.health() {
            // The Master of Damage heals in full before a lethal hit: the hit is sent whole, then the
            // heal of everything he had lost with it (`master-of-damage.jsonl` seq 219-220: 92 into 79
            // left, then `[55, 92, 1.0]`); he does not die.
            unit.modify_health(unit.max_health());
            frames.push(agent_packets::agent_property_update_float(
                combat_packets::PROPERTY_HEALTH_GIVEN,
                npc,
                1.0,
            ));
        } else {
            unit.modify_health(-points);
            if unit.is_dead() {
                self.pending
                    .push((at + u64::from(rules.death_after_hit_ms), npc, false));
            }
        }
        // A hit stops the NPC's regeneration, and a rate it was told is told again as zero after the
        // damage (`master-of-damage.jsonl` seq 193-194).
        let pips = unit.health_pips(body);
        if !unit.is_dead() && self.told_pips.get(&npc).copied().unwrap_or(0) != pips {
            self.told_pips.insert(npc, pips);
            frames.push(crate::agents::effects::regeneration_frame(
                unit, body, npc, pips,
            ));
        }

        if let Some(judge) = judge {
            let second = u64::from(judge.second_ms);
            let test = self.tests.entry((npc, player_id)).or_insert_with(|| Test {
                // The test's seconds are the judge's own clock's: the first is the one the first hit
                // fell in (`master-of-damage.jsonl`: the first hit at tick 646139015, his reports at
                // 646143156 + 5000 n, so his second began at 646138156).
                start_ms: at - at % second,
                seconds: Vec::new(),
                reported: 0,
                bowed_ms: None,
                best_due_ms: None,
            });
            if test.best_due_ms.is_none() {
                let index = ((at - test.start_ms) / second) as usize;
                if test.seconds.len() <= index {
                    test.seconds.resize(index + 1, 0);
                }
                test.seconds[index] += swing.points;
            }
        }
        frames
    }

    /// The judges' lines that fell due.
    fn judge(
        &mut self,
        t: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        map: Option<&NpcCombat>,
    ) -> Vec<Delivery> {
        let mut out = Vec::new();
        let mut done = Vec::new();
        for (&(npc, player), test) in self.tests.iter_mut() {
            let Some(known) = info(npc) else {
                continue;
            };
            let Some(judge) = map.and_then(|map| map.judge(known.definition)) else {
                continue;
            };
            let second = u64::from(judge.second_ms);
            let every = u64::from(judge.report_every_seconds);
            // The averages, every `every` seconds, until the test is closed.
            loop {
                let due = test.start_ms + (u64::from(test.reported) + 1) * every * second;
                if due > t
                    || test.bowed_ms.is_some_and(|bowed| due > bowed)
                    || test.best_due_ms.is_some()
                {
                    break;
                }
                let first = (test.reported as usize) * every as usize;
                test.reported += 1;
                if let Some(average) = window_average(&test.seconds, first, every as usize) {
                    out.push(Delivery {
                        audience: Audience::Player(player),
                        frames: line(judge, npc, &[judge.average_text], &[average]),
                    });
                }
            }
            // The total, at the judge's first second after the emote.
            if let (Some(bowed), None) = (test.bowed_ms, test.best_due_ms) {
                let closing = test.start_ms + ((bowed - test.start_ms) / second + 1) * second;
                if closing <= t {
                    let seconds = ((closing - test.start_ms) / second) as u32;
                    let total: u32 = test.seconds.iter().sum();
                    let mut frames = vec![agent_packets::agent_property_update_int(
                        judge.before_closing_line,
                        npc,
                        0,
                    )];
                    frames.extend(line(
                        judge,
                        npc,
                        &[judge.total_text],
                        &[total, seconds, total / seconds.max(1)],
                    ));
                    if let Some(unit) = units.get_mut(&npc) {
                        frames.push(heal_to_full(unit, npc));
                    }
                    frames.push(combat_packets::agent_update_allegiance(
                        npc,
                        judge.team_while_closing,
                    ));
                    self.teams.insert(npc, judge.team_while_closing);
                    out.push(Delivery {
                        audience: Audience::Player(player),
                        frames,
                    });
                    test.best_due_ms = Some(closing + u64::from(judge.best_after_ms));
                }
            }
            // The best second, `best_after_ms` after the total; then the judge is a foe again.
            if test.best_due_ms.is_some_and(|due| due <= t) {
                let (index, best) = test.seconds.iter().copied().enumerate().fold(
                    (0, 0),
                    |held, (index, points)| {
                        if points > held.1 {
                            (index, points)
                        } else {
                            held
                        }
                    },
                );
                let mut frames = vec![agent_packets::agent_property_update_int(
                    judge.before_closing_line,
                    npc,
                    0,
                )];
                frames.extend(line(
                    judge,
                    npc,
                    &[judge.best_text],
                    &[best, index as u32 + 1],
                ));
                if let Some(unit) = units.get_mut(&npc) {
                    frames.push(heal_to_full(unit, npc));
                }
                frames.push(combat_packets::agent_update_allegiance(npc, known.team));
                self.teams.remove(&npc);
                out.push(Delivery {
                    audience: Audience::Player(player),
                    frames,
                });
                done.push((npc, player));
            }
        }
        for key in done {
            self.tests.remove(&key);
        }
        out
    }
}

/// The average of one report's window: the damage of its seconds over the seconds up to the last that
/// held any - one reading of `master-of-damage.jsonl`'s four reports (seq 103, 175, 259, 329: 188 / 5
/// = 37, 239 / 5 = 47, 317 / 5 = 63 with its third second empty, 116 / 4 = 29 with its last second
/// empty), floored. `None` for a window with no damage: no recording shows what is then said.
fn window_average(seconds: &[u32], first: usize, length: usize) -> Option<u32> {
    let window: Vec<u32> = (first..first + length)
        .map(|index| seconds.get(index).copied().unwrap_or(0))
        .collect();
    let last = window.iter().rposition(|points| *points > 0)?;
    Some(window.iter().sum::<u32>() / (last as u32 + 1))
}

/// A judge's line: the coded string's ids, each number as a parameter, then who says it
/// (`master-of-damage.jsonl` seq 103-104, 349-350).
fn line(judge: &DamageJudge, npc: u32, text: &[u32], numbers: &[u32]) -> Vec<Vec<u8>> {
    let mut body = Vec::new();
    for id in text {
        body.extend(chat_packets::coded_number(*id));
    }
    for (index, number) in numbers.iter().enumerate() {
        body.push(FIRST_PARAMETER + index as u16);
        body.extend(chat_packets::coded_number(*number));
    }
    let mut frames: Vec<Vec<u8>> = chat_packets::fragments(&body)
        .into_iter()
        .map(chat_packets::chat_message_core)
        .collect();
    frames.push(chat_packets::chat_message_npc(
        npc,
        judge.channel,
        &judge.speaker_name,
    ));
    frames
}

/// Heal a body to full, told as `0x00A2 [55, npc, given]` - what it lacked over its maximum
/// (`master-of-damage.jsonl` seq 351: 260 of 590 = 0.44068; seq 403: 0.0 when full).
fn heal_to_full(unit: &mut Unit, npc: u32) -> Vec<u8> {
    let max = unit.max_health().max(1);
    let given = (max - unit.health()).max(0) as f32 / max as f32;
    unit.modify_health(max);
    agent_packets::agent_property_update_float(combat_packets::PROPERTY_HEALTH_GIVEN, npc, given)
}

#[cfg(test)]
mod tests {
    //! Each test drives a fight by the milliseconds of a retail recording and compares the frames it
    //! sends with the recorded records (`recordings/client/feature/isle/`, struct layer: every field
    //! padded to four bytes there, turned back into the table's wire sizes here). The damage numbers are
    //! the recorded ones, handed in where `Damage.rs` would make them.

    use super::*;

    const PRACTICE: &str =
        include_str!("../../../recordings/client/feature/isle/practice-target.jsonl");
    const SUITS: &str = include_str!("../../../recordings/client/feature/isle/armour-suits.jsonl");
    const MASTER: &str =
        include_str!("../../../recordings/client/feature/isle/master-of-damage.jsonl");

    fn rules() -> CombatRules {
        CombatRules::from_json(include_str!(
            "../../../config/flavors/Vanilla/World/combat.json"
        ))
        .expect("combat.json reads")
    }

    fn isle() -> NpcCombat {
        NpcCombat::from_json(
            include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/npc_combat.json"),
            280,
        )
        .expect("npc_combat.json reads")
    }

    fn mon1() -> u32 {
        u32::from_be_bytes(*b"mon1")
    }

    /// The recorded player (agent 25) with the recorded axe (item type 2), at a speed modifier.
    fn axe(rules: &CombatRules, speed_modifier: f32) -> Attacker {
        Attacker {
            player_id: 1,
            agent: 25,
            level: 20,
            weapon: rules.weapon(2).expect("the axe").clone(),
            modifiers: Vec::new(),
            rank: None,
            speed_modifier,
        }
    }

    /// The wire sizes of each field after the header (`game/src/Server/Protocol/Tables.rs`).
    fn sizes(header: u16) -> &'static [usize] {
        match header {
            0x0035 | 0x009F | 0x00A2 => &[4, 4, 4],
            0x00A0 | 0x00A3 => &[4, 4, 4, 4],
            0x00CF | 0x00F1 | 0x002F => &[4, 4],
            0x0026 => &[4, 1],
            other => panic!("no wire sizes written for 0x{other:04X}"),
        }
    }

    /// The units of a recorded string field, up to its terminator.
    fn units_from(bytes: &[u8]) -> Vec<u8> {
        let units: Vec<[u8; 2]> = bytes
            .chunks(2)
            .map(|pair| [pair[0], pair[1]])
            .take_while(|pair| *pair != [0, 0])
            .collect();
        let mut out = (units.len() as u16).to_le_bytes().to_vec();
        out.extend(units.into_iter().flatten());
        out
    }

    /// One recorded record, turned from the struct layer into the wire frame.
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
        match header {
            0x005D => frame.extend(units_from(&bytes[4..])),
            0x005F => {
                frame.extend_from_slice(&bytes[4..8]);
                frame.extend_from_slice(&bytes[8..12]);
                frame.extend(units_from(&bytes[12..]));
            }
            _ => {
                for (slot, size) in sizes(header).iter().enumerate() {
                    let at = 4 + slot * 4;
                    frame.extend_from_slice(&bytes[at..at + size]);
                }
            }
        }
        frame
    }

    fn records(file: &str, seqs: &[u64]) -> Vec<Vec<u8>> {
        seqs.iter().map(|seq| recorded(file, *seq)).collect()
    }

    /// A recorded record's client tick.
    fn tick(file: &str, seq: u64) -> u64 {
        let line = file
            .lines()
            .find(|line| line.starts_with(&format!("{{\"seq\":{seq},")))
            .expect("the record");
        serde_json::from_str::<serde_json::Value>(line).expect("a record")["tick"]
            .as_u64()
            .expect("a tick")
    }

    /// Step a fight one millisecond at a time, gathering what it sends with the millisecond and who it
    /// is for.
    #[allow(clippy::too_many_arguments)]
    fn run(
        fight: &mut Fight,
        ms: u64,
        from: u64,
        units: &mut BTreeMap<u32, Unit>,
        info: &dyn Fn(u32) -> Option<NpcInfo>,
        map: &NpcCombat,
        damage: &mut dyn FnMut(&SwingAsk) -> Result<Swing, Missing>,
        sent: &mut Vec<(u64, Audience, Vec<u8>)>,
    ) {
        let (rules, body) = (rules(), crate::agents::unit::tests::rules());
        for at in from + 1..=from + ms {
            for delivery in fight.step_ms(1, units, info, &rules, Some(map), &body, damage) {
                for frame in delivery.frames {
                    sent.push((at, delivery.audience, frame));
                }
            }
        }
    }

    /// The swing timings the recordings drift by: the server's ticks put a recorded swing up to 27 ms
    /// off an exact grid (`practice-target.jsonl` seq 278: 11610 ms after the first swing, 11583 on the
    /// grid).
    const DRIFT_MS: u64 = 30;

    /// Seven Weapon Stance's 0.67: the order (seq 129-131), fifteen swings, two of three kinds of
    /// critical, the first with maximum Health (seq 142), the target dead 250 ms after the lethal hit
    /// with 38 sent against 28 left (seq 307-313), the attack's end at the next swing (seq 315), and the
    /// target back in place exactly 30 s after its death (seq 554-557).
    #[test]
    fn a_practice_target_is_swung_at_to_death_and_comes_back() {
        let (rules, map, body) = (rules(), isle(), crate::agents::unit::tests::rules());
        let mut units = BTreeMap::from([(29, Unit::create_creature(&body, 20, None, None))]);
        assert_eq!(units[&29].max_health(), 480, "seq 142");
        let info = |agent: u32| {
            (agent == 29).then_some(NpcInfo {
                definition: 152,
                team: mon1(),
            })
        };
        let mut fight = Fight::default();
        let start = fight
            .start_now(axe(&rules, 0.67), 29, info(29), units.get(&29), &rules)
            .expect("started");
        assert_eq!(start, records(PRACTICE, &[129, 130, 131]));

        let recorded_hits = [
            (32, false),
            (33, false),
            (10, false),
            (28, false),
            (63, true),
            (20, false),
            (31, false),
            (39, false),
            (63, true),
            (18, false),
            (63, true),
            (20, false),
            (15, false),
            (17, false),
            (38, false),
        ];
        let mut hits = recorded_hits.iter().map(|(points, critical)| Swing {
            points: *points,
            critical: *critical,
        });
        let mut damage = |_: &SwingAsk| Ok(hits.next().expect("a recorded hit"));
        let mut sent = Vec::new();
        run(
            &mut fight,
            44_000,
            0,
            &mut units,
            &info,
            &map,
            &mut damage,
            &mut sent,
        );

        let seqs: [u64; 66] = [
            140, 141, 142, 143, 149, 151, 152, 153, 156, 158, 159, 160, 163, 169, 170, 171, 174,
            179, 180, 181, 189, 191, 192, 193, 212, 214, 215, 216, 223, 225, 226, 227, 232, 234,
            235, 236, 245, 247, 248, 249, 252, 254, 255, 256, 261, 263, 264, 265, 268, 270, 271,
            272, 278, 281, 282, 283, 298, 305, 306, 307, 311, 313, 315, 554, 555, 557,
        ];
        let frames: Vec<Vec<u8>> = sent.iter().map(|(_, _, frame)| frame.clone()).collect();
        assert_eq!(frames, records(PRACTICE, &seqs));
        let start_tick = tick(PRACTICE, 130);
        for ((at, _, _), seq) in sent.iter().zip(seqs) {
            let want = tick(PRACTICE, seq) - start_tick;
            assert!(
                at.abs_diff(want) <= DRIFT_MS,
                "seq {seq}: sent at {at}, recorded at {want}"
            );
        }
        let when = |seq: u64| sent[seqs.iter().position(|one| *one == seq).unwrap()].0;
        assert_eq!(when(140), 344, "the first hit, seq 130 to 140");
        assert_eq!(when(311) - when(307), 250, "the death after the lethal hit");
        assert_eq!(when(554) - when(311), 30_000, "the return after the death");
        assert!(
            sent[..60]
                .iter()
                .all(|(_, audience, _)| *audience == Audience::Player(1))
        );
        assert!(
            sent[60..62]
                .iter()
                .chain(&sent[63..])
                .all(|(_, audience, _)| *audience == Audience::Knowing(29))
        );
        assert_eq!(units[&29].health(), 480, "back with full Health");
        assert_eq!(fight.attacking(1), None);
    }

    /// The axe at modifier 1.0: the speed told (seq 68), the hit 563 ms after the swing (seq 69 to 73)
    /// and the next swing 1330 ms after the first (`master-of-damage.jsonl` seq 316 to 327).
    #[test]
    fn an_unstanced_axe_lands_at_563_and_swings_every_1330() {
        let (rules, map, body) = (rules(), isle(), crate::agents::unit::tests::rules());
        let mut units = BTreeMap::from([(29, Unit::create_creature(&body, 20, None, None))]);
        let info = |agent: u32| {
            (agent == 29).then_some(NpcInfo {
                definition: 152,
                team: mon1(),
            })
        };
        let mut fight = Fight::default();
        let start = fight
            .start_now(axe(&rules, 1.0), 29, info(29), units.get(&29), &rules)
            .expect("started");
        assert_eq!(start, records(SUITS, &[68, 69, 70]));
        let mut damage = |_: &SwingAsk| {
            Ok(Swing {
                points: 2,
                critical: false,
            })
        };
        let mut sent = Vec::new();
        run(
            &mut fight,
            1330,
            0,
            &mut units,
            &info,
            &map,
            &mut damage,
            &mut sent,
        );
        let mut want = records(SUITS, &[73, 74]);
        want.push(agent_packets::agent_property_update_int(42, 29, 480));
        want.push(recorded(SUITS, 75));
        want.push(recorded(SUITS, 69));
        let frames: Vec<Vec<u8>> = sent.iter().map(|(_, _, frame)| frame.clone()).collect();
        assert_eq!(frames, want);
        assert_eq!((sent[0].0, sent[4].0), (563, 1330));
    }

    /// The Suit of 80: no speed told when it is the one last told (seq 206-207), maximum Health with the
    /// first hit (seq 211), a move inside a swing stops it with `[8]` and `[3]` (seq 256-257), and the
    /// suit's regeneration told from 5 s after its last hit, one quantum more every 2 s (seq 301, 318,
    /// 347).
    #[test]
    fn a_stopped_attack_leaves_the_suit_to_regenerate() {
        let (rules, map, body) = (rules(), isle(), crate::agents::unit::tests::rules());
        let mut units = BTreeMap::from([
            (29, Unit::create_creature(&body, 20, None, None)),
            (30, Unit::create_creature(&body, 20, None, None)),
        ]);
        let info = |agent: u32| match agent {
            29 => Some(NpcInfo {
                definition: 152,
                team: mon1(),
            }),
            30 => Some(NpcInfo {
                definition: 153,
                team: mon1(),
            }),
            _ => None,
        };
        let mut fight = Fight::default();
        fight
            .start_now(axe(&rules, 0.67), 29, info(29), units.get(&29), &rules)
            .expect("started");
        assert!(fight.stop(1).len() == 2, "stopped inside its first swing");
        assert_eq!(fight.stop(1), Vec::<Vec<u8>>::new(), "nothing to stop");
        let start = fight
            .start_now(axe(&rules, 0.67), 30, info(30), units.get(&30), &rules)
            .expect("started");
        assert_eq!(start, records(SUITS, &[206, 207]));

        let mut hits = [
            (17, false),
            (8, false),
            (16, false),
            (29, false),
            (44, true),
        ]
        .into_iter()
        .map(|(points, critical)| Swing { points, critical });
        let mut damage = |_: &SwingAsk| Ok(hits.next().expect("a recorded hit"));
        let start_tick = tick(SUITS, 206);
        let moved = tick(SUITS, 256) - start_tick;
        let mut sent = Vec::new();
        run(
            &mut fight,
            moved,
            0,
            &mut units,
            &info,
            &map,
            &mut damage,
            &mut sent,
        );
        let seqs = [
            209, 210, 211, 212, 215, 219, 220, 221, 224, 228, 229, 230, 234, 238, 239, 240, 246,
            248, 249, 250, 253,
        ];
        let frames: Vec<Vec<u8>> = sent.iter().map(|(_, _, frame)| frame.clone()).collect();
        assert_eq!(frames, records(SUITS, &seqs));
        assert_eq!(fight.stop(1), records(SUITS, &[256, 257]));
        let last_hit = sent[19].0;

        let mut after = Vec::new();
        run(
            &mut fight,
            10_000,
            moved,
            &mut units,
            &info,
            &map,
            &mut damage,
            &mut after,
        );
        let frames: Vec<Vec<u8>> = after.iter().map(|(_, _, frame)| frame.clone()).collect();
        assert_eq!(frames, records(SUITS, &[301, 318, 347]));
        let times: Vec<u64> = after.iter().map(|(at, _, _)| at - last_hit).collect();
        assert_eq!(times, vec![5000, 7000, 9000], "recorded 5015, 7015, 9031");
    }

    /// The Master of Damage: maximum Health with the first hit (seq 42), the heal before a lethal hit
    /// (seq 219-220), the four averages every 5 s (seq 103-104, 175-176, 259-260, 329-330), and `/bow`
    /// (seq 338) answered at his next second with the total, a heal and 'nonc' (seq 348-353) and 8 s
    /// later with the best second and 'mon1' (seq 400-405).
    #[test]
    fn the_master_of_damage_judges_a_test_and_closes_it_on_a_bow() {
        let (rules, map, body) = (rules(), isle(), crate::agents::unit::tests::rules());
        let mut units = BTreeMap::from([(92, Unit::create_creature(&body, 20, Some(590), None))]);
        let info = |agent: u32| {
            (agent == 92).then_some(NpcInfo {
                definition: 144,
                team: mon1(),
            })
        };
        let mut fight = Fight::default();
        // His second began at tick 646138156: the reports are 5000 ms after it, n times.
        let origin = tick(MASTER, 103) - 5000;
        let hits: [(u64, u32, bool); 21] = [
            (43, 13, false),
            (59, 31, false),
            (73, 63, true),
            (80, 17, false),
            (98, 64, false),
            (120, 60, false),
            (131, 63, true),
            (144, 63, true),
            (151, 38, false),
            (168, 15, false),
            (180, 31, false),
            (196, 53, false),
            (219, 92, true),
            (241, 63, false),
            (250, 63, true),
            (257, 15, false),
            (268, 43, false),
            (282, 65, false),
            (307, 5, false),
            (321, 3, false),
            (334, 3, false),
        ];
        let bowed = tick(MASTER, 338) - origin;
        let mut damage =
            |_: &SwingAsk| -> Result<Swing, Missing> { unreachable!("no swing is ordered") };
        let mut sent = Vec::new();
        let mut struck = Vec::new();
        let mut at = 0;
        for end in 1..=29_000u64 {
            for (seq, points, critical) in hits {
                if tick(MASTER, seq) - origin == at {
                    struck.push((
                        seq,
                        fight.strike_now(
                            1,
                            25,
                            92,
                            Swing { points, critical },
                            &mut units,
                            &info,
                            &rules,
                            Some(&map),
                            &body,
                        ),
                    ));
                }
            }
            if at == bowed {
                assert!(fight.emote_now(1, 92, "bow", info(92), Some(&map)));
            }
            run(
                &mut fight,
                1,
                at,
                &mut units,
                &info,
                &map,
                &mut damage,
                &mut sent,
            );
            at = end;
        }
        assert_eq!(struck[0].1, records(MASTER, &[42, 43]));
        for (seq, frames) in &struck[1..] {
            if *seq == 219 {
                assert_eq!(
                    *frames,
                    records(MASTER, &[219, 220]),
                    "the heal before a lethal hit"
                );
            } else {
                assert_eq!(*frames, records(MASTER, &[*seq]), "seq {seq}");
            }
        }
        let seqs = [
            103, 104, 175, 176, 259, 260, 329, 330, 348, 349, 350, 351, 353, 400, 401, 402, 403,
            405,
        ];
        let frames: Vec<Vec<u8>> = sent.iter().map(|(_, _, frame)| frame.clone()).collect();
        assert_eq!(frames, records(MASTER, &seqs));
        for ((at, audience, _), seq) in sent.iter().zip(seqs) {
            assert_eq!(*at, tick(MASTER, seq) - origin, "seq {seq}");
            assert_eq!(*audience, Audience::Player(1));
        }
        assert_eq!(fight.team_of(92, mon1()), mon1(), "his own team again");
    }
}
