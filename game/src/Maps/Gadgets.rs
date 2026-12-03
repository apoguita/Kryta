//! What a map's gadgets do when they are used: their states, the uses each state answers, the bundles
//! a player carries to them, and the timers, shots and pulses a use starts. The reference keeps a
//! gameobject's behaviour as its template's data (`GameObjectTemplate`, read by
//! `ObjectMgr::LoadGameObjectTemplate`, `src/server/game/Globals/ObjectMgr.cpp`) and runs it in
//! `GameObject::Use` (`src/server/game/Entities/GameObject/GameObject.cpp:1479`); here the data is the
//! map folder's `gadgets.json`, because what a map's gadgets do is the map's setup
//! (`docs/port/26-simulation-contract.md`, "Where a map's content plugs in"; `AGENTS.md` rule 7).
//!
//! This file only parses the text, against the map's population (`game/src/Maps/Population.rs`): an
//! entry is named by its `recorded_agent` and must be the kind its field needs. A missing or unknown
//! field stops the load. Nothing here decides what is sent; the copy does
//! (`game/src/Districts/Gadgets.rs`).

use serde_json::{Map, Value};

use super::population::{Kind, Population};

/// The name of the file in a map's folder that holds its gadgets' behaviour.
pub const GADGETS_FILE: &str = "gadgets.json";

/// What a held bundle does to the body, raw as recorded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Carrying {
    /// The speed (`0x0027`) while carrying.
    pub speed: f32,
    /// `0x0151`'s first field.
    pub hold_word: u16,
    /// The `0x00F1` word while carrying.
    pub status_while_carrying: u32,
    /// The `0x00F1` word once released.
    pub status_after: u32,
    /// `0x003B`'s second field.
    pub attribute: u8,
    /// `0x003B`'s last two fields while carrying.
    pub attribute_while_carrying: (u8, u8),
    /// And once released.
    pub attribute_after: (u8, u8),
}

/// An item on the ground that is carried rather than put in a bag.
#[derive(Debug, Clone, PartialEq)]
pub struct Bundle {
    /// Its name, which uses and steps name it by.
    pub name: String,
    /// Its population entry (an index into `Population::agents`).
    pub entry: usize,
    /// The coded lines sent after the pickup line.
    pub lines_after_pick_up: Vec<Vec<u16>>,
    /// Whether `0x802E` puts it back on the ground.
    pub droppable: bool,
}

/// One thing a use, a timer or a shot does, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// `0x010E [object, byte, value]` for a map object entry.
    MapObjectState {
        /// The map object's entry.
        entry: usize,
        /// The byte.
        byte: u8,
        /// The dword.
        value: u32,
    },
    /// `0x010F [object, value]`.
    MapObject0x010f {
        /// The map object's entry.
        entry: usize,
        /// The byte.
        value: u8,
    },
    /// `0x0115 [gadget, flags]`.
    GadgetFlags {
        /// The gadget's entry.
        entry: usize,
        /// The flags.
        flags: u32,
    },
    /// `0x0112 [gadget, value]`.
    Gadget0x0112 {
        /// The gadget's entry.
        entry: usize,
        /// The byte.
        value: u8,
    },
    /// The held bundle is let go of, and is gone.
    Release,
    /// A new copy of a bundle at its own entry's point.
    Respawn {
        /// The bundle, by index.
        bundle: usize,
    },
    /// The body's own speed is sent back.
    RestoreSpeed,
    /// A shot is fired.
    Fire {
        /// The shot, by index.
        shot: usize,
    },
    /// A timer is started.
    StartTimer {
        /// The timer, by index.
        timer: usize,
    },
    /// A pulse is started.
    StartPulse {
        /// The pulse, by index.
        pulse: usize,
    },
}

/// One use a gadget answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Use {
    /// The state it is made in.
    pub in_state: String,
    /// The bundle the player holds, by index, or `None` for none.
    pub holding: Option<usize>,
    /// The state it leaves.
    pub then: String,
    /// What it does.
    pub steps: Vec<Step>,
}

/// One gadget and what it answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Gadget {
    /// Its name.
    pub name: String,
    /// Its population entry.
    pub entry: usize,
    /// The state a copy starts it in.
    pub initial: String,
    /// What it answers.
    pub uses: Vec<Use>,
}

/// A timer a step starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Timer {
    /// Its name.
    pub name: String,
    /// The gadget whose state it leaves, by index.
    pub gadget: usize,
    /// After how long it runs.
    pub after_ms: u32,
    /// The state it leaves the gadget in.
    pub then: String,
    /// What it does.
    pub steps: Vec<Step>,
}

/// A shot a step fires.
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    /// Its name.
    pub name: String,
    /// Where it lands.
    pub impact: (f32, f32),
    /// The plane it lands on.
    pub plane: u16,
    /// When `0x00A1` is sent, after the shot.
    pub effect_after_ms: u32,
    /// `0x00A1`'s effect.
    pub effect: u16,
    /// When `0x0047` is sent and the hits are counted, after the shot.
    pub landing_after_ms: u32,
    /// `0x0047`'s two leading values, raw.
    pub landing_0x0047: (f32, f32),
    /// The bodies the recorded shot struck, by entry.
    pub hits: Vec<usize>,
    /// The recorded `0x00A2 17` value for a hit.
    pub health_fraction: f32,
}

/// A pulse a step starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Pulse {
    /// Its name.
    pub name: String,
    /// Where it strikes from, by entry.
    pub entry: usize,
    /// The first strike, after the start.
    pub first_after_ms: u32,
    /// Each strike after.
    pub every_ms: u32,
    /// How near a player must stand.
    pub range: f32,
    /// The skill `0x009F 10` names.
    pub skill: u32,
    /// `0x00CF`'s value.
    pub value_0x00cf: u32,
    /// `0x00A2 17`'s value, and the share of maximum Health the body loses.
    pub health_fraction: f32,
    /// `0x009F 20`'s value.
    pub value_property_20: u32,
}

/// A map's gadgets, as its file states them.
#[derive(Debug, Clone, PartialEq)]
pub struct GadgetSetup {
    /// The map.
    pub map_id: u32,
    /// How near a use must be made, or the player walks there first.
    pub use_reach: f32,
    /// What a held bundle does to the body.
    pub carrying: Carrying,
    /// The bundles.
    pub bundles: Vec<Bundle>,
    /// The gadgets.
    pub gadgets: Vec<Gadget>,
    /// The timers.
    pub timers: Vec<Timer>,
    /// The shots.
    pub shots: Vec<Shot>,
    /// The pulses.
    pub pulses: Vec<Pulse>,
}

impl GadgetSetup {
    /// Read a map's gadgets from the text of its `gadgets.json`, against its population.
    pub fn from_json(text: &str, population: &Population) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{GADGETS_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            GADGETS_FILE,
            &[
                "note",
                "information",
                "map_id",
                "use_reach",
                "carrying",
                "bundles",
                "gadgets",
                "timers",
                "shots",
                "pulses",
            ],
        )?;
        let map_id = top.u32("map_id")?;
        if map_id != population.map_id {
            return Err(format!(
                "{GADGETS_FILE} states map_id {map_id} in the folder of map {}",
                population.map_id
            ));
        }
        let entry = |at: &str, recorded: u32, wanted: &str| -> Result<usize, String> {
            let index = population
                .agents
                .iter()
                .position(|entry| entry.recorded_agent == recorded)
                .ok_or_else(|| format!("{at}: no agent {recorded} in the map's population"))?;
            let kind = match population.agents[index].kind {
                Kind::Living { .. } => "living",
                Kind::Gadget { .. } => "gadget",
                Kind::MapObject { .. } => "map_object",
                Kind::GroundItem { .. } => "ground_item",
            };
            if wanted != "any" && kind != wanted {
                return Err(format!(
                    "{at}: agent {recorded} is a {kind}, not a {wanted}"
                ));
            }
            Ok(index)
        };

        let carrying = Fields::new(
            top.value("carrying"),
            "carrying",
            &[
                "speed",
                "hold_word",
                "status_while_carrying",
                "status_after",
                "attribute",
                "attribute_while_carrying",
                "attribute_after",
                "recorded",
            ],
        )?;
        carrying.text("recorded")?;
        let carrying = Carrying {
            speed: carrying.f32("speed")?,
            hold_word: u16::try_from(carrying.u32("hold_word")?)
                .map_err(|_| "carrying.hold_word is not a word".to_string())?,
            status_while_carrying: carrying.u32("status_while_carrying")?,
            status_after: carrying.u32("status_after")?,
            attribute: carrying.u8("attribute")?,
            attribute_while_carrying: carrying.byte_pair("attribute_while_carrying")?,
            attribute_after: carrying.byte_pair("attribute_after")?,
        };

        let mut bundles = Vec::new();
        for (index, row) in top.list("bundles")?.iter().enumerate() {
            let at = format!("bundles[{index}]");
            let row = Fields::new(
                row,
                &at,
                &[
                    "name",
                    "entry",
                    "lines_after_pick_up",
                    "droppable",
                    "recorded",
                ],
            )?;
            row.text("recorded")?;
            let mut lines = Vec::new();
            for (number, line) in row.list("lines_after_pick_up")?.iter().enumerate() {
                lines.push(units(line, &format!("{at}.lines_after_pick_up[{number}]"))?);
            }
            bundles.push(Bundle {
                name: row.text("name")?,
                entry: entry(&at, row.u32("entry")?, "ground_item")?,
                lines_after_pick_up: lines,
                droppable: row.boolean("droppable")?,
            });
        }

        // Names a step refers to, read before the steps.
        let names = |key: &str| -> Result<Vec<String>, String> {
            top.list(key)?
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    row.get("name")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                        .ok_or_else(|| format!("{key}[{index}] states no name"))
                })
                .collect()
        };
        let (timer_names, shot_names, pulse_names, gadget_names) = (
            names("timers")?,
            names("shots")?,
            names("pulses")?,
            names("gadgets")?,
        );
        let bundle_names: Vec<String> = bundles.iter().map(|bundle| bundle.name.clone()).collect();
        let named = |list: &[String], name: &str, at: &str| -> Result<usize, String> {
            list.iter()
                .position(|known| known == name)
                .ok_or_else(|| format!("{at}: '{name}' is not stated"))
        };
        let steps = |value: &Value, at: &str| -> Result<Vec<Step>, String> {
            let list = value
                .as_array()
                .ok_or_else(|| format!("{at} is not a list"))?;
            let mut steps = Vec::new();
            for (index, row) in list.iter().enumerate() {
                let at = format!("{at}[{index}]");
                let kind = row
                    .get("step")
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("{at} states no step"))?;
                let own: &[&str] = match kind {
                    "map_object_state" => &["object", "byte", "value"],
                    "map_object_0x010f" => &["object", "value"],
                    "gadget_flags" => &["gadget", "flags"],
                    "gadget_0x0112" => &["gadget", "value"],
                    "release" | "restore_speed" => &[],
                    "respawn" => &["bundle"],
                    "fire" => &["shot"],
                    "start_timer" => &["timer"],
                    "start_pulse" => &["pulse"],
                    other => return Err(format!("{at}.step is '{other}'")),
                };
                let known: Vec<&str> = std::iter::once("step").chain(own.iter().copied()).collect();
                let row = Fields::new(row, &at, &known)?;
                steps.push(match kind {
                    "map_object_state" => Step::MapObjectState {
                        entry: entry(&at, row.u32("object")?, "map_object")?,
                        byte: row.u8("byte")?,
                        value: row.u32("value")?,
                    },
                    "map_object_0x010f" => Step::MapObject0x010f {
                        entry: entry(&at, row.u32("object")?, "map_object")?,
                        value: row.u8("value")?,
                    },
                    "gadget_flags" => Step::GadgetFlags {
                        entry: entry(&at, row.u32("gadget")?, "gadget")?,
                        flags: row.u32("flags")?,
                    },
                    "gadget_0x0112" => Step::Gadget0x0112 {
                        entry: entry(&at, row.u32("gadget")?, "gadget")?,
                        value: row.u8("value")?,
                    },
                    "release" => Step::Release,
                    "restore_speed" => Step::RestoreSpeed,
                    "respawn" => Step::Respawn {
                        bundle: named(&bundle_names, &row.text("bundle")?, &at)?,
                    },
                    "fire" => Step::Fire {
                        shot: named(&shot_names, &row.text("shot")?, &at)?,
                    },
                    "start_timer" => Step::StartTimer {
                        timer: named(&timer_names, &row.text("timer")?, &at)?,
                    },
                    _ => Step::StartPulse {
                        pulse: named(&pulse_names, &row.text("pulse")?, &at)?,
                    },
                });
            }
            Ok(steps)
        };

        let mut gadgets = Vec::new();
        for (index, row) in top.list("gadgets")?.iter().enumerate() {
            let at = format!("gadgets[{index}]");
            let row = Fields::new(row, &at, &["name", "entry", "initial", "uses", "recorded"])?;
            row.text("recorded")?;
            let mut uses = Vec::new();
            for (number, one) in row.list("uses")?.iter().enumerate() {
                let at = format!("{at}.uses[{number}]");
                let one = Fields::new(one, &at, &["in", "holding", "then", "steps", "recorded"])?;
                one.text("recorded")?;
                let holding = if one.value("holding").is_null() {
                    None
                } else {
                    Some(named(&bundle_names, &one.text("holding")?, &at)?)
                };
                uses.push(Use {
                    in_state: one.text("in")?,
                    holding,
                    then: one.text("then")?,
                    steps: steps(one.value("steps"), &format!("{at}.steps"))?,
                });
            }
            gadgets.push(Gadget {
                name: row.text("name")?,
                entry: entry(&at, row.u32("entry")?, "gadget")?,
                initial: row.text("initial")?,
                uses,
            });
        }

        let mut timers = Vec::new();
        for (index, row) in top.list("timers")?.iter().enumerate() {
            let at = format!("timers[{index}]");
            let row = Fields::new(
                row,
                &at,
                &["name", "gadget", "after_ms", "then", "steps", "recorded"],
            )?;
            row.text("recorded")?;
            timers.push(Timer {
                name: row.text("name")?,
                gadget: named(&gadget_names, &row.text("gadget")?, &at)?,
                after_ms: row.u32("after_ms")?,
                then: row.text("then")?,
                steps: steps(row.value("steps"), &format!("{at}.steps"))?,
            });
        }

        let mut shots = Vec::new();
        for (index, row) in top.list("shots")?.iter().enumerate() {
            let at = format!("shots[{index}]");
            let row = Fields::new(
                row,
                &at,
                &[
                    "name",
                    "impact",
                    "plane",
                    "effect_after_ms",
                    "effect",
                    "landing_after_ms",
                    "landing_0x0047",
                    "hits",
                    "health_fraction",
                    "recorded",
                ],
            )?;
            row.text("recorded")?;
            let impact = row.float_pair("impact")?;
            let landing = row.float_pair("landing_0x0047")?;
            let mut hits = Vec::new();
            for value in row.list("hits")? {
                let recorded = value
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .ok_or_else(|| format!("{at}.hits holds a value that is not an agent"))?;
                hits.push(entry(&format!("{at}.hits"), recorded, "living")?);
            }
            shots.push(Shot {
                name: row.text("name")?,
                impact,
                plane: u16::try_from(row.u32("plane")?)
                    .map_err(|_| format!("{at}.plane is not a word"))?,
                effect_after_ms: row.u32("effect_after_ms")?,
                effect: u16::try_from(row.u32("effect")?)
                    .map_err(|_| format!("{at}.effect is not a word"))?,
                landing_after_ms: row.u32("landing_after_ms")?,
                landing_0x0047: landing,
                hits,
                health_fraction: row.f32("health_fraction")?,
            });
        }

        let mut pulses = Vec::new();
        for (index, row) in top.list("pulses")?.iter().enumerate() {
            let at = format!("pulses[{index}]");
            let row = Fields::new(
                row,
                &at,
                &[
                    "name",
                    "entry",
                    "first_after_ms",
                    "every_ms",
                    "range",
                    "skill",
                    "value_0x00cf",
                    "health_fraction",
                    "value_property_20",
                    "recorded",
                ],
            )?;
            row.text("recorded")?;
            let every_ms = row.u32("every_ms")?;
            if every_ms == 0 {
                return Err(format!("{at}.every_ms is 0"));
            }
            pulses.push(Pulse {
                name: row.text("name")?,
                entry: entry(&at, row.u32("entry")?, "any")?,
                first_after_ms: row.u32("first_after_ms")?,
                every_ms,
                range: row.f32("range")?,
                skill: row.u32("skill")?,
                value_0x00cf: row.u32("value_0x00cf")?,
                health_fraction: row.f32("health_fraction")?,
                value_property_20: row.u32("value_property_20")?,
            });
        }

        Ok(Self {
            map_id,
            use_reach: top.f32("use_reach")?,
            carrying,
            bundles,
            gadgets,
            timers,
            shots,
            pulses,
        })
    }

    /// A bundle by its population entry.
    pub fn bundle_at(&self, entry: usize) -> Option<usize> {
        self.bundles.iter().position(|bundle| bundle.entry == entry)
    }
}

/// A coded line: a list of units.
fn units(value: &Value, at: &str) -> Result<Vec<u16>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{at} is not a list"))?
        .iter()
        .map(|unit| {
            unit.as_u64()
                .and_then(|number| u16::try_from(number).ok())
                .ok_or_else(|| format!("{at} holds a value that is not a unit"))
        })
        .collect()
}

/// An object of the file with exactly the fields named: a field it lacks or one it does not know
/// stops the load (`AGENTS.md` rule 7), as `Population.rs` reads `agents.json`.
struct Fields<'a> {
    map: &'a Map<String, Value>,
    at: String,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, at: &str, known: &[&str]) -> Result<Self, String> {
        let map = value
            .as_object()
            .ok_or_else(|| format!("{at} is not an object"))?;
        for key in map.keys() {
            if !known.contains(&key.as_str()) {
                return Err(format!("{at} has a field it does not know: {key}"));
            }
        }
        for key in known {
            if !map.contains_key(*key) {
                return Err(format!("{at} lacks the field {key}"));
            }
        }
        Ok(Self {
            map,
            at: at.to_owned(),
        })
    }

    fn value(&self, key: &str) -> &'a Value {
        &self.map[key]
    }

    fn u32(&self, key: &str) -> Result<u32, String> {
        self.map[key]
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("{}.{key} is not a 32-bit whole number", self.at))
    }

    fn u8(&self, key: &str) -> Result<u8, String> {
        u8::try_from(self.u32(key)?).map_err(|_| format!("{}.{key} is not a byte", self.at))
    }

    fn f32(&self, key: &str) -> Result<f32, String> {
        self.map[key]
            .as_f64()
            .map(|number| number as f32)
            .ok_or_else(|| format!("{}.{key} is not a number", self.at))
    }

    fn boolean(&self, key: &str) -> Result<bool, String> {
        self.map[key]
            .as_bool()
            .ok_or_else(|| format!("{}.{key} is not true or false", self.at))
    }

    fn text(&self, key: &str) -> Result<String, String> {
        self.map[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{}.{key} is not text", self.at))
    }

    fn list(&self, key: &str) -> Result<&'a Vec<Value>, String> {
        self.map[key]
            .as_array()
            .ok_or_else(|| format!("{}.{key} is not a list", self.at))
    }

    fn byte_pair(&self, key: &str) -> Result<(u8, u8), String> {
        let list = self.list(key)?;
        let byte = |value: &Value| {
            value
                .as_u64()
                .and_then(|number| u8::try_from(number).ok())
                .ok_or_else(|| format!("{}.{key} holds a value that is not a byte", self.at))
        };
        match list.as_slice() {
            [first, second] => Ok((byte(first)?, byte(second)?)),
            _ => Err(format!("{}.{key} is not two bytes", self.at)),
        }
    }

    fn float_pair(&self, key: &str) -> Result<(f32, f32), String> {
        let list = self.list(key)?;
        let float = |value: &Value| {
            value
                .as_f64()
                .map(|number| number as f32)
                .ok_or_else(|| format!("{}.{key} holds a value that is not a number", self.at))
        };
        match list.as_slice() {
            [first, second] => Ok((float(first)?, float(second)?)),
            _ => Err(format!("{}.{key} is not two numbers", self.at)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/agents.json");
    const GADGETS: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/gadgets.json");

    #[test]
    fn the_isle_s_gadgets_read_against_its_population() {
        let population = Population::from_json(ISLE, 280).expect("the isle's population");
        let setup = GadgetSetup::from_json(GADGETS, &population).expect("the isle's gadgets");
        assert_eq!(setup.bundles.len(), 2);
        assert_eq!(setup.gadgets.len(), 2);
        assert_eq!(setup.gadgets[0].uses.len(), 4);
        assert_eq!(
            setup.shots[0].hits.len(),
            16,
            "seq 384-399: sixteen bodies struck"
        );
        assert_eq!(
            setup.carrying.speed.to_bits(),
            0x4366_6667,
            "seq 149: 230.4"
        );
        assert_eq!(
            setup.pulses[0].health_fraction.to_bits(),
            0xBD72_CDDB,
            "seq 1039"
        );
        assert_eq!(
            setup.shots[0].health_fraction.to_bits(),
            0xBFBC_8889,
            "seq 384"
        );
    }

    #[test]
    fn an_unknown_or_missing_field_or_a_wrong_entry_stops_the_load() {
        let population = Population::from_json(ISLE, 280).expect("the isle's population");
        let unknown = GADGETS.replacen("\"map_id\": 280,", "\"map_id\": 280, \"extra\": 1,", 1);
        assert!(
            GadgetSetup::from_json(&unknown, &population)
                .unwrap_err()
                .contains("does not know")
        );
        let missing = GADGETS.replacen("\"use_reach\": 2.0,", "", 1);
        assert!(
            GadgetSetup::from_json(&missing, &population)
                .unwrap_err()
                .contains("use_reach")
        );
        // The lever's trebuchet named as a gadget: A22 is a map object.
        let wrong = GADGETS.replacen(
            "\"gadget\": 21, \"flags\": 4",
            "\"gadget\": 22, \"flags\": 4",
            1,
        );
        assert!(
            GadgetSetup::from_json(&wrong, &population)
                .unwrap_err()
                .contains("not a gadget")
        );
        let unnamed = GADGETS.replacen("\"shot\": \"trebuchet\"", "\"shot\": \"catapult\"", 1);
        assert!(
            GadgetSetup::from_json(&unnamed, &population)
                .unwrap_err()
                .contains("catapult")
        );
    }
}
