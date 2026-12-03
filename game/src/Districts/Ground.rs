//! What lies on the ground of one running copy, and the frames the copy owes a body later.
//!
//! A dropped item stops being a row and becomes an agent of the item kind whose model is the item's own
//! id (`docs/game-rules.md` E46; `recordings/client/feature/items/ground-explorable.jsonl` seq 62). The
//! copy keeps it - the whole item, so a pickup can give it back under its own id (seq 1089) - until a
//! body picks it up. Telling the other bodies of the copy about it, and creating and removing it by
//! view range as the retail server does (seq 455 and 641, about 5,000 units, E250), is not done here:
//! the dropper is the one told (`docs/port/20-open-issues.md`, issue 67).
//!
//! **The frames owed later** are the action hold a pickup takes and releases about one second on
//! (`ground-explorable.jsonl` seq 1084 then 1097, seq 1217 then 1232; `pickup-full-inventory.jsonl` seq
//! 131 then 148). The copy's clock hands them to the body's own connection when they fall due, so the
//! time is the copy's, handed in, and nothing here reads a clock.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::characters::HeldItem;

/// One item lying on the ground of a copy.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundItem {
    /// The agent the item is drawn as.
    pub agent_id: u32,
    /// The item itself, under its own id, as it left the bag.
    pub item: HeldItem,
    /// Where it lies.
    pub position: (f32, f32),
    /// The plane it lies on.
    pub plane: u16,
}

/// What lies on a copy's ground, by agent, and what the copy owes a body later.
#[derive(Debug, Default)]
pub struct Ground {
    items: BTreeMap<u32, GroundItem>,
    owed: Vec<(Instant, u32, Vec<Vec<u8>>)>,
}

impl Ground {
    /// Put an item on the ground.
    pub fn put(&mut self, item: GroundItem) {
        self.items.insert(item.agent_id, item);
    }

    /// Take an item off the ground: whoever takes it first has it.
    pub fn take(&mut self, agent_id: u32) -> Option<GroundItem> {
        self.items.remove(&agent_id)
    }

    /// The item an agent is, when it is one on this ground.
    pub fn get(&self, agent_id: u32) -> Option<&GroundItem> {
        self.items.get(&agent_id)
    }

    /// Owe one body these frames at `due`.
    pub fn owe(&mut self, due: Instant, player_id: u32, frames: Vec<Vec<u8>>) {
        self.owed.push((due, player_id, frames));
    }

    /// Everything that has fallen due by `now`, in the order it was owed, taken out.
    pub fn due(&mut self, now: Instant) -> Vec<(u32, Vec<Vec<u8>>)> {
        let mut due = Vec::new();
        self.owed.retain(|(at, player_id, frames)| {
            if *at <= now {
                due.push((*player_id, frames.clone()));
                false
            } else {
                true
            }
        });
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn what_is_owed_is_handed_out_once_when_it_falls_due() {
        let start = Instant::now();
        let mut ground = Ground::default();
        ground.owe(start + Duration::from_millis(1000), 7, vec![vec![0x9F, 0x00]]);
        assert!(ground.due(start + Duration::from_millis(999)).is_empty());
        assert_eq!(
            ground.due(start + Duration::from_millis(1000)),
            vec![(7, vec![vec![0x9F, 0x00]])]
        );
        assert!(ground.due(start + Duration::from_millis(5000)).is_empty(), "handed out once");
    }

    /// A pickup's hold release reaches the picker's connection at the first step of the copy's clock
    /// that is one second on, and nobody else's (`ground-explorable.jsonl` seq 1084 -> 1097).
    #[test]
    fn a_copy_hands_an_owed_frame_to_its_body_when_its_clock_reaches_it() {
        use crate::districts::{PeerView, Pushed, RunningCopy, Standing};
        let view = |player_id: u32| PeerView {
            player_id,
            agent_id: player_id,
            name: format!("player {player_id}"),
            standing: Standing {
                position: (0.0, 0.0),
                plane: 0,
                direction: (1.0, 0.0),
            },
            equipped: [0u32; 9],
            displayed_rank: 0,
            map_id: 148,
            district: 1,
        };
        let start = Instant::now();
        let portals = crate::maps::Portals::empty();
        let mut copy = RunningCopy::new(148, 1);
        let (picker, mut picked) = tokio::sync::mpsc::unbounded_channel();
        let (other, mut watched) = tokio::sync::mpsc::unbounded_channel();
        copy.join(view(25), picker, start);
        copy.join(view(26), other, start);
        copy.owe(start + Duration::from_millis(1000), 25, vec![vec![0x9F, 0x00]]);

        copy.step(start + Duration::from_millis(500), &portals, None);
        while let Ok(pushed) = picked.try_recv() {
            assert!(matches!(pushed, Pushed::Tick(_)), "only the tick before it is due");
        }
        copy.step(start + Duration::from_millis(1005), &portals, None);
        let mut owed = Vec::new();
        while let Ok(pushed) = picked.try_recv() {
            if let Pushed::Frames(frames) = pushed {
                owed.push(frames);
            }
        }
        assert_eq!(owed, vec![vec![vec![0x9F, 0x00]]]);
        while let Ok(pushed) = watched.try_recv() {
            assert!(matches!(pushed, Pushed::Tick(_)), "the others are owed nothing");
        }
    }
}
