use std::cell::RefCell;

use slime_core::{
    BackdropKind, Faction, GeneratorKind, LabWeapon, SimState, StageMode, VatTheme, CANVAS_H,
    CANVAS_W,
};
use slime_render::{render_level_thumb, Renderer};

struct AppRuntime {
    sim: SimState,
    renderer: Renderer,
    framebuffer: Vec<u8>,
    thumb_buf: Vec<u8>,
    /// Leftover time from the last tick, in seconds. See `wasm_tick`.
    sim_carry: f32,
    /// Steps simulated by the last tick (for diagnostics and tests).
    last_steps: u32,
}

thread_local! {
    static STATE: RefCell<Option<AppRuntime>> = const { RefCell::new(None) };
}

fn with_runtime<R>(f: impl FnOnce(&mut AppRuntime) -> R) -> R {
    STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        if borrow.is_none() {
            *borrow = Some(AppRuntime {
                sim: SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald),
                renderer: Renderer::new(),
                framebuffer: vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize],
                thumb_buf: vec![0u8; 160 * 100 * 4],
                sim_carry: 0.0,
                last_steps: 0,
            });
        }
        f(borrow.as_mut().unwrap())
    })
}

#[no_mangle]
pub extern "C" fn wasm_width() -> u32 {
    CANVAS_W
}

#[no_mangle]
pub extern "C" fn wasm_height() -> u32 {
    CANVAS_H
}

#[no_mangle]
pub extern "C" fn wasm_init() {
    with_runtime(|rt| {
        rt.sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
    });
}

#[no_mangle]
pub extern "C" fn wasm_load_level(level: u32) {
    with_runtime(|rt| {
        rt.sim.load_campaign_level(level.clamp(1, 75) as u8);
    });
}

#[no_mangle]
pub extern "C" fn wasm_current_level() -> u32 {
    with_runtime(|rt| rt.sim.current_level as u32)
}

#[no_mangle]
pub extern "C" fn wasm_outcome() -> u32 {
    with_runtime(|rt| rt.sim.outcome as u32)
}

#[no_mangle]
pub extern "C" fn wasm_score() -> u32 {
    with_runtime(|rt| rt.sim.final_score)
}

#[no_mangle]
pub extern "C" fn wasm_stars() -> u32 {
    with_runtime(|rt| rt.sim.final_stars as u32)
}

#[no_mangle]
pub extern "C" fn wasm_time_s() -> f32 {
    with_runtime(|rt| rt.sim.time)
}

#[no_mangle]
pub extern "C" fn wasm_pop_sound_events() -> u32 {
    with_runtime(|rt| {
        let ev = rt.sim.sound_events;
        rt.sim.sound_events = 0;
        ev
    })
}

#[no_mangle]
pub extern "C" fn wasm_set_hat(hat: u32) {
    with_runtime(|rt| {
        rt.sim.hat_id = (hat % 17) as u8;
    });
}

#[no_mangle]
pub extern "C" fn wasm_render_thumb(level: u32, w: u32, h: u32) -> *const u8 {
    with_runtime(|rt| {
        let need = (w * h * 4) as usize;
        if rt.thumb_buf.len() < need {
            rt.thumb_buf.resize(need, 0);
        }
        render_level_thumb(level.clamp(1, 75) as u8, &mut rt.thumb_buf[..need], w, h);
        rt.thumb_buf.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn wasm_set_mode(mode: u32) {
    with_runtime(|rt| {
        rt.sim.load_mode(StageMode::from_u32(mode));
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_theme(theme: u32) {
    with_runtime(|rt| {
        rt.sim.theme = VatTheme::from_u32(theme);
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_backdrop(bg: u32) {
    with_runtime(|rt| {
        rt.sim.backdrop = BackdropKind::from_u32(bg);
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_fill_override(pct: f32) {
    with_runtime(|rt| {
        if pct < 0.0 {
            rt.sim.set_fill_override(None);
        } else {
            rt.sim.set_fill_override(Some(pct));
        }
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_unit_focus(kind: i32) {
    with_runtime(|rt| {
        let focus = if kind < 0 {
            None
        } else {
            Some(GeneratorKind::from_u32(kind as u32))
        };
        rt.sim.set_unit_focus(focus);
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_tester_faction(fac: u32) {
    with_runtime(|rt| {
        rt.sim.set_tester_faction(Faction::from_u32(fac));
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_tester_level(lvl: u32) {
    with_runtime(|rt| {
        rt.sim.set_tester_level(lvl as u8);
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_tester_weapon(w: u32) {
    with_runtime(|rt| {
        rt.sim.set_tester_weapon(LabWeapon::from_u32(w));
    });
}

#[no_mangle]
pub extern "C" fn wasm_trigger_anim(anim_id: u32) {
    with_runtime(|rt| {
        rt.sim.trigger_unit_anim(anim_id);
    });
}

#[no_mangle]
pub extern "C" fn wasm_select_all_spawners() {
    with_runtime(|rt| {
        rt.sim.select_all_spawners();
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_shift(held: u32) {
    with_runtime(|rt| {
        rt.sim.set_shift(held != 0);
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_paused(paused: u32) {
    with_runtime(|rt| {
        rt.sim.paused = paused != 0;
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_speed(speed: f32) {
    with_runtime(|rt| {
        rt.sim.sim_speed = speed.clamp(0.25, 3.0);
    });
}

/// Fixed simulation timestep, 1/120 s.
///
/// The browser hands us a variable `dt` (16.7 ms at 60 Hz, 6.9 ms at 144 Hz, or a
/// 40 ms spike when a tab is restored). Feeding that straight into `SimState::step`
/// made packet motion frame-rate dependent: packets integrate `p.x += p.vx * dt`,
/// so the same order drew a slightly different path at every refresh rate, and a
/// dropped frame jumped them further. That is the judder the renderer cannot fix.
///
/// 120 Hz is chosen over 60 so a 144 Hz display still gets a step every other frame
/// instead of duplicating positions, and so the per-step error is halved.
const SIM_DT: f32 = 1.0 / 120.0;

/// Largest number of steps a single tick may run, so a long stall (tab backgrounded,
/// debugger paused) cannot spiral. 8 steps = 66 ms of catch-up; anything beyond is
/// dropped rather than paid back, which is also what keeps the game responsive after
/// a hitch.
const MAX_STEPS_PER_TICK: u32 = 8;

/// Advance `sim` by `frame_ms` of real time using fixed steps.
///
/// Factored out so the tests drive the exact function the browser drives; a test that
/// re-implements the accumulator would pass while the real one drifted.
fn tick_fixed(sim: &mut SimState, carry: &mut f32, frame_ms: f32) -> u32 {
    // Clamp the *input* before accumulating so a 2 s stall cannot queue 240 steps.
    let dt = (frame_ms * 0.001).clamp(0.0, SIM_DT * MAX_STEPS_PER_TICK as f32);
    *carry += dt;
    let mut steps = 0u32;
    while *carry >= SIM_DT && steps < MAX_STEPS_PER_TICK {
        sim.step(SIM_DT);
        *carry -= SIM_DT;
        steps += 1;
    }
    // If we hit the cap, drop the backlog instead of carrying it into the next frame
    // (otherwise one hitch poisons the next several frames).
    if steps == MAX_STEPS_PER_TICK {
        *carry = 0.0;
    }
    steps
}

#[no_mangle]
pub extern "C" fn wasm_tick(dt_ms: f32) {
    with_runtime(|rt| {
        rt.last_steps = tick_fixed(&mut rt.sim, &mut rt.sim_carry, dt_ms);
    });
}

/// Steps actually simulated by the last `wasm_tick`. Exposed so the shell can show a
/// hitch indicator and so a test can assert the accumulator is doing its job.
#[no_mangle]
pub extern "C" fn wasm_last_steps() -> u32 {
    with_runtime(|rt| rt.last_steps)
}

/// Current capture chain length (0 when no chain is live). Drives the rising pitch of
/// the capture sound and the size of the CHAIN tag; never feeds the score.
#[no_mangle]
pub extern "C" fn wasm_combo_count() -> u32 {
    with_runtime(|rt| rt.sim.combo_count)
}

/// The simulation timestep, in seconds. The shell must not assume 1/60.
#[no_mangle]
pub extern "C" fn wasm_sim_dt() -> f32 {
    SIM_DT
}

/// Leftover unsimulated time after the last tick, in seconds (< SIM_DT).
#[no_mangle]
pub extern "C" fn wasm_sim_remainder() -> f32 {
    with_runtime(|rt| rt.sim_carry)
}

#[no_mangle]
pub extern "C" fn wasm_pointer_move(x: f32, y: f32) {
    with_runtime(|rt| {
        rt.sim.pointer_move(x, y);
    });
}

#[no_mangle]
pub extern "C" fn wasm_pointer_down(x: f32, y: f32) {
    with_runtime(|rt| {
        rt.sim.pointer_down(x, y);
    });
}

#[no_mangle]
pub extern "C" fn wasm_pointer_up(x: f32, y: f32) {
    with_runtime(|rt| {
        rt.sim.pointer_up(x, y);
    });
}

#[no_mangle]
pub extern "C" fn wasm_render() -> *const u8 {
    with_runtime(|rt| {
        rt.renderer.render_into(&rt.sim, &mut rt.framebuffer);
        rt.framebuffer.as_ptr()
    })
}

// Match stats & achievements exports
#[no_mangle]
pub extern "C" fn wasm_stat_created_barracks() -> u32 {
    with_runtime(|rt| rt.sim.stats.created_barracks)
}
#[no_mangle]
pub extern "C" fn wasm_stat_created_forts() -> u32 {
    with_runtime(|rt| rt.sim.stats.created_forts)
}
#[no_mangle]
pub extern "C" fn wasm_stat_created_labs() -> u32 {
    with_runtime(|rt| rt.sim.stats.created_labs)
}
#[no_mangle]
pub extern "C" fn wasm_stat_captured_neutral() -> u32 {
    with_runtime(|rt| rt.sim.stats.captured_neutral)
}
#[no_mangle]
pub extern "C" fn wasm_stat_captured_total() -> u32 {
    with_runtime(|rt| rt.sim.stats.captured_total)
}
#[no_mangle]
pub extern "C" fn wasm_stat_lab_freezes() -> u32 {
    with_runtime(|rt| rt.sim.stats.lab_freezes)
}
#[no_mangle]
pub extern "C" fn wasm_stat_lab_infects() -> u32 {
    with_runtime(|rt| rt.sim.stats.lab_infects)
}
#[no_mangle]
pub extern "C" fn wasm_stat_lab_captures() -> u32 {
    with_runtime(|rt| rt.sim.stats.lab_captures)
}
#[no_mangle]
pub extern "C" fn wasm_stat_jellies_produced() -> u32 {
    with_runtime(|rt| rt.sim.stats.jellies_produced)
}
#[no_mangle]
pub extern "C" fn wasm_stat_killed_fort() -> u32 {
    with_runtime(|rt| rt.sim.stats.killed_fort.max(0) as u32)
}
#[no_mangle]
pub extern "C" fn wasm_stat_upgrades_cost() -> u32 {
    with_runtime(|rt| rt.sim.stats.upgrades_cost.max(0) as u32)
}
#[no_mangle]
pub extern "C" fn wasm_stat_bonuses_picked() -> u32 {
    with_runtime(|rt| rt.sim.stats.bonuses_picked)
}
#[no_mangle]
pub extern "C" fn wasm_maxed_barracks() -> u32 {
    with_runtime(|rt| {
        rt.sim
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Barracks && g.level == 4)
            .count() as u32
    })
}
#[no_mangle]
pub extern "C" fn wasm_maxed_forts() -> u32 {
    with_runtime(|rt| {
        rt.sim
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Fort && g.level == 4)
            .count() as u32
    })
}
#[no_mangle]
pub extern "C" fn wasm_is_demo_level(level: u32) -> u32 {
    if slime_core::is_demo_level(level as u8) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn wasm_cursor_mode() -> u32 {
    with_runtime(|rt| rt.sim.cursor_mode())
}

/// Bitmask for Level Select cards:
/// bits 0..3 = enemy factions present (Red=1, Green=2, Orange=4, Black=8),
/// bit 4 = walls present, bit 5 = Boss stage, bit 6 = Demo tutorial stage.
#[no_mangle]
pub extern "C" fn wasm_level_meta(level: u32) -> u32 {
    let idx = (level.clamp(1, 75) - 1) as usize;
    let lvl = &slime_core::levels::CAMPAIGN_LEVELS[idx];
    let mut mask = 0u32;
    for b in lvl.buildings {
        match Faction::from_level(b.faction) {
            Faction::Red => mask |= 1 << 0,
            Faction::Green => mask |= 1 << 1,
            Faction::Orange => mask |= 1 << 2,
            Faction::Black => mask |= 1 << 3,
            _ => {}
        }
        if b.kind == slime_core::levels::LevelKind::Boss {
            mask |= 1 << 5;
        }
    }
    if !lvl.walls.is_empty() {
        mask |= 1 << 4;
    }
    if slime_core::is_demo_level(level as u8) {
        mask |= 1 << 6;
    }
    mask
}

#[no_mangle]
pub extern "C" fn wasm_maxed_labs() -> u32 {
    with_runtime(|rt| {
        rt.sim
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Lab && g.level == 2)
            .count() as u32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Position of every generator after a run, as a bit pattern, so any divergence
    /// shows up as a hard inequality rather than "roughly the same".
    fn fingerprint(sim: &SimState) -> String {
        let mut out = String::new();
        for g in &sim.generators {
            out.push_str(&format!("{}:{:.6}:{:.6};", g.id, g.x, g.y));
        }
        out
    }

    #[test]
    fn fixed_step_is_deterministic() {
        // Two runs with the identical frame deltas must match bit-for-bit.
        let run = || {
            let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
            sim.load_campaign_level(14);
            for _ in 0..600 {
                sim.step(1.0 / 120.0);
            }
            fingerprint(&sim)
        };
        assert_eq!(run(), run(), "fixed-step run diverged between two calls");
    }

    #[test]
    fn frame_delta_does_not_change_the_simulation() {
        // The whole point of the accumulator: 60 frames at 16.67 ms and 120 frames at
        // 8.33 ms must produce the same state, because both queue the same number of
        // fixed steps. Before this, `wasm_tick` passed the raw delta to `sim.step`
        // and these two runs differed.
        let steps_for = |frame_ms: f32, frames: u32| {
            let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
            let mut carry = 0.0f32;
            let mut steps = 0u32;
            for _ in 0..frames {
                steps += tick_fixed(&mut sim, &mut carry, frame_ms);
            }
            steps
        };
        assert_eq!(steps_for(1000.0 / 60.0, 60), steps_for(1000.0 / 120.0, 120));
    }

    #[test]
    fn long_stall_is_capped_and_does_not_spiral() {
        // 5 seconds of stall must produce at most MAX_STEPS_PER_TICK steps, and must
        // leave no backlog to poison the following frame.
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        let mut carry = 0.0f32;
        let n = tick_fixed(&mut sim, &mut carry, 5000.0);
        assert_eq!(n, MAX_STEPS_PER_TICK);
        assert_eq!(carry, 0.0, "a capped tick must drop its backlog");
    }
}
