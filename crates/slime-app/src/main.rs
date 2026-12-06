use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use slime_core::{
    Faction, GeneratorKind, LabWeapon, RadialAction, SimState, StageMode, VatTheme, CANVAS_H,
    CANVAS_W,
};
use slime_render::{render_level_thumb, HudMode, Renderer};
use tiny_skia::Pixmap;

fn render_png(renderer: &mut Renderer, sim: &SimState, path: &PathBuf) {
    let mut pm = Pixmap::new(CANVAS_W, CANVAS_H).expect("pixmap");
    let t0 = Instant::now();
    renderer.render_into(sim, pm.data_mut());
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    pm.save_png(path).expect("save png");
    println!("Wrote {} (first render {:.2} ms)", path.display(), ms);
}

fn run_showcase(out_dir: PathBuf) {
    fs::create_dir_all(&out_dir).expect("create out_dir");
    let mut renderer = Renderer::new();
    // The showcase is the diagnostic viewer: shots 01-09 must keep every pill so a
    // regression in the inspector/timer is visible in CI. Shot 10 flips to Clean to
    // review the shipping HUD. (Default Renderer is Clean, so this is explicit.)
    renderer.hud_mode = HudMode::Diagnostic;

    // 1. Level 1 Tutorial encounter (Easy Meadow)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(1);
        sim.send_units(1, 0, 0.5);
        for _ in 0..16 {
            sim.step(0.05);
        }
        let bx = sim.generators[1].x;
        let by = sim.generators[1].y;
        sim.pointer_down(bx, by);
        sim.pointer_up(bx, by);
        sim.pointer_move(sim.generators[0].x, sim.generators[0].y);
        render_png(&mut renderer, &sim, &out_dir.join("01_level1_tutorial.png"));
    }

    // 2. Level 14 Tactical Wall + Green Rival + Lab Maze + Contested Neutral Power Orb (EasyEmerald)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(14);
        if let Some(blue_i) = sim.generators.iter().position(|g| g.faction == Faction::Blue) {
            if let Some(neu_i) = sim.generators.iter().position(|g| g.faction == Faction::Neutral) {
                sim.send_units(blue_i, neu_i, 0.5);
            }
        }
        let _ = sim.spawn_bonus_orb();
        for _ in 0..76 {
            sim.step(0.05);
        }
        // Select Blue Spawner so we also showcase the golden Upgrade Radial Disk (↑ -5) cleanly,
        // and hover an enemy node so Inspector Pill demonstrates AI style + unit stats
        if let Some(blue_i) = sim.generators.iter().position(|g| g.faction == Faction::Blue) {
            let (bx, by) = (sim.generators[blue_i].x, sim.generators[blue_i].y);
            sim.pointer_down(bx, by);
            sim.pointer_up(bx, by);
            for _ in 0..8 {
                sim.step(0.05);
            }
        }
        if let Some(en) = sim.generators.iter().find(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral) {
            sim.pointer_move(en.x, en.y);
        }
        render_png(&mut renderer, &sim, &out_dir.join("02_level14_walls_lab.png"));
    }

    // 3. Level 45 Hard Boss Confrontation + Crown Hat + HUD Power Clock + Golden Upgrade Radial (MidDeepSea)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::MidDeepSea);
        sim.load_campaign_level(45);
        sim.hat_id = 1; // Show Crown hat on Blue units!
        sim.boosts[Faction::Blue as usize].prod_rem = 21.0;
        sim.boosts[Faction::Blue as usize].defense_rem = 34.0;
        for _ in 0..24 {
            sim.step(0.05);
        }
        if let Some(bl) = sim.generators.iter().find(|g| g.faction == Faction::Blue) {
            let (bx, by) = (bl.x, bl.y);
            sim.pointer_down(bx, by);
            sim.pointer_up(bx, by);
            for _ in 0..6 {
                sim.step(0.05);
            }
        }
        if let Some(boss) = sim.generators.iter().find(|g| g.kind == GeneratorKind::Boss) {
            sim.pointer_move(boss.x, boss.y);
        }
        render_png(&mut renderer, &sim, &out_dir.join("03_level45_boss.png"));
    }

    // 4. All Clean Living Jelly Units & Tiers Matrix (Normal Mist)
    {
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::EasyAqua);
        for _ in 0..18 {
            sim.step(0.05);
        }
        render_png(&mut renderer, &sim, &out_dir.join("04_all_units_matrix.png"));
    }

    // 5. All 6 Factions & Boss Showcase (Crazy Amber Dusk)
    {
        let mut sim = SimState::new(StageMode::FactionsShowcase, VatTheme::HardViolet);
        sim.theme = VatTheme::HardViolet;
        for _ in 0..14 {
            sim.step(0.05);
        }
        render_png(&mut renderer, &sim, &out_dir.join("05_factions_boss.png"));
    }

    // 6. Isolated 1.85x Fort + Crystal Bolt (Insane Slate)
    {
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::HardCrimson);
        sim.set_tester_faction(Faction::Blue);
        sim.set_tester_level(3);
        sim.set_unit_focus(Some(GeneratorKind::Fort));
        sim.set_tester_weapon(LabWeapon::Freeze);
        sim.trigger_unit_anim(2);
        for _ in 0..4 {
            sim.step(0.045);
        }
        render_png(&mut renderer, &sim, &out_dir.join("06_isolated_fort.png"));
    }

    // 7. Level Select miniature diorama contact sheet (adjacent stages within Chapter 1 + Chapters 2-5)
    {
        let mut sheet = Pixmap::new(CANVAS_W, CANVAS_H).expect("sheet pixmap");
        let dst = sheet.data_mut();
        for px in dst.chunks_exact_mut(4) {
            px[0] = 10;
            px[1] = 24;
            px[2] = 38;
            px[3] = 255;
        }
        let sample_levels: [u8; 12] = [4, 6, 7, 9, 11, 14, 18, 25, 36, 45, 63, 75];
        let tw = 240u32;
        let th = 150u32;
        let mut thumb = vec![0u8; (tw * th * 4) as usize];
        for (idx, &lvl) in sample_levels.iter().enumerate() {
            render_level_thumb(lvl, &mut thumb, tw, th);
            let col = (idx % 4) as usize;
            let row = (idx / 4) as usize;
            let ox = 16 + col * 252;
            let oy = 76 + row * 172;
            for y in 0..(th as usize) {
                for x in 0..(tw as usize) {
                    let si = (y * (tw as usize) + x) * 4;
                    let di = ((oy + y) * (CANVAS_W as usize) + (ox + x)) * 4;
                    dst[di..di + 4].copy_from_slice(&thumb[si..si + 4]);
                }
            }
        }
        let p = out_dir.join("07_level_thumbs_grid.png");
        sheet.save_png(&p).expect("save thumb sheet");
        println!("Wrote {}", p.display());
    }

    // 8. Lab Preparation Tube + Cancel Radial UI Showcase (Stage 8 Lab)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(8);
        if let Some(lid) = sim.generators.iter().position(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Lab) {
            let (lx, ly) = (sim.generators[lid].x, sim.generators[lid].y);
            sim.execute_radial_action(lid, RadialAction::ChargeWeapon(LabWeapon::Freeze));
            sim.pointer_down(lx, ly);
            sim.pointer_up(lx, ly);
            for _ in 0..130 {
                sim.step(0.05);
            }
        }
        render_png(&mut renderer, &sim, &out_dir.join("08_lab_prep_cancel.png"));
    }

    // 9. Hovering Radial Upgrade Button + Idle Purple Upgrade-Ready Arrows (Stage 17/14)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(14);
        for _ in 0..170 {
            sim.step(0.05);
        }
        // Boost a second pod/node or let Blue Spawner reach >= 20 units so Upgrade (-20) lights up GOLD!
        if let Some(bid) = sim.generators.iter().position(|g| g.faction == Faction::Blue) {
            sim.generators[bid].units = sim.generators[bid].units.max(24);
            if let Some(pod_id) = sim.generators.iter().position(|g| g.id != bid && g.kind == GeneratorKind::House) {
                sim.generators[pod_id].faction = Faction::Blue;
                sim.generators[pod_id].kind = GeneratorKind::Barracks;
                sim.generators[pod_id].level = 0;
                sim.generators[pod_id].units = 9;
            }
            let (bx, by) = (sim.generators[bid].x, sim.generators[bid].y);
            sim.pointer_down(bx, by);
            sim.pointer_up(bx, by);
            for _ in 0..12 {
                sim.step(0.05);
            }
            if let Some(upg_btn) = sim
                .radial_buttons_for(bid)
                .into_iter()
                .find(|b| b.action == RadialAction::Upgrade)
            {
                sim.pointer_move(upg_btn.x, upg_btn.y);
            }
        }
        render_png(&mut renderer, &sim, &out_dir.join("09_radial_hover_upgrade.png"));

    // 11: MID-SEND. Caught a fraction of a second after the launch so the send
    // release, the packet bloom and the impact ring are all in frame. This exists
    // because the effects are the part of the UI a still screenshot used to hide.
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(14);
        let blue_i = sim.generators.iter().position(|g| g.faction == Faction::Blue);
        let target_i = sim
            .generators
            .iter()
            .position(|g| g.faction == Faction::Red);
        if let (Some(b), Some(t)) = (blue_i, target_i) {
            sim.send_units(b, t, 0.5);
            // Short: long enough for the release and the packet to be visible, short
            // enough that the packet has not arrived yet.
            for _ in 0..8 {
                sim.step(1.0 / 120.0);
            }
        }
        render_png(&mut renderer, &sim, &out_dir.join("11_mid_send_effects.png"));
    }

    // 12: MID-CAPTURE. Advance until a packet actually lands, so the capture bloom
    // (overshoot ring + delayed second ring + warm core) is captured at its peak.
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(1);
        if let (Some(b), Some(t)) = (
            sim.generators.iter().position(|g| g.faction == Faction::Blue),
            sim.generators.iter().position(|g| g.faction == Faction::Red),
        ) {
            sim.send_units(b, t, 1.0);
            for _ in 0..400 {
                sim.step(1.0 / 120.0);
                let splashing = sim
                    .splashes
                    .iter()
                    .any(|sp| sp.max_radius >= 50.0 && sp.t < 0.12);
                if splashing {
                    break;
                }
            }
            render_png(&mut renderer, &sim, &out_dir.join("12_mid_capture_bloom.png"));
        }
    }

    // 10: SHIPPING HUD (HudMode::Clean). Everything else in this showcase renders
    // the diagnostic HUD so regressions stay visible, but this is what a player
    // sees: the share bar and the numbers, nothing else. Jelly Go's in-game HUD is
    // two elements; this keeps us honest about that (issue #1, V-1).
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(1);
        for _ in 0..120 {
            sim.step(1.0 / 60.0);
        }
        renderer.hud_mode = HudMode::Clean;
        render_png(&mut renderer, &sim, &out_dir.join("10_hud_clean_shipping.png"));
        renderer.hud_mode = HudMode::Diagnostic;
    }
    }

    // Cached-frame steady-state benchmark
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.load_campaign_level(45);
        let mut buf = vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize];
        renderer.render_into(&sim, &mut buf);
        let t0 = Instant::now();
        for _ in 0..120 {
            sim.step(0.016);
            renderer.render_into(&sim, &mut buf);
        }
        let avg_ms = (t0.elapsed().as_secs_f64() * 1000.0) / 120.0;
        println!("Steady-state cached frame benchmark: {:.3} ms / frame", avg_ms);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--render-showcase") {
        let dir = args
            .get(pos + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("ci-out/screenshots"));
        run_showcase(dir);
        return;
    }
    eprintln!("Running headless showcase into ci-out/screenshots");
    run_showcase(PathBuf::from("ci-out/screenshots"));
}
