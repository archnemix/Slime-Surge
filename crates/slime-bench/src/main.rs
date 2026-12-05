//! Deterministic render/sim benchmark for Slime Surge.
//!
//! Prints one labelled, machine-readable line per measurement so that a CI job
//! can diff them. The numbers are only meaningful under `valgrind --tool=callgrind`
//! (instructions) or when compared against themselves on the same machine —
//! wall-clock timings on shared CI runners are not a regression gate.
//!
//! Scenes match `slime-app --render-showcase` so the two can be cross-checked:
//!   A. tutorial        (level 1, EasyEmerald)   — simplest real board
//!   B. mid campaign    (level 14, EasyAqua)     — walls + several units
//!   C. boss            (level 45, MidDeepSea)   — most units on screen
//!   D. unit matrix     (GeneratorFillLab)       — every sprite, worst-case blitting

use std::time::Instant;

use slime_core::{SimState, StageMode, VatTheme, CANVAS_H, CANVAS_W};
use slime_render::Renderer;

const FRAMES: usize = 60;

/// Iterations per scene. Overridable with `SLIME_BENCH_FRAMES` so a profiling run
/// can shrink the base scenes to nothing and spend its instructions on one block.
fn frames() -> usize {
    std::env::var("SLIME_BENCH_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(FRAMES)
}

/// Set `SLIME_BENCH_ONLY=attrib` to skip the four base scenes and profile only the
/// repeat-run block, which is where the frame time unexpectedly explodes.
fn only_attrib() -> bool {
    std::env::var("SLIME_BENCH_ONLY").map(|v| v == "attrib").unwrap_or(false)
}

struct Scene {
    name: &'static str,
    mode: StageMode,
    theme: VatTheme,
    level: u8,
}

fn scenes() -> Vec<Scene> {
    vec![
        Scene { name: "A_tutorial", mode: StageMode::InteractiveArena, theme: VatTheme::EasyEmerald, level: 1 },
        Scene { name: "B_mid", mode: StageMode::InteractiveArena, theme: VatTheme::EasyAqua, level: 14 },
        Scene { name: "C_boss", mode: StageMode::InteractiveArena, theme: VatTheme::MidDeepSea, level: 45 },
        Scene { name: "D_matrix", mode: StageMode::GeneratorFillLab, theme: VatTheme::HardCrimson, level: 0 },
    ]
}

fn main() {
    let mut renderer = Renderer::new();
    // The bench measures the SHIPPING frame. Renderer::new() defaults to
    // HudMode::Clean, so these numbers no longer include the diagnostic pills --
    // which is why the instruction total dropped ~11% when the HUD was gated. Keep
    // it explicit so nobody reads that drop as a renderer optimisation.
    renderer.hud_mode = slime_render::HudMode::Clean;
    let mut buf = vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize];

    // Renderer::new() rasterises 855 glyphs; report it as its own number because
    // it is cold-start cost, not steady-state cost.
    let t0 = Instant::now();
    let _ = Renderer::new();
    println!("init_ms={:.3}", t0.elapsed().as_secs_f64() * 1000.0);

    for sc in scenes() {
        if only_attrib() && sc.name != "D_matrix" {
            continue;
        }
        let mut sim = SimState::new(sc.mode, sc.theme);
        if sc.level > 0 {
            sim.load_campaign_level(sc.level);
        }

        // Warm-up: first render includes level-load baking (backdrop JPEG decode,
        // organic shapes, pedestal blits). Reported separately so a slow bake
        // cannot hide inside the steady-state number.
        let t_bake = Instant::now();
        renderer.render_into(&sim, &mut buf);
        let bake_ms = t_bake.elapsed().as_secs_f64() * 1000.0;

        // Steady state: advance the sim and repaint, as the game loop does.
        let mut step_ms = 0.0f64;
        let counts = |sim: &SimState| {
            format!(
                "gens={} packets={} bolts={} splashes={} beams={} bubbles={} tags={}",
                sim.generators.len(),
                sim.packets.len(),
                sim.bolts.len(),
                sim.splashes.len(),
                sim.lab_beams.len(),
                sim.weapon_bubbles.len(),
                sim.tags.len()
            )
        };
        println!("counts {} start {}", sc.name, counts(&sim));
        let t1 = Instant::now();
        let base_frames = if only_attrib() { 1 } else { frames() };
        for _ in 0..base_frames {
            let ts = Instant::now();
            sim.step(1.0 / 60.0);
            step_ms += ts.elapsed().as_secs_f64() * 1000.0;
            renderer.render_into(&sim, &mut buf);
        }
        let total = t1.elapsed().as_secs_f64() * 1000.0;
        let render_ms = total - step_ms;

        println!(
            "scene={} bake_ms={:.3} frame_ms={:.4} sim_ms={:.4}",
            sc.name,
            bake_ms,
            render_ms / FRAMES as f64,
            step_ms / FRAMES as f64,
        );

        println!("counts {} after_clean {}", sc.name, counts(&sim));

        // Attribution for the shipping HUD. IMPORTANT: the first version of this
        // measured a *second* 60-frame run and got 160-239 ms/frame, i.e. a 60x
        // regression -- which had to be wrong, because the diagnostic path in this
        // mode is a handful of pills with no loops. The tell is that sim_ms stayed
        // at 0.0007. Re-running the identical block with the HUD still CLEAN is the
        // control: if the control also explodes, the cost is in the sim or the
        // allocator warming up, not in the HUD.
        if sc.name == "D_matrix" && (only_attrib() || std::env::var("SLIME_BENCH_ATTRIB").is_ok()) {
            let mut cstep = 0.0f64;
            println!("counts {} before_second {}", sc.name, counts(&sim));
            let tc = Instant::now();
            for _ in 0..frames() {
                let ts = Instant::now();
                sim.step(1.0 / 60.0);
                cstep += ts.elapsed().as_secs_f64() * 1000.0;
                renderer.render_into(&sim, &mut buf);
            }
            let ctotal = tc.elapsed().as_secs_f64() * 1000.0;
            println!("counts {} after_second {}", sc.name, counts(&sim));
            println!(
                "scene=D_matrix_second_clean bake_ms=0.000 frame_ms={:.4} sim_ms={:.4}",
                ctotal - cstep,
                cstep / FRAMES as f64,
            );

            renderer.hud_mode = slime_render::HudMode::Diagnostic;
            let mut dstep = 0.0f64;
            let td = Instant::now();
            for _ in 0..frames() {
                let ts = Instant::now();
                sim.step(1.0 / 60.0);
                dstep += ts.elapsed().as_secs_f64() * 1000.0;
                renderer.render_into(&sim, &mut buf);
            }
            let dtotal = td.elapsed().as_secs_f64() * 1000.0;
            println!(
                "scene=D_matrix_diagnostic bake_ms=0.000 frame_ms={:.4} sim_ms={:.4}",
                dtotal - dstep,
                dstep / FRAMES as f64,
            );
            renderer.hud_mode = slime_render::HudMode::Clean;
        }
    }

    // A checksum over the final frame of every scene. Two builds that produce
    // identical pixels must produce identical checksums, so this doubles as a
    // visual-regression signal that does not depend on committing PNGs.
    println!("frame_checksum={:016x}", fnv1a(&buf));
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}
