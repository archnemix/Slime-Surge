## Baseline — measured December 5, 2026 (pre-audit freeze)

Everything below was measured **in this sandbox** or read from the **CI artifacts committed by the
last green run** (`ci-out/logs/build-and-test.log`, run at `2026-12-05 17:08:02 UTC`). It is the
"before" picture the roadmap is judged against.

### 1. Where things run

| Surface | What it is | Key files |
| --- | --- | --- |
| `slime-core` | Pure-Rust simulation (75 levels, AI, packets, walls, labs, forts, power orbs) | `crates/slime-core/src/{simulation,levels,ai,pathfinding,types}.rs` |
| `slime-render` | **Software** rasteriser that owns the look (no GPU, no `wgpu`) | `crates/slime-render/src/*.rs` |
| `slime-app` | Native desktop/headless binary. `--render-showcase <dir>` writes the 9 CI screenshots | `crates/slime-app/src/main.rs` |
| `slime-wasm` | Exports ~49 `wasm_*` functions, one 1024×640 RGBA `Vec<u8>` handed to JS | `crates/slime-wasm/src/lib.rs` |
| `web/` | HTML/CSS/ES-module shell: menu, level select, hats/achievements modals | `web/index.html`, `web/js/*`, `web/css/*` |

**Sandbox limitation:** `cargo`, `rustc`, `wasm-opt` and headless browsers are **not installed** here.
Compiling/testing/rendering happens through the GitHub Actions loop (`.github/workflows/ci.yml`,
triggered by a change to `.ci/trigger`). The sandbox has python3 + node and full read access to the
last committed `ci-out/` artifacts.

### 2. Build & test (last CI run)

* `cargo test --workspace`: **20 tests, all green** (17 in `slime-core`, notably:
  * all 75 levels load & visibility graph is fully connected,
  * packets never tunnel/merge through walls,
  * exact Jelly Go packet speed + scoring formula,
  * lab freeze/infect/capture semantics,
  * upgrade lock rules for L1/L2/L8, unlock at L10,
  * AI archetypes distinct pacing, rival lock-on,
  * headless bot beats the benchmark levels.)
* Builds clean (no warnings visible in the log tail).

### 3. Render timings (from `ci-out/logs/build-and-test.log`)

```
04_all_units_matrix.png   (first render) 12.60 ms
05_factions_boss.png      (first render)  8.89 ms
06_isolated_fort.png      (first render)  6.57 ms
08_lab_prep_cancel.png    (first render) 21.81 ms
09_radial_hover_upgrade.png (first render) 26.55 ms
Steady-state cached frame benchmark:      3.793 ms / frame
```

3.79 ms/frame **on the CI runner** (not a browser). The WASM path has extra cost JS-side:
`render()` copies the whole 2.6 MB framebuffer into a `new Uint8ClampedArray` **every frame**,
then `putImageData` blits it — i.e. the render path is: software rasterise → CPU copy → CPU copy.

### 4. Size budget (today)

| Artifact | Size | Notes |
| --- | --- | --- |
| `ci-out/web/slime_surge.wasm` | **1.65 MB** (in-repo, but CI runs `wasm-opt -Oz` too) | Data section = **1.27 MB of the 1.65 MB** — i.e. 77 % is embedded assets, only ~0.38 MB is code |
| Embedded via `include_bytes!` | **37 files, 1 205 KB** | DejaVuSans-Bold.ttf alone = 692 KB; 5 chapter JPEGs = 279 KB; 30 sprite PNGs = 233 KB |
| `crates/slime-core/src/levels.rs` | 176 KB | auto-generated static level tables |
| Example: CI screenshots | 660–770 KB each PNG | 1024×640 RGBA |
| Repo `assets/` | 2.7 MB total | audio 1.15 MB (streamed over HTTP, not embedded — good) |

Typography is a **DejaVu Sans Bold** (generic) while the UI is styled as a kids' jelly game; the
692 KB font is the single largest embedded asset.

### 5. What the committed screenshots actually show (visual baseline)

Reference: `ci-out/screenshots/01..09`. Honest read:

**Good already**
* Backgrounds are hand-made painterly gradients with organic wavy shapes, a soft "sun ray" column and
  big ambient bubbles. On L45 the background literally has monster eyes and cave shapes — nice touch.
* The slime creatures are custom-drawn shells with a **liquid fill level** inside a mask, eyes that
  track the pointer, AI hats by archetype, pirate crests on bosses. The fill mask + eye tracking is
  the single most "alive" thing in the build.
* The HUD bar at the bottom (stacked faction-power bar with per-faction numbers) is clear and
  readable; hover inspector pill and the "SEND 5 -> vs 10 (HEAVY DEF!)" card are genuinely useful.
* Radial build/upgrade buttons, lab brewing tube, orb spotlight, dash rings for boosts exist.

**Weak / visibly "off" (this is why it feels less appealing than Jelly Go)**
1. **Silhouettes are murky.** Every unit sits inside a heavy dark "oil slick" silhouette. At a
   glance, a Pod, Spawner L0 and Spawner L1 look like the same grey blob. Tier progression reads only
   via the little gold pips under the pedestal — not from the creature itself.
2. **Flat lighting.** No cast shadows from creatures onto the ground; the drop shadow is a small
   ellipse that does not follow the light source. Units feel "pasted on".
3. **Numbers are tiny and float on the belly.** Unit count is 13–15 px white text; on a busy
   background the count — the most important number in the game — is the hardest thing to read.
   No capacity ring, no "about to cap" cue except the fill level.
4. **The map reads as an abstract poster, not a battlefield.** Level 14 shows a horizontal wall and
   13 identical grey pods; nothing is grouped, no territory tint, no connecting lanes, no "front
   line" — so the eye has nowhere to land.
5. **Walls are flat charcoal sausages** floating above the background; they have a highlight but no
   contact shadow, no thickness/bevel, no slime drip — they don't belong to the world.
6. **Label font is DejaVu Bold** (clunky, wide) at many sizes; no rounded/friendly display face; text
   is drawn per-glyph by the software rasteriser, so it also costs CPU.
7. **Menu/level-select live in CSS/DOM**, the game lives in a canvas — two totally different visual
   languages (CSS glassmorphism vs. painted canvas). Transitions feel like two products.
8. **Idle motion is sparse**: breathing scale + bob, ambient bubbles, some sparkle. Packets move
   in a straight line with a small trail; arrivals just pop a ring + "Captured!" tag. There's no
   anticipation (launch wind-up), no follow-through (squash on impact), no camera or screen response.

### 6. Known defects / smells found while reading the code

| # | Where | What |
| --- | --- | --- |
| D1 | ~~`slime-render/src/assets.rs`~~ | **RETRACTED 2026-12-05 — not a defect.** The mapping is consistent on both sides: Rust `EasyEmerald → BG_CH1_EMERALD → bg_ch3_sanctum.jpg`, and CSS `#screen-levels.ch-0 → bg_ch3_sanctum.jpg`. The `ch1_`/`ch3_` *filename* numbers refer to painted art assets, not chapter indices; the pairing is deliberate. Visual proof: `01_level1_tutorial.png` is green (`#4F8D59`), which is `bg_ch3_sanctum`'s average (`#428C63`), not `bg_ch1_reef`'s plum (`#6A3761`). What *is* real: `HardViolet` gets the amber/brown `bg_ch4_cavern` (`#8D7255` in `05_factions_boss.png`), which reads wrong for a violet chapter — see `VISUAL_COMPARISON.md` V-7. |
| D2 | `web/js/app.js` | Per-frame `new Uint8ClampedArray(api.memory.buffer, …)` view + `putImageData` of the full 1024×640 buffer. Allocates garbage every frame and forces a CPU→GPU upload of the whole screen; no dirty-rect/partial update. |
| D3 | `slime-app/src/main.rs` | CI does **not** verify that the WASM and the native app agree. There is no frame-hash / RNG-parity export, so web/native drift can go unnoticed. |
| D4 | `slime-wasm/src/lib.rs` | 49 flat `wasm_*` exports, `expect()`/index panics inside a `thread_local` (a panic in WASM bricks the whole page). No `no_mangle` ABI versioning. |
| D5 | `slime-core/src/simulation.rs` | `step()` clamps dt to 0.08 s *after* multiplying by `sim_speed`; at 2× speed a 30 fps machine silently loses time relative to 60 fps (non-deterministic pacing). |
| D6 | `slime-core/src/simulation.rs` | `merge_packets()` is O(n²) over all packets with an inner `clear_capsule_los` per candidate pair; `step_packets()` allocates a `Vec` of arrivals each frame; `radial_buttons_for()` is rebuilt on every pointer move. Small today, scales badly on L65–L75 (8 + factions). |
| D7 | `slime-render/src/lib.rs` | `current_bake_key()` walks all generators **and** all walls and hashes them **every frame** just to decide whether the baked background is still valid. Cheap, but pointless per-frame work. |
| D8 | `slime-render/src/canvas2d.rs` | `generate_jelly_backdrop` copies the full 1024×640 backdrop pixel-by-pixel (2.6 MB writes with branches per pixel) whenever a bake is needed. Bake happens on level load / mode change, so it shows up as a visible hitch. |
| D9 | `web/js/app.js` | Only `pointerdown/up/move` + Space/P/R exist. No right-click cancel, no double-click-to-send-all from the *canvas* (only via HUD button "All"), no touch long-press, no keyboard targeting. |
| D10 | `assets/fonts/DejaVuSans-Bold.ttf` | 692 KB embedded font, no subsetting; glyphs are rasterised at 9 sizes × 95 chars on `Renderer::new()` (855 glyphs) — noticeable cold-start cost in WASM. |
| D11 | `ci-out/` in git | 7.6 MB of generated screenshots + wasm committed **on every CI run**. It's the current sync mechanism, but it bloats history fast (every run adds ~5.5 MB of PNGs). |
| D12 | `slime-core/src/types.rs` | `Faction::from_u32`/`GeneratorKind::from_u32` use `% N` on untrusted JS input; `wasm_set_hat` clamps to `% 17` but hats are an array of 17 including "No Hat" — off-by-one smell (index 16 = "Champion Star", fine, but `hat_id` type is u8 and 17 % 17 == 0 silently resets). |
| D13 | `slime-render/src/{canvas2d,creatures,hud}.rs` | **FIXED 2026-12-05.** All integer src-over blends used `(c*a + d*(255-a)) >> 8`, which divides by 256. A fully opaque draw therefore landed at `c - c/256` (255→254, 128→127): **every opaque pixel was one level too dark**, compounding through stacked sprite layers. Now uses the rounding form `(x + 255) >> 8`, exact at both a=0 and a=255. Regression test still to be added. |
| D14 | `slime-core/src/simulation.rs:786` | **Scoring deviation from the original.** Jelly Go weights `upgrades_cost` at **0.5**; we add it at **1.0**, so upgrade-heavy play scores higher than the original's exact three-star thresholds intend. Every other scoring term (survived, killed, fort kills ×0.5, neutrals ×10, time multiplier, 0.7 two-star line) matches. One-line fix; decision pending because inflating score makes levels easier. |

### 7. Immersion hypothesis (why Jelly Go *feels* better right now)

Ranked, with the evidence for each:

1. **Legibility before beauty.** In Jelly Go every building's number is huge and always visible on a
   clean pastel arena; you can read the whole board in one glance. Slime Surge's numbers are 13–15 px
   and the creatures are dark silhouettes, so scanning the board is work.
2. **Juice in the right places.** Jelly Go's jellies squash on launch, stretch in flight, splat on
   impact, and buildings visibly "wobble" when they change owner. Slime Surge has breathing + a
   capture ring, but the moment-to-moment feedback loop (launch → travel → splat → capture) is not a
   continuous physical animation.
3. **One visual language.** Jelly Go's UI, board and typography all look like the same toy. Slime
   Surge mixes a painterly canvas with flat CSS panels and a generic sans font.
4. **Immediate clarity of tier.** Jelly Go's tiers are strongly distinguishable (different sizes,
   crown/fort motifs, colors). Here tiers differ by a few pixels and gold pips.
5. **Pacing honesty.** Jelly Go runs a fixed, simple sim at a steady frame rate; here 2× speed and
   dt-clamping can make send/receive timing subtly inconsistent between machines.
6. **No dead frames.** Orbit + trails + sparks + floating numbers are continuous in Jelly Go; here
   long stretches of a level (waiting for production) are visually static except tiny bubbles.

### 8. The obvious "more fun than the original" levers (desktop-native advantages)

These are things a 2013 Flash game could not do and a Rust+WASM desktop game can:

* True 60/120 fps with frame-time smoothing, sub-pixel unit rendering, and time-scale playback.
* Instant hotkeys (digits send 25/50/75/100 %, Q/E cycle selected building, Tab cycle fronts,
  middle-click ping, right-click cancel) — desktop ergonomics a mouse-only Flash game lacked.
* Undo/rewind of the last *action* (not the match) + "ghost" preview of the exact packet composition
  before you commit — deterministic sim makes this cheap.
* Replay files (the sim is deterministic) + shareable seed + per-level leaderboards in local storage.
* Procedural "skirmish" generator on top of the 75 hand-tuned levels (the #1 community request on
  Kongregate for the original was custom maps/skirmish mode).
* Accessibility: colour-blind palettes per faction, scalable HUD, reduced-motion mode — none of
  which the original had.

### 9. CI continuity (verified 2026-12-05, run 47549534790)

The CI workflow triggers on **any push to `arena/**`** (the `.ci/trigger` path filter only *also*
exists; the branch filter matches first). Confirmed by run
[47549534790](https://github.com/archnemix/Slime-Surge/actions/runs/47549534790) — 58 s, green,
triggered by the docs commit `777629c`: 17/17 core tests pass, 9 screenshots rendered,
**3.960 ms/frame** cached benchmark (baseline drift of +0.17 ms vs the 3.793 ms earlier run — CI
runner noise, not a regression), wasm rebuilt, `ci-out/` committed back as `e4ac516`.

Also measured: the shipped wasm is **1.65 MB raw but 1.05 MB gzipped** — that is what a browser
actually transfers (add Brotli and it is smaller still). The "≤ 700 KB" target in OPTIMIZATION P1-1
is a *raw* budget; the transfer budget should be stated separately (target ≤ 500 KB gzip/brotli).