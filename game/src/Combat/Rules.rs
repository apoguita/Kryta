//! The numbers a world's attacks run by (`combat.json` in the world pack) and what each map says of its
//! own bodies in a fight (`npc_combat.json` in a map's folder): their armour, when they come back, and
//! the bodies that judge a player's damage.
//!
//! Every number is a file's (`AGENTS.md` rule 7) and every file says where its numbers came from; this
//! file holds none. The world reads both files once at start-up (`World::load_combat`) and this file
//! only parses their text, because a module that serves a connection reads no file
//! (`worldserver/tests/content_is_held.rs`). A missing or unknown field stops the load.

use serde_json::Value;

use crate::agents::unit::Fields;

/// The name of the world pack's file of attack numbers.
pub const COMBAT_FILE: &str = "combat.json";
/// The name of the file in a map's folder that says what its bodies are in a fight.
pub const NPC_COMBAT_FILE: &str = "npc_combat.json";

/// When a swing lands, for one attack interval: the two the recordings hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwingTiming {
    /// The time from one swing's start to the next, in milliseconds: the weapon's base times the
    /// modifier, as `0x0035` states them.
    pub interval_ms: u32,
    /// The time from a swing's start to its damage.
    pub hit_after_ms: u32,
}

/// One kind of weapon a player can attack with, by the item type its lead hand holds.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponKind {
    /// The item's kind code.
    pub item_type: u8,
    /// The weapon's base attack duration in seconds, as `0x0035`'s first float.
    pub attack_seconds: f32,
    /// The attribute whose rank its strike level is read from.
    pub attribute: u32,
    /// The armour a critical takes off the target.
    pub critical_armour_reduction: f64,
}

/// The arithmetic of a swing's damage.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageRules {
    /// `2^((SL - AR) / divisor)`.
    pub armour_divisor: f64,
    /// Strike level a rank gives up to the threshold.
    pub per_rank: f64,
    /// Strike level a rank gives above the threshold.
    pub per_rank_above_threshold: f64,
    /// The threshold is `(level + offset) / divisor`.
    pub threshold_level_offset: f64,
    /// See `threshold_level_offset`.
    pub threshold_level_divisor: f64,
    /// The chance of a critical at the measured ranks, ascending.
    pub critical_rate_by_rank: Vec<(u32, f64)>,
}

/// The world pack's attack numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct CombatRules {
    /// The team codes a player may attack, as the dwords the wire carries.
    pub foe_teams: Vec<u32>,
    /// The adrenaline each landed swing gives (`0x00CF`'s second field).
    pub adrenaline_per_hit: u32,
    /// How long after the lethal hit an NPC is told dead.
    pub death_after_hit_ms: u32,
    /// When a swing lands, by attack interval.
    pub swings: Vec<SwingTiming>,
    /// The weapons a player can attack with.
    pub weapons: Vec<WeaponKind>,
    /// The damage arithmetic.
    pub damage: DamageRules,
}

impl CombatRules {
    /// When a swing of this interval lands, if a recording measured it.
    pub fn swing(&self, interval_ms: u32) -> Option<SwingTiming> {
        self.swings
            .iter()
            .find(|swing| swing.interval_ms == interval_ms)
            .copied()
    }

    /// The weapon an item type is, if the world knows it as one.
    pub fn weapon(&self, item_type: u8) -> Option<&WeaponKind> {
        self.weapons
            .iter()
            .find(|weapon| weapon.item_type == item_type)
    }

    /// Read the pack's attack numbers from the text of `combat.json`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{COMBAT_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            COMBAT_FILE,
            &[
                "note",
                "information",
                "foe_teams",
                "adrenaline_per_hit",
                "death_after_hit_ms",
                "swings",
                "weapons",
                "damage",
            ],
        )?;
        let foe_teams = list(top.value("foe_teams"), "foe_teams")?
            .iter()
            .map(|team| team_code(team, "foe_teams"))
            .collect::<Result<Vec<u32>, String>>()?;

        let mut swings = Vec::new();
        for (index, row) in list(top.value("swings"), "swings")?.iter().enumerate() {
            let at = format!("swings[{index}]");
            let row = Fields::new(row, &at, &["interval_ms", "hit_after_ms", "recorded"])?;
            text_of(row.value("recorded"), &format!("{at}.recorded"))?;
            swings.push(SwingTiming {
                interval_ms: row.positive("interval_ms")?,
                hit_after_ms: row.positive("hit_after_ms")?,
            });
        }

        let mut weapons = Vec::new();
        for (index, row) in list(top.value("weapons"), "weapons")?.iter().enumerate() {
            let at = format!("weapons[{index}]");
            let row = Fields::new(
                row,
                &at,
                &[
                    "item_type",
                    "name",
                    "attack_seconds",
                    "attribute",
                    "critical_armour_reduction",
                    "source",
                ],
            )?;
            text_of(row.value("name"), &format!("{at}.name"))?;
            text_of(row.value("source"), &format!("{at}.source"))?;
            let item_type = u8::try_from(row.count("item_type")?)
                .map_err(|_| format!("{at}.item_type is not a byte"))?;
            if weapons
                .iter()
                .any(|known: &WeaponKind| known.item_type == item_type)
            {
                return Err(format!("{at}: item type {item_type} is stated twice"));
            }
            weapons.push(WeaponKind {
                item_type,
                attack_seconds: row.number("attack_seconds")?,
                attribute: row.count("attribute")?,
                critical_armour_reduction: f64::from(row.number("critical_armour_reduction")?),
            });
        }

        let damage = Fields::new(
            top.value("damage"),
            "damage",
            &[
                "armour_divisor",
                "per_rank",
                "per_rank_above_threshold",
                "threshold_level_offset",
                "threshold_level_divisor",
                "critical_rate_by_rank",
            ],
        )?;
        let mut critical_rate_by_rank = Vec::new();
        for (index, row) in list(
            damage.value("critical_rate_by_rank"),
            "critical_rate_by_rank",
        )?
        .iter()
        .enumerate()
        {
            let row = Fields::new(
                row,
                &format!("critical_rate_by_rank[{index}]"),
                &["rank", "rate"],
            )?;
            let rate = row
                .value("rate")
                .as_f64()
                .filter(|rate| (0.0..=1.0).contains(rate))
                .ok_or_else(|| format!("critical_rate_by_rank[{index}].rate is not a chance"))?;
            critical_rate_by_rank.push((row.count("rank")?, rate));
        }
        if critical_rate_by_rank.is_empty()
            || critical_rate_by_rank
                .windows(2)
                .any(|pair| pair[0].0 >= pair[1].0)
        {
            return Err("critical_rate_by_rank is empty or not in ascending rank".to_owned());
        }

        Ok(Self {
            foe_teams,
            adrenaline_per_hit: top.count("adrenaline_per_hit")?,
            death_after_hit_ms: top.positive("death_after_hit_ms")?,
            swings,
            weapons,
            damage: DamageRules {
                armour_divisor: f64::from(damage.number("armour_divisor")?),
                per_rank: f64::from(damage.number("per_rank")?),
                per_rank_above_threshold: f64::from(damage.number("per_rank_above_threshold")?),
                threshold_level_offset: f64::from(damage.integer("threshold_level_offset")?),
                threshold_level_divisor: f64::from(damage.number("threshold_level_divisor")?),
                critical_rate_by_rank,
            },
        })
    }
}

/// What one kind of body is in a fight on a map.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyInCombat {
    /// The NPC definition it is.
    pub definition: u32,
    /// Its armour rating, where a source states it.
    pub armour: Option<f64>,
    /// How long after its death it is brought back where it fell; `None` for a body that stays dead
    /// (R31).
    pub respawn_after_ms: Option<u32>,
}

/// A body that judges the damage a player does to it: the Master of Damage
/// (`recordings/client/feature/isle/master-of-damage.jsonl`, `isle-attacks-and-skill.md`, test 27).
#[derive(Debug, Clone, PartialEq)]
pub struct DamageJudge {
    /// The NPC definition it is.
    pub definition: u32,
    /// The length of the second its clock counts damage by.
    pub second_ms: u32,
    /// Every how many seconds it reports the average.
    pub report_every_seconds: u32,
    /// The chat channel its lines go on (`0x005F`'s second field).
    pub channel: u32,
    /// The coded name its lines are spoken under (`0x005F`'s third field).
    pub speaker_name: Vec<u16>,
    /// The string id of "You are averaging <number> damage per second in the last 5 seconds."
    pub average_text: u32,
    /// The string id of "You did <number> damage over <number> seconds, for an average of <number>
    /// damage per second."
    pub total_text: u32,
    /// The string id of "Your best damage in a single second was <number>, done at <number> seconds."
    pub best_text: u32,
    /// The `0x009F` kind sent before each of the two closing lines.
    pub before_closing_line: u32,
    /// The emote that ends a test.
    pub ended_by_emote: String,
    /// How long after the total line the best-second line comes.
    pub best_after_ms: u32,
    /// The team it takes between the two closing lines, as the wire's dword.
    pub team_while_closing: u32,
    /// Whether it heals in full before a lethal hit.
    pub heals_before_lethal: bool,
}

/// What a map says of its bodies in a fight.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NpcCombat {
    /// Each kind of body that has anything stated.
    pub bodies: Vec<BodyInCombat>,
    /// The bodies that judge damage.
    pub judges: Vec<DamageJudge>,
}

impl NpcCombat {
    /// What is stated of one definition.
    pub fn body(&self, definition: u32) -> Option<&BodyInCombat> {
        self.bodies
            .iter()
            .find(|body| body.definition == definition)
    }

    /// The judge one definition is, if it is one.
    pub fn judge(&self, definition: u32) -> Option<&DamageJudge> {
        self.judges
            .iter()
            .find(|judge| judge.definition == definition)
    }

    /// Read a map's `npc_combat.json`.
    pub fn from_json(text: &str, map_id: u32) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{NPC_COMBAT_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            NPC_COMBAT_FILE,
            &["note", "information", "map_id", "bodies", "judges"],
        )?;
        let stated = top.count("map_id")?;
        if stated != map_id {
            return Err(format!(
                "{NPC_COMBAT_FILE} states map_id {stated} in the folder of map {map_id}"
            ));
        }
        let mut bodies = Vec::new();
        for (index, row) in list(top.value("bodies"), "bodies")?.iter().enumerate() {
            let at = format!("bodies[{index}]");
            let row = Fields::new(
                row,
                &at,
                &["definition", "what", "armour", "respawn_after_ms", "source"],
            )?;
            text_of(row.value("what"), &format!("{at}.what"))?;
            text_of(row.value("source"), &format!("{at}.source"))?;
            let definition = row.count("definition")?;
            if bodies
                .iter()
                .any(|known: &BodyInCombat| known.definition == definition)
            {
                return Err(format!("{at}: definition {definition} is stated twice"));
            }
            bodies.push(BodyInCombat {
                definition,
                armour: row.optional_count("armour")?.map(f64::from),
                respawn_after_ms: row.optional_count("respawn_after_ms")?,
            });
        }
        let mut judges = Vec::new();
        for (index, row) in list(top.value("judges"), "judges")?.iter().enumerate() {
            let at = format!("judges[{index}]");
            let row = Fields::new(
                row,
                &at,
                &[
                    "definition",
                    "what",
                    "second_ms",
                    "report_every_seconds",
                    "channel",
                    "speaker_name",
                    "average_text",
                    "total_text",
                    "best_text",
                    "before_closing_line",
                    "ended_by_emote",
                    "best_after_ms",
                    "team_while_closing",
                    "heals_before_lethal",
                    "source",
                ],
            )?;
            text_of(row.value("what"), &format!("{at}.what"))?;
            text_of(row.value("source"), &format!("{at}.source"))?;
            let speaker_name = list(row.value("speaker_name"), &format!("{at}.speaker_name"))?
                .iter()
                .map(|unit| {
                    unit.as_u64()
                        .and_then(|unit| u16::try_from(unit).ok())
                        .ok_or_else(|| {
                            format!("{at}.speaker_name holds a value that is not a unit")
                        })
                })
                .collect::<Result<Vec<u16>, String>>()?;
            judges.push(DamageJudge {
                definition: row.count("definition")?,
                second_ms: row.positive("second_ms")?,
                report_every_seconds: row.positive("report_every_seconds")?,
                channel: row.count("channel")?,
                speaker_name,
                average_text: row.count("average_text")?,
                total_text: row.count("total_text")?,
                best_text: row.count("best_text")?,
                before_closing_line: row.count("before_closing_line")?,
                ended_by_emote: text_of(
                    row.value("ended_by_emote"),
                    &format!("{at}.ended_by_emote"),
                )?,
                best_after_ms: row.positive("best_after_ms")?,
                team_while_closing: team_code(
                    row.value("team_while_closing"),
                    &format!("{at}.team_while_closing"),
                )?,
                heals_before_lethal: row
                    .value("heals_before_lethal")
                    .as_bool()
                    .ok_or_else(|| format!("{at}.heals_before_lethal is not true or false"))?,
            });
        }
        Ok(Self { bodies, judges })
    }
}

fn list<'a>(value: &'a Value, at: &str) -> Result<&'a Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{at} is not a list"))
}

fn text_of(value: &Value, at: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{at} is not text"))
}

/// A four-character team code, as the dword the wire carries it (`Population.rs` reads `team` the same
/// way: the characters' bytes, the first the most significant).
fn team_code(value: &Value, at: &str) -> Result<u32, String> {
    let text = text_of(value, at)?;
    let bytes: [u8; 4] = text
        .as_bytes()
        .try_into()
        .map_err(|_| format!("{at} is not four characters"))?;
    Ok(u32::from_be_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORLD: &str = include_str!("../../../config/flavors/Vanilla/World/combat.json");
    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/npc_combat.json");

    #[test]
    fn the_shipped_files_read() {
        let rules = CombatRules::from_json(WORLD).expect("combat.json reads");
        assert_eq!(rules.swing(1330).map(|swing| swing.hit_after_ms), Some(563));
        assert_eq!(rules.swing(891).map(|swing| swing.hit_after_ms), Some(344));
        assert_eq!(
            rules.weapon(2).map(|axe| axe.attack_seconds.to_bits()),
            Some(0x3FAA_3D70),
            "armour-suits.jsonl seq 68"
        );
        assert_eq!(rules.foe_teams, vec![u32::from_be_bytes(*b"mon1")]);
        let isle = NpcCombat::from_json(ISLE, 280).expect("npc_combat.json reads");
        assert_eq!(
            isle.body(152).and_then(|body| body.respawn_after_ms),
            Some(30_000)
        );
        assert_eq!(isle.body(154).and_then(|body| body.armour), Some(100.0));
        let judge = isle.judge(144).expect("the Master of Damage");
        assert_eq!(
            (judge.average_text, judge.total_text, judge.best_text),
            (49949, 49948, 49950)
        );
        assert_eq!(judge.team_while_closing, u32::from_be_bytes(*b"nonc"));
    }

    #[test]
    fn an_unknown_or_missing_field_stops_the_load() {
        let unknown = WORLD.replacen(
            "\"adrenaline_per_hit\": 25",
            "\"extra\": 1, \"adrenaline_per_hit\": 25",
            1,
        );
        assert!(
            CombatRules::from_json(&unknown)
                .unwrap_err()
                .contains("does not know")
        );
        let missing = ISLE.replacen("\"respawn_after_ms\": 30000", "\"respawn_ms\": 30000", 1);
        assert!(NpcCombat::from_json(&missing, 280).is_err());
        assert!(
            NpcCombat::from_json(ISLE, 281)
                .unwrap_err()
                .contains("map_id")
        );
    }
}
