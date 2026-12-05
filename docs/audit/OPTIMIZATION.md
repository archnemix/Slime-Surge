## OPTIMIZATION — exhaustive register (P0–P4), with budgets and verification

Every item has: **ID · area · symptom today · root cause · fix · expected gain · risk · verify**.
Items are grouped by priority (P0 = do first, biggest win / lowest risk). Numbers in *gain* are
estimates anchored on the CI baseline (3.79 ms/frame native; 1.65 MB wasm of which 1.27 MB data;
~9 text passes per outlined number; full-screen `putImageData` per frame on web).

**Golden rule:** no optimisation lands without a *measured before/after*. `slime-app --bench-sim`,
the CI frame benchmark, and the F3 overlay (desktop + harness) are the instruments.

---

### P0 — Correctness & measurement (these make everything else provable)

#### P0-1 · Fixed-step simulation clock (correctness bug, not just perf)
*Symptom:* `SimState::step(dt)` does `let dt = (dt * self.sim_speed).clamp(0.0, 0.08)` — the clamp is
applied **after** the speed multiply. At 2× speed on a 30 fps machine, requested step = 0.066 s →
clamped to 0.08 (ok), but at 4× (future) or during a hitch the game *silently slows*; also frame-rate
changes alter production/combat tick alignment. Two machines can get different results.
*Fix:* `FixedClock { acc: f64, step: 1/60.0, max_steps: 8 }`; `while acc >= step { sim.step_fixed(step);
acc -= step; }` where `step_fixed` takes dt as **constant**; `sim_speed` changes how many steps are
consumed (`speed=2 → consume 2 steps per frame`). Rendering may interpolate (`alpha`) later.
*Gain:* determinism + honest speed toggle + no time loss under load. Unlocks replays (P0-4).
*Risk:* low; existing tests call `step(dt)` — keep `step()` as the accumulator wrapper and add
`step_fixed` for tests.
*Verify:* unit test: same input script at fake dt sequences [16.6 ms] vs [33.3 ms] → same hash.

#### P0-2 · Scene-dirty flag instead of per-frame bake hashing
*Symptom:* `Renderer::current_bake_key()` hashes all generators **and walls** every frame (FNV over
~15–40 entries) to decide the baked background is valid. Pure waste: 60–240 hash steps/frame.
*Fix:* `Renderer::mark_scene_dirty()` called by loaders/mode switches/unit-tester mutations; bake key
only computed in `ensure_baked_bg` when dirty.
*Gain:* small CPU (≈0.05–0.15 ms/frame), but removes a scaling trap (hash cost grows with unit count).
*Risk:* a missed dirty call shows a stale background → add a debug assert in tests that compares the
hash to the cached key for 1 frame in debug builds.
*Verify:* `--bench-sim`/render bench delta; debug assert catches regressions.

#### P0-3 · Parity referee (native ↔ wasm ↔ CI)
*Symptom:* nothing proves the WASM build behaves like the native build. Visual and sim drift can
ship silently.
*Fix:* `SimState::hash() -> u64` (FNV-1a over gameplay fields only, excluding visual timers);
`wasm_frame_hash()` export; a scripted-scenario harness (10 scenarios: L1 tutorial, L14 walls,
L45 boss, orb landing, lab brew, freeze/infect/capture, wall maze, AI lock-on, fort volley,
scoring/par). Native prints `scenario:hash`; a Node script runs the same scenarios in the harness and
compares. CI job fails on mismatch.
*Gain:* *enables* all later optimisation work safely. Zero runtime cost.
*Risk:* none (test-only).
*Verify:* this job is the verification.

#### P0-4 · Replay format + verifier (cheap because of P0-1)
*Symptom:* deterministic sim but no way to prove/reuse it; bug reports can't be reproduced.
*Fix:* record input events (pointer, keys, speed changes, seed) at fixed step; `.slime` JSON
`{version, level, seed, events:[{step, ev}]}`. `--replay FILE --verify` re-simulates and prints the
final hash + score. Golden replays in CI.
*Gain:* bug reproducibility, replay feature (GAME_FEATURES), regression detection of *feel* changes.
*Risk:* event enum drift → versioned format.
*Verify:* CI replays 5 golden files; hashes stable across runs/targets.

#### P0-5 · Frame-time instruments in both shells
*Symptom:* we have CI timings but no in-game measurement; users can't verify.
*Fix:* F3 overlay: sim ms, render ms, present ms, steps/frame, entity counts, text-draws/frame,
and a rolling 120-frame p50/p95. Harness exports via `wasm_perf()`; desktop prints to stderr too.
*Gain:* every later optimisation is measurable on the user's hardware.
*Risk:* overlay itself must be cheap (draw once per 10 frames).
*Verify:* numbers appear in harness and desktop.

#### P0-6 · CI perf guards
*Symptom:* no budget enforcement; regressions ship.
*Fix:* CI fails if (a) wasm size grows > 10 %, (b) sim bench for L45/L75 exceeds `2.0 ms`, (c) render
bench p95 exceeds `8 ms`, (d) golden hashes change (unless `.ci/golden-update` marker present).
*Gain:* keeps the "highly optimised" promise honest.
*Verify:* the guards themselves.

---

### P1 — Biggest wins (CPU, memory, bundle)

#### P1-1 · Bundle diet: 1.65 MB → ≤ 700 KB
*Symptom:* wasm is 77 % data. Breakdown (measured): DejaVu font **692 KB**, 5 chapter JPEGs
**279 KB** (embedded), 30 sprite PNGs **233 KB**, code+data ≈ 0.38 MB.
*Fix (in order):*
1. **Font subset** to ASCII + `·★↑↓←→` at 5 sizes of *vector* font in the TTF: target ≤ 60 KB
   (**−630 KB**). Tool: `pyftsubset` in CI (`tools/subset_font.py`), output committed.
2. **Backgrounds**: embed 512×320 (≈ 70 KB total) and upscale smoothly for board backgrounds; full
   res stays for web menus (HTTP) and desktop (fs). (**−200 KB**)
3. Sprite PNGs: re-encode with `oxipng -Oz` (**−60–90 KB**), or lossless WebP if decoder cost is
   acceptable (measure decode at startup!).
4. Code: `wasm-opt -Oz --strip-debug` (already), `panic=abort` (already), remove `format!` in hot
   paths (P2-3), `opt-level=s` → test `z` for size vs `s` for speed trade-off.
*Gain:* wasm ≈ 600–700 KB (**−60 %**), first-paint −40 %, memory −1 MB.
*Risk:* font subsetting misses a glyph → fallback path + CI glyph-coverage assertion (scan all
`&'static str` UI strings, assert every char is in the subset).
*Verify:* size guard P0-6; glyph coverage test.

#### P1-2 · Text rendering: atlas instead of per-glyph fontdue draws
*Symptom:* outlined numbers = 9 full text passes; 855 glyphs pre-warmed at startup (cold-start cost,
especially WASM); per-glyph `HashMap<(char,u16)>` lookups each draw.
*Fix:* build-time **glyph atlas** (R8, 5 sizes + outline variants baked) via `tools/gen_atlas.py`
using the subset TTF; runtime draws spans (`per-row copy with alpha`). Numbers get baked outline,
so 1 pass instead of 9.
*Gain:* count-badge text (V01) becomes nearly free; text-draws/frame −80 %; startup faster.
*Risk:* atlas must include all glyphs → coverage test (same as P1-1).
*Verify:* F3 "text draws/frame" counter; render bench on L45.

#### P1-3 [H] · Web present path: kill the 2.6 MB/frame round-trip *(harness-only)*

> **This item is `[H]`**: it makes the streaming debug viewer smoother. It is worth doing because the
> owner uses it constantly, but it must never delay a `[D]` desktop step. If the harness is ever
> retired, this item disappears with it.
*Symptom:* every frame JS does `new Uint8ClampedArray(memory.buffer, ptr, W*H*4)` (allocates a view
object per frame) + `putImageData` of the full frame. That's ~2.6 MB of CPU copy + full texture
upload. On integrated GPUs this alone can cost 4–8 ms.
*Fix (staged):*
1. Cache the view once; grow only if memory grows (`memory.buffer` can detach after `grow` → re-create
   only on `instance.export.memory.buffer !== cachedBuffer`).
2. **Dirty rects**: `wasm_render()` returns a packed list of changed rects (renderer tracks damage:
   bounding boxes of moving entities + HUD regions). JS `putImageData(imgData, x, y, sx, sy, sw, sh)`
   per rect. Static frames → 0 uploads.
3. If still not enough: **WebGL/WebGL2 canvas** — upload the RGBA to a texture via
   `texSubImage2D` on dirty regions, draw a full-screen quad. Scales to 1440p cheaply.
*Gain:* web p95 frame from unknown (likely 6–12 ms) to ≤ 8 ms; idle ≤ 1 ms.
*Risk:* dirty-rect bookkeeping bugs → debug mode draws full frame after rects and diffs (test).
*Verify:* browser benchmark scenario in CI + F3 overlay.

#### P1-4 · Packet spatial index & bucketed merges
*Symptom:* `merge_packets()` is O(n²) with an inner `clear_capsule_los` per candidate pair (line
intersections over all walls!). `step_packets` allocates a `Vec` of arrivals; fort targeting loops all
packets per fort.
*Fix:* uniform grid (cell 64 px) rebuilt each frame (n ≤ ~500, cheap); merge only same
`(faction,dst,src)` in the same/successor cell; fort targeting queries the grid within `FORT_RANGE`;
`arrivals` reuses a scratch Vec; bucket packets by `dst_id` for prediction and fort logic.
*Gain:* L75 worst case from O(n²+walls) to O(n·k); estimated **−0.5–2 ms** step at 200+ packets.
*Risk:* merging misses a valid pair across cell borders → check 4-neighbourhood (documented).
*Verify:* test with 500 synthetic packets asserts pairwise result matches old brute force; bench.

#### P1-5 · Allocation elimination in the sim hot path
*Symptom:* `spawned_bubbles`, `spawned_tags`, `arrivals`, `new_bolts`, `sources.to_vec()` allocate
every frame/click; `format!` + `String` for floating tags ("Captured!", "Frozen!", orb labels).
*Fix:* scratch buffers in `SimState` (cleared, not freed); tags become `enum TagText` rendered by the
renderer with `&'static str`/small fixed buffer (no heap); `send_from_sources` iterates a copy-free
snapshot (indices collected into a scratch).
*Gain:* zero steady-state allocations (measurable), less GC pressure in WASM (there is no JS GC for
Rust but allocator churn still costs).
*Risk:* low.
*Verify:* counting allocator in the bench asserts `allocs == 0` for steady-state steps.

#### P1-6 · Pathfinding & bake costs are load-time, keep them there
*Symptom:* `rebuild_path_graph()` is O(V² · walls) with node dedupe doing `.all(...)` scans (fine at
load); `generate_jelly_backdrop` writes 2.6 MB with per-pixel branches on bake; a visible hitch on
level load/mode switch (~20–40 ms inferred; CI's 21–26 ms "first render" includes it).
*Fix:* pre-bake the 5 chapter backdrops × 2 variants **offline** (build tool) into compact files; at
runtime the "bake" is a memcpy of the base + cheap organic overlay for the level number (or pre-bake
all 75 board backgrounds entirely — total ≈ 75 × ~150 KB = 11 MB → too big for web; keep 10 base
variants and blit). Move `rebuild_path_graph` into a load screen with a progress frame (> 50 ms work
must not block first present).
*Gain:* level load hitch → ≤ 1 frame; keeps worst-case frame budget.
*Verify:* startup trace; first-frame time in `--render-showcase`.

#### P1-7 · Cache derived UI data
*Symptom:* `radial_buttons_for()` rebuilt on every pointer move; `measure_text` per frame per string;
`active_bonus_badges()` builds a Vec per frame; `format!` for inspector strings per frame.
*Fix:* cache radial buttons keyed by `(id, kind, level, units, lab_state, upgrades_locked)` invalidated
on actions; cache measured text widths per string in the glyph cache; build HUD strings only when
values change (store last-shown values).
*Gain:* −0.2–0.5 ms on boards with selection/hover; fewer allocations.
*Verify:* F3 numbers while moving the mouse over a busy board.

---

### P2 — Renderer & simulation micro-optimisations (drill-down)

#### P2-1 · `fill_circle_aa` / `fill_rounded_rect_aa` are called thousands of times per frame
Ambient bubbles (~36), packet trails (3 circles/packet), shadows, rings, HUD pills, badges.
*Fix:* batch: (a) precompute span tables per radius for circles (integer radius), (b) use a
**coverage table** (256-entry alpha LUT) instead of per-pixel float sqrt, (c) draw all circles of the
same colour/alpha as a single pass over a sorted list (sprites already do this pattern).
*Gain:* fill time −30–50 %. *Verify:* render bench.

#### P2-2 · Sprite blitting: integer fast path is already used; add "atlas + one memset per row"
`composite_jelly_creature` runs per-pixel float math for the liquid fill (`sr = px/sa` divisions per
pixel!). Convert shell pixels to **premultiplied u32** at decode time; fill blend becomes integer ops.
*Gain:* creature composite −40 % (it's the heaviest per-frame raster). *Verify:* microbench.

#### P2-3 · `format!` in `draw_generator` (lab labels, stat pills, unit counts)
Unit counts as strings every frame per building; lab timer strings per frame.
*Fix:* integer-to-ascii into a stack buffer (`itoa`-style), no allocation; only rebuild when the value
changes (cache last value per generator in the renderer scratch).
*Gain:* −0.1–0.3 ms + no allocs. *Verify:* alloc counter.

#### P2-4 · Ambient bubbles & eyes: cheap but everywhere
36 bubbles each with sin/cos; eyes per creature with gaze math. Fine today; move sin/cos to a
**256-entry LUT** shared across the renderer (also saves WASM code size vs `libm`).
*Gain:* small CPU + code size. *Verify:* size guard + bench.

#### P2-5 · WASM memory: framebuffer + bake + scratch ≈ 5.2 MB
bg_baked 2.6 MB + framebuffer 2.6 MB + back glyph cache etc. `wasm_memory` starts small then grows
(causing `buffer` detach — see P1-3.1). *Fix:* bake into the framebuffer initially (one 2.6 MB buffer)
since the baked scene is recomposed every frame anyway; only keep a separate bake buffer if dirty
rects demand. *Gain:* −2.6 MB steady memory, fewer growth/reallocation events.

#### P2-6 · `HashMap<(char,u16), CachedGlyph>` lookup per glyph
Covered by P1-2 (atlas + index math). Keep as note: the HashMap also hashes `(char,u16)` per draw.

#### P2-7 · `step()` boolean soup
`g.faction != Faction::Neutral && !g.frozen && !g.infected && !g.is_locked() && stats.prod > 0.0`
per generator per frame — negligible but branchy; precompute per-generator flags when state changes
(dirty on capture/freeze/infect). Optional.

#### P2-8 · AI tick cost
AI already ticks at 4.2–5.6 s intervals (`tick_dt`), good. But `predict_building_outcome` sorts
incoming packets per candidate and `score_target_ax` loops all generators × sources. Worst case
(6 factions, 20 buildings, 100 packets) × per tick is fine (only 1–2 AIs tick per second). Leave;
add a bench to prove it. If it grows (difficulty modes with faster ticks), bucket by dst (P1-4).

#### P2-9 · Pathfinding at high wall counts
`min_dist_to_walls` loops all walls for each candidate node; node dedupe is `.all()` scans. At load
only. Add spatial hash for wall segments if level load > 16 ms (measure per level in a new
`--bench-load` mode).

#### P2-10 · `sim_speed` and `dt` clamp in `step()`
Covered by P0-1; ensure `step_fixed` has no clamp path (constant 1/60) and that the accumulator caps
steps (`max_steps=8`) to avoid spiral-of-death on tab-restore.

---

### P3 — Advanced / desktop-only (after P0–P2 are measured good)

> **These are the items that matter for the product.** The desktop binary is where optimisation pays
> off: multithreaded raster, GPU presentation, dirty-rect present, 120 Hz interpolation. The web
> harness only needs to be *fast enough to feel the game* (≤ 1 frame of lag), not perfect.

#### P3-1 · Multithreaded render (desktop)
Software raster is embarrassingly parallel by horizontal bands. `rayon` split of the framebuffer into
N bands (dynamic: bubbles, then creatures, then HUD) can use 4–8 cores. Complexity: effects that read
the framebuffer (blend) are band-local if bands are disjoint and we don't sample across bands —
mostly true (shadows under creatures are local). *Gain:* render 3.79 ms → ~1 ms on 4 cores.
*Risk:* medium; keep single-thread path as fallback + parity hash must match (band order fixed).
*Verify:* hash equality single vs multi-thread; bench.

#### P3-2 · Optional `wgpu` presenter
Upload the finished RGBA as a texture and let the GPU scale to the window. This removes CPU scaling
cost for 1440p+ windows and gives free bilinear filtering. Not a renderer rewrite: still software
raster, GPU only presents. *Gain:* big windows cost nothing extra.

#### P3-3 · Dirty-rect rendering on the CPU too
Renderer emits damage rects (moving packets' swept AABBs, HUD value changes, animation regions are
mostly static). Present only changed rects. Desktop softbuffer can present sub-rects. *Gain:* idle
render ≤ 0.3 ms. *Risk:* damage bookkeeping; verify with full-frame diff in debug.

#### P3-4 · Render interpolation for 120 Hz
`alpha = acc/step`; renderer lerps packet positions and tweened values (bob, ring) between the last
two sim states. Presentation-only, doesn't affect the sim. Enables 120 Hz monitors without a 120 Hz
sim (the sim is 60 Hz by design).

#### P3-5 · Compression & asset streaming
- Use `zstd`/`lzma`-compressed assets in the desktop binary (decompress at startup into memory) for
  faster disk reads and smaller binaries.
- In WASM, rely on the HTTP `Content-Encoding: br` for the wasm itself (server config), and keep
  assets as separate HTTP files when possible.

#### P3-6 · Save/replay compression
`.slime` replays are tiny JSON; compress with zstd if they grow. Not needed yet.

#### P3-7 · Shader-free "juice" budget guard
Effects can silently eat the frame. Add a per-effect ms cost (measured in F3 when enabled) and a
settings "Effects: Low/Med/High" that toggles groups (trails, splashes, wobble, screen shake,
hit-stop). Default High on desktop, Med on low-end (auto-detect via measured p95 in first 3 s).

---

### P4 — Long-term / speculative (keep the ledger honest)

| ID | Idea | Verdict |
| --- | --- | --- |
| P4-1 | Move the sim to integer/fixed-point maths for bit-exact cross-platform determinism | Worth it only if float hashes diverge across targets (P0-3 will tell us). f32 is deterministic on IEEE-754 for +−×/ but **not** for `sin/cos/sqrt` across libm versions. Mitigation: use LUTs for trig (P2-4) and `sqrt` only (IEEE exact) — then hashes agree. |
| P4-2 | `no_std` core for WASM size | Saves ~30–60 KB; do after P1-1. |
| P4-3 | GPU renderer | Only if we go 4K or add new heavy effects; out of scope for now. |
| P4-4 | WebGPU harness | Not needed; harness is a test tool. |
| P4-5 | Multiplayer lockstep | Deterministic fixed-step + input log already gives the protocol shape. Backlog. |

---

### The optimisation ledger (fill as items land)

| ID | Change | Scope | Measured before | Measured after | Δ | Date |
| --- | --- | --- | --- | --- | --- | --- |
| P0-1 | fixed-step clock | desktop + core | 2× speed drifts with fps | | | |
| P0-2 | scene dirty flag | desktop + core | hash 15–40 entries/frame | | | |
| P1-1 | bundle diet | harness hint (also desktop) | 1.65 MB wasm raw / 1.05 MB gzip | | | |
| P1-2 | glyph atlas | desktop + harness | 9 text passes/number | | | |
| P1-3 [H] | web present | harness only | 2.6 MB copy/frame | | | |
| P1-4 | packet grid | desktop + core | O(n²) merge | | | |
| P1-5 | zero alloc | desktop + core | alloc/frame | | | |
| P3-1 | multithreaded raster | desktop only | 3.79 ms/frame | | | |
| P3-2 | GPU presenter | desktop only | CPU scaling cost | | | |
| P3-3 | dirty-rect present | desktop only | full-frame copy | | | |

Rule: a row with an empty "after" is **not done**.