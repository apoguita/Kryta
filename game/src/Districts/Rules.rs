//! Entering and leaving a copy of a map: which district a character is admitted to, the last outpost
//! it records, where it stands on entry and where a travel places it.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own; nothing here changes what a client is sent. Every operation still runs on the caller's thread
//! and talks to the database as it goes.

use std::sync::{Arc, Mutex};

use super::RunningCopy;
use crate::characters::Position;
use crate::world::{MapEntry, World};

/// The district a character was admitted to, and the running copy it entered (`World::admit`).
pub type Admitted = (u32, Option<Arc<Mutex<RunningCopy>>>);

impl World {
    /// Which district a joining character enters, and the running copy it enters: the travel's own
    /// number when it named one (R57), otherwise the first with room (R22) - and a named full district
    /// is refused rather than moved (R58). The allotment is the world's setting (R5).
    pub fn admit(
        &self,
        map: &MapEntry,
        district_hint: u32,
        language: u32,
    ) -> Result<Admitted, String> {
        let districts = self.districts();
        let mut districts = districts
            .lock()
            .map_err(|_| "the world's district copies are poisoned".to_string())?;
        let district = districts.enter(map, district_hint, language, self.settings().district_allotment)?;
        let running = districts.running(map.id, district);
        drop(districts);
        // A copy is given its map's population when it is first entered: every agent the map's
        // file states, with ids from the counter the players' come from (`RunningCopy::populate`).
        if let (Some(copy), Some(population)) = (running.as_ref(), self.population(map.id))
            && let Ok(mut copy) = copy.lock()
        {
            copy.populate(population, || self.allocate_player_id(), self.body());
        }
        // And what its gadgets do when used (`RunningCopy::set_gadgets`), once it has its population.
        if let (Some(copy), Some(setup)) = (running.as_ref(), self.gadget_setup(map.id))
            && let Ok(mut copy) = copy.lock()
        {
            copy.set_gadgets(setup);
        }
        Ok((district, running))
    }

    /// R14: the outpost a character is now in is its last outpost, so a later load - or the login's
    /// list - places it there. **Only an outpost**: an explorable must not overwrite it
    /// (`ASURA/crates/asura-world/src/player.rs:447`), or a party that walks into one and logs out
    /// would be sent back into it instead of the town it came from.
    pub fn record_last_outpost(&self, character: &[u8; 16], map: &MapEntry) -> Result<(), String> {
        if map.kind != Some(crate::world::map_kind::OUTPOST) {
            return Ok(());
        }
        match self.characters() {
            Some(characters) => characters
                .set_last_outpost(&crate::characters::uuid_text(character), map.id as u16),
            None => Ok(()),
        }
    }

    /// A player leaves the copy it was in: its place in the district is given back, and its body is
    /// taken out of everyone else's world - the player destroyed, then its agent removed, in that order
    /// (`ASURA/crates/asura-world/src/instance.rs:466-473`, `farewell`).
    ///
    /// The copy itself stays open: R37 holds it for its hold and R40 disposes it.
    pub fn depart(
        &self,
        entered: Option<(u32, u32)>,
        copy: Option<Arc<Mutex<RunningCopy>>>,
        player_id: u32,
        now_unix: u64,
    ) {
        if let Some((map_id, district)) = entered {
            let districts = self.districts();
            if let Ok(mut districts) = districts.lock() {
                districts.leave(map_id, district, now_unix);
            }
        }
        if let Some(copy) = copy
            && let Ok(mut copy) = copy.lock()
            && let Some(peer) = copy.leave(player_id)
        {
            let frames = crate::districts::farewell(peer.player_id, peer.agent_id);
            copy.broadcast(peer.player_id, &frames);
        }
    }

    /// Write where a travel's destination puts the character, or clear the saved position when the
    /// trigger states none: a travel does not preserve where a character was, only a disconnect does
    /// (`ASURA/crates/asura-world/src/travel.rs:446-468`).
    pub fn place_for_travel(
        &self,
        character: &[u8; 16],
        destination: &MapEntry,
        landing: Option<(f32, f32)>,
    ) -> Result<(), String> {
        let Some(characters) = self.characters() else {
            return Ok(());
        };
        let uuid = crate::characters::uuid_text(character);
        match landing {
            Some((x, y)) => characters
                .record_position(
                    &uuid,
                    &Position {
                        map_id: destination.id,
                        x,
                        y,
                        plane: 0,
                    },
                )
                .map(|_| ()),
            None => characters.forget_position(&uuid).map(|_| ()),
        }
    }

    /// Where a character stands when it enters a map: a doorway's landing (R21), the position it was
    /// saved at, or one point of the map's own spawn list scattered by the world's setting (R13).
    ///
    /// The rule is `crate::agents::entry_point` (`game/src/Agents/Entry.rs`; ASURA's
    /// `Standing::at_spawn`/`arrival`/`resume`, `agent.rs:460-545`); the world adds its spawn points and
    /// its scatter.
    pub fn entry_point(
        &self,
        map: &MapEntry,
        landing: Option<crate::agents::Landing>,
        saved: Option<Position>,
    ) -> Option<(f32, f32, u16, (f32, f32))> {
        crate::agents::entry_point(&crate::agents::Entering {
            map,
            spawns: self.spawns(),
            landing,
            saved,
            scatter: self.settings().spawn_scatter,
        })
    }
}
