//! A map's population: every agent the map's own server creates besides its players - living bodies,
//! gadgets, map objects and items on the ground - with the definitions and gadget models they are
//! declared by. The reference keeps the same thing as its creature and gameobject spawn tables, read
//! once by `ObjectMgr::LoadCreatures` / `LoadGameobjects` (`src/server/game/Globals/ObjectMgr.cpp`);
//! here it is the map folder's `agents.json`, because what a map holds is the map's configuration
//! (`docs/port/26-simulation-contract.md`, "Where a map's content plugs in"; `AGENTS.md` rule 7).
//!
//! This file only parses the text: the pack reads the file once at start-up (`maps::pack::Pack`),
//! and the world hands the parsed value to a copy when it opens one. A missing or unknown field stops
//! the load. Nothing here decides what is sent; the copy does (`game/src/Districts/Sight.rs`).

use serde_json::{Map, Value};

use crate::server::packets::item_packets::NamedItem;

/// The name of the file in a map's folder that holds its population.
pub const POPULATION_FILE: &str = "agents.json";

/// The ranges at which a client is told about an agent, by kind: created when its player comes within
/// it, removed when it goes beyond.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ranges {
    /// A living body.
    pub living: f32,
    /// A gadget.
    pub gadget: f32,
    /// An item on the ground.
    pub ground_item: f32,
    /// A map object.
    pub map_object: f32,
}

/// One NPC definition: `0x0056` and `0x0057` as recorded.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    /// The client's NPC table index.
    pub id: u32,
    /// The model file.
    pub model_file: u32,
    /// The third dword, raw.
    pub h000a: u32,
    /// The fourth dword, raw.
    pub visual: u32,
    /// The fifth dword, raw.
    pub h0012: u32,
    /// The flags word, raw.
    pub flags: u32,
    /// The primary profession.
    pub profession: u8,
    /// The level.
    pub level: u8,
    /// The encoded name's units.
    pub name: Vec<u16>,
    /// The model files `0x0057` lists; empty means no `0x0057`.
    pub model_files: Vec<u32>,
    /// A maximum Health a source states for the body, in place of its level's.
    pub health: Option<i32>,
    /// A maximum Energy a source states for the body, in place of the base.
    pub energy: Option<i32>,
}

/// How a gadget model is declared to a connection.
#[derive(Debug, Clone, PartialEq)]
pub enum GadgetDeclaration {
    /// `0x0107`: the model, two dwords, a byte and a string, raw.
    Full {
        /// The first dword after the model.
        dword1: u32,
        /// The second.
        dword2: u32,
        /// The byte.
        byte: u8,
        /// The string's units.
        name: Vec<u16>,
    },
    /// `0x0108`: the model alone.
    ModelOnly,
}

/// One gadget model and how it is declared.
#[derive(Debug, Clone, PartialEq)]
pub struct GadgetModel {
    /// The model a gadget's `0x0020` names.
    pub model: u32,
    /// Its declaration.
    pub declaration: GadgetDeclaration,
}

/// Where a load creates an agent that is in range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadPhase {
    /// After `0x001F`, before the player's `0x0059`.
    BeforePlayer,
    /// After the load's `0x018E`.
    AfterLoadFinish,
}

/// An item a body holds, or one lying on the ground: `0x0161` with its id left to the copy.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldItem {
    /// The item, its `id` 0 until the copy gives it one.
    pub item: NamedItem,
    /// `0x015A`'s profession, sent after the item when there is one.
    pub profession: Option<u8>,
    /// Whether the modifier list is retail's whole list.
    pub modifiers_complete: bool,
}

/// One property sent after a body's `0x006D`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Property {
    /// `0x009F`: an integer property.
    Int {
        /// The property id.
        id: u32,
        /// The value.
        value: u32,
    },
    /// `0x00A2`: a float property.
    Float {
        /// The property id.
        id: u32,
        /// The value.
        value: f32,
    },
}

/// What one entry is.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// A living body (`0x0020` type 1).
    Living {
        /// Its definition's id.
        definition: u32,
        /// Its own name's units, when it has one (`0x009B`).
        name: Option<Vec<u16>>,
        /// Its level, sent as `0x009F` 36, when stated.
        level: Option<u32>,
        /// Its speed.
        speed: f32,
        /// The four-character team code, as the dword the wire carries.
        team: u32,
        /// What it holds.
        items: Vec<HeldItem>,
        /// The lead and offhand, as indexes into `items`.
        weapons: [Option<usize>; 2],
        /// The properties sent after `0x006D`.
        properties: Vec<Property>,
    },
    /// A gadget (`0x0020` type 2).
    Gadget {
        /// Its model.
        model: u32,
        /// Its `0x0020` float.
        h0027: f32,
        /// Its `0x0115` flags.
        flags: u32,
    },
    /// A map object (`0x0020` type 3).
    MapObject {
        /// Its model.
        model: u32,
        /// The object id `0x0111`, `0x010E` and `0x010F` name.
        object: u16,
        /// `0x0111`'s two dwords.
        state_0x0111: (u32, u32),
        /// `0x010E`'s byte and dword.
        state_0x010e: (u8, u32),
        /// `0x010F`'s byte, when sent.
        state_0x010f: Option<u8>,
    },
    /// An item on the ground (`0x0020` type 4).
    GroundItem {
        /// The item.
        item: HeldItem,
    },
}

/// One agent of the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The agent id retail gave it in the recording, for a reader.
    pub recorded_agent: u32,
    /// Where it stands.
    pub position: (f32, f32),
    /// Its plane.
    pub plane: u16,
    /// Its facing, as a unit vector.
    pub direction: (f32, f32),
    /// Where a load creates it.
    pub load_phase: LoadPhase,
    /// What it is.
    pub kind: Kind,
}

/// A map's population, as its file states it.
#[derive(Debug, Clone, PartialEq)]
pub struct Population {
    /// The map.
    pub map_id: u32,
    /// The ranges.
    pub ranges: Ranges,
    /// The definitions, by id.
    pub definitions: Vec<Definition>,
    /// The gadget models.
    pub gadget_models: Vec<GadgetModel>,
    /// The agents, in creation order.
    pub agents: Vec<Entry>,
}

impl Population {
    /// A definition by its id.
    pub fn definition(&self, id: u32) -> Option<&Definition> {
        self.definitions.iter().find(|definition| definition.id == id)
    }

    /// A gadget model's declaration.
    pub fn gadget_model(&self, model: u32) -> Option<&GadgetModel> {
        self.gadget_models.iter().find(|gadget| gadget.model == model)
    }

    /// Read a map's population from the text of its `agents.json`.
    pub fn from_json(text: &str, map_id: u32) -> Result<Self, String> {
        let file: Value = serde_json::from_str(text)
            .map_err(|error| format!("{POPULATION_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            POPULATION_FILE,
            &[
                "note",
                "information",
                "map_id",
                "ranges",
                "definitions",
                "gadget_models",
                "agents",
            ],
        )?;
        let stated = top.u32("map_id")?;
        if stated != map_id {
            return Err(format!(
                "{POPULATION_FILE} states map_id {stated} in the folder of map {map_id}"
            ));
        }
        let ranges = Fields::new(
            top.value("ranges"),
            "ranges",
            &["living", "gadget", "ground_item", "map_object"],
        )?;
        let ranges = Ranges {
            living: ranges.f32("living")?,
            gadget: ranges.f32("gadget")?,
            ground_item: ranges.f32("ground_item")?,
            map_object: ranges.f32("map_object")?,
        };

        let mut definitions = Vec::new();
        for (index, row) in top.list("definitions")?.iter().enumerate() {
            let row = Fields::new(
                row,
                &format!("definitions[{index}]"),
                &[
                    "id",
                    "model_file",
                    "h000a",
                    "visual",
                    "h0012",
                    "flags",
                    "profession",
                    "level",
                    "name",
                    "model_files",
                    "health",
                    "energy",
                    "recorded",
                ],
            )?;
            row.text("recorded")?;
            let id = row.u32("id")?;
            if definitions.iter().any(|known: &Definition| known.id == id) {
                return Err(format!("{}: definition {id} is stated twice", row.at));
            }
            definitions.push(Definition {
                id,
                model_file: row.u32("model_file")?,
                h000a: row.u32("h000a")?,
                visual: row.u32("visual")?,
                h0012: row.u32("h0012")?,
                flags: row.u32("flags")?,
                profession: row.u8("profession")?,
                level: row.u8("level")?,
                name: row.units("name")?,
                model_files: row.dwords("model_files")?,
                health: row.optional_i32("health")?,
                energy: row.optional_i32("energy")?,
            });
        }

        let mut gadget_models = Vec::new();
        for (index, row) in top.list("gadget_models")?.iter().enumerate() {
            let row = Fields::new(
                row,
                &format!("gadget_models[{index}]"),
                &["model", "message", "dword1", "dword2", "byte", "name", "recorded"],
            )?;
            row.text("recorded")?;
            let declaration = match row.text("message")?.as_str() {
                "0x0107" => GadgetDeclaration::Full {
                    dword1: row.u32("dword1")?,
                    dword2: row.u32("dword2")?,
                    byte: row.u8("byte")?,
                    name: row.units("name")?,
                },
                "0x0108" => {
                    for field in ["dword1", "dword2", "byte", "name"] {
                        if !row.value(field).is_null() {
                            return Err(format!("{}.{field} is stated for a 0x0108 model", row.at));
                        }
                    }
                    GadgetDeclaration::ModelOnly
                }
                other => {
                    return Err(format!("{}.message is '{other}', not 0x0107 or 0x0108", row.at));
                }
            };
            gadget_models.push(GadgetModel {
                model: row.u32("model")?,
                declaration,
            });
        }

        let mut agents = Vec::new();
        for (index, row) in top.list("agents")?.iter().enumerate() {
            let at = format!("agents[{index}]");
            let kind_name = row
                .get("kind")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{at} states no kind"))?;
            let common = [
                "kind",
                "recorded_agent",
                "recorded_seq",
                "what",
                "x",
                "y",
                "plane",
                "direction",
                "load_phase",
            ];
            let own: &[&str] = match kind_name {
                "living" => &[
                    "definition",
                    "name",
                    "level",
                    "speed",
                    "team",
                    "items",
                    "weapons",
                    "properties",
                    "moved",
                ],
                "gadget" => &["model", "h0027", "flags"],
                "map_object" => &[
                    "model",
                    "object",
                    "state_0x0111",
                    "state_0x010e",
                    "state_0x010f",
                ],
                "ground_item" => &["item"],
                other => return Err(format!("{at}.kind is '{other}'")),
            };
            let known: Vec<&str> = common.iter().chain(own.iter()).copied().collect();
            let row = Fields::new(row, &at, &known)?;
            row.u32("recorded_seq")?;
            row.text("what")?;
            let direction = row.dwords_f32("direction")?;
            if direction.len() != 2 {
                return Err(format!("{at}.direction is not two numbers"));
            }
            let load_phase = match row.text("load_phase")?.as_str() {
                "before_player" => LoadPhase::BeforePlayer,
                "after_load_finish" => LoadPhase::AfterLoadFinish,
                other => return Err(format!("{at}.load_phase is '{other}'")),
            };
            let kind = match kind_name {
                "living" => {
                    row.boolean("moved")?;
                    let definition = row.u32("definition")?;
                    if !definitions.iter().any(|known| known.id == definition) {
                        return Err(format!("{at}: definition {definition} is not stated"));
                    }
                    let team = row.text("team")?;
                    let team: [u8; 4] = team
                        .as_bytes()
                        .try_into()
                        .map_err(|_| format!("{at}.team is not four characters"))?;
                    let mut items = Vec::new();
                    for (number, item) in row.list("items")?.iter().enumerate() {
                        items.push(held_item(item, &format!("{at}.items[{number}]"))?);
                    }
                    let weapons = row.list("weapons")?;
                    if weapons.len() != 2 {
                        return Err(format!("{at}.weapons is not a lead and an offhand"));
                    }
                    let mut hands = [None, None];
                    for (hand, value) in weapons.iter().enumerate() {
                        if !value.is_null() {
                            let index = value
                                .as_u64()
                                .map(|index| index as usize)
                                .filter(|index| *index < items.len())
                                .ok_or_else(|| format!("{at}.weapons[{hand}] is not an item's index"))?;
                            hands[hand] = Some(index);
                        }
                    }
                    let mut properties = Vec::new();
                    for (number, property) in row.list("properties")?.iter().enumerate() {
                        let property = Fields::new(
                            property,
                            &format!("{at}.properties[{number}]"),
                            &["id", "int", "float", "recorded"],
                        )?;
                        property.text("recorded")?;
                        let id = property.u32("id")?;
                        properties.push(
                            match (property.value("int").is_null(), property.value("float").is_null()) {
                                (false, true) => Property::Int {
                                    id,
                                    value: property.u32("int")?,
                                },
                                (true, false) => Property::Float {
                                    id,
                                    value: property.f32("float")?,
                                },
                                _ => {
                                    return Err(format!(
                                        "{}: a property is an int or a float",
                                        property.at
                                    ));
                                }
                            },
                        );
                    }
                    Kind::Living {
                        definition,
                        name: row.optional_units("name")?,
                        level: row.optional_u32("level")?,
                        speed: row.f32("speed")?,
                        team: u32::from_be_bytes(team),
                        items,
                        weapons: hands,
                        properties,
                    }
                }
                "gadget" => {
                    let model = row.u32("model")?;
                    if !gadget_models.iter().any(|known| known.model == model) {
                        return Err(format!("{at}: gadget model {model} is not stated"));
                    }
                    Kind::Gadget {
                        model,
                        h0027: row.f32("h0027")?,
                        flags: row.u32("flags")?,
                    }
                }
                "map_object" => {
                    let first = row.dwords("state_0x0111")?;
                    let second = row.dwords("state_0x010e")?;
                    if first.len() != 2 || second.len() != 2 {
                        return Err(format!("{at}: a map object's states are two numbers each"));
                    }
                    Kind::MapObject {
                        model: row.u32("model")?,
                        object: u16::try_from(row.u32("object")?)
                            .map_err(|_| format!("{at}.object is not a word"))?,
                        state_0x0111: (first[0], first[1]),
                        state_0x010e: (
                            u8::try_from(second[0])
                                .map_err(|_| format!("{at}.state_0x010e[0] is not a byte"))?,
                            second[1],
                        ),
                        state_0x010f: row
                            .optional_u32("state_0x010f")?
                            .map(|value| {
                                u8::try_from(value)
                                    .map_err(|_| format!("{at}.state_0x010f is not a byte"))
                            })
                            .transpose()?,
                    }
                }
                _ => Kind::GroundItem {
                    item: held_item(row.value("item"), &format!("{at}.item"))?,
                },
            };
            agents.push(Entry {
                recorded_agent: row.u32("recorded_agent")?,
                position: (row.f32("x")?, row.f32("y")?),
                plane: u16::try_from(row.u32("plane")?)
                    .map_err(|_| format!("{at}.plane is not a word"))?,
                direction: (direction[0], direction[1]),
                load_phase,
                kind,
            });
        }

        Ok(Self {
            map_id,
            ranges,
            definitions,
            gadget_models,
            agents,
        })
    }
}

/// One `0x0161` as the file states it.
fn held_item(value: &Value, at: &str) -> Result<HeldItem, String> {
    let row = Fields::new(
        value,
        at,
        &[
            "file_id",
            "item_type",
            "dye_tint",
            "dye_colors",
            "materials",
            "unk1",
            "flags",
            "value",
            "model_id",
            "quantity",
            "name",
            "modifiers",
            "modifiers_complete",
            "profession",
            "recorded",
        ],
    )?;
    row.text("recorded")?;
    let word = |field: &str| {
        u16::try_from(row.u32(field)?).map_err(|_| format!("{at}.{field} is not a word"))
    };
    Ok(HeldItem {
        item: NamedItem {
            id: 0,
            file_id: row.u32("file_id")?,
            item_type: row.u8("item_type")?,
            dye_tint: row.u8("dye_tint")?,
            dye_colors: word("dye_colors")?,
            materials: word("materials")?,
            unk1: row.u8("unk1")?,
            flags: row.u32("flags")?,
            value: row.u32("value")?,
            model_id: row.u32("model_id")?,
            quantity: row.u32("quantity")?,
            name: row.units("name")?,
            modifiers: row.dwords("modifiers")?,
        },
        profession: row
            .optional_u32("profession")?
            .map(|value| u8::try_from(value).map_err(|_| format!("{at}.profession is not a byte")))
            .transpose()?,
        modifiers_complete: row.boolean("modifiers_complete")?,
    })
}

/// An object of the file with exactly the fields named: a field it lacks or one it does not know
/// stops the load (`AGENTS.md` rule 7). The same check `game/src/Agents/Unit.rs` reads `body.json` with.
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

    fn optional_u32(&self, key: &str) -> Result<Option<u32>, String> {
        if self.map[key].is_null() {
            Ok(None)
        } else {
            self.u32(key).map(Some)
        }
    }

    fn optional_i32(&self, key: &str) -> Result<Option<i32>, String> {
        if self.map[key].is_null() {
            return Ok(None);
        }
        self.map[key]
            .as_i64()
            .and_then(|number| i32::try_from(number).ok())
            .map(Some)
            .ok_or_else(|| format!("{}.{key} is not a whole number", self.at))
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

    fn dwords(&self, key: &str) -> Result<Vec<u32>, String> {
        self.list(key)?
            .iter()
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .ok_or_else(|| format!("{}.{key} holds a value that is not a dword", self.at))
            })
            .collect()
    }

    fn dwords_f32(&self, key: &str) -> Result<Vec<f32>, String> {
        self.list(key)?
            .iter()
            .map(|value| {
                value
                    .as_f64()
                    .map(|number| number as f32)
                    .ok_or_else(|| format!("{}.{key} holds a value that is not a number", self.at))
            })
            .collect()
    }

    fn units(&self, key: &str) -> Result<Vec<u16>, String> {
        self.dwords(key)?
            .into_iter()
            .map(|value| {
                u16::try_from(value).map_err(|_| format!("{}.{key} holds a value that is not a unit", self.at))
            })
            .collect()
    }

    fn optional_units(&self, key: &str) -> Result<Option<Vec<u16>>, String> {
        if self.map[key].is_null() {
            Ok(None)
        } else {
            self.units(key).map(Some)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn isle() -> Population {
        let text = std::fs::read_to_string("../config/flavors/Vanilla/World/maps/unplaced/280/agents.json")
            .expect("the isle's population file");
        Population::from_json(&text, 280).expect("the isle's population reads")
    }

    #[test]
    fn the_isle_holds_every_agent_of_the_tour_but_the_summoned() {
        let isle = isle();
        let count = |wanted: fn(&Kind) -> bool| isle.agents.iter().filter(|entry| wanted(&entry.kind)).count();
        // `isle-arrival-dialogue-gadgets.md` A.3: 102 living, 15 gadgets, 9 map objects and 2 items;
        // the three spirits a cast summoned are not the map's.
        assert_eq!(count(|kind| matches!(kind, Kind::Living { .. })), 99);
        assert_eq!(count(|kind| matches!(kind, Kind::Gadget { .. })), 15);
        assert_eq!(count(|kind| matches!(kind, Kind::MapObject { .. })), 9);
        assert_eq!(count(|kind| matches!(kind, Kind::GroundItem { .. })), 2);
        assert_eq!(isle.definitions.len(), 41);
        assert_eq!(isle.ranges.map_object, 10_000.0);
        let combat = isle.agents.iter().find(|entry| entry.recorded_agent == 28).expect("A28");
        assert_eq!((combat.position, combat.plane), ((-5832.0, 1761.0), 0));
        assert_eq!(isle.definition(144).and_then(|definition| definition.health), Some(590));
    }

    #[test]
    fn an_unknown_or_missing_field_stops_the_load() {
        let text = std::fs::read_to_string("../config/flavors/Vanilla/World/maps/unplaced/280/agents.json")
            .expect("the isle's population file");
        let unknown = text.replacen("\"map_id\": 280,", "\"map_id\": 280, \"extra\": 1,", 1);
        assert!(Population::from_json(&unknown, 280).unwrap_err().contains("does not know"));
        let missing = text.replacen("\"moved\":false", "\"x_moved\":false", 1);
        assert!(Population::from_json(&missing, 280).is_err());
        assert!(Population::from_json(&text, 281).unwrap_err().contains("map_id"));
    }
}
