//! The client's own skill table: one fixed record for every skill, read out of the client's file.
//!
//! This is the reference's `Spell.dbc` pass (`src/server/game/DataStores/DBCStores.cpp`): the
//! client ships a table of what every skill is, and the server reads the same table rather than
//! typing it again. Guild Wars keeps the table inside `Gw.exe` as static data, so it is found in
//! the file and decoded here; nothing is launched and nothing is written to the client.
//!
//! Two sources, each for what it holds (`docs/port/28-skill-system.md`, "Layer 1"):
//!
//! - **Finding the table** is ported from Rurik `toolkit/clientscan/skilltable.py:82-169`
//!   (`pe_sections`, `probe_score`, `locate_table`). The table is located by its structure, never
//!   by an address, so a new client build needs no new number here.
//! - **The record's layout** is Py4GW Reforged Native `include/GW/context/skill.h:17-65` at
//!   `82e4746`, which names all 164 bytes. Rurik decodes a subset of the same offsets
//!   (`skilltable.py:190-324`) and agrees on every one it reads.
//!
//! A column neither source can explain keeps Py4GW's placeholder name (`h0004`, `h0032`, `h0037`,
//! `h0050`) and is carried as it is: a record decoded here encodes back to the same 164 bytes.

/// The size of one record: `RECORD_SIZE = 0xA4` (Rurik `skilltable.py:51`; Py4GW `skill.h:87`,
/// `static_assert(sizeof(Skill) == 0xA4)`).
pub const RECORD_SIZE: usize = 0xA4;

/// The value the six visual columns hold for "none" (Rurik `skilltable.py:52`; Py4GW
/// `skill.h:57`, "2077 == max == no animation").
pub const NO_VISUAL: u32 = 2077;

/// The flag bits of [`SkillRecord::special`] that the sources name (Rurik `skilltable.py:54-63`;
/// Py4GW `skill.h:75-84`).
pub mod flags {
    /// The overcast column is valid.
    pub const OVERCAST_VALID: u32 = 0x0000_0001;
    /// Used at touch range.
    pub const TOUCH_RANGE: u32 = 0x0000_0002;
    /// An elite skill.
    pub const ELITE: u32 = 0x0000_0004;
    /// Used at half the casting range.
    pub const HALF_RANGE: u32 = 0x0000_0008;
    /// Stacks with itself.
    pub const STACKING: u32 = 0x0001_0000;
    /// Does not stack with itself.
    pub const NON_STACKING: u32 = 0x0002_0000;
    /// Usable only outside player-versus-player.
    pub const PVE_ONLY: u32 = 0x0008_0000;
    /// The player-versus-player version of a skill.
    pub const PVP_ONLY: u32 = 0x0040_0000;
    /// Not a skill a player can use.
    pub const NOT_PLAYABLE: u32 = 0x0200_0000;
}

/// One skill, as the client's table states it. Field names are Py4GW's (`skill.h:17-65`); the
/// offset of each is in its comment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillRecord {
    /// `+0x00`: the skill's id, which is also its row.
    pub skill_id: u32,
    /// `+0x04`: not explained by any source.
    pub h0004: u32,
    /// `+0x08`: the campaign.
    pub campaign: u32,
    /// `+0x0C`: the type - stance, hex, spell, attack and so on, 1 to 29.
    pub skill_type: u32,
    /// `+0x10`: the flags word ([`flags`]).
    pub special: u32,
    /// `+0x14`: what the skill must follow: 1 a dual attack, 2 a lead, 4 an off-hand.
    pub combo_req: u32,
    /// `+0x18`: not decoded by any source.
    pub effect1: u32,
    /// `+0x1C`: not decoded by any source.
    pub condition: u32,
    /// `+0x20`: not decoded by any source.
    pub effect2: u32,
    /// `+0x24`: the weapon mask: axe 1, bow 2, daggers 8, hammer 0x10, scythe 0x20, spear 0x40,
    /// sword 0x80; 0 is none.
    pub weapon_req: u32,
    /// `+0x28`: the profession; 0 is common.
    pub profession: u8,
    /// `+0x29`: the attribute the skill scales on.
    pub attribute: u8,
    /// `+0x2A`: the title the skill scales on.
    pub title: u16,
    /// `+0x2C`: the linked skill id. In row 0 it holds the table's own row count.
    pub skill_id_pvp: u32,
    /// `+0x30`: what the skill counts as in a chain: 1 lead, 2 off-hand, 3 dual.
    pub combo: u8,
    /// `+0x31`: the target kind.
    pub target: u8,
    /// `+0x32`: not explained by any source.
    pub h0032: u8,
    /// `+0x33`: 1 for a skill a player can put on a bar.
    pub skill_equip_type: u8,
    /// `+0x34`: overcast, valid when [`flags::OVERCAST_VALID`] is set.
    pub overcast: u8,
    /// `+0x35`: the energy cost as the table codes it; [`SkillRecord::energy`] decodes it.
    pub energy_cost: u8,
    /// `+0x36`: the health sacrifice, percent.
    pub health_cost: u8,
    /// `+0x37`: not explained by any source.
    pub h0037: u8,
    /// `+0x38`: the adrenaline needed, in units; 25 is one strike.
    pub adrenaline: u32,
    /// `+0x3C`: the activation time, seconds.
    pub activation: f32,
    /// `+0x40`: the aftercast, seconds.
    pub aftercast: f32,
    /// `+0x44`: the duration at rank 0.
    pub duration0: u32,
    /// `+0x48`: the duration at rank 15.
    pub duration15: u32,
    /// `+0x4C`: the recharge, whole seconds.
    pub recharge: u32,
    /// `+0x50`: four words no source explains.
    pub h0050: [u16; 4],
    /// `+0x58`: which amounts the skill uses: 1 the duration, 2 the scale, 4 the bonus scale.
    pub skill_arguments: u32,
    /// `+0x5C`: the scale at rank 0.
    pub scale0: u32,
    /// `+0x60`: the scale at rank 15.
    pub scale15: u32,
    /// `+0x64`: the bonus scale at rank 0.
    pub bonus_scale0: u32,
    /// `+0x68`: the bonus scale at rank 15.
    pub bonus_scale15: u32,
    /// `+0x6C`: the radius of the skill's area; 0 is none.
    pub aoe_range: f32,
    /// `+0x70`: not explained by any source.
    pub const_effect: f32,
    /// `+0x74`: a visual id; Py4GW's `caster_overhead_animation_id`.
    pub caster_overhead_animation_id: u32,
    /// `+0x78`: the visual played on the caster (Rurik `skilltable.py:274-293`).
    pub caster_body_animation_id: u32,
    /// `+0x7C`: the visual played on the recipient (Rurik `skilltable.py:274-294`).
    pub target_body_animation_id: u32,
    /// `+0x80`: a visual id; Py4GW's `target_overhead_animation_id`.
    pub target_overhead_animation_id: u32,
    /// `+0x84`: the visual of a projectile's impact (Rurik `skilltable.py:311-319`).
    pub projectile_animation_1_id: u32,
    /// `+0x88`: the projectile the skill launches (Rurik `skilltable.py:302-320`).
    pub projectile_animation_2_id: u32,
    /// `+0x8C`: the icon's file id.
    pub icon_file_id: u32,
    /// `+0x90`: a second icon file id.
    pub icon_file_id_2: u32,
    /// `+0x94`: a third icon file id.
    pub icon_file_id_hi_res: u32,
    /// `+0x98`: the name's text id.
    pub name: u32,
    /// `+0x9C`: the concise description's text id.
    pub concise: u32,
    /// `+0xA0`: the description's text id.
    pub description: u32,
}

impl SkillRecord {
    /// Decodes one 164-byte record.
    pub fn decode(bytes: &[u8; RECORD_SIZE]) -> Self {
        let u8_at = |offset: usize| bytes[offset];
        let u16_at = |offset: usize| u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
        let u32_at = |offset: usize| {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        let f32_at = |offset: usize| f32::from_bits(u32_at(offset));
        Self {
            skill_id: u32_at(0x00),
            h0004: u32_at(0x04),
            campaign: u32_at(0x08),
            skill_type: u32_at(0x0C),
            special: u32_at(0x10),
            combo_req: u32_at(0x14),
            effect1: u32_at(0x18),
            condition: u32_at(0x1C),
            effect2: u32_at(0x20),
            weapon_req: u32_at(0x24),
            profession: u8_at(0x28),
            attribute: u8_at(0x29),
            title: u16_at(0x2A),
            skill_id_pvp: u32_at(0x2C),
            combo: u8_at(0x30),
            target: u8_at(0x31),
            h0032: u8_at(0x32),
            skill_equip_type: u8_at(0x33),
            overcast: u8_at(0x34),
            energy_cost: u8_at(0x35),
            health_cost: u8_at(0x36),
            h0037: u8_at(0x37),
            adrenaline: u32_at(0x38),
            activation: f32_at(0x3C),
            aftercast: f32_at(0x40),
            duration0: u32_at(0x44),
            duration15: u32_at(0x48),
            recharge: u32_at(0x4C),
            h0050: [u16_at(0x50), u16_at(0x52), u16_at(0x54), u16_at(0x56)],
            skill_arguments: u32_at(0x58),
            scale0: u32_at(0x5C),
            scale15: u32_at(0x60),
            bonus_scale0: u32_at(0x64),
            bonus_scale15: u32_at(0x68),
            aoe_range: f32_at(0x6C),
            const_effect: f32_at(0x70),
            caster_overhead_animation_id: u32_at(0x74),
            caster_body_animation_id: u32_at(0x78),
            target_body_animation_id: u32_at(0x7C),
            target_overhead_animation_id: u32_at(0x80),
            projectile_animation_1_id: u32_at(0x84),
            projectile_animation_2_id: u32_at(0x88),
            icon_file_id: u32_at(0x8C),
            icon_file_id_2: u32_at(0x90),
            icon_file_id_hi_res: u32_at(0x94),
            name: u32_at(0x98),
            concise: u32_at(0x9C),
            description: u32_at(0xA0),
        }
    }

    /// Encodes the record back into the 164 bytes it was decoded from.
    pub fn encode(&self) -> [u8; RECORD_SIZE] {
        let mut bytes = [0u8; RECORD_SIZE];
        let mut put = |offset: usize, value: &[u8]| {
            bytes[offset..offset + value.len()].copy_from_slice(value);
        };
        put(0x00, &self.skill_id.to_le_bytes());
        put(0x04, &self.h0004.to_le_bytes());
        put(0x08, &self.campaign.to_le_bytes());
        put(0x0C, &self.skill_type.to_le_bytes());
        put(0x10, &self.special.to_le_bytes());
        put(0x14, &self.combo_req.to_le_bytes());
        put(0x18, &self.effect1.to_le_bytes());
        put(0x1C, &self.condition.to_le_bytes());
        put(0x20, &self.effect2.to_le_bytes());
        put(0x24, &self.weapon_req.to_le_bytes());
        put(0x28, &[self.profession]);
        put(0x29, &[self.attribute]);
        put(0x2A, &self.title.to_le_bytes());
        put(0x2C, &self.skill_id_pvp.to_le_bytes());
        put(0x30, &[self.combo]);
        put(0x31, &[self.target]);
        put(0x32, &[self.h0032]);
        put(0x33, &[self.skill_equip_type]);
        put(0x34, &[self.overcast]);
        put(0x35, &[self.energy_cost]);
        put(0x36, &[self.health_cost]);
        put(0x37, &[self.h0037]);
        put(0x38, &self.adrenaline.to_le_bytes());
        put(0x3C, &self.activation.to_bits().to_le_bytes());
        put(0x40, &self.aftercast.to_bits().to_le_bytes());
        put(0x44, &self.duration0.to_le_bytes());
        put(0x48, &self.duration15.to_le_bytes());
        put(0x4C, &self.recharge.to_le_bytes());
        for (index, word) in self.h0050.iter().enumerate() {
            put(0x50 + index * 2, &word.to_le_bytes());
        }
        put(0x58, &self.skill_arguments.to_le_bytes());
        put(0x5C, &self.scale0.to_le_bytes());
        put(0x60, &self.scale15.to_le_bytes());
        put(0x64, &self.bonus_scale0.to_le_bytes());
        put(0x68, &self.bonus_scale15.to_le_bytes());
        put(0x6C, &self.aoe_range.to_bits().to_le_bytes());
        put(0x70, &self.const_effect.to_bits().to_le_bytes());
        put(0x74, &self.caster_overhead_animation_id.to_le_bytes());
        put(0x78, &self.caster_body_animation_id.to_le_bytes());
        put(0x7C, &self.target_body_animation_id.to_le_bytes());
        put(0x80, &self.target_overhead_animation_id.to_le_bytes());
        put(0x84, &self.projectile_animation_1_id.to_le_bytes());
        put(0x88, &self.projectile_animation_2_id.to_le_bytes());
        put(0x8C, &self.icon_file_id.to_le_bytes());
        put(0x90, &self.icon_file_id_2.to_le_bytes());
        put(0x94, &self.icon_file_id_hi_res.to_le_bytes());
        put(0x98, &self.name.to_le_bytes());
        put(0x9C, &self.concise.to_le_bytes());
        put(0xA0, &self.description.to_le_bytes());
        bytes
    }

    /// The energy cost in points: the table codes 15 as 11 and 25 as 12 (Rurik
    /// `skilltable.py:176-178`, `decode_energy`; Py4GW `skill.h:67-73`, `GetEnergyCost`).
    pub fn energy(&self) -> u8 {
        match self.energy_cost {
            11 => 15,
            12 => 25,
            cost => cost,
        }
    }
}

/// Why a file could not be read as a client holding a skill table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillTableError(pub String);

impl std::fmt::Display for SkillTableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SkillTableError {}

/// Where the table was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableLocation {
    /// The table's offset in the file.
    pub file_offset: usize,
    /// How many records it holds, as its own row 0 declares.
    pub record_count: usize,
    /// How strongly the candidate matched (Rurik's `probe_score`).
    pub score: u32,
}

/// The client's skill table.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillTable {
    /// Where it was found in the file.
    pub location: TableLocation,
    /// Every record, in row order: the record at index `n` is skill `n`.
    pub records: Vec<SkillRecord>,
}

impl SkillTable {
    /// Finds the skill table in a client executable's bytes and decodes every record.
    pub fn read(image: &[u8]) -> Result<Self, SkillTableError> {
        let location = locate_table(image)?;
        let records = (0..location.record_count)
            .map(|row| {
                let start = location.file_offset + row * RECORD_SIZE;
                let bytes: &[u8; RECORD_SIZE] = image[start..start + RECORD_SIZE]
                    .try_into()
                    .expect("the located table lies inside the image");
                SkillRecord::decode(bytes)
            })
            .collect();
        Ok(Self { location, records })
    }
}

fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// The raw pointer and raw size of each section of a PE file. Port of Rurik
/// `skilltable.py:82-101`, `pe_sections`.
fn pe_sections(data: &[u8]) -> Result<Vec<(usize, usize)>, SkillTableError> {
    let malformed = || SkillTableError("the file ends inside its PE headers".to_owned());
    if data.get(..2) != Some(b"MZ".as_slice()) {
        return Err(SkillTableError("not an MZ image".to_owned()));
    }
    let e_lfanew = u32_at(data, 0x3C).ok_or_else(malformed)? as usize;
    if data.get(e_lfanew..e_lfanew + 4) != Some(b"PE\0\0".as_slice()) {
        return Err(SkillTableError("no PE signature".to_owned()));
    }
    let coff = e_lfanew + 4;
    let section_count = u16_at(data, coff + 2).ok_or_else(malformed)? as usize;
    let optional_size = u16_at(data, coff + 16).ok_or_else(malformed)? as usize;
    let table = coff + 20 + optional_size;

    let mut sections = Vec::with_capacity(section_count);
    for index in 0..section_count {
        let header = table + index * 40;
        let raw_size = u32_at(data, header + 16).ok_or_else(malformed)? as usize;
        let raw_pointer = u32_at(data, header + 20).ok_or_else(malformed)? as usize;
        sections.push((raw_pointer, raw_size));
    }
    Ok(sections)
}

/// Scores one candidate offset as the start of the table, or refuses it. Port of Rurik
/// `skilltable.py:108-145`, `probe_score`: row 0 holds id 0 and the row count, row 1 holds id 1
/// and a description id one above its name id, and over the first 256 rows at least 32 look live
/// with their small codes in range. Any one of these could coincide; a false candidate would have
/// to satisfy all of them.
fn probe_score(data: &[u8], offset: usize, count: usize) -> Option<u32> {
    if offset + count * RECORD_SIZE > data.len() {
        return None;
    }
    if u32_at(data, offset)? != 0 {
        return None;
    }
    if u32_at(data, offset + 0x2C)? as usize != count {
        return None;
    }

    let row1 = offset + RECORD_SIZE;
    if u32_at(data, row1)? != 1 {
        return None;
    }
    let name1 = u32_at(data, row1 + 0x98)?;
    let description1 = u32_at(data, row1 + 0xA0)?;
    if name1 == 0 || description1 != name1.wrapping_add(1) {
        return None;
    }

    let mut score = 0;
    let mut live = 0;
    for row in 1..count.min(256) {
        let record = offset + row * RECORD_SIZE;
        let name_id = u32_at(data, record + 0x98)?;
        if name_id == 0 {
            continue;
        }
        if u32_at(data, record + 0xA0)? == name_id.wrapping_add(1) {
            score += 4;
            live += 1;
        }
        if u32_at(data, record + 0x08)? <= 4 {
            score += 1;
        }
        if u32_at(data, record + 0x0C)? <= 29 {
            score += 1;
        }
        if data[record + 0x28] <= 10 {
            score += 1;
        }
        if data[record + 0x33] <= 3 {
            score += 1;
        }
    }

    if live < 32 {
        return None;
    }
    Some(score)
}

/// Finds the best candidate for the table in any section, at 4-byte steps. Port of Rurik
/// `skilltable.py:148-169`, `locate_table`.
pub fn locate_table(data: &[u8]) -> Result<TableLocation, SkillTableError> {
    let mut best: Option<TableLocation> = None;
    for (raw_pointer, raw_size) in pe_sections(data)? {
        let start = raw_pointer;
        let end = (raw_pointer + raw_size).min(data.len());
        if end <= start + RECORD_SIZE * 2 {
            continue;
        }
        let mut offset = start;
        while offset + RECORD_SIZE * 2 <= end {
            let Some(count) = u32_at(data, offset + 0x2C) else {
                break;
            };
            let count = count as usize;
            if (512..=10000).contains(&count)
                && offset + count * RECORD_SIZE <= end
                && let Some(score) = probe_score(data, offset, count)
                && best.is_none_or(|found| score > found.score)
            {
                best = Some(TableLocation {
                    file_offset: offset,
                    record_count: count,
                    score,
                });
            }
            offset += 4;
        }
    }
    best.ok_or_else(|| {
        SkillTableError("the skill table was not found by its structure".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PE file of one section holding a table of `count` records at `table_offset`.
    fn image_with_table(count: u32, table_offset: usize) -> Vec<u8> {
        let section_start = 0x200;
        let section_size = table_offset - section_start + count as usize * RECORD_SIZE + 64;
        let mut image = vec![0u8; section_start + section_size];
        image[..2].copy_from_slice(b"MZ");
        image[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        image[0x40..0x44].copy_from_slice(b"PE\0\0");
        let coff = 0x44;
        image[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
        image[coff + 16..coff + 18].copy_from_slice(&0u16.to_le_bytes());
        let header = coff + 20;
        image[header + 16..header + 20].copy_from_slice(&(section_size as u32).to_le_bytes());
        image[header + 20..header + 24].copy_from_slice(&(section_start as u32).to_le_bytes());

        for row in 0..count {
            let record = SkillRecord {
                skill_id: row,
                skill_id_pvp: count,
                skill_type: 5,
                profession: (row % 11) as u8,
                skill_equip_type: 1,
                energy_cost: if row == 7 { 11 } else { 5 },
                activation: 1.0,
                aftercast: 0.75,
                recharge: row,
                h0050: [1, 2, 3, 4],
                caster_body_animation_id: NO_VISUAL,
                name: if row == 0 { 0 } else { 1000 + row * 2 },
                description: if row == 0 { 0 } else { 1001 + row * 2 },
                ..SkillRecord::decode(&[0u8; RECORD_SIZE])
            };
            let start = table_offset + row as usize * RECORD_SIZE;
            image[start..start + RECORD_SIZE].copy_from_slice(&record.encode());
        }
        image
    }

    #[test]
    fn the_table_is_found_by_its_structure_and_every_row_is_read() {
        let image = image_with_table(600, 0x300);
        let table = SkillTable::read(&image).expect("the table is found");
        assert_eq!(table.location.file_offset, 0x300);
        assert_eq!(table.location.record_count, 600);
        assert_eq!(table.records.len(), 600);
        assert_eq!(table.records[7].skill_id, 7);
        assert_eq!(table.records[7].energy(), 15);
        assert_eq!(table.records[599].recharge, 599);
        assert_eq!(table.records[3].h0050, [1, 2, 3, 4]);
    }

    #[test]
    fn a_record_encodes_back_to_the_bytes_it_was_decoded_from() {
        let mut bytes = [0u8; RECORD_SIZE];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = (index as u8).wrapping_mul(37).wrapping_add(11);
        }
        assert_eq!(SkillRecord::decode(&bytes).encode(), bytes);
    }

    #[test]
    fn a_file_without_the_table_is_refused() {
        let mut image = image_with_table(600, 0x300);
        let row1 = 0x300 + RECORD_SIZE;
        image[row1..row1 + 4].copy_from_slice(&9u32.to_le_bytes());
        assert!(SkillTable::read(&image).is_err());
        assert!(SkillTable::read(b"not a client").is_err());
    }

    /// The owner's client. Ignored unless `KRYTA_GW_EXE` names an unpatched `Gw.exe`:
    /// `$env:KRYTA_GW_EXE = 'F:\GW\GW1\Gw.exe'; cargo test -p game skill_table -- --ignored --nocapture`
    #[test]
    #[ignore = "needs KRYTA_GW_EXE to name an unpatched Gw.exe"]
    fn the_skill_table_of_a_real_client() {
        let exe = std::env::var("KRYTA_GW_EXE").expect("KRYTA_GW_EXE is not set");
        let image = std::fs::read(&exe).expect("the client file is read");
        let table = SkillTable::read(&image).expect("the table is found");
        let location = table.location;

        for (row, record) in table.records.iter().enumerate() {
            let start = location.file_offset + row * RECORD_SIZE;
            assert_eq!(record.encode().as_slice(), &image[start..start + RECORD_SIZE]);
        }
        let own_id = table
            .records
            .iter()
            .enumerate()
            .filter(|(row, record)| record.skill_id as usize == *row)
            .count();
        let named = table.records.iter().filter(|record| record.name != 0).count();
        let playable = table
            .records
            .iter()
            .filter(|record| record.skill_equip_type == 1)
            .count();
        println!(
            "{exe}: table at file offset {:#x}, {} records, score {}",
            location.file_offset, location.record_count, location.score
        );
        println!("rows holding their own id: {own_id}; rows with a name: {named}");
        println!("rows a player can put on a bar (equip type 1): {playable}");
        for id in [1usize, 2, 194, 281] {
            if let Some(record) = table.records.get(id) {
                println!("{id}: {record:?}");
            }
        }
    }
}
