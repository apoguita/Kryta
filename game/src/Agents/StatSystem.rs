//! A body's modifiers, and the maximums worked out from them: the reference's `StatSystem.cpp` and the
//! modifier store of its `Unit`.
//!
//! The reference keeps, for each value a body has (`UnitMods`, `Entities/Unit/Unit.h:150`), two flat
//! amounts - one added to the base, one to the total (`UnitModifierFlatType`, `Unit.h:128`) - and two
//! percentages - one on the base, one on the total (`UnitModifierPctType`, `Unit.h:135`). An effect
//! or an item adds its amount when it is applied and takes it away when it ends
//! (`Unit::HandleStatFlatModifier`, `Entities/Unit/Unit.cpp:11553`), and a maximum is worked out from
//! them in one order (`Player::UpdateMaxHealth`, `Entities/Unit/StatSystem.cpp:313`;
//! `Player::UpdateMaxPower`, `:326`):
//!
//! ```text
//! ((created + base amount) x base percentage + total amount) x total percentage
//! ```
//!
//! The game's own split is the same one. Morale is a percentage "of (20 + 60) based on the base energy
//! and the energy granted by Energy Storage ranks; all other sources do not get increased"
//! (`docs/evidence/mechanics-inventory/body-values.md`, entry 7): so morale is the base percentage,
//! an attribute's addition is the base amount, and equipment and skills are the total amount.
//!
//! The values here are the game's: Health and Energy, and the two pip scales of regeneration, which the
//! game sums in pips where the reference ticks each aura (`docs/decisions/0020-the-mechanics-model.md`,
//! departure 4). Which values a body has is machinery, so it is this enum and not a file
//! (`docs/port/31-mechanics-model.md`, "The structure").

/// The values a body's modifiers are kept for (`UnitMods`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitMod {
    /// Maximum Health (`UNIT_MOD_HEALTH`).
    Health,
    /// Maximum Energy (`UNIT_MOD_POWER_START + POWER_MANA`, the reference's spell resource).
    Energy,
    /// Health regeneration and degeneration, in pips: one signed scale.
    HealthRegeneration,
    /// Energy regeneration and degeneration, in pips: one signed scale.
    EnergyRegeneration,
}

impl UnitMod {
    /// Every value, in the order the store keeps them.
    pub const ALL: [UnitMod; 4] = [
        UnitMod::Health,
        UnitMod::Energy,
        UnitMod::HealthRegeneration,
        UnitMod::EnergyRegeneration,
    ];

    fn index(self) -> usize {
        self as usize
    }
}

/// Where a flat amount is added (`UnitModifierFlatType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlatModifier {
    /// Added to the created value, before the base percentage (`BASE_VALUE`).
    Base,
    /// Added after the base percentage (`TOTAL_VALUE`).
    Total,
}

/// Where a percentage applies (`UnitModifierPctType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PctModifier {
    /// On the created value and the base amount (`BASE_PCT`).
    Base,
    /// On everything (`TOTAL_PCT`).
    Total,
}

/// A body's modifiers: for each value, two amounts and two factors (`m_auraFlatModifiersGroup`,
/// `m_auraPctModifiersGroup`).
#[derive(Debug, Clone, PartialEq)]
pub struct Modifiers {
    flat: [[f64; 2]; 4],
    pct: [[f64; 2]; 4],
}

impl Default for Modifiers {
    /// No amounts and factors of one: a body as it was created.
    fn default() -> Self {
        Self {
            flat: [[0.0; 2]; 4],
            pct: [[1.0; 2]; 4],
        }
    }
}

impl Modifiers {
    /// Add an amount when its source is applied, take it away when the source ends
    /// (`Unit::HandleStatFlatModifier`, `Unit.cpp:11553`).
    pub fn handle_flat(&mut self, value: UnitMod, kind: FlatModifier, amount: f64, apply: bool) {
        self.flat[value.index()][kind as usize] += if apply { amount } else { -amount };
    }

    /// Apply a percentage when its source is applied, remove it when the source ends: each one
    /// multiplies the factor by `1 + percent / 100` and its removal divides it back out
    /// (`AddPct`, `src/common/Utilities/Util.h:58`, as `Unit::ApplyStatPctModifier` uses it,
    /// `Unit.cpp:11577`). A percentage of -100 cannot be removed, so it is refused.
    pub fn handle_pct(
        &mut self,
        value: UnitMod,
        kind: PctModifier,
        percent: f64,
        apply: bool,
    ) -> bool {
        let factor = 1.0 + percent / 100.0;
        if factor == 0.0 {
            return false;
        }
        let slot = &mut self.pct[value.index()][kind as usize];
        if apply {
            *slot *= factor;
        } else {
            *slot /= factor;
        }
        true
    }

    /// The flat amount of one kind (`GetFlatModifierValue`).
    pub fn flat(&self, value: UnitMod, kind: FlatModifier) -> f64 {
        self.flat[value.index()][kind as usize]
    }

    /// The factor of one kind (`GetPctModifierValue`).
    pub fn pct(&self, value: UnitMod, kind: PctModifier) -> f64 {
        self.pct[value.index()][kind as usize]
    }

    /// The value worked out from what the body was created with, in the reference's order
    /// (`Player::UpdateMaxHealth`, `StatSystem.cpp:313-323`). `morale` is a percentage on the base
    /// beside the base factor: it is one number on one scale, set rather than stacked
    /// (body-values entry 31), so it is applied as it stands and not multiplied in and out.
    pub fn total(&self, value: UnitMod, created: f64, morale: i32) -> f64 {
        let mut total = self.flat(value, FlatModifier::Base) + created;
        total *= self.pct(value, PctModifier::Base) * f64::from(100 + morale) / 100.0;
        total += self.flat(value, FlatModifier::Total);
        total * self.pct(value, PctModifier::Total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference's order: the base amount joins the created value before the base percentage, the
    /// total amount after it.
    #[test]
    fn a_maximum_is_worked_out_in_the_references_order() {
        let mut modifiers = Modifiers::default();
        assert_eq!(modifiers.total(UnitMod::Energy, 20.0, 0), 20.0);
        // Energy Storage 12: +36 to the base. A staff: +10. A 10% morale boost on the base.
        modifiers.handle_flat(UnitMod::Energy, FlatModifier::Base, 36.0, true);
        modifiers.handle_flat(UnitMod::Energy, FlatModifier::Total, 10.0, true);
        // (20 + 36) x 1.1 + 10: the wiki's rule that morale reaches base energy and Energy Storage only.
        assert!((modifiers.total(UnitMod::Energy, 20.0, 10) - 71.6).abs() < 1e-9);
        // A base percentage from an effect multiplies with morale.
        modifiers.handle_pct(UnitMod::Energy, PctModifier::Base, 50.0, true);
        assert!((modifiers.total(UnitMod::Energy, 20.0, 0) - 94.0).abs() < 1e-9);
    }

    /// What an applied source added, its end takes away, and the store is as it was.
    #[test]
    fn an_ended_source_takes_back_what_it_gave() {
        let mut modifiers = Modifiers::default();
        modifiers.handle_flat(UnitMod::HealthRegeneration, FlatModifier::Total, 4.0, true);
        modifiers.handle_pct(UnitMod::Health, PctModifier::Base, -15.0, true);
        modifiers.handle_flat(UnitMod::HealthRegeneration, FlatModifier::Total, 4.0, false);
        modifiers.handle_pct(UnitMod::Health, PctModifier::Base, -15.0, false);
        assert_eq!(
            modifiers.flat(UnitMod::HealthRegeneration, FlatModifier::Total),
            0.0
        );
        assert!((modifiers.pct(UnitMod::Health, PctModifier::Base) - 1.0).abs() < 1e-6);
        assert!(!modifiers.handle_pct(UnitMod::Health, PctModifier::Base, -100.0, true));
    }
}
