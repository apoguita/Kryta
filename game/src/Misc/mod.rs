//! `game/Misc/` - the reference's `src/server/game/Misc/` (6 files).
//!
//! Ported: `GameGraveyard`, a map's resurrection points. The rest is not ported yet.

#[path = "GameGraveyard.rs"]
pub mod game_graveyard;
pub use game_graveyard::{ResurrectionPoint, ResurrectionPoints, RESURRECTION_POINTS_FILE};
