## DESKTOP_ARCHITECTURE — making Slime Surge a real desktop app

> Finding: `crates/slime-app` is **not an app**. It is `main()` → `--render-showcase <dir>` → write
> PNGs and exit, or (no args) print a message and render into `ci-out/`. There is no window, no
> event loop, no audio device, no save directory, no input. The only playable surface is the
> browser harness. Fixing this is Phase D work; this document is the specification.

### 1. Target matrix

| Target | Backend | Binary size goal | Startup goal |
| --- | --- | --- | --- |
| Windows x64 (primary desktop) | `winit` + `softbuffer` (CPU blit) | ≤ 6 MB | ≤ 250 ms cold, ≤ 80 ms warm |
| macOS arm64 + x64 | `winit` + `metal` or `softbuffer` | ≤ 7 MB | ≤ 300 ms |
| Linux x64 | `winit` + `softbuffer` (X11/Wayland) | ≤ 5 MB | ≤ 250 ms |
| Web harness *(debug viewer, not a product target)* | `wasm-bindgen`-free C ABI + canvas | ≤ 700 KB wasm | ≤ 1.5 s first paint |
| Headless CI | `tiny-skia` PNG + hash | n/a | must match native pixels |

Rule: **one renderer, many presenters.** `slime-render` produces a 1024×640 RGBA buffer. A presenter
is ~100 lines that puts that buffer on a screen (`softbuffer`), in a PNG (`tiny-skia`), or in a
canvas (WASM). Presenters may not touch game state.

### 2. Recommended stack (and why)

#### 2.1 Windowing: `winit`
* Cross-platform, no `unsafe` in user code beyond presenters, works with softbuffer.
* Gives us IME, DPI scale, gamepad (`gilrs`), clipboard, drag-and-drop (replay files!).
* Rejected: `egui` (window manager UI framework, wrong tool for a game board), `sdl2` (C dep,
  licensing fine but adds build friction), `tao` (Tauri, webview-oriented).

#### 2.2 Presentation: `softbuffer` first, `wgpu` later
* The renderer is a **software rasteriser that already produces the final pixels**. `softbuffer`
  paints those pixels via `XShm`/`DIB`/`CGContext` — this is a *copy*, not a redraw, and costs
  ~1–2 ms on 1024×640 which is fine at 60 fps.
* If we later want 1440p/4K, we scale at presentation (nearest/bilinear) or add a `wgpu` presenter
  that uploads the same RGBA as a texture (see OPTIMIZATION §P3-2). No gameplay/render change.
* Rejected now: full GPU renderer (`wgpu` shape/text pipeline) — weeks of work, and the software
  renderer's *look* is the product's identity today.

#### 2.3 Audio: `cpal` + `kira` (or `rodio`)
* Need: 2D positional-ish mixing, pitch jitter per packet, music ducking, device selection, low
  latency (~20 ms), no clicks on suspend/resume.
* `kira` gives mixer tracks, effects (we need ducking + low-pass for pause), clock-synced tweens.
* Keep the **same SFX pool semantics** as `web/js/audio.js` (cooldowns, jitter, volume) so desktop
  and harness sound identical; move that config out of JS into `assets/audio/manifest.json` so both
  shells read the same table. (Today the table lives only in JS — duplication risk.)
* Audio must decode in the background at startup (OGG/MP3 via `lewton`/`symphonia`), never on the
  first click.

#### 2.4 Persistence
* `directories` crate → `%APPDATA%/SlimeSurge` (Win), `~/Library/Application Support/SlimeSurge`
  (mac), `~/.local/share/slime-surge` (Linux).
* One **versioned, migration-aware** save file: `save.json` + `save.backup.json`. The web harness
  keeps using `localStorage` with the *same schema* (`SAVE_KEY` version bump rule). Save schema is
  documented in `GAME_FEATURES.md` §8.
* Replays: `replays/<level>-<seed>-<date>.slime` (JSON, input log; see TESTING §4).
* Settings separate from progress (`settings.json`), so "reset progress" never nukes keybinds.

#### 2.5 Packaging & updates
* **Windows:** portable ZIP + an optional Inno Setup installer. Code signing is a *later* cost; until
  then the portable ZIP avoids SmartScreen SmartScreen-heuristics surprises in a dev loop.
* **macOS:** ad-hoc signed `.app` in a ZIP; notarisation later. Note: unsigned apps require
  right-click → Open — document it in README.
* **Linux:** `tar.gz` + a `.desktop` file; AppImage later.
* **Auto-update:** don't write an updater in year one. Ship a "check for updates" that opens the
  latest GitHub Release page (a `releases/latest` API call). An updater binary is its own security
  surface; postpone (BACKLOG).
* **The web harness** is deployed from CI (Pages or release assets) and shows its build stamp
  (ADR-0001 §3). Add a tiny `build-info.json` emitted by CI: `{commit, date, wasm_sha}`; the harness
  fetches it to display the badge and detect stale pages to reload.

#### 2.6 File/module layout after the desktop work

```
crates/
  slime-core/        unchanged (rules; no_std-friendly goal for later)
  slime-render/      unchanged (pixels)
  slime-platform/    NEW: window, event loop, presenters, audio, saves, settings
  slime-app/         thin main(): parse CLI, choose presenter (native | headless), run
  slime-wasm/        thin: C ABI → slime-core + slime-render (same as today, hardened)
web/                 harness only: HTML/CSS/JS shell, build-info badge, auto-reload
tools/               NEW: asset pipeline (font subset, bg downscale), replay verifier, harness deploy
```

`slime-platform` is the only crate allowed to depend on OS APIs; `slime-core` stays pure and
`slime-render` stays pure, which is what makes native/headless parity feasible. The WASM crate is a
**thin, disposable debug adapter** over the same pure crates: it must stay small, may lag a phase
behind, and may be broken for a day without blocking a release.

### 3. Native app loop (specification)

```
main():
  parse args (--replay, --level N, --window-size, --render-showcase DIR, --bench-sim)
  load settings.json + save.json (with migration)
  create window (winit), request 60 Hz present (vsync) + frame pacing
  spawn audio thread (kira), preload manifest assets in background
  SimClock::new()                        ← fixed step accumulator (see OPTIMIZATION §P0-1)
  loop:
    poll events → translate to `InputEvent` (shared enum with WASM!)
    fixed steps: while acc >= 1/60: sim.step(1/60); acc -= 1/60
    render: slime-render::render_into(&sim, &mut frame)
    present: softbuffer copy (dirty-rect aware later)
    housekeeping: save on state change (debounced 2 s), audio events from sim bitmask
```

**Input parity requirement:** define `slime-core::input::InputEvent` (pointer move/down/up, hover,
key actions, speeds, selections) and have *both* shells translate OS/browser events into it. Today
the web shell calls seven ad-hoc `wasm_*` functions; unify them into one `wasm_input(ev)` ABI so the
desktop can reuse the exact same semantics and tests can replay event logs.

### 4. Frame pacing & latency on desktop

* **VSync on, frame pacing measured**, not assumed: use `winit`'s `RequestRedraw` + a monotonic
  clock, target `16.666 ms`; if the presenter reports a missed vblank, *drop* to the accumulator's
  next step instead of spiralling (already the fixed-step design).
* **Input-to-photon target ≤ 50 ms** in a 60 Hz game: current architecture (event → sim step →
  render → present) is fine; don't add double buffering of *input*.
* **120 Hz support:** presentation can interpolate positions for display only (renderer gets
  `alpha = acc / step` and lerps packet positions) — a small, deterministic-safe addition
  (see OPTIMIZATION §P3-4).
* **Window scaling:** game is 1024×640 logical. Presenter scales to any window size with aspect
  preservation + letterbox. Optional "crisp" (nearest) vs "smooth" (bilinear) toggle — default
  smooth; the art is painterly.
* **Fullscreen / borderless:** `F11`, remembered in settings.
* **DPI:** render at logical 1024×640 always; presenter handles scale factor. Never render at
  2× then downscale (wasted fill rate).

### 5. CLI surface (headless stays first-class)

```
slime-app                        # play (native window)
slime-app --render-showcase DIR  # 9 CI screenshots (existing behaviour, keep)
slime-app --render-level N --after SECONDS --out FILE.png
slime-app --bench-sim [--levels 1,45,75] [--packets 200]
slime-app --replay FILE.slime --verify        # returns hash, exit 0/1 (CI)
slime-app --record FILE.slime --script FILE.json
slime-app --skirmish seed=42,factions=3,personalities=turtle+swarm --render-frame
```

Every non-window mode must run **without a display server** (CI requirement) and produce
deterministic bytes.

### 6. Task checklist (Phase D, step-by-step)

| # | Task | Done when |
| --- | --- | --- |
| D-1 | `slime-platform` skeleton + `winit` window showing a static frame | window opens on all 3 OSes (CI builds, manual smoke test) |
| D-2 | Fixed-step clock wired into the desktop loop | 2 h soak at 2× speed: CPU flat, no drift vs headless hash |
| D-3 | Presenter with aspect-preserving scale + letterbox | resizing the window keeps 16:10 and crisp art |
| D-4 | `InputEvent` unification (core enum, both shells) | web still plays identically; `--replay` reproduces a web session |
| D-5 | Native audio via `kira` using shared manifest | sounds match harness; no first-click hitch |
| D-6 | Save/settings in platform dirs + migration test | delete-corrupt-save test recovers gracefully |
| D-7 | Fullscreen/DPI/scaling settings | settings persist; no layout break at 125 %/150 % |
| D-8 | Gamepad via `gilrs` mapping to `InputEvent` | playable with only a controller |
| D-9 | Packaging scripts (zip/installer) in CI | downloadable artifact per tagged build |
| D-10 | Harness: build stamp + auto-reload + stale-cache detection | badge shows commit; pushing to `main` shows the new build without a hard refresh |
| D-11 | `--replay --verify` in CI for all three targets | hashes equal; failure is loud |
| D-12 | Remove `ci-out/` commits; publish harness + screenshots as artifacts | repo shrinks; preview still serves latest |

### 7. What "streaming the app" means concretely (harness)

The user asked for a way to *test the real app without recompiling*. The harness already runs the
real `slime-core` + `slime-render` — that part is right. To make it a trustworthy mirror:

1. **Build stamp in-game** (`build abc1234 · 2026-12-07` in the corner badge) — proves *which* build
   you're looking at.
2. **Auto-refresh on new build**: poll `build-info.json` every 60 s while on the menu (never during a
   match), show a "new build available — reload" pill instead of yanking the page.
3. **Same inputs**: add on-screen keyboard hints so the harness teaches the *desktop* controls.
4. **Same saves**: export/import save file buttons (JSON download/upload) so progress moves between
   desktop app and harness. `localStorage` stays the harness default.
5. **Performance overlay** (`F3`): sim ms, render ms, present ms, frame budget bar — so the user can
   verify optimisation claims on their own hardware from the harness.
6. **No gameplay divergence**: a CI job replays a recorded harness session through the native
   binary and compares hashes (D-11). If it ever differs, CI fails before the user sees it.