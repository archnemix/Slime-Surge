use crate::levels::LevelAi;
use crate::simulation::SimState;
use crate::types::{Faction, GeneratorKind, LabWeapon, LAB_CHARGE_TIME};

impl SimState {
    pub fn describe_faction_ai(&self, fac: Faction) -> Option<&'static str> {
        let a = self.ais.iter().find(|a| a.faction == fac)?;
        let desc = match (fac, a.kind) {
            (Faction::Red, LevelAi::Rush) => "Horns Boss · 30s Lab Surge",
            (Faction::Black, LevelAi::Rush) => "Horns Boss · Obsidian Surge",
            (Faction::Orange, LevelAi::Balanced) => "Napoleon · Amber Swarm & Regen",
            (Faction::Black, LevelAi::Balanced) => "Napoleon · Heavy Juggernaut",
            (Faction::Green, LevelAi::Defensive) => "Helmet · Fortress & Rival Lock",
            (Faction::Red, LevelAi::Expand) => "Crown · Red Fast Expander",
            (_, LevelAi::Expand) => "Crown · Agile Multi-Wave",
            (_, LevelAi::Balanced) => "Napoleon · Expand + 12s Regen",
            (_, LevelAi::Defensive) => "Helmet · Fort Guard + Retaliate",
            (_, LevelAi::Tactical) => "Wizard · Lab Master + Feed",
            (_, LevelAi::Siege) => "Pirate · Coordinated Rage Siege",
            (_, LevelAi::Rush) => "Horns · Boss Rush",
        };
        Some(desc)
    }

    pub fn describe_faction_target(&self, fac: Faction) -> Option<Faction> {
        self.ais.iter().find(|a| a.faction == fac)?.locked_rival
    }

    /// Exact AS3 `_-Dj` + `_-MF`: simulates incoming waves to predict who owns `dst_id` and
    /// how many jellies are required to capture it (returns `0` cost if already predicted owned!).
    fn predict_building_outcome(&self, dst_id: usize, ai_fac: Faction) -> (Faction, i32, i32) {
        let dst = &self.generators[dst_id];
        let eff = self.effective_stats(dst);
        let mut owner = dst.faction;
        let mut units = dst.units as f32;
        if owner != Faction::Neutral && !dst.frozen {
            units += eff.prod * 1.4;
        }
        let mut incoming: Vec<(f32, Faction, i32)> = self
            .packets
            .iter()
            .filter(|p| p.dst_id == dst_id && p.units > 0)
            .map(|p| ((dst.x - p.x).hypot(dst.y - p.y) / p.speed.max(15.0), p.faction, p.units))
            .collect();
        incoming.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        for (_, pfac, punits) in incoming {
            if pfac == owner {
                units = (units + punits as f32).min(999.0);
            } else {
                let eff_atk = (punits as f32) / eff.def.max(0.5);
                if eff_atk > units {
                    units = ((punits as f32) - (units * eff.def).ceil()).max(1.0);
                    owner = pfac;
                } else {
                    units = (units - eff_atk).max(0.0);
                }
            }
        }
        let needed_to_take = if owner == ai_fac {
            0
        } else {
            ((units.max(1.0)) * eff.def).ceil() as i32
        };
        (owner, units.round() as i32, needed_to_take)
    }

    /// Exact AS3 `_-8p._-AX` target score (lower = higher priority) combined with
    /// each AI archetype (`_-Ev`, `_-0d`, `_-SD`, `_-Eq`, `_-34`, `_-RH`) and Color strategy!
    #[allow(clippy::too_many_arguments)]
    fn score_target_ax(
        &self,
        src_id: usize,
        dst_id: usize,
        ai_fac: Faction,
        ai_kind: LevelAi,
        owned_count: usize,
        locked_rival: Option<Faction>,
        bonus_target: Option<usize>,
    ) -> Option<(i32, f32)> {
        if src_id == dst_id {
            return None;
        }
        let dst = &self.generators[dst_id];
        if dst.faction == ai_fac {
            return None;
        }
        let dist = self.path_distance(src_id, dst_id);
        if dist >= 1.0e7 {
            return None;
        }
        let (pred_owner, _pred_units, needed_cost) = self.predict_building_outcome(dst_id, ai_fac);
        if pred_owner == ai_fac || needed_cost == 0 {
            return None; // Already being captured by an allied wave in flight!
        }

        let dst_stats = self.effective_stats(dst);
        let in_flight_to_dst = self
            .packets
            .iter()
            .filter(|p| p.dst_id == dst_id && p.faction == ai_fac)
            .count() as f32;

        // Exact AS3 _-AX base formula: _-MF(b) + dist/50 + in_flight*5 - 10 - prod*3
        let mut score = (needed_cost as f32)
            + (dist / 50.0)
            + (in_flight_to_dst * 5.0)
            - 10.0
            - (dst_stats.prod * 3.0);

        // Archetype & Color Strategic Preferences:
        if dst.faction == Faction::Neutral {
            // _-Ev / _-3H neutral building priority: Barracks > Lab > Fort > Pod
            let kind_bonus = match dst.kind {
                GeneratorKind::Barracks => -12.0,
                GeneratorKind::Lab => -9.0,
                GeneratorKind::Fort => -4.0,
                GeneratorKind::House => -2.0,
                GeneratorKind::Boss => 0.0,
            };
            score += kind_bonus;
            if owned_count < 3 {
                score -= 10.0;
            }
            if bonus_target == Some(dst_id) {
                score -= match ai_fac {
                    Faction::Orange => 24.0,
                    _ => 15.0,
                };
            }
            // Color neutral appetite: Amber swarms neutrals fastest, Red early, Obsidian targets high-tier pods/labs
            score += match ai_fac {
                Faction::Orange => -10.0,
                Faction::Black => if dst.kind == GeneratorKind::Barracks || dst.kind == GeneratorKind::Lab { -6.0 } else { 2.0 },
                Faction::Green => -4.0,
                Faction::Red => -5.0,
                _ => 0.0,
            };
        } else {
            // Rival targeting rules (Color & Hat specialization!)
            if Some(dst.faction) == locked_rival {
                // _-Eq (`_-4h` / `_-Fm`): lock onto rival color, prioritizing its Barracks!
                score -= if ai_kind == LevelAi::Defensive || ai_fac == Faction::Green {
                    if dst.kind == GeneratorKind::Barracks { 24.0 } else { 14.0 }
                } else {
                    10.0
                };
            }
            match (ai_fac, ai_kind) {
                // Red Aggressor hunts Player Blue & high-output Spawners/Labs relentlessly
                (Faction::Red, _) => {
                    if dst.faction == Faction::Blue {
                        score -= 7.0;
                    }
                    if matches!(dst.kind, GeneratorKind::Barracks | GeneratorKind::Lab) {
                        score -= 5.0;
                    }
                }
                // Green Fortress plays defensive unless provoked (`locked_rival`), preferring weak edges
                (Faction::Green, _) => {
                    if Some(dst.faction) != locked_rival {
                        score += 7.0;
                    }
                }
                // Amber Swarm pokes undefended flanks & weak Spawners/Pods
                (Faction::Orange, _) => {
                    if dst.kind == GeneratorKind::Fort {
                        score += 8.0;
                    } else {
                        score -= 4.0;
                    }
                }
                // Obsidian Juggernaut seeks Labs, strongholds & high-value targets
                (Faction::Black, _) => {
                    if matches!(dst.kind, GeneratorKind::Lab | GeneratorKind::Barracks | GeneratorKind::Boss) {
                        score -= 6.0;
                    }
                }
                _ => {}
            }
            if ai_kind == LevelAi::Tactical && dst.kind == GeneratorKind::Lab {
                score -= 9.0;
            }
            if ai_kind == LevelAi::Siege && dst.kind == GeneratorKind::Barracks {
                score -= 6.0;
            }
        }

        Some((needed_cost, score))
    }

    pub(crate) fn step_ais(&mut self, dt: f32) {
        let num_ais = self.ais.len();
        let bonus_target = self.bonus_orb.as_ref().and_then(|o| {
            if self
                .generators
                .get(o.target_id)
                .is_some_and(|g| g.faction == Faction::Neutral)
            {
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

            // Refresh locked rival if missing or eliminated (`_-Eq._-5A`: strongest rival alive!)
            let current_lock_alive = self.ais[ai_idx]
                .locked_rival
                .is_some_and(|lf| self.generators.iter().any(|g| g.faction == lf));
            if !current_lock_alive {
                let mut best_rival: Option<(Faction, i32)> = None;
                for f in [
                    Faction::Blue,
                    Faction::Red,
                    Faction::Green,
                    Faction::Orange,
                    Faction::Black,
                ] {
                    if f == fac {
                        continue;
                    }
                    let sum: i32 = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == f)
                        .map(|g| g.units)
                        .sum();
                    if sum > 0 && best_rival.map_or(true, |b| sum > b.1) {
                        best_rival = Some((f, sum));
                    }
                }
                self.ais[ai_idx].locked_rival = best_rival.map(|r| r.0);
            }
            let locked_rival = self.ais[ai_idx].locked_rival;

            let in_flight = self.packets.iter().filter(|p| p.faction == fac).count();

            // Track territorial growth for _-0d regenerate() stalls
            if owned_count != self.ais[ai_idx].prev_owned {
                self.ais[ai_idx].prev_owned = owned_count;
                self.ais[ai_idx].stall_ticks = 0;
            } else {
                self.ais[ai_idx].stall_ticks = self.ais[ai_idx].stall_ticks.saturating_add(1);
            }

            // Authentic _-8p slowdown once AI controls >= 3 nodes
            if owned_count >= 3 && kind != LevelAi::Rush {
                self.ais[ai_idx].timer = -(self.ais[ai_idx].tick_dt * 0.58);
            }

            // Authentic _-RH Boss AI (L45 Red / L75 Obsidian): 75% cautious pause per think cycle
            if kind == LevelAi::Rush {
                if self.next_rand() < 0.75 || in_flight >= 1 {
                    continue;
                }
            } else {
                let max_in_flight = match (kind, fac) {
                    (LevelAi::Siege, _) => 4,
                    (LevelAi::Expand, _) | (_, Faction::Orange) => 3,
                    (LevelAi::Defensive, _) => 2,
                    _ => 2,
                };
                if in_flight >= max_in_flight {
                    continue;
                }
                if kind == LevelAi::Balanced
                    && self.ais[ai_idx].stall_ticks >= 5
                    && self.ais[ai_idx].regen_timer <= 0.0
                {
                    // _-0d regenerate(): 12s save & upgrade phase before coordinated strike
                    self.ais[ai_idx].regen_timer = 12.0;
                    self.ais[ai_idx].stall_ticks = 0;
                }
                if kind == LevelAi::Balanced && self.next_rand() < 0.25 {
                    continue;
                }
            }

            // 1. Lab Superweapon Dispatch & Charging (_-SD, _-RH, _-34, _-0d)
            let ready_lab = self.generators.iter().find(|g| {
                g.faction == fac
                    && g.kind == GeneratorKind::Lab
                    && g.can_act()
                    && g.lab_ready.is_some()
            });
            if let Some(lab) = ready_lab {
                let lab_id = lab.id;
                let w = lab.lab_ready.unwrap();
                let target_id = match w {
                    LabWeapon::Freeze => self
                        .generators
                        .iter()
                        .filter(|t| {
                            t.faction != fac
                                && t.faction != Faction::Neutral
                                && t.kind != GeneratorKind::Boss
                                && !t.frozen
                        })
                        .max_by_key(|t| {
                            let fort_bonus = if t.kind == GeneratorKind::Fort { 120 } else { 0 };
                            let lock_bonus = if Some(t.faction) == locked_rival { 40 } else { 0 };
                            fort_bonus + lock_bonus + t.units
                        })
                        .map(|t| t.id),
                    LabWeapon::Infect => self
                        .generators
                        .iter()
                        .filter(|t| {
                            t.faction != fac
                                && t.faction != Faction::Neutral
                                && t.kind != GeneratorKind::Boss
                                && !t.frozen
                                && !t.infected
                        })
                        .max_by_key(|t| t.units + if t.kind == GeneratorKind::Barracks { 30 } else { 0 })
                        .map(|t| t.id),
                    LabWeapon::Capture => self
                        .generators
                        .iter()
                        .filter(|t| {
                            t.faction != fac
                                && t.faction != Faction::Neutral
                                && t.kind != GeneratorKind::Boss
                                && !t.frozen
                        })
                        .max_by_key(|t| {
                            ((t.units as f32) * self.effective_stats(t).def) as i32
                                + if t.kind == GeneratorKind::Fort { 80 } else { 0 }
                                + if Some(t.faction) == locked_rival { 35 } else { 0 }
                        })
                        .map(|t| t.id),
                };
                if let Some(tid) = target_id {
                    self.apply_lab_weapon(lab_id, w, tid);
                    continue;
                }
            } else if matches!(
                kind,
                LevelAi::Rush | LevelAi::Tactical | LevelAi::Siege | LevelAi::Balanced
            ) {
                let lab_thresh = if kind == LevelAi::Tactical { 2 } else { 10 };
                let total_fac_units: i32 = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac)
                    .map(|g| g.units)
                    .sum();
                let allow_lab_charge = kind != LevelAi::Tactical || total_fac_units >= 52;
                let chargeable = if allow_lab_charge {
                    self.generators.iter().find(|g| {
                        g.faction == fac
                            && g.kind == GeneratorKind::Lab
                            && g.can_act()
                            && g.lab_charge.is_none()
                            && g.lab_ready.is_none()
                            && g.units >= LabWeapon::Freeze.cost() + lab_thresh
                    })
                } else {
                    None
                };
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

            // 2. Strategic Defense Rescue (`_-Eq` Defensive & `_-34` Siege; Green saves threatened strongholds once established)
            let mut defended = false;
            if matches!(kind, LevelAi::Defensive | LevelAi::Siege)
                || (fac == Faction::Green && owned_count >= 4)
            {
                let mut threatened: Option<(usize, i32)> = None;
                for g in &self.generators {
                    if g.faction != fac || g.kind == GeneratorKind::Boss {
                        continue;
                    }
                    let has_enemy_incoming = self
                        .packets
                        .iter()
                        .any(|p| p.dst_id == g.id && p.faction != fac);
                    if !has_enemy_incoming {
                        continue;
                    }
                    let (pred_owner, _pred_u, _) = self.predict_building_outcome(g.id, fac);
                    if pred_owner != fac {
                        threatened = Some((g.id, g.units));
                        break;
                    }
                }
                if let Some((th_id, th_units)) = threatened {
                    if let Some(rescuer_id) = self
                        .generators
                        .iter()
                        .filter(|s| {
                            s.faction == fac
                                && s.id != th_id
                                && s.can_act()
                                && s.kind != GeneratorKind::Fort
                                && s.units > th_units.max(8)
                                && self.can_reach(s.id, th_id)
                        })
                        .min_by_key(|s| self.path_distance(s.id, th_id) as i32)
                        .map(|s| s.id)
                    {
                        if self.send_units(rescuer_id, th_id, 0.8) {
                            defended = true;
                        }
                    }
                }
            }
            if defended {
                continue;
            }

            // 3. Strategic Morphing & Upgrades tuned per archetype + color
            let mut upgraded = false;
            if !self.upgrades_locked {
                let num_forts = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Fort)
                    .count();
                let num_labs = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Lab)
                    .count();
                let fort_target = if kind == LevelAi::Defensive || fac == Faction::Green {
                    3
                } else {
                    1
                };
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
                        } else if kind == LevelAi::Tactical && num_labs == 0 && owned_count >= 3 {
                            GeneratorKind::Lab
                        } else if fac == Faction::Green && num_forts < 2 && g.units >= 12 {
                            GeneratorKind::Fort
                        } else {
                            GeneratorKind::Barracks
                        };
                        let cost = if new_k == GeneratorKind::Barracks {
                            5
                        } else {
                            10
                        };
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
                            LevelAi::Expand => g.units >= cost.max((cap as f32 * 0.55) as i32),
                            LevelAi::Tactical if g.kind == GeneratorKind::Lab => {
                                g.units >= cost + 2
                            }
                            LevelAi::Defensive if g.kind == GeneratorKind::Fort => {
                                g.units >= cost + 4
                            }
                            LevelAi::Balanced if self.ais[ai_idx].regen_timer > 0.0 => {
                                g.units >= cost.max((cap as f32 * 0.88) as i32)
                            }
                            LevelAi::Rush => g.units >= cost + 5,
                            _ => g.units >= cost.max((cap as f32 * 0.78) as i32),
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
                continue;
            }

            // 4. Support & Feeding (_-SD feeds Labs, _-Eq feeds depleted Forts, _-RH feeds low Lab)
            if kind == LevelAi::Tactical || (kind == LevelAi::Rush && self.next_rand() < 0.30) {
                let target_thresh = if kind == LevelAi::Rush {
                    LabWeapon::Freeze.cost()
                } else {
                    LabWeapon::Capture.cost()
                };
                if let Some(lab_dst) = self
                    .generators
                    .iter()
                    .filter(|g| {
                        g.faction == fac
                            && g.kind == GeneratorKind::Lab
                            && g.units < target_thresh
                            && g.lab_ready.is_none()
                    })
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| {
                            g.faction == fac
                                && g.can_act()
                                && g.kind == GeneratorKind::Barracks
                                && g.id != lab_dst
                                && g.units >= (g.stats().cap as f32 * 0.60) as i32
                                && self.can_reach(g.id, lab_dst)
                        })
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
                    .filter(|g| {
                        g.faction == fac
                            && g.kind == GeneratorKind::Fort
                            && g.units < g.stats().cap / 2
                    })
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| {
                            g.faction == fac
                                && g.can_act()
                                && g.kind == GeneratorKind::Barracks
                                && g.id != fort_dst
                                && g.units >= (g.stats().cap as f32 * 0.68) as i32
                                && self.can_reach(g.id, fort_dst)
                        })
                        .min_by_key(|g| self.path_distance(g.id, fort_dst) as i32)
                        .map(|g| g.id)
                    {
                        self.send_units(feeder, fort_dst, 0.5);
                        continue;
                    }
                }
            }

            // 5. Offensive Strikes & Coordinated Rage (`_-Ev` 90%, `_-34` Rage Multi-Wave, `_-AX` scoring)
            let rush_surge = kind == LevelAi::Rush && self.ais[ai_idx].boss_rush_cd <= 0.0;
            let max_waves_this_tick: usize = match (kind, fac) {
                (LevelAi::Siege, _) => 3,
                (LevelAi::Expand, _) | (_, Faction::Orange) => 2,
                (LevelAi::Rush, _) => 1,
                _ => 1,
            };

            let min_src = match kind {
                LevelAi::Rush => 12,
                LevelAi::Expand => 10,
                LevelAi::Defensive => 20,
                LevelAi::Tactical => 18,
                _ => 14,
            };

            let mut src_ids: Vec<usize> = self
                .generators
                .iter()
                .filter(|src| {
                    src.faction == fac
                        && src.can_act()
                        && src.units >= min_src
                        && !(kind == LevelAi::Rush
                            && !matches!(src.kind, GeneratorKind::Barracks | GeneratorKind::House))
                })
                .map(|g| g.id)
                .collect();
            src_ids.sort_by(|&a, &b| self.generators[b].units.cmp(&self.generators[a].units));

            let mut waves_sent = 0usize;
            // `_-34` Coordinated Siege focus: pick one primary target so waves converge together!
            let mut siege_shared_target: Option<usize> = None;

            for src_id in src_ids {
                if waves_sent >= max_waves_this_tick {
                    break;
                }
                let src = &self.generators[src_id];
                let cap = src.stats().cap.max(1);
                if waves_sent > 0 && src.units < ((cap as f32) * 0.58) as i32 {
                    continue;
                }

                let under_threat = self
                    .packets
                    .iter()
                    .any(|p| p.dst_id == src_id && p.faction != fac);
                let send_ratio = match (kind, fac) {
                    (LevelAi::Expand, _) => {
                        if src.kind == GeneratorKind::Fort {
                            0.4
                        } else if under_threat {
                            0.45
                        } else if src.units >= ((cap as f32) * 0.58) as i32 {
                            0.9
                        } else {
                            0.5
                        }
                    }
                    (LevelAi::Siege, _) => {
                        if under_threat {
                            0.5
                        } else if owned_count >= 2 && src.units >= ((cap as f32) * 0.65) as i32 {
                            0.9
                        } else {
                            0.55
                        }
                    }
                    (LevelAi::Rush, _) => {
                        if rush_surge && src.units >= ((cap as f32) * 0.72) as i32 {
                            0.9
                        } else {
                            0.5
                        }
                    }
                    (_, Faction::Black) => {
                        if owned_count >= 3 && src.units >= cap - 3 {
                            0.85
                        } else {
                            0.55
                        }
                    }
                    _ => 0.5,
                };
                let send_n = ((src.units as f32) * send_ratio).round() as i32;

                // If Siege already chose a shared target for coordinated rage, reuse it if reachable
                let chosen_dst = if kind == LevelAi::Siege {
                    if let Some(st) = siege_shared_target.filter(|&id| self.can_reach(src_id, id)) {
                        Some(st)
                    } else {
                        None
                    }
                } else {
                    None
                };

                let dst_pick = chosen_dst.or_else(|| {
                    let mut best: Option<(usize, f32)> = None;
                    for dst in &self.generators {
                        let Some((needed_cost, score)) = self.score_target_ax(
                            src_id,
                            dst.id,
                            fac,
                            kind,
                            owned_count,
                            locked_rival,
                            bonus_target,
                        ) else {
                            continue;
                        };
                        let margin = match kind {
                            LevelAi::Expand | LevelAi::Balanced => 2,
                            LevelAi::Defensive => 5,
                            _ => 3,
                        };
                        let strong_enough = send_n > needed_cost + margin;
                        let can_chip_boss = dst.kind == GeneratorKind::Boss
                            && kind == LevelAi::Siege
                            && src.units >= ((cap as f32) * 0.68) as i32;
                        if !strong_enough && !can_chip_boss {
                            continue;
                        }
                        if best.map_or(true, |b| score < b.1) {
                            best = Some((dst.id, score));
                        }
                    }
                    best.map(|b| b.0)
                });

                if let Some(dst_id) = dst_pick {
                    if self.send_units(src_id, dst_id, send_ratio) {
                        if kind == LevelAi::Siege && siege_shared_target.is_none() {
                            siege_shared_target = Some(dst_id);
                        }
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
