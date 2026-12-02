use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use slime_core::{
    BackdropKind, Faction, GeneratorKind, LabWeapon, RadialAction, SimState, StageMode, VatTheme,
    CANVAS_H, CANVAS_W,
};
use slime_render::Renderer;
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

    // 1. Example Level (Easy Emerald, Bg Primary): selected Pod + active surge + Lab Cryo bubbles + barrier
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.send_units(0, 4, 0.5);
        sim.send_units(7, 4, 0.5);
        for _ in 0..24 {
            sim.step(0.05);
        }
        sim.selected_ids = vec![1];
        sim.selected_id = Some(1);
        sim.radial_anim = 1.0;
        sim.pointer_x = 405.0;
        sim.pointer_y = 128.0;
        render_png(&mut renderer, &sim, &out_dir.join("01_example_level_easy.png"));
    }

    // 2. Example Level (Mid Deep-Sea Blue, Bg Secondary / image-6) with background-matched pedestals!
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::MidDeepSea);
        sim.backdrop = BackdropKind::Secondary;
        sim.execute_radial_action(1, RadialAction::BuildFort);
        sim.send_units(0, 6, 0.5);
        for _ in 0..16 {
            sim.step(0.05);
        }
        sim.selected_ids = vec![3];
        sim.selected_id = Some(3);
        sim.radial_anim = 1.0;
        render_png(&mut renderer, &sim, &out_dir.join("02_example_level_mid_bg2.png"));
    }

    // 3. Complete Unit & Tier Matrix (Pod, Spawner L0-L4, Fort L0-L4, Lab Cryo/Toxic/Surge, Boss)
    {
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::EasyAqua);
        for _ in 0..18 {
            sim.step(0.05);
        }
        render_png(&mut renderer, &sim, &out_dir.join("03_all_units_matrix.png"));
    }

    // 4. Isolated Single-Unit 1.85x Zoomed: Crenellated Fort firing Crystal Bolt on Hard Violet
    {
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::HardViolet);
        sim.set_tester_faction(Faction::Blue);
        sim.set_tester_level(3);
        sim.set_unit_focus(Some(GeneratorKind::Fort));
        sim.trigger_unit_anim(2); // Fort crystal bolt fire
        for _ in 0..7 {
            sim.step(0.045);
        }
        render_png(&mut renderer, &sim, &out_dir.join("04_isolated_fort_anim.png"));
    }

    // 5. Isolated Single-Unit 1.85x Zoomed: Red Lab keeping Red liquid while emitting Toxic lime bubbles!
    {
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::EasyEmerald);
        sim.set_tester_faction(Faction::Red);
        sim.set_tester_level(2);
        sim.set_tester_weapon(LabWeapon::Infect);
        sim.set_unit_focus(Some(GeneratorKind::Lab));
        sim.trigger_unit_anim(3);
        for _ in 0..8 {
            sim.step(0.05);
        }
        render_png(&mut renderer, &sim, &out_dir.join("05_isolated_lab_bubbles.png"));
    }

    // 6. All Factions + Crowned Boss Overlord on Hard Crimson
    {
        let mut sim = SimState::new(StageMode::FactionsShowcase, VatTheme::HardCrimson);
        for _ in 0..14 {
            sim.step(0.05);
        }
        render_png(&mut renderer, &sim, &out_dir.join("06_factions_hard_crimson_boss.png"));
    }

    // Hot-loop cached-frame benchmark (steady-state 120 frames on cached scene!)
    {
        let mut sim = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        sim.send_units(0, 4, 0.5);
        let mut buf = vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize];
        renderer.render_into(&sim, &mut buf); // warm bake cache
        let t0 = Instant::now();
        for _ in 0..120 {
            sim.step(0.016);
            renderer.render_into(&sim, &mut buf);
        }
        let avg_ms = (t0.elapsed().as_secs_f64() * 1000.0) / 120.0;
        println!("Steady-state cached frame benchmark: {:.3} ms / frame", avg_ms);
    }
}

#[cfg(feature = "desktop")]
fn run_desktop() {
    use std::num::NonZeroU32;
    use std::rc::Rc;
    use winit::application::ApplicationHandler;
    use winit::event::{ElementState, MouseButton, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
    use winit::keyboard::{KeyCode, PhysicalKey};
    use winit::window::{Window, WindowAttributes, WindowId};

    struct DesktopApp {
        window: Option<Rc<Window>>,
        context: Option<softbuffer::Context<Rc<Window>>>,
        surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
        sim: SimState,
        renderer: Renderer,
        rgba_buf: Vec<u8>,
        last_frame: Instant,
    }

    impl ApplicationHandler for DesktopApp {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.window.is_none() {
                let attrs = WindowAttributes::default()
                    .with_title("Slime-Surge")
                    .with_inner_size(winit::dpi::LogicalSize::new(CANVAS_W, CANVAS_H))
                    .with_resizable(false);
                let win = Rc::new(el.create_window(attrs).expect("create window"));
                let ctx = softbuffer::Context::new(win.clone()).expect("softbuffer context");
                let mut surf =
                    softbuffer::Surface::new(&ctx, win.clone()).expect("softbuffer surface");
                surf.resize(
                    NonZeroU32::new(CANVAS_W).unwrap(),
                    NonZeroU32::new(CANVAS_H).unwrap(),
                )
                .unwrap();
                self.window = Some(win);
                self.context = Some(ctx);
                self.surface = Some(surf);
            }
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
            match ev {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::CursorMoved { position, .. } => {
                    self.sim.pointer_move(position.x as f32, position.y as f32);
                }
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Left,
                    ..
                } => {
                    let px = self.sim.pointer_x + slime_core::STAGE_OFFSET_X;
                    let py = self.sim.pointer_y + slime_core::STAGE_OFFSET_Y;
                    self.sim.pointer_down(px, py);
                }
                WindowEvent::MouseInput {
                    state: ElementState::Released,
                    button: MouseButton::Left,
                    ..
                } => {
                    let px = self.sim.pointer_x + slime_core::STAGE_OFFSET_X;
                    let py = self.sim.pointer_y + slime_core::STAGE_OFFSET_Y;
                    self.sim.pointer_up(px, py);
                }
                WindowEvent::KeyboardInput { event, .. }
                    if event.state == ElementState::Pressed =>
                {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        match code {
                            KeyCode::Digit1 => self.sim.load_mode(StageMode::InteractiveArena),
                            KeyCode::Digit2 => self.sim.load_mode(StageMode::GeneratorFillLab),
                            KeyCode::Digit3 => self.sim.load_mode(StageMode::FactionsShowcase),
                            KeyCode::Digit4 => self.sim.load_mode(StageMode::MenuPreview),
                            KeyCode::Digit5 => self.sim.load_mode(StageMode::VictoryPreview),
                            KeyCode::Space => self.sim.select_all_spawners(),
                            KeyCode::KeyT => {
                                let next = (self.sim.theme as u32 + 1) % 5;
                                self.sim.theme = VatTheme::from_u32(next);
                            }
                            KeyCode::KeyB => {
                                let next = (self.sim.backdrop as u32 + 1) % 2;
                                self.sim.backdrop = BackdropKind::from_u32(next);
                            }
                            KeyCode::KeyR => self.sim.load_mode(self.sim.mode),
                            _ => {}
                        }
                    }
                }
                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = now.duration_since(self.last_frame).as_secs_f32();
                    self.last_frame = now;
                    self.sim.step(dt);
                    self.renderer.render_into(&self.sim, &mut self.rgba_buf);
                    if let Some(surf) = &mut self.surface {
                        if let Ok(mut buf) = surf.buffer_mut() {
                            for (dst, src) in buf.iter_mut().zip(self.rgba_buf.chunks_exact(4)) {
                                *dst = ((src[0] as u32) << 16)
                                    | ((src[1] as u32) << 8)
                                    | (src[2] as u32);
                            }
                            let _ = buf.present();
                        }
                    }
                }
                _ => {}
            }
        }

        fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
    }

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = DesktopApp {
        window: None,
        context: None,
        surface: None,
        sim: SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald),
        renderer: Renderer::new(),
        rgba_buf: vec![0u8; (CANVAS_W * CANVAS_H * 4) as usize],
        last_frame: Instant::now(),
    };
    event_loop.run_app(&mut app).unwrap();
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

    #[cfg(feature = "desktop")]
    {
        run_desktop();
    }

    #[cfg(not(feature = "desktop"))]
    {
        eprintln!("Running headless showcase into ci-out/screenshots");
        run_showcase(PathBuf::from("ci-out/screenshots"));
    }
}
