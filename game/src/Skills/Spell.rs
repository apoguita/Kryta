//! A player using one of its own skills: the reference's `Spell` (`Spells/Spell.cpp`: `Spell::prepare`,
//! `Spell::cast`, `Spell::finish`) for the cast's checks and its steps, and `SpellHistory`
//! (`Spells/SpellHistory.cpp`) for the recharges, with the game's messages.
//!
//! Every message, value and order is a retail recording of 2026-12-02 on map 280
//! (`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`):
//!
//! - **a skill with an activation** (test 31, Putrid Bile, `own-skill.jsonl` seq 50-223): at the order
//!   `0x00E4`, the Energy spent (`0x00A2` 62), kind 60 and kind 8 with 1 (seq 51-54); one activation
//!   later `0x00E5` with the recharge, kind 58, the visual on the recipient (kind 20), the effect, kind 8
//!   with 0 and with 1 (seq 65-73); one aftercast later `0x00E3` and kind 8 with 0 (seq 81-82); and
//!   `0x00E6` exactly the recharge after `0x00E5` (seq 161);
//! - **an instant skill** (test 23, Seven Weapon Stance, `practice-target.jsonl` seq 98-113): one batch -
//!   `0x00E4`, the Energy, `0x00E5`, kind 48, the visual on the body (kind 21), the effect, `0x00E3` -
//!   and `0x00E6` the recharge later (seq 374).
//!
//! Which messages a kind of skill sends where the recordings show only one of each is Rurik's order
//! of a cast (`docs/port/28-skill-system.md`, "The order of a cast"): kind 21 before kind 20 on the
//! landing, kind 60 without a target as `0x009F` for a skill that does not land on another body, and
//! no `0x00E5` or `0x00E6` for a skill with no recharge.
//!
//! What is checked before a skill is used (`Spell::CheckCast`): that it is on the body's bar, that it
//! is not recharging, that the body is not casting, that the body has the Energy, and that a skill
//! aimed at another body names a living one. A refused use **sends nothing**: retail's answer to a
//! refusal is not in any recording on this build (Rurik's two chat lines and `0x00E2` are its own
//! builds', and its energy line is a reconstruction by its own word, `authsrv.py:27399`); the session
//! logs the refusal.
//!
//! Attack skills (`0x8027`) are not used: this tree keeps no adrenaline and no attack, and an attack
//! skill's `0x00E5` rides the weapon's hit (`isle-attacks-and-skill.md`, test 27).

use std::collections::BTreeMap;

use super::factory::{self, Amount, CastKind};
use crate::data_stores::skill_table::{NO_VISUAL, SkillRecord};
use crate::server::packets::{agent_packets, skill_packets};

/// The bar a load tells a player (`Player::load_block`, `0x00DA`): eight empty slots, as this tree
/// keeps no bar of a character's own. It is the bar a skill is checked against.
pub const LOAD_SKILLBAR: [u32; 8] = [0; 8];

/// What `0x8046` (`GAME_CMSG_USE_SKILL`) and `0x8027` say: the skill, which copy of it on the bar, the
/// target, and the call byte (`own-skill.jsonl` seq 50: `[2058, 0, 29, 0]`; `master-of-damage.jsonl`
/// seq 45: `0x8027 [330, 0, 92, 0]` - the same four fields, `28-skill-system.md` disagreement #7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UseSkill {
    /// The skill's id.
    pub skill: u32,
    /// Which copy of it.
    pub copy: u32,
    /// The agent it is aimed at; 0 for none.
    pub target: u32,
    /// The call byte.
    pub call: u8,
}

impl UseSkill {
    /// Read the message's body, the header taken off: three dwords and a byte (`Tables.rs:86`).
    pub fn read(body: &[u8]) -> Option<Self> {
        if body.len() < 13 {
            return None;
        }
        let dword =
            |at: usize| u32::from_le_bytes([body[at], body[at + 1], body[at + 2], body[at + 3]]);
        Some(Self {
            skill: dword(0),
            copy: dword(4),
            target: dword(8),
            call: body[12],
        })
    }
}

/// Why a use was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The world holds no such skill.
    UnknownSkill,
    /// The skill is an attack skill: this tree keeps no adrenaline and no attack.
    AttackSkill,
    /// The body is not in the copy, or holds nothing.
    NoBody,
    /// The body is dead.
    Dead,
    /// The skill is not on the body's bar.
    NotOnBar,
    /// The skill recharges until this time on the copy's clock.
    Recharging(u64),
    /// The body is still casting, until this time.
    Busy(u64),
    /// The body has less Energy than the skill costs.
    NotEnoughEnergy {
        /// The cost.
        needs: u32,
        /// What the body has.
        has: i32,
    },
    /// The skill is aimed at another body and names none that is alive.
    NoLivingTarget,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::UnknownSkill => f.write_str("the world holds no such skill"),
            Refusal::AttackSkill => f.write_str(
                "it is an attack skill, and this tree keeps no adrenaline and no attack",
            ),
            Refusal::NoBody => f.write_str("the player has no body in the copy"),
            Refusal::Dead => f.write_str("the body is dead"),
            Refusal::NotOnBar => f.write_str("it is not on the body's bar"),
            Refusal::Recharging(until) => write!(f, "it recharges until {until} ms"),
            Refusal::Busy(until) => write!(f, "the body casts until {until} ms"),
            Refusal::NotEnoughEnergy { needs, has } => {
                write!(f, "it costs {needs} Energy and the body has {has}")
            }
            Refusal::NoLivingTarget => f.write_str("it names no living body to land on"),
        }
    }
}

/// Where a cast's lasting effect goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOn {
    /// The caster's own body: a skill whose record aims at no one else (target kind 0).
    Caster,
    /// Another body, by agent id.
    Target(u32),
}

/// One cast in progress: what the steps after the order need.
#[derive(Debug, Clone, PartialEq)]
pub struct Cast {
    /// The caster's agent.
    pub caster: u32,
    /// The skill.
    pub skill: u32,
    /// Which copy of it.
    pub copy: u32,
    /// Whether it is used at once.
    pub instant: bool,
    /// The agent it lands on, when that is another body.
    pub target: Option<u32>,
    /// Where its lasting effect goes.
    pub effect_on: EffectOn,
    /// The caster's rank in the skill's attribute.
    pub rank: u32,
    /// Its effect's duration at the rank, when the record states one in seconds.
    pub duration: Option<u32>,
    /// The recharge in whole seconds; 0 for none.
    pub recharge: u32,
    /// The visual on the caster (the record's +0x78), when it has one.
    pub caster_visual: Option<u32>,
    /// The visual on the recipient (the record's +0x7C), when it has one.
    pub target_visual: Option<u32>,
    /// When it lands, on the copy's clock.
    pub lands_ms: u64,
    /// When the caster is free again.
    pub free_ms: u64,
    landed: bool,
}

/// What a body's skills hold between uses: its bar, the time each skill recharges until, and the cast
/// in progress.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Caster {
    bar: Option<[u32; 8]>,
    recharged_at: BTreeMap<(u32, u32), u64>,
    cast: Option<Cast>,
}

/// A step a cast has reached, for the copy to carry out.
#[derive(Debug, Clone, PartialEq)]
pub enum Due {
    /// The activation ended: `0x00E5`, the landing, the effect.
    Land(Cast),
    /// The aftercast ended: `0x00E3`.
    Complete(Cast),
    /// A recharge ended: `0x00E6`, by agent, skill and copy.
    Recharged(u32, u32, u32),
}

/// Every player's skills in one copy, by player id.
#[derive(Debug, Clone, Default)]
pub struct Casts {
    casters: BTreeMap<u32, Caster>,
    /// Recharges outstanding: when, which player, which agent, skill and copy.
    recharges: Vec<(u64, u32, u32, u32, u32)>,
}

/// A time in seconds as milliseconds of the copy's clock.
fn ms(seconds: f32) -> u64 {
    if seconds.is_finite() && seconds > 0.0 {
        (f64::from(seconds) * 1000.0).round() as u64
    } else {
        0
    }
}

impl Casts {
    /// The bar a player's skills are checked against: its own once set, the load's until then.
    pub fn bar(&self, player_id: u32) -> [u32; 8] {
        self.casters
            .get(&player_id)
            .and_then(|caster| caster.bar)
            .unwrap_or(LOAD_SKILLBAR)
    }

    /// Give a player's body a bar.
    pub fn set_bar(&mut self, player_id: u32, bar: [u32; 8]) {
        self.casters.entry(player_id).or_default().bar = Some(bar);
    }

    /// A player left the copy: its casts and recharges go with it.
    pub fn forget(&mut self, player_id: u32) {
        self.casters.remove(&player_id);
        self.recharges
            .retain(|(_, player, ..)| *player != player_id);
    }

    /// Check a use and, when it may go ahead, begin it: the Energy is taken from `unit`, and the frames
    /// of the order are answered with the cast. `target_alive` is whether the named target is a living
    /// body of the copy (`None` when the copy holds no such body). The cast's later steps come from
    /// [`Casts::due`].
    #[allow(clippy::too_many_arguments)]
    pub fn begin(
        &mut self,
        player_id: u32,
        caster_agent: u32,
        used: UseSkill,
        record: &SkillRecord,
        unit: &mut crate::agents::Unit,
        target_alive: Option<bool>,
        now_ms: u64,
    ) -> Result<(Vec<Vec<u8>>, Cast), Refusal> {
        let kind = factory::cast_kind(record);
        if kind == CastKind::Attack {
            return Err(Refusal::AttackSkill);
        }
        if unit.is_dead() {
            return Err(Refusal::Dead);
        }
        if !self.bar(player_id).contains(&used.skill) {
            return Err(Refusal::NotOnBar);
        }
        let caster = self.casters.entry(player_id).or_default();
        if let Some(until) = caster.recharged_at.get(&(used.skill, used.copy))
            && *until > now_ms
        {
            return Err(Refusal::Recharging(*until));
        }
        if let Some(cast) = caster.cast.as_ref()
            && cast.free_ms > now_ms
        {
            return Err(Refusal::Busy(cast.free_ms));
        }
        let cost = u32::from(record.energy());
        if i64::from(unit.energy()) < i64::from(cost) {
            return Err(Refusal::NotEnoughEnergy {
                needs: cost,
                has: unit.energy(),
            });
        }
        let aims_elsewhere = record.target != 0;
        let target = if aims_elsewhere {
            if used.target == 0 || target_alive != Some(true) {
                return Err(Refusal::NoLivingTarget);
            }
            (used.target != caster_agent).then_some(used.target)
        } else {
            None
        };

        let rank = unit.attribute(u32::from(record.attribute)).1;
        let instant = kind == CastKind::Instant;
        let lands_ms = if instant {
            now_ms
        } else {
            now_ms + ms(record.activation)
        };
        let free_ms = if instant {
            now_ms
        } else {
            lands_ms + ms(record.aftercast)
        };
        let visual = |id: u32| (id != NO_VISUAL).then_some(id);
        let cast = Cast {
            caster: caster_agent,
            skill: used.skill,
            copy: used.copy,
            instant,
            target,
            effect_on: if aims_elsewhere {
                EffectOn::Target(used.target)
            } else {
                EffectOn::Caster
            },
            rank,
            duration: factory::amount(record, Amount::Duration, rank),
            recharge: if record.recharge >= 0x7FFF_FFFF {
                0
            } else {
                record.recharge
            },
            caster_visual: visual(record.caster_body_animation_id),
            target_visual: visual(record.target_body_animation_id),
            lands_ms,
            free_ms,
            landed: false,
        };

        let max_energy = unit.max_energy();
        unit.modify_energy(-i32::try_from(cost).unwrap_or(i32::MAX));
        let skill = word(used.skill);
        let mut frames = vec![skill_packets::skill_activate(
            caster_agent,
            skill,
            used.copy,
        )];
        if cost > 0 {
            frames.push(agent_packets::agent_property_update_float(
                skill_packets::PROPERTY_ENERGY_SPENT,
                caster_agent,
                -(cost as f32) / max_energy.max(1) as f32,
            ));
        }
        if !instant {
            frames.push(match target {
                Some(target) => skill_packets::agent_property_update_int_target(
                    skill_packets::PROPERTY_SKILL_BEGINS,
                    caster_agent,
                    target,
                    used.skill,
                ),
                None => agent_packets::agent_property_update_int(
                    skill_packets::PROPERTY_SKILL_BEGINS,
                    caster_agent,
                    used.skill,
                ),
            });
            frames.push(agent_packets::agent_property_update_int(
                skill_packets::PROPERTY_ACTING,
                caster_agent,
                1,
            ));
        }
        caster.cast = Some(cast.clone());
        Ok((frames, cast))
    }

    /// The steps the copy's clock has reached by `now_ms`, oldest first, for each player: a landing,
    /// a completion, a recharge's end. A landing schedules its skill's recharge from the landing's
    /// own time, so `0x00E6` is exactly the recharge after `0x00E5` (`own-skill.jsonl` seq 65 and 161).
    pub fn due(&mut self, now_ms: u64) -> Vec<(u32, Due)> {
        let mut due = Vec::new();
        for (player_id, caster) in self.casters.iter_mut() {
            let Some(cast) = caster.cast.as_mut() else {
                continue;
            };
            if !cast.landed && cast.lands_ms <= now_ms {
                land(
                    cast,
                    *player_id,
                    &mut caster.recharged_at,
                    &mut self.recharges,
                );
                due.push((cast.lands_ms, *player_id, Due::Land(cast.clone())));
            }
            if cast.landed && cast.free_ms <= now_ms {
                let done = cast.clone();
                caster.cast = None;
                if !done.instant {
                    due.push((done.free_ms, *player_id, Due::Complete(done)));
                }
            }
        }
        let mut index = 0;
        while index < self.recharges.len() {
            let (until, player_id, agent, skill, copy) = self.recharges[index];
            if until <= now_ms {
                self.recharges.remove(index);
                due.push((until, player_id, Due::Recharged(agent, skill, copy)));
            } else {
                index += 1;
            }
        }
        due.sort_by_key(|(at, ..)| *at);
        due.into_iter()
            .map(|(_, player_id, step)| (player_id, step))
            .collect()
    }
}

impl Casts {
    /// Land an instant skill's cast at once, in the order's own batch (`practice-target.jsonl` seq
    /// 99-113 are one batch): its recharge is scheduled and the caster is free. `None` when the player
    /// has no cast waiting to land.
    pub fn land_at_once(&mut self, player_id: u32) -> Option<Cast> {
        let caster = self.casters.get_mut(&player_id)?;
        let mut cast = caster.cast.take()?;
        if cast.landed {
            return None;
        }
        land(
            &mut cast,
            player_id,
            &mut caster.recharged_at,
            &mut self.recharges,
        );
        Some(cast)
    }
}

/// A cast lands: its recharge runs from now, until the recharge in whole seconds later.
fn land(
    cast: &mut Cast,
    player_id: u32,
    recharged_at: &mut BTreeMap<(u32, u32), u64>,
    recharges: &mut Vec<(u64, u32, u32, u32, u32)>,
) {
    cast.landed = true;
    if cast.recharge > 0 {
        let until = cast.lands_ms + u64::from(cast.recharge) * 1000;
        recharged_at.insert((cast.skill, cast.copy), until);
        recharges.push((until, player_id, cast.caster, cast.skill, cast.copy));
    }
}

/// A skill id as the bar messages write it: a word (`Tables.rs:437-440`).
fn word(skill: u32) -> u16 {
    u16::try_from(skill).unwrap_or(u16::MAX)
}

/// What a landing sends before its effect: `0x00E5` when the skill recharges, then for a skill with an
/// activation kind 58, for an instant one kind 48 with the skill, and the visuals - on the caster
/// (kind 21), on the recipient (kind 20).
pub fn landing_head(cast: &Cast) -> Vec<Vec<u8>> {
    let skill = word(cast.skill);
    let mut frames = Vec::new();
    if cast.recharge > 0 {
        frames.push(skill_packets::skill_recharge(
            cast.caster,
            skill,
            cast.copy,
            cast.recharge,
        ));
    }
    frames.push(if cast.instant {
        agent_packets::agent_property_update_int(
            skill_packets::PROPERTY_INSTANT_SKILL,
            cast.caster,
            cast.skill,
        )
    } else {
        agent_packets::agent_property_update_int(
            skill_packets::PROPERTY_SKILL_FINISHED,
            cast.caster,
            0,
        )
    });
    if let Some(visual) = cast.caster_visual {
        frames.push(agent_packets::agent_property_update_int(
            skill_packets::PROPERTY_VISUAL_ON_SELF,
            cast.caster,
            visual,
        ));
    }
    if let (Some(visual), Some(target)) = (cast.target_visual, cast.target) {
        frames.push(skill_packets::agent_property_update_int_target(
            skill_packets::PROPERTY_VISUAL_ON_RECIPIENT,
            target,
            cast.caster,
            visual,
        ));
    }
    frames
}

/// What a landing sends after its effect: for a skill with an activation kind 8 with 0 and with 1
/// (`own-skill.jsonl` seq 72-73); for an instant one `0x00E3` (`practice-target.jsonl` seq 113).
pub fn landing_tail(cast: &Cast) -> Vec<Vec<u8>> {
    if cast.instant {
        vec![skill_packets::skill_activated(
            cast.caster,
            word(cast.skill),
            cast.copy,
        )]
    } else {
        vec![
            agent_packets::agent_property_update_int(
                skill_packets::PROPERTY_ACTING,
                cast.caster,
                0,
            ),
            agent_packets::agent_property_update_int(
                skill_packets::PROPERTY_ACTING,
                cast.caster,
                1,
            ),
        ]
    }
}

/// The aftercast's end: `0x00E3` and kind 8 with 0 (`own-skill.jsonl` seq 81-82).
pub fn complete(cast: &Cast) -> Vec<Vec<u8>> {
    vec![
        skill_packets::skill_activated(cast.caster, word(cast.skill), cast.copy),
        agent_packets::agent_property_update_int(skill_packets::PROPERTY_ACTING, cast.caster, 0),
    ]
}

/// The recharge's end: `0x00E6` (`own-skill.jsonl` seq 161).
pub fn recharged(agent: u32, skill: u32, copy: u32) -> Vec<u8> {
    skill_packets::skill_recharged(agent, word(skill), copy)
}

#[cfg(test)]
mod tests {
    //! Each test builds the frames this tree sends for a recorded use of a skill and compares them,
    //! field by field, with the retail records (`recordings/client/feature/isle/`, struct layer: every
    //! field is padded to four bytes there, and turned back into the table's wire sizes here).

    use std::time::Instant;

    use super::*;
    use crate::agents::{Agent, BodyRules, EffectRules, FlatModifier, LifeRules, Unit, UnitMod};
    use crate::districts::{PeerView, Pushed, RunningCopy, Standing};

    const OWN_SKILL: &str = include_str!("../../../recordings/client/feature/isle/own-skill.jsonl");
    const PRACTICE: &str =
        include_str!("../../../recordings/client/feature/isle/practice-target.jsonl");

    /// The wire sizes of each field after the header, as the game table's rows give them
    /// (`game/src/Server/Protocol/Tables.rs`: 86, 269, 276, 278, 369, 370, 372, 437-440, 451).
    fn sizes(header: u16) -> &'static [usize] {
        match header {
            // A client message is recorded without its 0x8000 bit (`own-skill.jsonl` seq 50: `46 00`).
            0x0046 => &[4, 4, 4, 1],
            0x00E3 | 0x00E4 | 0x00E6 => &[4, 2, 4],
            0x00E5 => &[4, 2, 4, 4],
            0x0042 => &[4, 2, 4, 4, 4],
            0x0044 | 0x00F1 => &[4, 4],
            0x003B => &[4, 1, 1, 1],
            0x009F | 0x00A2 => &[4, 4, 4],
            0x00A0 => &[4, 4, 4, 4],
            other => panic!("no wire sizes written for 0x{other:04X}"),
        }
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
        for (slot, size) in sizes(header).iter().enumerate() {
            let at = 4 + slot * 4;
            frame.extend_from_slice(&bytes[at..at + size]);
        }
        frame
    }

    fn records(file: &str, seqs: &[u64]) -> Vec<Vec<u8>> {
        seqs.iter().map(|seq| recorded(file, *seq)).collect()
    }

    fn skill(text: &str) -> crate::skills::Skill {
        crate::skills::Skill::from_json(text).expect("the skill file reads")
    }

    /// The two skills the recordings use, as the pack writes them.
    fn catalog() -> crate::skills::Catalog {
        crate::skills::Catalog::of([
            skill(include_str!(
                "../../../config/flavors/Vanilla/World/skills/playable/necromancer/2058-Putrid_Bile/skill.json"
            )),
            skill(include_str!(
                "../../../config/flavors/Vanilla/World/skills/playable/warrior/3426-Seven_Weapon_Stance/skill.json"
            )),
        ])
    }

    /// A copy of map 280 with the player (player 1, agent 25) in it, told, and holding `unit`; the
    /// Suit of 60 Armor as agent 29, a level 20 creature of 480 Health
    /// (`isle-attacks-and-skill.md`, test 23).
    struct Run {
        copy: RunningCopy,
        outbox: tokio::sync::mpsc::UnboundedReceiver<Pushed>,
        body: BodyRules,
        effects: EffectRules,
        catalog: crate::skills::Catalog,
    }

    impl Run {
        fn new(unit: Unit, first_effect_id: u32) -> Self {
            let body = crate::agents::unit::tests::rules();
            let mut copy = RunningCopy::new(280, 1);
            *copy.life_mut() = crate::agents::CopyLife::with_first_effect_id(first_effect_id);
            copy.place(
                1,
                Agent::new(25, (-5915.0 + 100.0, 2079.0), 0, (1.0, 0.0), 288.0),
            );
            copy.give_unit(1, unit);
            let (tx, outbox) = tokio::sync::mpsc::unbounded_channel();
            copy.join(
                PeerView {
                    player_id: 1,
                    agent_id: 25,
                    name: "player".to_string(),
                    standing: Standing {
                        position: (0.0, 0.0),
                        plane: 0,
                        direction: (1.0, 0.0),
                    },
                    equipped: [0; 9],
                    displayed_rank: 0,
                    map_id: 280,
                    district: 1,
                },
                tx,
                Instant::now(),
            );
            copy.give_creature(
                Agent::new(29, (-5915.0, 2079.0), 0, (1.0, 0.0), 12.0),
                Unit::create_creature(&body, 20, None, None),
            );
            Self {
                copy,
                outbox,
                body,
                effects: crate::agents::life::tests::effect_rules(),
                catalog: catalog(),
            }
        }

        fn use_skill(
            &mut self,
            used: UseSkill,
        ) -> Result<crate::districts::running::Used, Refusal> {
            let rules = LifeRules {
                body: &self.body,
                effects: &self.effects,
                setup: None,
            };
            self.copy.use_skill(1, used, &self.catalog, rules)
        }

        /// One step of the copy's clock by `ms`, and what the player's client was pushed.
        fn step(&mut self, ms: u64) -> Vec<Vec<u8>> {
            let pulses = self.copy.life_mut().advance_ms(ms, None);
            let rules = LifeRules {
                body: &self.body,
                effects: &self.effects,
                setup: None,
            };
            self.copy
                .step_life_by(&pulses, None, rules.body, rules.effects);
            let mut frames = Vec::new();
            while let Ok(pushed) = self.outbox.try_recv() {
                match pushed {
                    Pushed::Frames(more) => frames.extend(more),
                    other => panic!("not frames: {other:?}"),
                }
            }
            frames
        }

        /// Steps of 50 ms until one sends something; answers it and the milliseconds it took.
        fn until_sent(&mut self, most_ms: u64) -> (u64, Vec<Vec<u8>>) {
            let mut spent = 0;
            while spent < most_ms {
                spent += 50;
                let frames = self.step(50);
                if !frames.is_empty() {
                    return (spent, frames);
                }
            }
            panic!("nothing was sent in {most_ms} ms");
        }
    }

    /// The client's own message reads as `[skill, copy, target, call]` (`own-skill.jsonl` seq 50).
    #[test]
    fn the_use_message_is_skill_copy_target_call() {
        let wire = recorded(OWN_SKILL, 50);
        assert_eq!(wire.len(), 15, "the table's 15 bytes");
        assert_eq!(
            UseSkill::read(&wire[2..]),
            Some(UseSkill {
                skill: 2058,
                copy: 0,
                target: 29,
                call: 0
            })
        );
        assert_eq!(UseSkill::read(&wire[2..10]), None, "too short");
    }

    /// Test 31, Putrid Bile on the Suit of 60 Armor: the order (seq 51-54), the landing one activation
    /// later (seq 65-73), the aftercast's end 750 ms after it (seq 81-82), the recharge's end 12 000 ms
    /// after the landing (seq 161), and the hex's end on the suit (seq 220-223).
    ///
    /// The recorded character had 63 maximum Energy (10 Energy is 0.15873 of it) and, by the hex's 21 s
    /// and its 3 pips, rank 12 in Death Magic (`isle-attacks-and-skill.md`, test 31): the body here is
    /// given both. Retail's hex ended 20 984 ms after it landed; this copy's clock ends it at 21 000.
    #[test]
    fn putrid_bile_is_the_recorded_cast() {
        let body = crate::agents::unit::tests::rules();
        let mut caster = Unit::create(&body, 20);
        caster.handle_flat(&body, UnitMod::Energy, FlatModifier::Total, 43.0, true);
        assert_eq!(caster.max_energy(), 63);
        caster.set_attribute(5, 12, 12);
        let mut run = Run::new(caster, 1);
        run.copy.set_skillbar(1, [2058, 0, 0, 0, 0, 0, 0, 0]);

        let used = run
            .use_skill(UseSkill {
                skill: 2058,
                copy: 0,
                target: 29,
                call: 0,
            })
            .expect("the cast begins");
        assert_eq!(used.frames, records(OWN_SKILL, &[51, 52, 53, 54]));
        assert_eq!(
            used.left_out,
            vec!["its other clauses are not run: deal_damage".to_string()]
        );
        assert_eq!(run.copy.with_unit(1, |unit| unit.energy()), Some(53));

        let (waited, landed) = run.until_sent(2_000);
        assert_eq!(waited, 1_000, "one activation");
        assert_eq!(
            landed,
            records(OWN_SKILL, &[65, 66, 67, 68, 69, 70, 71, 72, 73])
        );
        let (waited, complete) = run.until_sent(2_000);
        assert_eq!(waited, 750, "one aftercast");
        assert_eq!(complete, records(OWN_SKILL, &[81, 82]));

        // A second use while the skill recharges is refused, and nothing is spent.
        let again = run.use_skill(UseSkill {
            skill: 2058,
            copy: 0,
            target: 29,
            call: 0,
        });
        assert_eq!(again, Err(Refusal::Recharging(13_000)));
        assert_eq!(run.copy.with_unit(1, |unit| unit.energy()), Some(53));

        let (waited, recharged) = run.until_sent(20_000);
        assert_eq!(1_000 + 750 + waited, 13_000, "the recharge after 0x00E5");
        assert_eq!(recharged, records(OWN_SKILL, &[161]));

        let (waited, ended) = run.until_sent(20_000);
        assert_eq!(13_000 + waited, 1_000 + 21_000, "21 s at rank 12");
        assert_eq!(ended, records(OWN_SKILL, &[220, 221, 222, 223]));
    }

    /// Test 23, Seven Weapon Stance: one batch (seq 99-113), the stance's end 17 s later (seq 325-333)
    /// and the recharge's end 20 s after the use (seq 374).
    ///
    /// The recorded character's ranks before the stance are the ones the batch's `0x003B` and its end
    /// show (Axe Mastery 4, Swordsmanship 0 with 4 effective, the other five 0), its Strength rank 12
    /// by the stance's 17 s and its +12, and its maximum Energy 24 (5 Energy is 0.20833 of it); the body
    /// here is given them. Retail's effect id was 123, which this copy hands out first.
    ///
    /// **Left out:** `0x009F [42, 25, 505]` (seq 112) and `[42, 25, 460]` (seq 333): the maximum Health
    /// the stance raises by 45 is in no source and not in the skill's own text
    /// (`isle-attacks-and-skill.md`, question 7), so it is not sent; every other record is.
    #[test]
    fn seven_weapon_stance_is_the_recorded_batch() {
        let body = crate::agents::unit::tests::rules();
        let mut warrior = Unit::create(&body, 20);
        warrior.handle_flat(&body, UnitMod::Energy, FlatModifier::Total, 4.0, true);
        assert_eq!(warrior.max_energy(), 24);
        warrior.set_attribute(17, 12, 12);
        warrior.set_attribute(18, 4, 4);
        warrior.set_attribute(20, 0, 4);
        let mut run = Run::new(warrior, 123);
        run.copy.set_skillbar(1, [0, 3426, 0, 0, 0, 0, 0, 0]);

        let used = run
            .use_skill(UseSkill {
                skill: 3426,
                copy: 0,
                target: 0,
                call: 0,
            })
            .expect("the stance is used");
        assert_eq!(
            used.frames,
            records(
                PRACTICE,
                &[
                    99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 113
                ]
            )
        );
        assert_eq!(
            used.left_out,
            vec!["its effect leaves out what the body does not hold: attack_speed".to_string()]
        );
        assert_eq!(
            run.copy
                .with_unit(1, |unit| (unit.energy(), unit.attribute(18))),
            Some((19, (4, 16)))
        );

        let (waited, ended) = run.until_sent(30_000);
        assert_eq!(waited, 17_000);
        assert_eq!(
            ended,
            records(PRACTICE, &[325, 326, 327, 328, 329, 330, 331, 332])
        );
        assert_eq!(
            run.copy.with_unit(1, |unit| unit.attribute(20)),
            Some((0, 4))
        );

        let (waited, recharged) = run.until_sent(30_000);
        assert_eq!(17_000 + waited, 20_000);
        assert_eq!(recharged, records(PRACTICE, &[374]));
    }

    /// The checks before a use, each refused with nothing sent and nothing spent: a skill not on the bar
    /// (the load's bar is empty), too little Energy, a target that is not a living body.
    #[test]
    fn a_use_the_checks_refuse_sends_nothing() {
        let body = crate::agents::unit::tests::rules();
        let mut caster = Unit::create(&body, 20);
        caster.set_attribute(5, 12, 12);
        let mut run = Run::new(caster, 1);
        let bile = |target| UseSkill {
            skill: 2058,
            copy: 0,
            target,
            call: 0,
        };
        assert_eq!(
            run.use_skill(bile(29)),
            Err(Refusal::NotOnBar),
            "the load's bar"
        );
        run.copy.set_skillbar(1, [2058, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(run.use_skill(bile(0)), Err(Refusal::NoLivingTarget));
        assert_eq!(run.use_skill(bile(77)), Err(Refusal::NoLivingTarget));
        run.copy.with_unit(1, |unit| unit.modify_energy(-15));
        assert_eq!(
            run.use_skill(bile(29)),
            Err(Refusal::NotEnoughEnergy { needs: 10, has: 5 })
        );
        assert_eq!(
            run.use_skill(UseSkill {
                skill: 9999,
                copy: 0,
                target: 29,
                call: 0
            }),
            Err(Refusal::UnknownSkill)
        );
        assert!(run.step(100).is_empty());
    }
}
