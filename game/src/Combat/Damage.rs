//! How much a player's swing takes off its target: the one place the number comes from.
//!
//! The arithmetic is Rurik's, ported line for line (`research/Rurik/toolkit/authsrv/combatmath.py`):
//! `attack_strength` (`:628-633`), `critical_rate` (`:636-648`), `swing_damage` (`:651-670`) and
//! `weapon_damage_range` (`:584-611`, with `word_fields` `:726-733` and the customisation word 585),
//! measured by Rurik on retail's isle (`docs/evidence/isle-of-the-nameless/rurik.md`, "Armour and
//! damage formula"; `docs/game-rules.md` E180):
//!
//! ```text
//! points = round(roll x mult x 2^((SL - AR) / 40))
//! SL     = 5 x rank up to T = (level + 4) / 2, then 5 x T + 2 x (rank - T)
//! a critical rolls the range's maximum against AR - 20
//! ```
//!
//! Every number is the world pack's `combat.json`; the target's armour is the map's `npc_combat.json`.
//!
//! **What this tree cannot know, so no number is made** ([`swing`] answers what is missing): the
//! character's attribute rank. This tree holds no attributes for a character - the load sends 42 zeros
//! (`game/src/Agents/Player.rs:197`) and nothing stores or changes a rank - so the strike level a swing
//! needs has no source, and a swing that lands sends no damage. The weapon's damage range is read from
//! its own modifier words; the armour from the map's file.

use super::rules::{DamageRules, WeaponKind};

/// One swing's damage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swing {
    /// Whole points of Health.
    pub points: u32,
    /// Whether it is a critical hit (`0x00A3` kind 17).
    pub critical: bool,
}

/// What a swing's number needs and this tree does not hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The rank of the weapon's attribute: the character has no attributes in this tree.
    AttributeRank,
    /// The weapon's damage range: its item carries no 584 or 634 word.
    DamageRange,
    /// The target's armour rating: the map's `npc_combat.json` states none for its definition.
    Armour,
}

impl Missing {
    /// The sentence a log says.
    pub fn says(self) -> &'static str {
        match self {
            Missing::AttributeRank => {
                "the character's weapon attribute rank: this tree holds no attributes for a character"
            }
            Missing::DamageRange => "the weapon's damage range: its item has no 584 or 634 word",
            Missing::Armour => "the target's armour: the map's npc_combat.json states none for it",
        }
    }
}

/// What a swing is asked with.
#[derive(Debug, Clone, PartialEq)]
pub struct SwingAsk {
    /// The attacker's level.
    pub level: u32,
    /// The weapon it holds.
    pub weapon: WeaponKind,
    /// The weapon item's modifier words.
    pub modifiers: Vec<u32>,
    /// The rank of the weapon's attribute, when this tree holds it.
    pub rank: Option<u32>,
    /// The target's armour rating, when the map states it.
    pub armour: Option<f64>,
}

/// `combatmath.py:581`, `DAMAGE_RANGE_REQUIRED`: the range on a weapon with a requirement.
const DAMAGE_RANGE_REQUIRED: u32 = 634;
/// `research/Rurik/toolkit/clientscan/itemmods.py:617`, `DAMAGE_RANGE`.
const DAMAGE_RANGE: u32 = 584;
/// `combatmath.py:625`, `CUSTOMISED`: the customisation word, its argument the percentage.
const CUSTOMISED: u32 = 585;

/// `(identifier, arg, arg2)` of one modifier word, or `None` for a word the client's walker skips
/// (`combatmath.py:726-733`, `word_fields`).
fn word_fields(word: u32) -> Option<(u32, u32, u32)> {
    if (word >> 30) & 3 == 3 || (word >> 18) & 1 == 1 {
        return None;
    }
    Some(((word >> 20) & 0x3FF, (word >> 8) & 0x3FF, word & 0xFF))
}

/// `(min, max)` Health points from an item's own 584 (or 634) word, scaled by its 585 percentage
/// (`combatmath.py:589-611`).
pub fn weapon_damage_range(modifiers: &[u32]) -> Option<(u32, u32)> {
    let mut range = None;
    let mut percent = None;
    for (identifier, arg, arg2) in modifiers.iter().filter_map(|word| word_fields(*word)) {
        if (identifier == DAMAGE_RANGE || identifier == DAMAGE_RANGE_REQUIRED) && range.is_none() {
            range = Some(if arg2 <= arg {
                (arg2, arg)
            } else {
                (arg, arg2)
            });
        } else if identifier == CUSTOMISED {
            percent = Some(arg);
        }
    }
    let (low, high) = range?;
    Some(match percent {
        Some(percent) if percent != 0 => (low * percent / 100, high * percent / 100),
        _ => (low, high),
    })
}

/// The strike level of a rank at a level (`combatmath.py:628-633`, `attack_strength`).
pub fn strike_level(rank: u32, level: u32, rules: &DamageRules) -> f64 {
    let threshold =
        (f64::from(level) + rules.threshold_level_offset) / rules.threshold_level_divisor;
    let rank = f64::from(rank);
    if rank <= threshold {
        rules.per_rank * rank
    } else {
        rules.per_rank * threshold + rules.per_rank_above_threshold * (rank - threshold)
    }
}

/// The chance of a critical at a rank: the measured table, the nearest end outside it, a straight line
/// between two measured ranks (`combatmath.py:636-648`).
pub fn critical_rate(rank: u32, rules: &DamageRules) -> f64 {
    let table = &rules.critical_rate_by_rank;
    let (first, last) = (table[0], table[table.len() - 1]);
    if rank <= first.0 {
        return first.1;
    }
    if rank >= last.0 {
        return last.1;
    }
    let low = table
        .iter()
        .rev()
        .find(|(at, _)| *at <= rank)
        .copied()
        .unwrap_or(first);
    let high = table
        .iter()
        .find(|(at, _)| *at >= rank)
        .copied()
        .unwrap_or(last);
    if low.0 == high.0 {
        return low.1;
    }
    low.1 + (high.1 - low.1) * f64::from(rank - low.0) / f64::from(high.0 - low.0)
}

/// One swing in Health points (`combatmath.py:651-670`, `swing_damage`): a critical takes the range's
/// maximum against the armour less the weapon's reduction; `mult` is 1.0 where the weapon states no
/// damage modifier.
#[allow(clippy::too_many_arguments)]
pub fn swing_points(
    range: (u32, u32),
    roll: f64,
    strike_level: f64,
    armour: f64,
    critical: bool,
    critical_armour_reduction: f64,
    mult: f64,
    rules: &DamageRules,
) -> u32 {
    let (roll, armour) = if critical {
        (f64::from(range.1), armour - critical_armour_reduction)
    } else {
        (roll, armour)
    };
    let points = (roll * mult * 2f64.powf((strike_level - armour) / rules.armour_divisor)).round();
    points.max(0.0) as u32
}

/// One swing, or what its number lacks. `draw` gives numbers in `[0, 1)`: the first decides the
/// critical by [`critical_rate`], the second the roll, a whole number inside the range as Rurik's
/// `random.randint` (`combatmath.py:664`).
pub fn swing(
    ask: &SwingAsk,
    rules: &DamageRules,
    draw: &mut dyn FnMut() -> f64,
) -> Result<Swing, Missing> {
    let rank = ask.rank.ok_or(Missing::AttributeRank)?;
    let range = weapon_damage_range(&ask.modifiers).ok_or(Missing::DamageRange)?;
    let armour = ask.armour.ok_or(Missing::Armour)?;
    let critical = draw() < critical_rate(rank, rules);
    let span = f64::from(range.1 - range.0 + 1);
    let roll = f64::from(range.0) + (draw() * span).floor().min(span - 1.0);
    Ok(Swing {
        points: swing_points(
            range,
            roll,
            strike_level(rank, ask.level, rules),
            armour,
            critical,
            ask.weapon.critical_armour_reduction,
            1.0,
            rules,
        ),
        critical,
    })
}

/// A number in `[0, 1)` from the operating system's entropy, for [`swing`].
pub fn draw() -> f64 {
    let mut bytes = [0u8; 8];
    if getrandom::getrandom(&mut bytes).is_err() {
        return 0.0;
    }
    (u64::from_le_bytes(bytes) >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> DamageRules {
        crate::combat::rules::CombatRules::from_json(include_str!(
            "../../../config/flavors/Vanilla/World/combat.json"
        ))
        .expect("combat.json reads")
        .damage
    }

    /// Rurik's own check against retail's isle bands (`research/Rurik/toolkit/authsrv/
    /// test_agentlife.py:405-427`): a 15-22 sword with its +20% customisation at rank 13 lands 19..27
    /// on 60 armour, 13..19 on 80, 9..14 on 100, and a critical on 60 is 39.
    #[test]
    fn the_formula_lands_on_rurik_s_measured_bands() {
        let rules = rules();
        let sword = (15, 22);
        let level = strike_level(13, 20, &rules);
        assert_eq!(level, 62.0, "T = (20 + 4) / 2 = 12: 5 x 12 + 2 x 1");
        for (armour, band) in [(60.0, (19, 27)), (80.0, (13, 19)), (100.0, (9, 14))] {
            let got: Vec<u32> = (sword.0 * 8..=sword.1 * 8)
                .map(|eighth| {
                    swing_points(
                        sword,
                        f64::from(eighth) / 8.0,
                        level,
                        armour,
                        false,
                        20.0,
                        1.2,
                        &rules,
                    )
                })
                .collect();
            assert_eq!(
                (*got.iter().min().unwrap(), *got.iter().max().unwrap()),
                band,
                "armour {armour}"
            );
        }
        assert_eq!(
            swing_points(sword, 0.0, level, 60.0, true, 20.0, 1.2, &rules),
            39
        );
    }

    /// `test_weapons.py:1093-1101`: a strike level handed in, and rank 12's own.
    #[test]
    fn a_strike_level_scales_a_flat_roll() {
        let rules = rules();
        assert_eq!(
            swing_points((5, 5), 5.0, 60.0, 60.0, false, 20.0, 1.0, &rules),
            5
        );
        assert_eq!(
            swing_points((5, 5), 5.0, 30.0, 60.0, false, 20.0, 1.0, &rules),
            3
        );
        assert_eq!(
            swing_points(
                (5, 5),
                5.0,
                strike_level(12, 20, &rules),
                60.0,
                false,
                20.0,
                1.0,
                &rules
            ),
            5
        );
    }

    /// The measured critical rates, and Rurik's line between them.
    #[test]
    fn the_critical_rate_is_the_measured_table() {
        let rules = rules();
        assert_eq!(critical_rate(4, &rules), 0.0625);
        assert_eq!(critical_rate(12, &rules), 0.2368);
        assert!((critical_rate(10, &rules) - (0.1569 + 0.1860) / 2.0).abs() < 1e-12);
        assert_eq!(critical_rate(16, &rules), 0.3429);
    }

    /// Rurik's hammer word `0xA4880503` is 584 with 5 and 3: `Blunt Dmg: 3-5` (`combatmath.py:563-567`);
    /// a 585 of 120 scales the range's ends (`:613-623`: "15-22 rolled 18..26").
    #[test]
    fn the_damage_range_is_the_item_s_own_word() {
        assert_eq!(weapon_damage_range(&[0xA488_0503]), Some((3, 5)));
        let customised = (585 << 20) | (120 << 8);
        assert_eq!(
            weapon_damage_range(&[(634 << 20) | (22 << 8) | 15, customised]),
            Some((18, 26))
        );
        assert_eq!(weapon_damage_range(&[0x2200_0000]), None);
    }

    /// The tree has no attribute rank, so no number: the swing says what is missing.
    #[test]
    fn a_swing_without_a_rank_has_no_number() {
        let rules = rules();
        let ask = SwingAsk {
            level: 20,
            weapon: crate::combat::rules::WeaponKind {
                item_type: 2,
                attack_seconds: 1.33,
                attribute: 18,
                critical_armour_reduction: 20.0,
            },
            modifiers: vec![0xA488_0503],
            rank: None,
            armour: Some(60.0),
        };
        assert_eq!(
            swing(&ask, &rules, &mut || 0.5),
            Err(Missing::AttributeRank)
        );
        let ranked = SwingAsk {
            rank: Some(12),
            ..ask
        };
        let hit = swing(&ranked, &rules, &mut || 0.99).expect("a number");
        assert!(!hit.critical && hit.points == 5, "{hit:?}");
    }
}
