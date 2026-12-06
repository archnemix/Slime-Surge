use super::*;
use crate::levels::CAMPAIGN_LEVELS;

#[test]
    fn all_75_campaign_levels_load_cleanly() {
        assert_eq!(CAMPAIGN_LEVELS.len(), 75);
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in 1..=75u8 {
            s.load_campaign_level(num);
            assert!(!s.generators.is_empty(), "level {} empty", num);
            assert!(
                s.generators.iter().any(|g| g.faction == Faction::Blue),
                "level {} missing Blue",
                num
            );
            assert!(
                s.generators.iter().any(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral),
                "level {} missing rival",
                num
            );
        }
    }

    #[test]
    fn all_75_levels_visibility_graph_connected() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in 1..=75u8 {
            s.load_campaign_level(num);
            let nb = s.generators.len();
            for i in 0..nb {
                for j in 0..nb {
                    if i == j {
                        continue;
                    }
                    let d = s.path_distance(i, j);
                    assert!(
                        d < 1.0e7,
                        "level {} disconnected path {} -> {}",
                        num,
                        i,
                        j
                    );
                }
            }
        }
    }

    #[test]
    fn packets_route_cleanly_around_multi_wall_mazes() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in [14u8, 19, 24, 37, 74] {
            s.load_campaign_level(num);
            s.ai_enabled = false;
            // Neutralize Forts for the pure wall-maze routing check (Fort defense is tested separately)
            for g in &mut s.generators {
                if g.kind == GeneratorKind::Fort {
                    g.kind = GeneratorKind::House;
                }
            }
            let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
            let e_idx = s
                .generators
                .iter()
                .position(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral)
                .unwrap();
            s.generators[b_idx].units = 80;
            s.generators[e_idx].units = 5;
            assert!(s.send_units(b_idx, e_idx, 0.5), "send failed on L{}", num);
            let mut arrived = false;
            for _ in 0..1600 {
                s.step(0.05);
                if s.generators[e_idx].faction == Faction::Blue {
                    arrived = true;
                    break;
                }
            }
            assert!(arrived, "packet trapped around walls on L{}", num);
        }
    }

    #[test]
    fn headless_campaign_bot_beats_benchmark_levels() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in [1u8, 2, 3, 5, 8, 10, 14, 19, 37, 45, 74, 75] {
            s.load_campaign_level(num);
            let mut tick_idx = 0usize;
            for _ in 0..10000 {
                tick_idx += 1;
                if tick_idx % 8 == 0 && s.outcome == MatchOutcome::Playing {
                    // Smart human-like heuristic controller
                    if num == 8 {
                        // L8 Freeze tutorial: charge Freeze on Lab and freeze both Red Forts
                        if let Some(lab) = s.generators.iter().find(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Lab) {
                            let lid = lab.id;
                            if let Some(w) = lab.lab_ready {
                                if let Some(t) = s.generators.iter().find(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral && g.kind != GeneratorKind::Boss) {
                                    let tid = t.id;
                                    s.apply_lab_weapon(lid, w, tid);
                                }
                            } else if lab.lab_charge.is_none() && lab.units >= LabWeapon::Freeze.cost() {
                                s.execute_radial_action(lid, RadialAction::ChargeWeapon(LabWeapon::Freeze));
                            }
                        }
                    } else {
                        // 1. Fire ready Lab weapons on highest non-Boss enemy
                        let ready: Option<(usize, LabWeapon)> = s
                            .generators
                            .iter()
                            .find(|g| g.faction == Faction::Blue && g.can_act() && g.lab_ready.is_some())
                            .map(|g| (g.id, g.lab_ready.unwrap()));
                        if let Some((lid, w)) = ready {
                            if let Some(t) = s
                                .generators
                                .iter()
                                .filter(|t| t.faction != Faction::Blue && t.faction != Faction::Neutral && t.kind != GeneratorKind::Boss && !t.frozen)
                                .max_by_key(|t| (t.units as f32 * t.stats().def) as i32)
                            {
                                let tid = t.id;
                                s.apply_lab_weapon(lid, w, tid);
                            }
                        }

                        // 2. Transform Pods -> Barracks, upgrade Barracks/Labs smartly (never drop exposed bases near 0!)
                        if !s.upgrades_locked {
                            let blue_count = s.generators.iter().filter(|g| g.faction == Faction::Blue).count();
                            let cheap_neu = s.generators.iter().any(|g| g.faction == Faction::Neutral && g.units <= 6);
                            for idx in 0..s.generators.len() {
                                let g = &s.generators[idx];
                                if g.faction != Faction::Blue || !g.can_act() {
                                    continue;
                                }
                                let has_hostile = s.generators.iter().any(|e| e.faction != Faction::Blue && e.faction != Faction::Neutral && e.kind != GeneratorKind::Boss);
                                if g.kind == GeneratorKind::House && g.units >= 6 && (!has_hostile || g.units >= 8 || blue_count > 2) {
                                    s.execute_radial_action(idx, RadialAction::BuildBarracks);
                                    break;
                                } else if matches!(g.kind, GeneratorKind::Barracks | GeneratorKind::Lab) {
                                    if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                                        let safe_margin = if has_hostile && cost >= 10 {
                                            if blue_count == 1 && cheap_neu { 8 } else { 6 }
                                        } else if has_hostile {
                                            2
                                        } else {
                                            0
                                        };
                                        if g.units >= cost + safe_margin {
                                            s.execute_radial_action(idx, RadialAction::Upgrade);
                                            break;
                                        }
                                    }
                                }
                            }
                        }

                        // 3. Charge Labs when wealthy
                        for idx in 0..s.generators.len() {
                            let g = &s.generators[idx];
                            if g.faction == Faction::Blue && g.kind == GeneratorKind::Lab && g.can_act() && g.lab_charge.is_none() && g.lab_ready.is_none() {
                                let w = if g.level >= 2 && g.units >= LabWeapon::Capture.cost() {
                                    Some(LabWeapon::Capture)
                                } else if g.units >= LabWeapon::Freeze.cost() + 10 {
                                    Some(LabWeapon::Freeze)
                                } else {
                                    None
                                };
                                if let Some(wp) = w {
                                    s.execute_radial_action(idx, RadialAction::ChargeWeapon(wp));
                                }
                            }
                        }

                        // 4. Expand to affordable neutrals first, or coordinate multi-source surge on weakest target!
                        let enemy_non_neutral: Vec<usize> = s
                            .generators
                            .iter()
                            .filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral)
                            .map(|g| g.id)
                            .collect();

                        // Authentic Boss Finale: when ONLY Boss remains, funnel Spawner output into closest Fort/Lab staging nodes until ready, then 100% ALL-IN surge!
                        if enemy_non_neutral.len() == 1 && s.generators[enemy_non_neutral[0]].kind == GeneratorKind::Boss {
                            let boss_id = enemy_non_neutral[0];
                            let boss_units = s.generators[boss_id].units;
                            let boss_def = s.generators[boss_id].stats().def;
                            let boss_hp = ((boss_units as f32) * boss_def).ceil() as i32;
                            let close_total: i32 = s
                                .generators
                                .iter()
                                .filter(|g| g.faction == Faction::Blue && g.can_act() && s.path_distance(g.id, boss_id) < 280.0)
                                .map(|g| g.units)
                                .sum();
                            let all_blue: Vec<usize> = s
                                .generators
                                .iter()
                                .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 12)
                                .map(|g| g.id)
                                .collect();
                            if close_total >= boss_hp + 180 {
                                s.send_from_sources(&all_blue, boss_id, 1.0);
                            } else {
                                // Feed full Spawners forward to the closest non-Boss staging Fort/Lab near Boss
                                let stage_id = s
                                    .generators
                                    .iter()
                                    .filter(|g| g.faction == Faction::Blue && g.can_act() && matches!(g.kind, GeneratorKind::Lab | GeneratorKind::Fort))
                                    .min_by_key(|g| s.path_distance(g.id, boss_id) as i32)
                                    .map(|g| g.id);
                                if let Some(sid_dst) = stage_id {
                                    for g in &s.generators {
                                        if g.faction == Faction::Blue && g.can_act() && g.id != sid_dst && g.kind == GeneratorKind::Barracks && g.units >= g.stats().cap - 6 {
                                            let src = g.id;
                                            let _ = src;
                                        }
                                    }
                                    let feeders: Vec<usize> = s
                                        .generators
                                        .iter()
                                        .filter(|g| g.faction == Faction::Blue && g.can_act() && g.id != sid_dst && g.kind == GeneratorKind::Barracks && g.units >= g.stats().cap - 6)
                                        .map(|g| g.id)
                                        .collect();
                                    if !feeders.is_empty() {
                                        s.send_from_sources(&feeders, sid_dst, 0.5);
                                    }
                                }
                            }
                            s.step(0.05);
                            if s.outcome != MatchOutcome::Playing {
                                break;
                            }
                            continue;
                        }

                        // Single-source safe neutral grab
                        let mut sent = false;
                        let blue_srcs: Vec<usize> = s
                            .generators
                            .iter()
                            .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 8 && g.kind != GeneratorKind::Lab)
                            .map(|g| g.id)
                            .collect();
                        if !blue_srcs.is_empty() {
                            let mut best: Option<(usize, usize, f32)> = None;
                            for &sid in &blue_srcs {
                                let src = &s.generators[sid];
                                let half = src.units / 2;
                                for dst in &s.generators {
                                    if dst.faction == Faction::Blue {
                                        continue;
                                    }
                                    // Avoid feeding Labs or Boss early before overwhelming
                                    if dst.kind == GeneratorKind::Boss && enemy_non_neutral.len() > 1 {
                                        continue;
                                    }
                                    let need = ((dst.units as f32) * s.effective_stats(dst).def).ceil() as i32 + 1;
                                    let fort_guard = dst.faction != Faction::Neutral
                                        && s.generators.iter().any(|f| {
                                            f.faction != Faction::Blue
                                                && f.faction != Faction::Neutral
                                                && f.kind == GeneratorKind::Fort
                                                && !f.frozen
                                                && (f.x - dst.x).hypot(f.y - dst.y) <= FORT_RANGE + 30.0
                                        });
                                    let chip_fort = dst.kind == GeneratorKind::Fort && enemy_non_neutral.len() == 1 && src.units >= src.stats().cap - 6 && half >= 12;
                                    if (half >= need + if fort_guard { 16 } else { 0 }) || chip_fort {
                                        let d = s.path_distance(sid, dst.id).max(30.0);
                                        let neu_w = if dst.faction == Faction::Neutral { 1.8 } else { 1.0 };
                                        let prod_w = if dst.kind == GeneratorKind::Barracks { 1.4 } else { 1.0 };
                                        let sc = 1000.0 * neu_w * prod_w / (d * (need.max(1) as f32));
                                        if best.map_or(true, |b| sc > b.2) {
                                            best = Some((sid, dst.id, sc));
                                        }
                                    }
                                }
                            }
                            if let Some((sid, tid, _)) = best {
                                s.send_units(sid, tid, 0.5);
                                sent = true;
                            }
                            // Multi-source / double-click strike when single 50% isn't enough (e.g. L2, L3, L5, L10, Boss!)
                            if !sent && s.packets.iter().filter(|p| p.faction == Faction::Blue).count() == 0 {
                                let total_half: i32 = blue_srcs.iter().map(|&id| s.generators[id].units / 2).sum();
                                if let Some(tid) = s
                                    .generators
                                    .iter()
                                    .filter(|g| g.faction != Faction::Blue)
                                    .min_by_key(|g| (if g.kind == GeneratorKind::Boss && enemy_non_neutral.len() > 1 { 1 } else { 0 }, (g.units as f32 * s.effective_stats(g).def) as i32))
                                    .map(|g| g.id)
                                {
                                    let dst = &s.generators[tid];
                                    let def_hp = ((dst.units as f32) * s.effective_stats(dst).def).ceil() as i32;
                                    let fort_guard = dst.faction != Faction::Neutral
                                        && s.generators.iter().any(|f| {
                                            f.faction != Faction::Blue
                                                && f.faction != Faction::Neutral
                                                && f.kind == GeneratorKind::Fort
                                                && !f.frozen
                                                && (f.x - dst.x).hypot(f.y - dst.y) <= FORT_RANGE + 30.0
                                        });
                                    let guard_pad = if fort_guard { 45 } else { 2 };
                                    let all_blue: Vec<usize> = s
                                        .generators
                                        .iter()
                                        .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 12)
                                        .map(|g| g.id)
                                        .collect();
                                    let all_sum: i32 = all_blue.iter().map(|&id| s.generators[id].units).sum();
                                    if total_half > def_hp + guard_pad {
                                        s.send_from_sources(&blue_srcs, tid, 0.5);
                                    } else if all_blue.len() >= 4 && dst.kind != GeneratorKind::Boss && all_sum > def_hp + 90 {
                                        s.send_from_sources(&all_blue, tid, 1.0);
                                    } else if let Some(&big_id) = blue_srcs.iter().max_by_key(|&&id| s.generators[id].units) {
                                        let big = &s.generators[big_id];
                                        if big.units >= big.stats().cap - 2 && big.units > def_hp + 3 {
                                            s.send_units(big_id, tid, 1.0);
                                        } else if blue_srcs.iter().all(|&id| s.generators[id].units >= s.generators[id].stats().cap - 2) && total_half >= 14 {
                                            s.send_from_sources(&blue_srcs, tid, 0.5);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                s.step(0.05);
                if s.outcome != MatchOutcome::Playing {
                    break;
                }
            }
            assert_eq!(
                s.outcome,
                MatchOutcome::Victory,
                "bot could not win level {} (time={:.1}s, blue_cnt={}, enemy_cnt={}, blue_units={}, enemy_units={})",
                num,
                s.time,
                s.generators.iter().filter(|g| g.faction == Faction::Blue).count(),
                s.generators.iter().filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral).count(),
                s.generators.iter().filter(|g| g.faction == Faction::Blue).map(|g| g.units).sum::<i32>(),
                s.generators.iter().filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral).map(|g| g.units).sum::<i32>(),
            );
        }
    }

    #[test]
    fn production_and_overcap_decay() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.ai_enabled = false;
        s.load_campaign_level(10);
        // Find blue Spawner/Pod and test production + overcap decay
        let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        s.generators[b_idx].kind = GeneratorKind::Barracks;
        s.generators[b_idx].level = 1;
        s.generators[b_idx].units = 10;
        for _ in 0..52 {
            s.step(0.05);
        }
        assert!(s.generators[b_idx].units >= 12);

        s.generators[b_idx].units = 25;
        for _ in 0..32 {
            s.step(0.05);
        }
        assert_eq!(s.generators[b_idx].units, 24);
    }

    #[test]
    fn exact_jelly_go_packet_speed_and_scoring() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(1);
        let blue_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        let red_idx = s.generators.iter().position(|g| g.faction == Faction::Red).unwrap();
        s.generators[blue_idx].units = 60;
        assert!(s.send_units(blue_idx, red_idx, 0.5));
        assert_eq!(s.packets[0].speed, 50.0); // Exact Jelly Go Spawner speed!
        let r = s.packets[0].radius();
        assert!(r >= 11.5 && r <= 18.0, "expected proportional packet radius, got {}", r);

        let (score, stars) = s.calculate_score();
        assert!(score > 0);
        assert!(stars >= 1 && stars <= 3);
    }

    #[test]
    fn lab_weapons_freeze_infect_and_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(14);
        s.ai_enabled = false;
        let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        let g_idx = s.generators.iter().position(|g| g.faction == Faction::Green).unwrap();
        s.generators[b_idx].kind = GeneratorKind::Lab;
        s.generators[b_idx].level = 2;
        s.generators[b_idx].units = 120;
        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Freeze, g_idx));
        assert_eq!(s.generators[g_idx].faction, Faction::Neutral);
        assert!(s.generators[g_idx].frozen);

        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Infect, g_idx));
        assert!(s.generators[g_idx].infected);

        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Capture, g_idx));
        assert_eq!(s.generators[g_idx].faction, Faction::Blue);
    }

    #[test]
    fn upgrade_lock_on_l1_l2_l8_and_unlock_on_l10() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(1);
        let b1 = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        assert!(s.radial_buttons_for(b1).is_empty());

        s.load_campaign_level(10);
        let b10 = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        assert!(!s.radial_buttons_for(b10).is_empty());
    }

    #[test]
    fn bonus_orb_targets_neutral_and_waits_for_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(14);
        assert!(s.tutorial.is_none());
        assert!(s.bonus_spawn_timer >= 30.0 && s.bonus_spawn_timer <= 60.0);

        // Trigger exact _-BZ() neutral selection
        assert!(s.spawn_bonus_orb());
        let orb = s.bonus_orb.as_ref().expect("bonus orb spawned");
        let tid = orb.target_id;
        assert_eq!(s.generators[tid].faction, Faction::Neutral);

        // Descend until landed — orb must stay hovering and NOT activate while target remains Neutral
        for _ in 0..300 {
            s.step(0.05);
            if s.bonus_orb.as_ref().map_or(false, |o| o.landed) {
                break;
            }
        }
        assert!(s.bonus_orb.as_ref().map_or(false, |o| o.landed));
        assert!(s.active_bonus_badges().is_empty());

        // Once captured by Blue, orb vanishes and grants faction-wide bonus + live inheritance
        let kind = s.bonus_orb.as_ref().unwrap().kind;
        s.apply_packet_arrival(tid, Faction::Blue, 80);
        s.step(0.05);
        assert!(s.bonus_orb.is_none());
        let badges = s.active_bonus_badges();
        assert_eq!(badges.len(), 1);
        assert_eq!(badges[0].0, Faction::Blue);
        assert_eq!(badges[0].1, kind);

        // Verify live inheritance on every Blue building
        let blue_g = s.generators.iter().find(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Barracks);
        if let Some(bg) = blue_g {
            let eff = s.effective_stats(bg);
            match kind {
                BonusKind::Speed => assert!(eff.speed > bg.stats().speed),
                BonusKind::Defense => assert!(eff.def > bg.stats().def),
                BonusKind::Production => assert!(eff.prod > bg.stats().prod),
            }
        }
    }

    #[test]
    fn ai_archetypes_and_colors_have_distinct_pacing() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(74); // Multi-faction clash: Green (Defensive), Black (Balanced), Red (Tactical)
        let ticks: Vec<(Faction, f32)> = s.ais.iter().map(|a| (a.faction, a.tick_dt)).collect();
        assert_eq!(ticks.len(), 3);
        let t_red = ticks.iter().find(|t| t.0 == Faction::Red).unwrap().1;
        let t_green = ticks.iter().find(|t| t.0 == Faction::Green).unwrap().1;
        assert!(t_red < t_green, "Red Tactical should tick faster than Green Defensive");
        assert!(s.describe_faction_ai(Faction::Green).is_some());
    }

    #[test]
    fn neutral_fort_attacks_all_colors_and_colored_fort_spares_own() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(6); // Has Neutral Forts
        s.ai_enabled = false;
        let fort_idx = s
            .generators
            .iter()
            .position(|g| g.kind == GeneratorKind::Fort && g.faction == Faction::Neutral)
            .expect("level 6 has neutral fort");
        let fx = s.generators[fort_idx].x;
        let fy = s.generators[fort_idx].y;

        // Spawn an incoming Blue packet inside FORT_RANGE aimed at the Neutral Fort
        s.packets.push(Packet {
            id: 901,
            faction: Faction::Blue,
            src_id: 1,
            dst_id: fort_idx,
            units: 12,
            x: fx - 95.0,
            y: fy,
            vx: 5.0,
            vy: 0.0,
            speed: 5.0,
            launch_timer: 0.0,
            arrive_timer: 0.0,
            phase: 0.0,
            anim_phase: 0.0,
            waypoints: vec![(fx, fy)],
        });
        s.step(0.05);
        assert!(
            !s.bolts.is_empty(),
            "Neutral Fort must fire defensive bolts at incoming Blue packets!"
        );

        // Now capture the Fort as Red and place a Red packet in range: Red Fort must NOT shoot Red
        s.bolts.clear();
        s.packets.clear();
        s.generators[fort_idx].faction = Faction::Red;
        s.generators[fort_idx].turret_cooldown = 0.0;
        s.packets.push(Packet {
            id: 902,
            faction: Faction::Red,
            src_id: 0,
            dst_id: fort_idx,
            units: 12,
            x: fx - 95.0,
            y: fy,
            vx: 5.0,
            vy: 0.0,
            speed: 5.0,
            launch_timer: 0.0,
            arrive_timer: 0.0,
            phase: 0.0,
            anim_phase: 0.0,
            waypoints: vec![(fx, fy)],
        });
        s.step(0.05);
        assert!(
            s.bolts.is_empty(),
            "Red Fort must spare its own Red packets!"
        );
    }

    #[test]
    fn lab_blocks_sending_while_preparing_until_cancelled() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(8); // Blue Lab at idx 1, Red Fort at idx 0
        s.ai_enabled = false;
        let lab_id = s
            .generators
            .iter()
            .position(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Lab)
            .unwrap();
        let target_id = s
            .generators
            .iter()
            .position(|g| g.faction == Faction::Red)
            .unwrap();

        assert!(s.execute_radial_action(lab_id, RadialAction::ChargeWeapon(LabWeapon::Freeze)));
        assert!(s.generators[lab_id].lab_charge.is_some());
        assert!(
            !s.send_units(lab_id, target_id, 0.5),
            "Must NOT allow sending jellies out of a Lab while brewing a chemical!"
        );

        // Even once loaded & ready, sending jellies remains blocked until fired or cancelled
        for _ in 0..320 {
            s.step(0.05);
        }
        assert_eq!(s.generators[lab_id].lab_ready, Some(LabWeapon::Freeze));
        assert!(
            !s.send_units(lab_id, target_id, 0.5),
            "Must NOT allow sending jellies while holding a ready Lab chemical!"
        );

        // Radial menu offers CancelWeapon; cancelling unlocks sending again
        let btns = s.radial_buttons_for(lab_id);
        assert!(btns.iter().any(|b| b.action == RadialAction::CancelWeapon));
        assert!(s.execute_radial_action(lab_id, RadialAction::CancelWeapon));
        assert!(s.generators[lab_id].lab_charge.is_none());
        assert!(s.generators[lab_id].lab_ready.is_none());
        assert!(
            s.send_units(lab_id, target_id, 0.5),
            "Cancelling Lab weapon must unlock jelly dispatching!"
        );
    }

    #[test]
    fn demo_levels_cleanly_separated_from_playable_levels() {
        use crate::levels::{is_demo_level, DEMO_LEVEL_IDS, PLAYABLE_LEVEL_IDS};
        assert_eq!(DEMO_LEVEL_IDS.len(), 6);
        assert_eq!(PLAYABLE_LEVEL_IDS.len(), 69);
        assert_eq!(DEMO_LEVEL_IDS.len() + PLAYABLE_LEVEL_IDS.len(), 75);
        for &d in &DEMO_LEVEL_IDS {
            assert!(is_demo_level(d));
            assert!(CAMPAIGN_LEVELS[(d - 1) as usize].ais.is_empty());
        }
        for &p in &PLAYABLE_LEVEL_IDS {
            assert!(!is_demo_level(p));
            assert!(!CAMPAIGN_LEVELS[(p - 1) as usize].ais.is_empty());
        }
    }

    #[test]
    fn sealed_border_walls_isolate_paths_and_keep_buildings_clear() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in 1..=75u8 {
            s.load_campaign_level(num);
            for g in &s.generators {
                let d = crate::pathfinding::min_dist_to_walls(g.x, g.y, &s.walls);
                assert!(
                    d >= 24.0,
                    "L{} building {} at ({:.1},{:.1}) too close to wall (d={:.1})",
                    num,
                    g.id,
                    g.x,
                    g.y,
                    d
                );
            }
        }

        // Artificial fully-sealed border-to-border wall across arena must block routing & send_units
        s.load_campaign_level(1);
        s.ai_enabled = false;
        s.walls = vec![SlimeWall {
            x1: 512.0,
            y1: -18.0,
            x2: 512.0,
            y2: 658.0,
            thickness: 14.0,
        }];
        s.rebuild_path_graph();
        let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        let r_idx = s.generators.iter().position(|g| g.faction == Faction::Red).unwrap();
        s.generators[b_idx].units = 60;
        assert!(
            !s.can_reach(b_idx, r_idx),
            "sealed border-to-border wall must block graph reachability"
        );
        assert!(
            !s.send_units(b_idx, r_idx, 0.5),
            "send_units must refuse impossible paths across a sealed wall"
        );
    }

    #[test]
    fn packets_never_tunnel_or_merge_through_slime_walls() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(1);
        s.ai_enabled = false;
        let wall = SlimeWall {
            x1: 512.0,
            y1: -18.0,
            x2: 512.0,
            y2: 658.0,
            thickness: 14.0,
        };
        s.walls = vec![wall];

        // Launch high-speed packet straight into the sealed wall — must never cross x >= 503
        s.packets.push(Packet {
            id: 701,
            faction: Faction::Blue,
            src_id: 0,
            dst_id: 1,
            units: 20,
            x: 470.0,
            y: 320.0,
            vx: 400.0,
            vy: 0.0,
            speed: 400.0,
            launch_timer: 0.0,
            arrive_timer: 0.0,
            phase: 0.0,
            anim_phase: 0.0,
            waypoints: vec![(620.0, 320.0)],
        });
        for _ in 0..25 {
            s.step_packets(0.05);
            if let Some(p) = s.packets.first() {
                assert!(
                    p.x < 504.0,
                    "packet tunneled past wall x=512 (x={:.2})",
                    p.x
                );
            }
        }

        // Two packets of the same faction/destination separated by a wall must NOT merge through it
        s.packets.clear();
        s.packets.push(Packet {
            id: 702,
            faction: Faction::Blue,
            src_id: 0,
            dst_id: 1,
            units: 12,
            x: 495.0,
            y: 320.0,
            vx: 0.0,
            vy: 0.0,
            speed: 50.0,
            launch_timer: 0.0,
            arrive_timer: 0.0,
            phase: 0.0,
            anim_phase: 0.0,
            waypoints: vec![(512.0, 100.0)],
        });
        s.packets.push(Packet {
            id: 703,
            faction: Faction::Blue,
            src_id: 0,
            dst_id: 1,
            units: 12,
            x: 529.0,
            y: 320.0,
            vx: 0.0,
            vy: 0.0,
            speed: 50.0,
            launch_timer: 0.0,
            arrive_timer: 0.0,
            phase: 0.0,
            anim_phase: 0.0,
            waypoints: vec![(512.0, 100.0)],
        });
        s.merge_packets();
        assert_eq!(
            s.packets.len(),
            2,
            "packets separated by a wall must not merge across it"
        );
    }

    #[test]
    fn ai_rival_lock_on_and_orange_palette_distinction() {
        // Orange must be vivid amber-gold (clearly distinct from Red #ED2834)
        let (orange_base, _, _) = Faction::Orange.palette();
        let (red_base, _, _) = Faction::Red.palette();
        assert!(
            orange_base[1] >= 155 && orange_base[1] > red_base[1] + 90,
            "Orange base green channel {} must stand far apart from Red {}",
            orange_base[1],
            red_base[1]
        );

        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(28); // Red Defensive stage
        s.notify_ai_under_attack(Faction::Red, Faction::Blue);
        assert_eq!(s.describe_faction_target(Faction::Red), Some(Faction::Blue));
        assert_eq!(s.ai_kind_for(Faction::Red), Some(crate::levels::LevelAi::Defensive));

        s.load_campaign_level(14); // Green Tactical stage
        s.notify_ai_under_attack(Faction::Green, Faction::Blue);
        assert_eq!(s.describe_faction_target(Faction::Green), Some(Faction::Blue));
        assert_eq!(s.ai_kind_for(Faction::Green), Some(crate::levels::LevelAi::Tactical));
    }

    #[test]
    fn boss_stages_and_all_ai_hats_cover_campaign() {
        use std::collections::HashSet;
        let mut seen_ais = HashSet::new();
        for lvl in &CAMPAIGN_LEVELS {
            for ai in lvl.ais {
                seen_ais.insert(ai.ai);
            }
        }
        assert_eq!(seen_ais.len(), 6, "all 6 AI archetypes must exist in campaign");

        let l45 = &CAMPAIGN_LEVELS[44];
        let l75 = &CAMPAIGN_LEVELS[74];
        assert!(l45.buildings.iter().any(|b| b.kind == crate::levels::LevelKind::Boss));
        assert!(l75.buildings.iter().any(|b| b.kind == crate::levels::LevelKind::Boss));
        assert!(l45.ais.iter().any(|a| a.ai == crate::levels::LevelAi::Rush));
        assert!(l75.ais.iter().any(|a| a.ai == crate::levels::LevelAi::Rush));
    }

// ---------------------------------------------------------------------------
// Capture chain ("x N CHAIN!"). Presentation only -- the tests exist to prove it
// cannot move the score curve the bot is validated against.
// ---------------------------------------------------------------------------

#[test]
fn capture_chain_grows_and_expires() {
    let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
    // Level 4 is the earliest campaign level with at least two neutrals (verified
    // against levels.rs: L1 has 0, L2 has 1, L3 has 0). The first version of this test
    // used level 1 and failed for exactly that reason.
    s.load_campaign_level(4);
    s.outcome = MatchOutcome::Playing;

    let neutral: Vec<usize> = s
        .generators
        .iter()
        .filter(|g| g.faction == Faction::Neutral)
        .map(|g| g.id)
        .collect();
    assert!(
        neutral.len() >= 2,
        "level 4 needs >= 2 neutral buildings for this test, found {}",
        neutral.len()
    );

    // First capture starts a chain at 1. No tag: a chain of one is not a chain.
    s.apply_packet_arrival(neutral[0], Faction::Blue, 200);
    assert_eq!(s.combo_count, 1, "first capture opens the chain");
    let tags_before = s.tags.len();

    // Second capture inside the window: 2, and now a tag is worth showing.
    s.apply_packet_arrival(neutral[1], Faction::Blue, 200);
    assert_eq!(s.combo_count, 2, "second capture extends the chain");
    assert!(
        s.tags.len() > tags_before,
        "a chain of 2 or more should add a CHAIN tag"
    );
    assert!(
        s.tags.iter().any(|t| t.text.contains("CHAIN")),
        "the tag text names the chain"
    );

    // Let the window lapse: the chain resets to zero.
    for _ in 0..200 {
        s.step(1.0 / 30.0);
    }
    assert_eq!(s.combo_count, 0, "chain expires after COMBO_WINDOW");
}

#[test]
fn capture_chain_does_not_change_score_or_stats() {
    // The score/stat surface must be identical whether or not a chain fired. Capture
    // the same buildings twice: once fast (chain), once slow (no chain).
    let capture_sequence = |gap_steps: usize| -> (u32, MatchStats, Vec<usize>) {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(4);
        let neutral: Vec<usize> = s
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Neutral)
            .map(|g| g.id)
            .collect();
        assert!(neutral.len() >= 2, "level 4 must have >= 2 neutrals");
        s.apply_packet_arrival(neutral[0], Faction::Blue, 200);
        for _ in 0..gap_steps {
            s.step(1.0 / 30.0);
        }
        s.apply_packet_arrival(neutral[1], Faction::Blue, 200);
        (s.combo_count, s.stats.clone(), neutral)
    };

    let (fast_chain, fast_stats, fast_neutral) = capture_sequence(1); // 1/30 s apart
    let (slow_chain, slow_stats, slow_neutral) = capture_sequence(120); // 4 s apart

    assert_eq!(fast_chain, 2, "the fast sequence should chain");
    assert_eq!(slow_chain, 1, "the slow sequence should not chain");
    assert_ne!(fast_chain, slow_chain, "the sequences really did differ");

    // ...and yet every scored/statistic field is identical.
    assert_eq!(
        fast_stats.captured_total, slow_stats.captured_total,
        "chain must not alter captured_total"
    );
    assert_eq!(fast_stats.captured_neutral, slow_stats.captured_neutral);
    assert_eq!(fast_stats.killed, slow_stats.killed);
    assert_eq!(fast_neutral, slow_neutral);
}

// ---------------------------------------------------------------------------
// Spell flash (全屏色调变化). Presentation only.
// ---------------------------------------------------------------------------

#[test]
fn spell_flash_rides_the_beam_and_never_touches_score() {
    let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
    s.load_campaign_level(14);
    s.ai_enabled = false;
    assert!(s.spell_flash().is_none(), "no flash before any cast");

    let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
    // Any non-Boss target works; prefer a rival, fall back to any non-Blue building so
    // the test does not depend on level 14 keeping a Green one forever.
    let g_idx = s
        .generators
        .iter()
        .position(|g| g.faction == Faction::Green)
        .or_else(|| {
            s.generators
                .iter()
                .position(|g| g.faction != Faction::Blue && g.kind != GeneratorKind::Boss)
        })
        .expect("level 14 has a valid spell target");
    s.generators[b_idx].kind = GeneratorKind::Lab;
    s.generators[b_idx].level = 2;
    s.generators[b_idx].units = 120;

    let stats_before = s.stats;
    assert!(s.apply_lab_weapon(b_idx, LabWeapon::Freeze, g_idx));
    let stats_after = s.stats;

    // The flash exists at the instant of the cast, and it is the spell's own colour.
    let (col, a) = s.spell_flash().expect("a cast should light the screen");
    assert_eq!(col, LabWeapon::Freeze.fume_rgb(), "flash uses the spell colour");
    assert!(a > 0, "flash has strength at cast time");

    // ...and it decays to nothing without the beam list needing its own timer.
    let dur = s.lab_beams[0].duration;
    for _ in 0..((dur / 0.05).ceil() as i32 + 4) {
        s.step(0.05);
    }
    assert!(s.spell_flash().is_none(), "flash must expire with the beam");

    // The only stat that may move is the lab's own cast counter.
    assert_eq!(
        stats_after.captured_total, stats_before.captured_total,
        "a spell must not touch captured_total"
    );
    assert_eq!(stats_after.killed, stats_before.killed);
    assert_eq!(stats_after.lab_freezes, stats_before.lab_freezes + 1);
}

#[test]
fn radial_buttons_never_overlap_each_other() {
    // A radial whose buttons overlap is unreadable: labels and cost text collide. The
    // House ring shipped that way (centres 33.6 px apart, buttons 38 px wide) and it
    // took a screenshot to notice. Assert the property directly instead of eyeballing.
    let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
    s.load_campaign_level(4);
    s.ai_enabled = false;

    let mut kinds_to_check: Vec<usize> = Vec::new();
    if let Some(b) = s.generators.iter().position(|g| g.faction == Faction::Blue) {
        s.generators[b].units = 200;
        kinds_to_check.push(b);
    }
    // Also check a converted House, which is the crowded case.
    if let Some(b) = s.generators.iter().position(|g| g.faction == Faction::Blue) {
        s.generators[b].kind = GeneratorKind::House;
        kinds_to_check.push(b);
    }

    for id in kinds_to_check {
        let btns = s.radial_buttons_for(id);
        if btns.len() < 2 {
            continue;
        }
        for i in 0..btns.len() {
            for j in (i + 1)..btns.len() {
                let (a, b) = (&btns[i], &btns[j]);
                let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                let need = (a.radius + b.radius) * 0.92; // allow a hair of visual overlap
                assert!(
                    d >= need,
                    "radial buttons {:?} and {:?} overlap: centres {:.1} px apart, need {:.1}",
                    a.action,
                    b.action,
                    d,
                    need
                );
            }
        }
    }
}
