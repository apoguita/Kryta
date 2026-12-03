//! A place on a map that puts a lasting effect on a player standing in it: a Student's circle, a torch.
//! The reference's `DynamicObject` (`Entities/DynamicObject/DynamicObject.{h,cpp}`) - an object at a
//! point with a radius that applies an area aura to the units inside it on its own update - with the
//! game's timing.
//!
//! Where the places are, how far they reach, which effect they put on and for how long is the map's setup
//! (`maps/<...>/effect_areas.json`; `docs/port/25-world-simulation.md`, "Where a map's content plugs
//! in"): a skill file says only what the effect is. The world reads the file once at start-up
//! (`World::load_life`); this file parses its text.
//!
//! How one works is the retail recordings of the Isle of the Nameless (`docs/evidence/recordings-2026-12-02/
//! isle-conditions-torches-death.md`, tests 25 and 26): the effect is put on as soon as the player is
//! inside, with no caster on the wire; it is renewed on every pulse while the player stays; it ends one
//! duration after the last renewal. The running copy's step does it (`game/Agents/Life.rs`).

use serde_json::Value;

use super::unit::Fields;

/// The name of a map's file of effect areas.
pub const EFFECT_AREAS_FILE: &str = "effect_areas.json";

/// One area.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectArea {
    /// Who or what stands there, for people.
    pub name: String,
    /// The centre.
    pub centre: (f32, f32),
    /// How far from it a player is inside.
    pub radius: f32,
    /// The effect's skill.
    pub skill: u32,
    /// Its rank.
    pub rank: u32,
    /// Its duration, as the client is told it.
    pub seconds: f32,
    /// How often a player inside is renewed.
    pub pulse_ms: u32,
}

impl EffectArea {
    /// Whether a point is inside.
    pub fn holds(&self, point: (f32, f32)) -> bool {
        let (dx, dy) = (point.0 - self.centre.0, point.1 - self.centre.1);
        dx * dx + dy * dy <= self.radius * self.radius
    }
}

/// Read a map's `effect_areas.json`.
pub fn from_json(text: &str) -> Result<Vec<EffectArea>, String> {
    let file: Value =
        serde_json::from_str(text).map_err(|error| format!("{EFFECT_AREAS_FILE}: {error}"))?;
    let top = Fields::new(&file, EFFECT_AREAS_FILE, &["note", "information", "areas"])?;
    let rows = top.value("areas").as_array().ok_or("areas is not a list")?;
    let mut areas = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let at = format!("areas[{index}]");
        let row = Fields::new(
            row,
            &at,
            &[
                "name", "x", "y", "radius", "skill", "rank", "seconds", "pulse_ms",
            ],
        )?;
        areas.push(EffectArea {
            name: row
                .value("name")
                .as_str()
                .ok_or_else(|| format!("{at}.name is not text"))?
                .to_owned(),
            centre: (row.float("x")?, row.float("y")?),
            radius: row.number("radius")?,
            skill: row.count("skill")?,
            rank: row.count("rank")?,
            seconds: row.number("seconds")?,
            pulse_ms: row.positive("pulse_ms")?,
        });
    }
    Ok(areas)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Map 280's file reads: ten Students and three torches, every one on a 3000 ms pulse.
    #[test]
    fn the_isles_areas_read() {
        let areas = from_json(include_str!(
            "../../../config/flavors/Vanilla/World/maps/unplaced/280/effect_areas.json"
        ))
        .expect("map 280's areas read");
        assert_eq!(areas.len(), 13);
        assert!(
            areas
                .iter()
                .all(|area| area.pulse_ms == 3000 && area.rank == 0)
        );
        let disease = &areas[0];
        assert_eq!(
            (disease.skill, disease.seconds, disease.centre),
            (483, 5.0, (-10830.0, 1173.0))
        );
        assert!(
            disease.holds((-10830.0, 1173.0 + 101.0)),
            "standing at 101 renews (test 25)"
        );
    }

    #[test]
    fn a_field_it_does_not_know_stops_the_load() {
        let text = include_str!(
            "../../../config/flavors/Vanilla/World/maps/unplaced/280/effect_areas.json"
        );
        assert!(from_json(&text.replacen("\"pulse_ms\"", "\"pulse\"", 1)).is_err());
    }
}
