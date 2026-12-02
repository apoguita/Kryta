# Brief: a census of what Guild Wars skills do (read fully first)

Context. Kryta (C:\Users\Apo\Documents\GitHub\Kryta) is a Rust private server for the Guild Wars 1
client. Before any game mechanic is built, its owner wants one shared model that every mechanic
plugs into. To design it we need to know EVERYTHING the game's skills do, including the rare
things only one skill does. There are 2,320 skills with a wiki page; you are given one block of 40.

This is a CENSUS. You read each skill and write down, in a fixed form, what it does. You design
nothing, you recommend nothing, and you do not judge whether a skill is good.

## Your input

One file, named in your task: `research/skill-census/blocks/block-NNN.md`. For each skill it holds
the client's record (type, target code, costs, timings, the three scaled amounts), HeroAI's record,
and from the skill's wiki page: type, target, range, the full and the concise description, the rows
of its number table, its `causes` / `removes` / `requires` / `prevents` / `special` / `aoe` lists,
its other form fields, and its sections (Notes, Hero Usage, anomalies, Trivia). Read ALL of it for
every skill: the Notes and anomaly lines often state a mechanic the description leaves out.

Use only that file. Do not use your own knowledge of the game to add anything the file does not
say. If the file does not say what a skill does (some monster skills have no description), say so.

## What to write for each skill

Break the skill into four lists of items. Each item is a TERM from the lists below plus a short
DETAIL in plain words quoting the numbers as the file gives them.

1. **actions** - what the skill makes happen.
2. **conditions** - what must be true for an action to happen or to happen more strongly
   ("if target is hexed", "if you are below 50% health", "for each adjacent foe").
3. **triggers** - what event starts an action when the skill is not simply "when it is used"
   ("whenever you are hit", "when this ends", "the next time target casts a spell", "every second").
4. **reads** - which values the skill's size or outcome depends on (attribute rank, target's maximum
   health, number of enchantments on you, energy lost, and so on).

Use these terms where one fits. Where none fits, COIN a new snake_case term, mark it `"new": true`,
and say in the detail exactly what it means. A new term is valuable: it is a mechanic the list
missed. Do not force a skill into a term that does not fit.

### Action terms

deal_damage, deal_armor_ignoring_damage, extra_weapon_damage, heal, health_gain, health_loss,
life_steal, sacrifice_health, health_regeneration, health_degeneration, change_max_health,
energy_gain, energy_loss, energy_steal, energy_regeneration, energy_degeneration,
change_max_energy, cause_overcast, adrenaline_gain, adrenaline_loss,
apply_condition, remove_condition, transfer_condition, spread_condition,
apply_hex, remove_hex, apply_enchantment, remove_enchantment, steal_enchantment,
apply_stance, apply_shout_effect, apply_chant_effect, apply_weapon_spell, apply_preparation,
apply_glyph, apply_form, apply_other_effect, end_effect, extend_effect, shorten_effect,
change_armor, armor_penetration, change_attribute, change_movement_speed, change_attack_speed,
change_activation_time, change_recharge, change_energy_cost, change_adrenaline_gain,
change_damage_dealt, change_damage_taken, change_healing_received, change_healing_done,
convert_damage_type, redirect_damage, reflect_damage, split_damage, prevent_damage,
block_chance, miss_chance, unblockable, critical_chance, guaranteed_critical,
interrupt, knock_down, disable_skill, recharge_skill, copy_skill, replace_skill,
prevent_action, immunity, resurrect, kill, exploit_corpse, create_minion, create_spirit,
create_ally, create_area_effect, create_trap, shadow_step, teleport, move_body,
make_attack, extra_attack, launch_projectile, change_target, taunt_or_aggro,
pet_action, hold_bundle, drop_bundle, transform_body, change_morale, grant_reward, no_effect_stated

### Condition terms

target_has_condition, target_has_hex, target_has_enchantment, target_has_effect,
target_lacks_effect, caster_has_condition, caster_has_hex, caster_has_enchantment,
caster_has_effect, caster_lacks_effect, health_above, health_below, energy_above, energy_below,
target_is_casting, target_is_attacking, target_is_moving, target_is_knocked_down,
target_creature_kind, weapon_equipped, chain_position, attack_hits, attack_is_blocked,
foes_in_range, allies_in_range, per_foe, per_ally, per_condition, per_hex, per_enchantment,
per_effect, corpse_available, spirit_in_range, holding_bundle, attribute_rank_threshold,
position_relative, time_elapsed, random_chance, compared_to_caster, in_pvp_or_pve, overcast_state

### Trigger terms

on_use, on_attack_hit, on_attack_made, on_being_hit, on_being_attacked, on_damage_taken,
on_damage_dealt, on_spell_cast, on_skill_use, on_effect_end, on_effect_removed, on_effect_applied,
on_death_self, on_death_ally, on_death_foe, on_kill, on_block, on_critical, on_knock_down,
on_interrupt, on_condition_applied, on_enchantment_applied, on_hex_applied, on_heal,
on_energy_change, periodic, on_enter_area, on_next_n (the next N times something happens),
while_active (holds for as long as the effect lasts), on_movement, on_resurrect

## Your output

1. Write a JSON file to the path named in your task (`research/skill-census/results/block-NNN.json`),
   one object:

```json
{ "block": 30,
  "skills": [
    { "id": 1479, "name": "Offering of Spirit",
      "actions":    [ { "term": "energy_gain", "new": false, "detail": "gain 8...17 Energy" },
                      { "term": "sacrifice_health", "new": false, "detail": "17% sacrifice, as a cost" } ],
      "conditions": [ { "term": "spirit_in_range", "new": false, "detail": "no sacrifice if any spirit is within earshot" } ],
      "triggers":   [ { "term": "on_use", "new": false, "detail": "" } ],
      "reads":      [ "Channeling Magic rank", "whether a spirit is within earshot" ],
      "unusual": null } ] }
```

   `unusual` is `null` for an ordinary skill. Where a skill does something no other skill you read
   does, or its Notes describe an anomaly, a bug or an exception to a general rule, put one or two
   plain sentences there, quoting the file.

2. Then return the structured summary your task asks for: every term you used with how many skills
   used it, every NEW term with its meaning and one example skill, and the unusual skills.

## Rules

- Every skill in the block gets an entry. Count them: the summary states how many you read.
- Facts only, from the block file. Quote numbers as written. Never fill a gap from memory.
- Do not design, group into a model, or recommend.
- Write only your results file. Do not edit any other file. Do not run any git command that changes
  anything. Do not spawn other agents. Do not contact the network.
- ASCII only in your file.
