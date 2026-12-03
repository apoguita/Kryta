//! The map pack: a world's maps read from its own folders, not from database rows.
//!
//! Reference: `ASURA/crates/asura-config/src/world.rs` (`pack`, `load`, `catalogue`) and
//! `ASURA/crates/asura-world/src/map_spawns.rs` / `portals.rs`. The arrangement is ASURA's and the
//! owner's direction for this tree: what a world *is* is a file, and a row is what a server writes
//! (`docs/decisions/0014-the-world-content-is-a-pack.md`).
//!
//! ```text
//! <pack>/maps/<campaign>/<area>/<kind>/<map id>/
//!   basic.json     the map's record: its id, kind, blob, name and instance-table value
//!   spawns.json    where a character may stand on entry
//!   portals.json   the walls a step crosses, and where an arrival from another map lands
//!   agents.json    every agent the map's server creates besides its players (`Population.rs`)
//!   dialogues.json what the map's NPCs say when talked to (`Dialogues.rs`)
//!   <file id>.stripped.ffna   a map made outside the game, as its editor built it
//!   <file id>.ffna            the same map as a client compiled it, which holds its walk graph
//! ```
//!
//! The two map files belong to a custom map (`docs/port/24-custom-maps.md`): the file id is the
//! record's `map_file_id` as eight hexadecimal digits. The finished file is the one the server
//! hosts for its clients (`authserver/src/Server/client_link.rs`, `host_maps`). A map of the game's
//! own has neither, and its walk graph comes from the extracted cache.
//!
//! The last two JSON files are optional: a map with no `spawns.json` has no measured entry point, and a map with
//! no `portals.json` has no doorway. A folder whose name is not the `map_id` its record states is an
//! error, not a warning - the number is how a client names a map, and two answers cannot both be
//! right. Catalogue readers walk recursively, so where a map sits in the tree decides nothing but
//! where a reader finds it.

use std::path::{Path, PathBuf};

use common::configuration::json::Document;
use common::logging::{Log, LogLevel};

use crate::maps::{Arch, Arrival, MapSpawn};
use crate::world::MapEntry;

/// A world read from a pack folder: every map record, every entry point, every wall and arrival.
#[derive(Debug, Clone, Default)]
pub struct Pack {
    /// The maps, by id.
    maps: Vec<MapEntry>,
    /// Every spawn point, in the order the files state them.
    spawns: Vec<MapSpawn>,
    /// Every arch, and the map it leads to.
    arches: Vec<Arch>,
    /// Every arrival point, keyed by the map the character arrived on and the map it came from.
    arrivals: Vec<Arrival>,
    /// The map files the pack carries, for the maps made outside the game.
    map_files: Vec<MapFiles>,
    /// What the pack states of its maps' rows in the client.
    client_rows: Vec<ClientRow>,
    /// The maps' populations: one for each map whose folder holds an `agents.json`
    /// (`game/Maps/Population.rs`).
    populations: Vec<crate::maps::population::Population>,
    /// The maps' dialogues: one for each map whose folder holds a `dialogues.json`
    /// (`game/Maps/Dialogues.rs`).
    dialogues: Vec<crate::maps::dialogues::Dialogues>,
    /// The maps' gadgets: one for each map whose folder holds a `gadgets.json` beside its
    /// `agents.json` (`game/Maps/Gadgets.rs`).
    gadget_setups: Vec<crate::maps::gadgets::GadgetSetup>,
}

/// What one map's record states of the row the client itself holds for the map: its name, kind,
/// region and world-map place (`docs/port/24-custom-maps.md`, "The map's row in the client"). The
/// client's table is compiled into it and cannot be edited, so the record's `client_row` is where
/// a row is stated, and `Kryta.dll` answers the client with it. A field the record does not state
/// keeps the client's own value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRow {
    /// The map.
    pub map_id: u32,
    /// The fields stated, by the row's field names, each a 32-bit value. The names are checked by
    /// the program that sends them (`authserver/src/Server/client_link.rs`, `host_map_rows`).
    pub fields: Vec<(String, u32)>,
    /// `client_row.name`: the map's name as text of the pack's own, in place of a `name_id` of
    /// the client's text files.
    pub name: Option<String>,
    /// `client_row.description`: the same for the map's description, in place of a
    /// `description_id`.
    pub description: Option<String>,
}

/// The map files one map's folder carries (`docs/port/24-custom-maps.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapFiles {
    /// The map.
    pub map_id: u32,
    /// Its record's `map_file_id`, which names both files.
    pub file_id: u32,
    /// `<file id>.stripped.ffna`: the map as its editor built it.
    pub stripped: Option<PathBuf>,
    /// `<file id>.ffna`: the map as a client compiled it.
    pub finished: Option<PathBuf>,
}

/// Read a map file of the pack and check that it is one: the game's map container, of a map type,
/// whose records parse. A client sent to a map whose file is not a map ends by its own assertion
/// (`docs/port/24-custom-maps.md`, "What phase 3 has"), so both programs that read these files
/// refuse one here, at start-up.
pub fn read_map_file(path: &Path, map_id: u32) -> Result<Vec<u8>, String> {
    use crate::terrain::map_data::{Chunks, RIFF_MAP1, RIFF_MAP2, riff_type};
    let bytes = std::fs::read(path)
        .map_err(|error| format!("cannot read the map file {}: {error}", path.display()))?;
    let is_map = matches!(riff_type(&bytes), Some(RIFF_MAP1 | RIFF_MAP2));
    if !is_map || Chunks::parse(&bytes).is_err() {
        return Err(format!(
            "{} is not a map file: map {map_id} cannot be served from it",
            path.display()
        ));
    }
    Ok(bytes)
}

/// The name of a map's stripped file: the file id as eight hexadecimal digits.
pub fn stripped_file_name(file_id: u32) -> String {
    format!("{file_id:08X}.stripped.ffna")
}

/// The name of a map's finished file.
pub fn finished_file_name(file_id: u32) -> String {
    format!("{file_id:08X}.ffna")
}

impl Pack {
    /// Read the pack at `root`: the folder that holds `maps/`.
    ///
    /// A pack with no `maps/` folder is an error rather than an empty world, because a world with no
    /// maps hosts nothing and serving an empty catalogue hides that until a client asks to travel.
    pub fn load(root: impl AsRef<Path>, log: &Log) -> Result<Self, String> {
        let root = root.as_ref();
        let maps_root = root.join("maps");
        if !maps_root.is_dir() {
            return Err(format!(
                "no map pack at {}: a world with no maps hosts nothing",
                maps_root.display()
            ));
        }

        let mut pack = Pack::default();
        let mut folders = Vec::new();
        walk(&maps_root, &mut folders)?;
        folders.sort();
        for folder in folders {
            pack.read_map(&folder, log)?;
        }

        if pack.maps.is_empty() {
            return Err(format!(
                "the map pack at {} holds no map record",
                maps_root.display()
            ));
        }
        log.out(
            LogLevel::Info,
            "server.worldserver",
            format!(
                "Map pack {}: {} map record(s), {} entry point(s), {} arch(es), {} arrival(s).",
                maps_root.display(),
                pack.maps.len(),
                pack.spawns.len(),
                pack.arches.len(),
                pack.arrivals.len()
            ),
        );
        Ok(pack)
    }

    /// Every map record, and every spawn point.
    pub fn load_maps(&self) -> Result<(Vec<MapEntry>, Vec<MapSpawn>), String> {
        Ok((self.maps.clone(), self.spawns.clone()))
    }

    /// Every arrival point.
    pub fn arrivals(&self) -> Result<Vec<Arrival>, String> {
        Ok(self.arrivals.clone())
    }

    /// Every arch.
    pub fn arches(&self) -> Result<Vec<Arch>, String> {
        Ok(self.arches.clone())
    }

    /// The map files the pack carries: one entry for each map whose folder holds either file.
    pub fn map_files(&self) -> &[MapFiles] {
        &self.map_files
    }

    /// What the pack states of its maps' rows in the client: one entry for each map whose record
    /// has a `client_row`.
    pub fn client_rows(&self) -> &[ClientRow] {
        &self.client_rows
    }

    /// The maps' populations, one for each map whose folder holds an `agents.json`.
    pub fn populations(&self) -> &[crate::maps::population::Population] {
        &self.populations
    }

    /// The maps' dialogues, one for each map whose folder holds a `dialogues.json`.
    pub fn dialogues(&self) -> &[crate::maps::dialogues::Dialogues] {
        &self.dialogues
    }

    /// The maps' gadgets, one for each map whose folder holds a `gadgets.json`.
    pub fn gadget_setups(&self) -> &[crate::maps::gadgets::GadgetSetup] {
        &self.gadget_setups
    }

    /// One map's folder: its record, its spawn points and its doorways.
    fn read_map(&mut self, folder: &Path, log: &Log) -> Result<(), String> {
        let id = folder
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.parse::<u32>().ok())
            .ok_or_else(|| {
                format!(
                    "{} is not a map folder: a map is a folder named by its id",
                    folder.display()
                )
            })?;

        let basic = folder.join("basic.json");
        let document = Document::read(&basic).map_err(|error| error.to_string())?;
        let record = document.record("")?;

        // The folder is the id, and the record must say the same one. A disagreement is the file
        // lying about which map it describes, and a reader cannot pick a winner.
        let stated = number(&record, "map_id")?.ok_or_else(|| {
            format!("{} states no map_id", basic.display())
        })?;
        if stated != u64::from(id) {
            return Err(format!(
                "{} is folder {} but states map_id {}; a map's folder is its id",
                basic.display(),
                id,
                stated
            ));
        }

        let name = record.text("name")?.unwrap_or_default();
        self.maps.push(MapEntry {
            id,
            // The record's kind, when it has one: a record with none is a destination a client can
            // name and this world cannot load (`MapEntry::kind` is `None`).
            kind: number(&record, "map_type")?.map(|value| value as u8),
            file_id: number(&record, "map_file_id")?.unwrap_or(0) as u32,
            name: if name.is_empty() {
                format!("map {id}")
            } else {
                name
            },
            instance_value: number(&record, "instance_value")?.map(|value| value as u32),
        });

        if let Some(file_id) = self.maps.last().map(|map| map.file_id).filter(|file_id| *file_id != 0) {
            let stripped = Some(folder.join(stripped_file_name(file_id))).filter(|path| path.is_file());
            let finished = Some(folder.join(finished_file_name(file_id))).filter(|path| path.is_file());
            if stripped.is_some() || finished.is_some() {
                self.map_files.push(MapFiles { map_id: id, file_id, stripped, finished });
            }
        }

        if let Some(stated) = record.fields("client_row")? {
            let mut fields = Vec::with_capacity(stated.len());
            let (mut own_name, mut own_description) = (None, None);
            for (name, text) in stated {
                // The two fields that are text of the pack's own and not a number of the row.
                if name == "name" {
                    own_name = Some(text);
                    continue;
                }
                if name == "description" {
                    own_description = Some(text);
                    continue;
                }
                let value = text.trim().parse::<u32>().map_err(|_| {
                    format!(
                        "> Config: client_row.{name} in {} is '{text}', which is not a 32-bit whole number",
                        basic.display()
                    )
                })?;
                fields.push((name, value));
            }
            self.client_rows.push(ClientRow {
                map_id: id,
                fields,
                name: own_name,
                description: own_description,
            });
        }

        let spawns = folder.join("spawns.json");
        if spawns.exists() {
            let document = Document::read(&spawns).map_err(|error| error.to_string())?;
            let record = document.record("")?;
            for point in record.rows("spawns")? {
                self.spawns.push(MapSpawn {
                    map_id: id,
                    index: number(&point, "idx")?.unwrap_or(0) as i16,
                    x: float(&point, "x")?,
                    y: float(&point, "y")?,
                    plane: number(&point, "plane")?.unwrap_or(0) as i16,
                    angle: optional_float(&point, "angle")?,
                });
            }
        } else {
            log.out(
                LogLevel::Debug,
                "server.worldserver",
                format!(
                    "Map {id} has no spawns.json: it has no measured entry point, and a character cannot be placed in it before one is measured."
                ),
            );
        }

        // The map's population: every agent its server creates besides the players. A map with no
        // such file has none (`docs/port/26-simulation-contract.md`, "Where a map's content plugs in").
        let population = folder.join(crate::maps::population::POPULATION_FILE);
        if population.exists() {
            let text = std::fs::read_to_string(&population)
                .map_err(|error| format!("{}: {error}", population.display()))?;
            let read = crate::maps::population::Population::from_json(&text, id)
                .map_err(|error| format!("{}: {error}", population.display()))?;
            log.out(
                LogLevel::Info,
                "server.worldserver",
                format!(
                    "Map {id} has a population: {} agent(s) of {} definition(s) and {} gadget model(s), from {}.",
                    read.agents.len(),
                    read.definitions.len(),
                    read.gadget_models.len(),
                    population.display()
                ),
            );
            // What its gadgets do when used, read against the population it names its agents in
            // (`game/src/Maps/Gadgets.rs`).
            let gadgets = folder.join(crate::maps::gadgets::GADGETS_FILE);
            if gadgets.exists() {
                let text = std::fs::read_to_string(&gadgets)
                    .map_err(|error| format!("{}: {error}", gadgets.display()))?;
                let setup = crate::maps::gadgets::GadgetSetup::from_json(&text, &read)
                    .map_err(|error| format!("{}: {error}", gadgets.display()))?;
                log.out(
                    LogLevel::Info,
                    "server.worldserver",
                    format!(
                        "Map {id} has {} gadget(s) that answer a use, {} bundle(s), {} timer(s), {} shot(s) and {} pulse(s), from {}.",
                        setup.gadgets.len(),
                        setup.bundles.len(),
                        setup.timers.len(),
                        setup.shots.len(),
                        setup.pulses.len(),
                        gadgets.display()
                    ),
                );
                self.gadget_setups.push(setup);
            }
            self.populations.push(read);
        } else if folder.join(crate::maps::gadgets::GADGETS_FILE).exists() {
            return Err(format!(
                "{}: a map's gadgets name its agents, and its folder holds no {}",
                folder.join(crate::maps::gadgets::GADGETS_FILE).display(),
                crate::maps::population::POPULATION_FILE
            ));
        }

        // What the map's NPCs say, against the population just read: a dialogue names a definition
        // of a living agent the folder's `agents.json` states (`game/src/Maps/Dialogues.rs`).
        let dialogues = folder.join(crate::maps::dialogues::DIALOGUES_FILE);
        if dialogues.exists() {
            let text = std::fs::read_to_string(&dialogues)
                .map_err(|error| format!("{}: {error}", dialogues.display()))?;
            let population = self.populations.iter().find(|population| population.map_id == id);
            let read = crate::maps::dialogues::Dialogues::from_json(&text, id, population)
                .map_err(|error| format!("{}: {error}", dialogues.display()))?;
            log.out(
                LogLevel::Info,
                "server.worldserver",
                format!(
                    "Map {id} has dialogues: {} NPC definition(s), from {}.",
                    read.dialogues.len(),
                    dialogues.display()
                ),
            );
            self.dialogues.push(read);
        }

        let portals = folder.join("portals.json");
        if portals.exists() {
            let document = Document::read(&portals).map_err(|error| error.to_string())?;
            let record = document.record("")?;
            for arch in record.rows("arches")? {
                self.arches.push(Arch {
                    from_map: id,
                    idx: number(&arch, "idx")?.unwrap_or(0) as u32,
                    to_map: number(&arch, "to_map")?.map(|value| value as u32),
                    from: (float(&arch, "from_x")?, float(&arch, "from_y")?),
                    to: (float(&arch, "to_x")?, float(&arch, "to_y")?),
                });
            }
            for arrival in record.rows("arrivals")? {
                // The file's own key is `from` (`ASURA/crates/asura-world/src/portals.rs:16-22`,
                // `Arrival { from, x, y, angle }`): the receiving map states where a character
                // arriving *from* that map stands. A doorway crossing finds its landing by that
                // source map, and for a map with no spawn list (an explorable such as Lakeside
                // County) an arrival is the only point the pack states to stand on.
                self.arrivals.push(Arrival {
                    map_id: id,
                    from_map: number(&arrival, "from")?.unwrap_or(0) as u32,
                    x: float(&arrival, "x")?,
                    y: float(&arrival, "y")?,
                    plane: number(&arrival, "plane")?.unwrap_or(0) as i16,
                    angle: optional_float(&arrival, "angle")?,
                });
            }
        }
        Ok(())
    }
}

/// Every folder under `root` that holds a `basic.json`, in one pass.
fn walk(root: &Path, folders: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(root)
        .map_err(|error| format!("{} cannot be listed: {error}", root.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{} cannot be listed: {error}", root.display()))?;
        let path = entry.path();
        if path.is_dir() {
            walk(&path, folders)?;
        } else if path.file_name().and_then(|name| name.to_str()) == Some("basic.json") {
            if let Some(folder) = path.parent() {
                folders.push(folder.to_path_buf());
            }
        }
    }
    Ok(())
}

/// One scalar number from a record.
fn number(record: &common::configuration::json::Record<'_>, field: &str) -> Result<Option<u64>, String> {
    let Some(text) = record.text(field)? else {
        return Ok(None);
    };
    text.trim().parse::<u64>().map(Some).map_err(|_| {
        format!(
            "> Config: {}.{field} is '{}', which is not a whole number",
            record.at(),
            text
        )
    })
}

/// One scalar float from a record that must state it.
fn float(record: &common::configuration::json::Record<'_>, field: &str) -> Result<f32, String> {
    optional_float(record, field)?.ok_or_else(|| {
        format!(
            "> Config: {} states no '{}', and a point needs both of its axes",
            record.at(),
            field
        )
    })
}

/// One scalar float from a record that may leave it out.
fn optional_float(
    record: &common::configuration::json::Record<'_>,
    field: &str,
) -> Result<Option<f32>, String> {
    let Some(text) = record.text(field)? else {
        return Ok(None);
    };
    text.trim().parse::<f32>().map(Some).map_err(|_| {
        format!(
            "> Config: {}.{field} is '{}', which is not a number",
            record.at(),
            text
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Pack {
        let log = Log::new();
        Pack::load("../config/flavors/Vanilla/World", &log).expect("the shipped pack reads")
    }

    #[test]
    fn the_shipped_pack_is_the_whole_catalogue() {
        let pack = shipped();
        let (maps, spawns) = pack.load_maps().expect("the maps");
        // 265 records of the game's own maps, and the test map made outside the game (map 10000).
        assert_eq!(maps.len(), 266, "every map record of the pack");
        // The count is the pack's own statement of what it states; map 148 states three of them.
        assert_eq!(spawns.len(), 468, "and every entry point the pack states");
        assert_eq!(pack.arches().expect("the arches").len(), 28);
        assert_eq!(pack.arrivals().expect("the arrivals").len(), 28);

        // A record that states a kind and a blob is a map this world can host; one that states only
        // an instance value is a destination the client can name and this world cannot load.
        let hostable = maps.iter().filter(|map| map.kind.is_some()).count();
        assert_eq!(hostable, 146, "the hostable records");
    }

    /// An arrival names the map it comes from, under the file's own key (`from`, ASURA's
    /// `portals.rs` `Arrival { from, x, y, angle }`). A reader that looks for another name leaves
    /// every arrival with source map 0, and then a doorway crossing finds no landing: the map it
    /// leads to (an explorable such as Lakeside County, which states no spawn list) refuses its load.
    #[test]
    fn an_arrival_names_the_map_it_comes_from() {
        let pack = shipped();
        let arrivals = pack.arrivals().expect("the arrivals");
        let lakeside = arrivals
            .iter()
            .find(|arrival| arrival.map_id == 146 && arrival.from_map == 148)
            .expect("map 146 states an arrival from 148 in its own portals.json");
        assert!(
            (lakeside.x - 6602.0).abs() < 0.01 && (lakeside.y - 4485.0).abs() < 0.01,
            "the arrival is the file's own point, {lakeside:?}"
        );
        assert!(
            arrivals.iter().all(|arrival| arrival.from_map != 0),
            "an arrival with source map 0 is a read that missed the file's `from` key"
        );
    }

    #[test]
    fn a_map_is_named_and_blobbed_as_its_record_states() {
        let pack = shipped();
        let (maps, _) = pack.load_maps().expect("the maps");
        let city = maps
            .iter()
            .find(|map| map.id == 148)
            .expect("Ascalon City (pre-Searing)");
        assert_eq!(city.name, "Ascalon City (pre-Searing)");
        assert_eq!(city.file_id, 113_021, "its blob in the archive");
        assert!(city.instance_value.is_some(), "and its instance-table value");
    }

    #[test]
    fn a_folder_that_disagrees_with_its_record_is_refused() {
        let root = std::env::temp_dir().join("kryta-pack-test");
        let folder = root.join("maps").join("Prophecies").join("148");
        std::fs::create_dir_all(&folder).expect("the folder");
        std::fs::write(
            folder.join("basic.json"),
            "{\"map_id\": 149, \"map_type\": 0, \"map_file_id\": 1, \"name\": \"not 148\"}",
        )
        .expect("the record");
        let error = Pack::load(&root, &Log::new()).expect_err("a lie is refused");
        assert!(error.contains("folder 148"), "{error}");
        std::fs::remove_dir_all(&root).ok();
    }

    /// A custom map's folder carries its map files under its file id. In the shipped pack the
    /// game's own maps carry none, and the one map made outside the game carries its finished file
    /// and states its whole row in the client.
    #[test]
    fn a_folder_carries_the_map_files_its_file_id_names() {
        let pack = shipped();
        let files = pack.map_files();
        assert_eq!(files.len(), 1, "only the map made outside the game has a file here");
        assert_eq!((files[0].map_id, files[0].file_id), (10_000, 389_376));
        assert!(files[0].finished.is_some() && files[0].stripped.is_none());
        let rows = pack.client_rows();
        assert_eq!(rows.len(), 1);
        // Every field of the row: 29 numbers, and the name and the description as its own text.
        assert_eq!((rows[0].map_id, rows[0].fields.len()), (10_000, 29));
        assert_eq!(rows[0].name.as_deref(), Some("Kryta Test Vale"));
        assert!(rows[0].description.is_some());

        let root = std::env::temp_dir().join("kryta-pack-test-map-files");
        std::fs::remove_dir_all(&root).ok();
        let folder = root.join("maps").join("Custom").join("148");
        std::fs::create_dir_all(&folder).expect("the folder");
        std::fs::write(
            folder.join("basic.json"),
            "{\"map_id\": 148, \"map_type\": 0, \"map_file_id\": 389376, \"name\": \"a vale\"}",
        )
        .expect("the record");
        std::fs::write(folder.join("0005F100.stripped.ffna"), b"ffna\x03").expect("the stripped file");
        std::fs::write(folder.join("0005F101.ffna"), b"ffna\x03").expect("another id's file");

        let pack = Pack::load(&root, &Log::new()).expect("the pack reads");
        assert_eq!(
            pack.map_files(),
            [MapFiles {
                map_id: 148,
                file_id: 389_376,
                stripped: Some(folder.join("0005F100.stripped.ffna")),
                finished: None,
            }],
            "the files are the ones the record's file id names"
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
