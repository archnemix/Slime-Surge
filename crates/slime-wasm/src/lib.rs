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

#[no_mangle]
pub extern "C" fn wasm_tick(dt_ms: f32) {
    with_runtime(|rt| {
        rt.sim.step((dt_ms * 0.001).clamp(0.0, 0.05));
    });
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
