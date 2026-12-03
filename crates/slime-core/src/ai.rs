use crate::levels::LevelAi;
use crate::simulation::SimState;
use crate::types::{Faction, GeneratorKind, LabWeapon, LAB_CHARGE_TIME};

impl SimState {
    pub fn describe_faction_ai(&self, fac: Faction) -> Option<&'static str> {
        let a = self.ais.iter().find(|a| a.faction == fac)?;
        let desc = match (fac, a.kind) {
            (Faction::Red, LevelAi::Rush) => "Boss Rush (75% Skip + 30s Surge)",
            (Faction::Black, LevelAi::Rush) => "Obsidian Boss Rush (30s Surge)",
            (_, LevelAi::Expand) => "Agile Swarm (Multi-Wave 90%)",
            (_, LevelAi::Balanced) => "Expand + 12s Regen Cycle",
            (_, LevelAi::Defensive) => "Fortress First (3x Margin)",
            (_, LevelAi::Tactical) => "Lab Master (Superweapons + Feed)",
            (_, LevelAi::Siege) => "Coordinated Siege (Rage Multi-Wave)",
            (_, LevelAi::Rush) => "Boss Rush (30s Surge)",
        };
        Some(desc)
    }


    pub(crate) fn step_ais(&mut self, dt: f32) {
        let num_ais = self.ais.len();
        let bonus_target = self.bonus_orb.as_ref().and_then(|o| {
            if self.generators.get(o.target_id).map_or(false, |g| g.faction == Faction::Neutral) {
                Some(o.target_id)
            } else {
                None
            }
        });

        for ai_idx in 0..num_ais {
            let fac = self.ais[ai_idx].faction;
            let kind = self.ais[ai_idx].kind;
            if self.ais[ai_idx].regen_timer > 0.0 {
                self.ais[ai_idx].regen_timer = (self.ais[ai_idx].regen_timer - dt).max(0.0);
            }
            if self.ais[ai_idx].boss_rush_cd > 0.0 {
                self.ais[ai_idx].boss_rush_cd = (self.ais[ai_idx].boss_rush_cd - dt).max(0.0);
            }
            self.ais[ai_idx].timer += dt;
            if self.ais[ai_idx].timer < self.ais[ai_idx].tick_dt {
                continue;
            }
            self.ais[ai_idx].timer = 0.0;

            let owned_count = self.generators.iter().filter(|g| g.faction == fac).count();
            if owned_count == 0 {
                continue;
            }
            let in_flight = self.packets.iter().filter(|p| p.faction == fac).count();

            // Track territorial growth for _-0d regenerate() stalls
            if owned_count != self.ais[ai_idx].prev_owned {
                self.ais[ai_idx].prev_owned = owned_count;
                self.ais[ai_idx].stall_ticks = 0;
            } else {
                self.ais[ai_idx].stall_ticks = self.ais[ai_idx].stall_ticks.saturating_add(1);
            }

            // Authentic _-8p slowdown once AI controls >= 3 nodes (keeps waves breathable & natural!)
            if owned_count >= 3 && kind != LevelAi::Rush {
                self.ais[ai_idx].timer = -(self.ais[ai_idx].tick_dt * 0.60);
            }

            // Authentic _-RH Boss AI (L45 Red / L75 Obsidian): 75% cautious pause per think cycle
            if kind == LevelAi::Rush {
                if self.next_rand() < 0.75 || in_flight >= 1 {
                    continue;
                }
            } else {
                let max_in_flight = match (kind, fac) {
                    (LevelAi::Siege, _) => 3,
                    (LevelAi::Expand, _) | (_, Faction::Orange) => 2,
                    (LevelAi::Defensive, _) => 1,
                    _ => 2,
                };
                if in_flight >= max_in_flight {
                    continue;
                }
                if kind == LevelAi::Balanced && self.ais[ai_idx].stall_ticks >= 5 && self.ais[ai_idx].regen_timer <= 0.0 {
                    // _-0d regenerate(): brief 12s save & upgrade phase before heavy push
                    self.ais[ai_idx].regen_timer = 12.0;
                    self.ais[ai_idx].stall_ticks = 0;
                }
                if kind == LevelAi::Balanced && self.next_rand() < 0.30 {
                    continue;
                }
            }

            // 1. Lab Superweapon Dispatch & Charging (_-SD, _-RH, _-34, _-0d)
            let ready_lab = self.generators.iter().find(|g| {
                g.faction == fac && g.kind == GeneratorKind::Lab && g.can_act() && g.lab_ready.is_some()
            });
            if let Some(lab) = ready_lab {
                let lab_id = lab.id;
                let w = lab.lab_ready.unwrap();
                if let Some(t) = self
                    .generators
                    .iter()
                    .filter(|t| {
                        t.faction != fac
                            && t.faction != Faction::Neutral
                            && t.kind != GeneratorKind::Boss
                            && !t.frozen
                    })
                    .max_by_key(|t| ((t.units as f32) * self.effective_stats(t).def) as i32)
                {
                    let tid = t.id;
                    self.apply_lab_weapon(lab_id, w, tid);
                    continue;
                }
            } else if matches!(kind, LevelAi::Rush | LevelAi::Tactical | LevelAi::Siege | LevelAi::Balanced) {
                let lab_thresh = if kind == LevelAi::Tactical { 2 } else { 10 };
                let chargeable = self.generators.iter().find(|g| {
                    g.faction == fac
                        && g.kind == GeneratorKind::Lab
                        && g.can_act()
                        && g.lab_charge.is_none()
                        && g.lab_ready.is_none()
                        && g.units >= LabWeapon::Freeze.cost() + lab_thresh
                });
                if let Some(lab) = chargeable {
                    let lid = lab.id;
                    let w = if lab.level >= 2 && lab.units >= LabWeapon::Capture.cost() + 4 {
                        LabWeapon::Capture
                    } else if lab.level >= 1 && lab.units >= LabWeapon::Infect.cost() + 4 {
                        LabWeapon::Infect
                    } else {
                        LabWeapon::Freeze
                    };
                    self.generators[lid].lab_charge = Some((w, 0.0, LAB_CHARGE_TIME));
                }
            }

            // 2. Strategic Morphing & Upgrades tuned per archetype + color
            let mut upgraded = false;
            if !self.upgrades_locked {
                let num_forts = self.generators.iter().filter(|g| g.faction == fac && g.kind == GeneratorKind::Fort).count();
                let num_labs = self.generators.iter().filter(|g| g.faction == fac && g.kind == GeneratorKind::Lab).count();
                let fort_target = if kind == LevelAi::Defensive || fac == Faction::Green { 3 } else { 1 };
                for idx in 0..self.generators.len() {
                    let rush_roll = self.next_rand();
                    let g = &self.generators[idx];
                    if g.faction != fac || !g.can_act() || g.kind == GeneratorKind::Boss {
                        continue;
                    }
                    if kind == LevelAi::Rush && rush_roll > 0.22 {
                        continue;
                    }
                    let cap = g.stats().cap;
                    if g.kind == GeneratorKind::House && g.units >= 7 {
                        let new_k = if kind == LevelAi::Defensive && num_forts < fort_target {
                            GeneratorKind::Fort
                        } else if kind == LevelAi::Tactical && num_labs == 0 && g.units >= 12 {
                            GeneratorKind::Lab
                        } else if fac == Faction::Green && num_forts < 2 && g.units >= 12 {
                            GeneratorKind::Fort
                        } else {
                            GeneratorKind::Barracks
                        };
                        let cost = if new_k == GeneratorKind::Barracks { 5 } else { 10 };
                        if g.units >= cost + 3 {
                            let gm = &mut self.generators[idx];
                            gm.units -= cost;
                            gm.kind = new_k;
                            gm.level = 0;
                            gm.morph_total = 0.8;
                            gm.morph_timer = 0.8;
                            upgraded = true;
                            break;
                        }
                    } else if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                        let want = match kind {
                            LevelAi::Tactical if g.kind == GeneratorKind::Lab => g.units >= cost + 2,
                            LevelAi::Defensive if g.kind == GeneratorKind::Fort => g.units >= cost + 4,
                            LevelAi::Rush => g.units >= cost + 5,
                            _ => g.units >= cost.max((cap as f32 * 0.82) as i32),
                        };
                        if want {
                            let gm = &mut self.generators[idx];
                            gm.units -= cost;
                            gm.level += 1;
                            gm.morph_total = 0.8;
                            gm.morph_timer = 0.8;
                            upgraded = true;
                            break;
                        }
                    }
                }
            }
            if upgraded {
                continue;
            }
            if kind == LevelAi::Balanced && self.ais[ai_idx].regen_timer > 0.0 {
                // While regenerating, hold non-full troops and charge stronger bases
                continue;
            }

            // 3. Support & Feeding (_-SD feeds Labs, _-Eq feeds depleted Forts, _-RH occasionally feeds low Lab)
            if kind == LevelAi::Tactical || (kind == LevelAi::Rush && self.next_rand() < 0.30) {
                let target_thresh = if kind == LevelAi::Rush { LabWeapon::Freeze.cost() } else { LabWeapon::Capture.cost() };
                if let Some(lab_dst) = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Lab && g.units < target_thresh && g.lab_ready.is_none())
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == fac && g.can_act() && g.kind == GeneratorKind::Barracks && g.id != lab_dst && g.units >= (g.stats().cap as f32 * 0.65) as i32)
                        .min_by_key(|g| self.path_distance(g.id, lab_dst) as i32)
                        .map(|g| g.id)
                    {
                        let ratio = if kind == LevelAi::Rush { 0.8 } else { 0.5 };
                        self.send_units(feeder, lab_dst, ratio);
                        continue;
                    }
                }
            }
            if kind == LevelAi::Defensive || fac == Faction::Green {
                if let Some(fort_dst) = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Fort && g.units < g.stats().cap / 2)
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == fac && g.can_act() && g.kind == GeneratorKind::Barracks && g.id != fort_dst && g.units >= (g.stats().cap as f32 * 0.72) as i32)
                        .min_by_key(|g| self.path_distance(g.id, fort_dst) as i32)
                        .map(|g| g.id)
                    {
                        self.send_units(feeder, fort_dst, 0.5);
                        continue;
                    }
                }
            }

            // 4. Multi-Wave vs Precision Strikes by Archetype & Color
            //    _-Ev (Expand) & _-34 (Siege) can dispatch from MULTIPLE full buildings in one cycle!
            let rush_surge = kind == LevelAi::Rush && self.ais[ai_idx].boss_rush_cd <= 0.0;
            let max_waves_this_tick: usize = match (kind, fac) {
                (LevelAi::Expand, _) => 2,
                (LevelAi::Siege, _) => 2,
                (LevelAi::Rush, _) => 1,
                (_, Faction::Orange) => 2,
                _ => 1,
            };

            let min_src = match kind {
                LevelAi::Rush => 12,
                LevelAi::Expand => 12,
                LevelAi::Defensive => 24,
                LevelAi::Tactical => 20,
                _ => 15,
            };

            // Collect eligible ready sources sorted fullest first
            let mut src_ids: Vec<usize> = self
                .generators
                .iter()
                .filter(|src| {
                    src.faction == fac
                        && src.can_act()
                        && src.units >= min_src
                        && !(kind == LevelAi::Rush && !matches!(src.kind, GeneratorKind::Barracks | GeneratorKind::House))
                })
                .map(|g| g.id)
                .collect();
            src_ids.sort_by(|&a, &b| self.generators[b].units.cmp(&self.generators[a].units));

            let mut waves_sent = 0usize;
            for src_id in src_ids {
                if waves_sent >= max_waves_this_tick {
                    break;
                }
                let src = &self.generators[src_id];
                let cap = src.stats().cap.max(1);
                // Check _-Ev 60% full requirement for secondary burst waves
                if waves_sent > 0 && src.units < ((cap as f32) * 0.60) as i32 {
                    continue;
                }

                // Evaluate enemy incoming threat to this node
                let under_threat = self.packets.iter().any(|p| p.dst_id == src_id && p.faction != fac);
                let send_ratio = match (kind, fac) {
                    (LevelAi::Expand, _) => {
                        if under_threat { 0.4 } else if owned_count >= 2 && src.units >= ((cap as f32) * 0.65) as i32 { 0.85 } else { 0.5 }
                    }
                    (LevelAi::Siege, _) => {
                        if under_threat { 0.5 } else if owned_count >= 2 && src.units >= ((cap as f32) * 0.70) as i32 { 0.9 } else { 0.5 }
                    }
                    (LevelAi::Rush, _) => {
                        if rush_surge && src.units >= ((cap as f32) * 0.75) as i32 { 0.85 } else { 0.5 }
                    }
                    (_, Faction::Black) => if owned_count >= 4 && src.units >= cap - 3 { 0.8 } else { 0.5 },
                    _ => 0.5,
                };
                let send_n = ((src.units as f32) * send_ratio).round() as i32;

                let mut best_dst: Option<(usize, f32)> = None;
                for dst in &self.generators {
                    if dst.id == src_id || dst.faction == fac {
                        continue;
                    }
                    let dist = self.path_distance(src_id, dst.id).max(30.0);
                    if dist > 1.0e7 {
                        continue;
                    }
                    // Use live effective_stats(dst).def so Defense power-ups work accurately against AIs too!
                    let dst_def = self.effective_stats(dst).def;
                    let def_cost = ((dst.units as f32) * dst_def).ceil() as i32;

                    let margin = match kind {
                        LevelAi::Expand | LevelAi::Balanced => 3,
                        LevelAi::Defensive => 6,
                        _ => 4,
                    };
                    let strong_enough = send_n > def_cost + margin;
                    let can_chip_boss = dst.kind == GeneratorKind::Boss
                        && kind == LevelAi::Siege
                        && src.units >= ((cap as f32) * 0.72) as i32;
                    if !strong_enough && !can_chip_boss {
                        continue;
                    }

                    let mut priority = 1000.0 / dist;
                    // Neutral expansion bias (highest early game + Amber swarm + Bonus Orb contest!)
                    if dst.faction == Faction::Neutral {
                        let expand_boost = if owned_count < 3 { 2.2 } else { 1.45 };
                        priority *= match (kind, fac) {
                            (LevelAi::Expand, _) | (_, Faction::Orange) => expand_boost * 1.25,
                            (LevelAi::Balanced, _) => expand_boost * 1.15,
                            _ => expand_boost,
                        };
                        if bonus_target == Some(dst.id) {
                            priority *= 1.85; // Race to capture Neutral holding the Power-Up orb!
                        }
                    } else {
                        if fac == Faction::Red && owned_count >= 3 {
                            priority *= 1.12;
                        }
                        if kind == LevelAi::Defensive {
                            priority *= 0.45;
                        }
                    }
                    if best_dst.map_or(true, |b| priority > b.1) {
                        best_dst = Some((dst.id, priority));
                    }
                }

                if let Some((dst_id, _)) = best_dst {
                    if self.send_units(src_id, dst_id, send_ratio) {
                        if rush_surge {
                            self.ais[ai_idx].boss_rush_cd = 30.0;
                        }
                        waves_sent += 1;
                    }
                }
            }
        }
    }

}
