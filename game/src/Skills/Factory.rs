//! The skill factory: what can be worked out from a skill's record alone.
//!
//! A record describes a skill (`Record.rs`). This holds the arithmetic and the classification that
//! need nothing but the record - no body, no map, no client - so that whatever later carries a
//! skill out starts from the same answers (`docs/port/28-skill-system.md`).
//!
//! What is here:
//!
//! - the amounts of a skill at a rank - Rurik `toolkit/authsrv/skillread.py:43-117`
//!   (`skill_scale_value`, `skill_flat_constant`);
//! - the kind of cast a skill is, from its type - Rurik `toolkit/authsrv/authsrv.py:4562`,
//!   `:4645` (`ATTACK_TYPE_CODE`, `INSTANT_TYPE_CODES`).
//!
//! What is not here, and is not designed: health and energy, the skill bar, casting, combat,
//! interrupts, and anything a client is sent.

use crate::data_stores::skill_table::SkillRecord;

/// Which of a record's three amounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    /// The duration, bit 1 of `skill_arguments`.
    Duration,
    /// The scale, bit 2.
    Scale,
    /// The bonus scale, bit 4.
    BonusScale,
}

impl Amount {
    fn bit(self) -> u32 {
        match self {
            Amount::Duration => 1,
            Amount::Scale => 2,
            Amount::BonusScale => 4,
        }
    }

    fn ends(self, record: &SkillRecord) -> (u32, u32) {
        match self {
            Amount::Duration => (record.duration0, record.duration15),
            Amount::Scale => (record.scale0, record.scale15),
            Amount::BonusScale => (record.bonus_scale0, record.bonus_scale15),
        }
    }
}

/// A duration at or above this is a code, not seconds: `0x20000` marks a maintained enchantment
/// (Rurik `toolkit/authsrv/effects.py:153-167`).
pub const DURATION_IS_A_CODE: u32 = 0x10000;

/// The client's own interpolation between an amount's two ends:
/// `max(0, round(lo + (hi - lo) * rank / 15))`, rounded half up, with no upper limit on the rank
/// (Rurik `skillread.py:43-83`, "MEASURED, at 0x005A8920").
pub fn value_at_rank(low: u32, high: u32, rank: u32) -> u32 {
    let exact = f64::from(low) + (f64::from(high) - f64::from(low)) * f64::from(rank) / 15.0;
    let rounded = (exact + 0.5).floor();
    if rounded <= 0.0 { 0 } else { rounded as u32 }
}

/// One amount of a skill at a rank, or `None` where the record holds no amount there.
///
/// - The amount's bit is set: the two ends are a progression, read at the rank
///   (`skill_scale_value`).
/// - The bit is clear and the two ends are equal: a flat constant from the description, such as
///   the 25 of "move 25% faster" (`skill_flat_constant`).
/// - The bit is clear and the ends differ: no source says what such a pair means, and it is not
///   read.
/// - A duration that is a code is not seconds and is not read here.
pub fn amount(record: &SkillRecord, which: Amount, rank: u32) -> Option<u32> {
    let (low, high) = which.ends(record);
    if which == Amount::Duration && (low >= DURATION_IS_A_CODE || high >= DURATION_IS_A_CODE) {
        return None;
    }
    if record.skill_arguments & which.bit() != 0 {
        Some(value_at_rank(low, high, rank))
    } else if low == high {
        Some(low)
    } else {
        None
    }
}

/// The record's type column for an attack skill (Rurik `authsrv.py:4562`).
pub const ATTACK_TYPE: u32 = 14;

/// The types that are used at once, with no activation: stance, shout and the second "skill" type
/// (Rurik `authsrv.py:4645`, 133 of 133 recorded).
pub const INSTANT_TYPES: [u32; 3] = [3, 15, 16];

/// How a skill is cast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastKind {
    /// A stance, a shout or a type-16 skill: used at once.
    Instant,
    /// An attack skill: it lands with a weapon swing.
    Attack,
    /// Everything else: it has an activation, then it lands.
    Activated,
}

/// The kind of cast a record is.
pub fn cast_kind(record: &SkillRecord) -> CastKind {
    if record.skill_type == ATTACK_TYPE {
        CastKind::Attack
    } else if INSTANT_TYPES.contains(&record.skill_type) {
        CastKind::Instant
    } else {
        CastKind::Activated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_stores::skill_table::RECORD_SIZE;

    fn record(change: impl FnOnce(&mut SkillRecord)) -> SkillRecord {
        let mut record = SkillRecord::decode(&[0u8; RECORD_SIZE]);
        change(&mut record);
        record
    }

    #[test]
    fn an_amount_is_read_at_its_rank() {
        // Flare in the owner's client: 20 at rank 0, 65 at rank 15.
        assert_eq!(value_at_rank(20, 65, 0), 20);
        assert_eq!(value_at_rank(20, 65, 15), 65);
        assert_eq!(value_at_rank(20, 65, 12), 56);
        assert_eq!(value_at_rank(20, 65, 16), 68, "a rank above 15 extrapolates");
        assert_eq!(value_at_rank(10, 0, 30), 0, "the floor is zero");
        assert_eq!(value_at_rank(0, 1, 7), 0);
        assert_eq!(value_at_rank(0, 1, 8), 1);
    }

    #[test]
    fn an_amount_whose_bit_is_clear_is_a_constant_or_nothing() {
        let rush = record(|r| {
            r.scale0 = 25;
            r.scale15 = 25;
            r.bonus_scale0 = 10;
            r.bonus_scale15 = 18;
            r.duration0 = 0x20000;
            r.duration15 = 0x20000;
            r.skill_arguments = 1;
        });
        assert_eq!(amount(&rush, Amount::Scale, 9), Some(25));
        assert_eq!(amount(&rush, Amount::BonusScale, 9), None);
        assert_eq!(amount(&rush, Amount::Duration, 9), None, "a code is not seconds");
    }

    #[test]
    fn a_skills_type_says_how_it_is_cast() {
        assert_eq!(cast_kind(&record(|r| r.skill_type = 14)), CastKind::Attack);
        assert_eq!(cast_kind(&record(|r| r.skill_type = 3)), CastKind::Instant);
        assert_eq!(cast_kind(&record(|r| r.skill_type = 15)), CastKind::Instant);
        assert_eq!(cast_kind(&record(|r| r.skill_type = 5)), CastKind::Activated);
    }
}
