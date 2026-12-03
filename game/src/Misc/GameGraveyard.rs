//! Where a dead player is brought back: the reference's graveyards (`Misc/GameGraveyard.{h,cpp}`,
//! `Graveyard::GetClosestGraveyard`), a map's resurrection points here.
//!
//! The points, the wait and what the return gives back are the map's setup
//! (`maps/<...>/resurrection_points.json`), read once at start-up (`World::load_life`); this file parses
//! its text. The one recorded return is map 280's (`recordings/client/feature/isle/master-of-hexes-death.jsonl`
//! seq 380-408; `docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`, test 29).

use serde_json::Value;

use crate::agents::unit::Fields;

/// The name of a map's file of resurrection points.
pub const RESURRECTION_POINTS_FILE: &str = "resurrection_points.json";

/// One point.
#[derive(Debug, Clone, PartialEq)]
pub struct ResurrectionPoint {
    /// Where the player is put.
    pub position: (f32, f32),
    /// On which plane.
    pub plane: u16,
    /// Which way it faces, as `0x0025` carries it.
    pub direction: (f32, f32),
}

/// A map's points and the rules of a return there.
#[derive(Debug, Clone, PartialEq)]
pub struct ResurrectionPoints {
    /// How long a dead player waits: the countdown it is shown.
    pub return_after_ms: u32,
    /// What share of maximum Health the return gives back.
    pub health_percent: u32,
    /// What share of maximum Energy.
    pub energy_percent: u32,
    /// The points.
    pub points: Vec<ResurrectionPoint>,
}

impl ResurrectionPoints {
    /// The point nearest to where the player died (`Graveyard::GetClosestGraveyard`).
    pub fn closest(&self, to: (f32, f32)) -> Option<&ResurrectionPoint> {
        let distance = |point: &ResurrectionPoint| {
            let (dx, dy) = (point.position.0 - to.0, point.position.1 - to.1);
            dx * dx + dy * dy
        };
        self.points
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

/// Read a map's `resurrection_points.json`.
pub fn from_json(text: &str) -> Result<ResurrectionPoints, String> {
    let file: Value = serde_json::from_str(text)
        .map_err(|error| format!("{RESURRECTION_POINTS_FILE}: {error}"))?;
    let top = Fields::new(
        &file,
        RESURRECTION_POINTS_FILE,
        &[
            "note",
            "information",
            "return_after_ms",
            "health_percent",
            "energy_percent",
            "points",
        ],
    )?;
    let rows = top
        .value("points")
        .as_array()
        .ok_or("points is not a list")?;
    let mut points = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let at = format!("points[{index}]");
        let row = Fields::new(row, &at, &["x", "y", "plane", "direction_x", "direction_y"])?;
        points.push(ResurrectionPoint {
            position: (row.float("x")?, row.float("y")?),
            plane: u16::try_from(row.count("plane")?)
                .map_err(|_| format!("{at}.plane is not a plane"))?,
            direction: (row.float("direction_x")?, row.float("direction_y")?),
        });
    }
    if points.is_empty() {
        return Err(format!("{RESURRECTION_POINTS_FILE} states no point"));
    }
    let percent = |key: &str| {
        top.positive(key).and_then(|value| {
            (value <= 100)
                .then_some(value)
                .ok_or_else(|| format!("{key} is above 100"))
        })
    };
    Ok(ResurrectionPoints {
        return_after_ms: top.positive("return_after_ms")?,
        health_percent: percent("health_percent")?,
        energy_percent: percent("energy_percent")?,
        points,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Map 280's point is the recorded `0x002C` and `0x0025`, to the bit (seq 383, 393).
    #[test]
    fn the_isles_point_is_the_recorded_one() {
        let points = from_json(include_str!(
            "../../../config/flavors/Vanilla/World/maps/unplaced/280/resurrection_points.json"
        ))
        .expect("map 280's points read");
        assert_eq!(points.return_after_ms, 10_000);
        let point = points.closest((3478.0, 3917.0)).expect("a point");
        assert_eq!(point.position.0.to_bits(), 0x44f0_a29b);
        assert_eq!(point.position.1.to_bits(), 0x45d0_ffc0);
        assert_eq!(point.plane, 38);
        assert_eq!(
            (point.direction.0.to_bits(), point.direction.1.to_bits()),
            (0xbf80_0000, 0x362a_2217)
        );
    }
}
