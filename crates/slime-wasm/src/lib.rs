use std::cell::RefCell;

use slime_core::{SimState, StageMode, VatTheme, CANVAS_H, CANVAS_W};
use slime_render::Renderer;

struct AppRuntime {
    sim: SimState,
    renderer: Renderer,
    framebuffer: Vec<u8>,
}

thread_local! {
    static STATE: RefCell<Option<AppRuntime>> = const { RefCell::new(None) };
}

fn with_runtime<R>(f: impl FnOnce(&mut AppRuntime) -> R) -> R {
    STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        if borrow.is_none() {
            *borrow = Some(AppRuntime {
                sim: SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate),
                renderer: Renderer::new(),
                framebuffer: vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize],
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
        rt.sim = SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate);
    });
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
