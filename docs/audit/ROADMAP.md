> **⚠ SUPERSEDED (2026-12-05):** this 15-step sketch was the first pass. The plan of record is now
> **[`ROADMAP_V2.md`](./ROADMAP_V2.md)** — phases 0–9 with ~90 concrete steps. This file is kept for
> history; do not work from it.

## ROADMAP — Jelly Go parity, desktop-native, optimised, more fun

**How to use this file:** it is a living TODO list. Each step has a *why*, concrete *tasks*, and
*acceptance criteria* that are measured, not felt. After finishing a step, append an entry to
[OBSERVATIONS.md](./OBSERVATIONS.md) and tick the checkbox here. If reality contradicts the plan,
edit the plan in the same commit (the plan is allowed to change — silently skipping steps is not).

Ordering rule: **parity of rules → parity of information design → performance → juice → new fun.**
Do not polish art before the board is legible and the sim is fast; do not add new modes before the
original's loop feels right.

---

### Phase A — Foundation & truth (steps 1–4)

#### [ ] Step 1 — Audit the real game (this document + BASELINE)
*Why:* you can't improve what you haven't measured. Also, the game currently lives on a side branch,
which makes it look like it's not part of the project.
*Tasks*
- [x] Read all of `crates/` + `web/` (13.3k lines) and the 9 committed screenshots.
- [x] Record build/test/render numbers, asset sizes, wasm composition (`BASELINE.md`).
- [x] Write the immersion analysis (why Jelly Go feels better) — `BASELINE.md` §7.
- [x] Answer "why is the code on a branch?" — `README.md` §Where the code lives.
- [x] Merge the side branch into this session's branch so audit + code live together.
*Acceptance:* documents exist; a new contributor can understand the repo from them alone.
*Status:* **done** (2026-12-05).

#### [ ] Step 2 — Legal clean-room pass (remove derivation evidence)
*Why:* "decompile it to see how it works" is already done; what's left in the repo is the **proof**.
*Tasks*
- [ ] Rewrite the header of `crates/slime-core/src/levels.rs`; remove "extracted from Jelly Go".
- [ ] Grep for `Jelly Go`, `_-`, `AS3`, `SWF`, `Professor Jelly`, `Napoleon`, `Horns Boss`,
  `Wizard`, `Pirate`, `Helmet`, `Crown` in code/comments/UI strings; replace with our own names
  (e.g. "Rusher", "Turtle", "Swarm", "Juggernaut", "Alchemist", "Warlord") **or** keep generic
  ("AI style") wording.
- [ ] Keep the numbers (they're rules) but re-derive comments as "our tuning" with rationale.
- [ ] Add `docs/audit/JELLY_GO_REFERENCE.md` §Clean-room rules to the README.
*Acceptance:* `git grep -i "jelly go"` returns only `docs/audit/`; no original symbol names remain.
*(Roadmap note: this is the only step that must be done by a human-reviewed commit, because it
touches level provenance. Everything else can be incremental.)*

#### [ ] Step 3 — One-command dev loop (desktop + web + headless)
*Why:* today the only way to test is a CI round-trip (~40 s) that commits screenshots back.
*Tasks*
- [ ] `justfile`/`Makefile`: `make run` (native), `make web` (wasm + serve.py on :8002),
  `make shots` (headless showcase), `make check` (fmt + clippy + test).
- [ ] `web/serve.py`: add `--dev` that injects `Cache-Control: no-store` (already) and prints
  `http://localhost:8002` instead of `0.0.0.0`.
- [ ] Add `--render-showcase` variants: `--render-level N out.png`, `--render-after S` (step the sim
  S seconds before capturing) so one level can be inspected quickly.
*Acceptance:* from a clean checkout, `make web && open :8002` plays; `make shots` reproduces the 9
CI screenshots locally.

#### [ ] Step 4 — Parity referee: deterministic replay + frame hash
*Why:* the roadmap will change simulation internals; without a referee we can't prove the game still
behaves like Jelly Go.
*Tasks*
- [ ] Make the sim clock **fixed-step**: accumulate real dt, step 1/60 s chunks (max 4 per frame),
  multiply by `sim_speed` only by consuming more steps. Kills defect D5 (speed-dependent drift).
- [ ] Add `SimState::hash()` (FNV over all gameplay fields, excluding visuals) and a
  `wasm_frame_hash()` export.
- [ ] Native + CI: render the "golden" scenarios (L1 tutorial, L14 walls, L45 boss, lab brew, orb
  landing) and assert hashes match the committed reference.
- [ ] Store reference hashes in `crates/slime-core/tests/golden.json` (or a `const` table).
*Acceptance:* `cargo test` catches any behavioural drift; native & wasm produce the same hash on the
same scripted inputs.

---

### Phase B — Information design parity (steps 5–7): make the board readable in one glance

#### [ ] Step 5 — Unit legibility overhaul (the #1 visual fix)
*Why:* BASELINE §5.1/§5.3/§5.4 — murky silhouettes + tiny numbers + identical grey pods = you can't
read the board.
*Tasks*
- [ ] **Count badge**: rounded pill under/inside each unit, 18–22 px bold, white on faction-tinted
  dark, always visible (never only on hover). Add a thin **capacity ring** around the creature that
  fills clockwise, turns amber at 90 %, pulses when the building can be upgraded.
- [ ] **Tier identity**: spawner tiers get *visibly* different silhouettes (size ramp already exists
  at 0.84→1.16; add crown/spike/armour motifs per tier + a colour accent stripe), so tier is
  readable without the pips. Forts keep the crystal but add tier count of notches.
- [ ] **Silhouette contrast**: lift the creature palette 12–18 % in luminance and thin the dark
  outline; keep the dark "oil" only as a drop shadow *under* the creature (see step 6).
- [ ] **Neutral identity**: neutral pods get one shared, calm grey-blue that never competes with any
  faction colour (today neutral grey ≈ Obsidian at a glance).
- [ ] **Faction colour-blind safety**: 5 faction palettes distinguishable under deuteranopia; add a
  HUD toggle to switch to "pattern mode" (each faction gets a distinct glyph on the badge).
*Acceptance:* squint test — from a 25 % scaled screenshot, a new reader can still tell (a) which
units are mine, (b) which is strongest, (c) which can be upgraded.

#### [ ] Step 6 — Lighting & depth pass
*Why:* units look pasted on; the world has no light.
*Tasks*
- [ ] One global light direction (top-left, matching the background sun column). Every creature gets
  a **contact shadow** offset along the light, projected onto the pedestal.
- [ ] Pedestal top gets a subtle inner shadow where the creature meets it (ambient occlusion line).
- [ ] Walls: bevel + contact shadow + soft top sheen + rounded caps that match the creature outline
  style; they must sit **in** the ground, not float above it.
- [ ] Background: grade per chapter so units always have local contrast (vignette behind clusters,
  slight desaturation of the floor where units stand).
*Acceptance:* every screenshot passes "does anything look pasted on?" — units, walls and the HUD
all share one light rig.

#### [ ] Step 7 — Typography & HUD system
*Why:* 692 KB generic font, 9 rasterised sizes, inconsistent text.
*Tasks*
- [ ] Replace DejaVu with a **rounded, bold, open-licence display face** (e.g. Baloo 2 / Fredoka /
  Nunito ExtraBold, OFL) **subset to the exact glyph set used** (ASCII + · ★ ↑ ↓ ← → + digits), target
  < 60 KB. Keep a fallback path if a glyph is missing.
- [ ] Define 5 type sizes (badge 22, header 14, body 12, caption 10, micro 9) and use only those.
- [ ] Unify HUD: top-left stage badge, top-centre inspector, top-right timer, bottom power bar.
  Everything else floats (hover card, radial, tags). One style: dark glass, 1.5 px light rim, 8 px
  radius, drop shadow — used by *both* canvas HUD and CSS modal panels (see step 9).
- [ ] Numbers use tabular figures so the bar/counts don't jitter.
*Acceptance:* wasm drops below ~1.0 MB; no text is drawn below 9 px; no more than 5 sizes in a frame.

---

### Phase C — Frame-time & memory (steps 8–10): "highly optimised, less resource intensive"

#### [ ] Step 8 — Kill the framebuffer round-trip (web), target 60 fps at 1440p
*Why:* BASELINE §3/D2 — software raster + 2.6 MB copy + `putImageData` every frame.
*Tasks*
- [ ] Replace the raw RGBA framebuffer blit with **`ImageBitmap` + `transferToImageBitmap`** or, better,
  a **dirty-rect** protocol: `wasm_render_dirty(buffer)` returns changed rectangles; JS uploads only
  those. Static frames (paused / menu / idle HUD) become ~0 CPU.
- [ ] Cache the JS `Uint8ClampedArray` view once (grow-only), not per frame.
- [ ] Move the framebuffer to a **2D WebGL canvas** if dirty-rects aren't enough: upload the RGBA
  texture once per frame with `texSubImage2D` on dirty regions.
- [ ] Measure: frame time in ms at 1024×640 with 60 packets, in Chrome (headless) via a CI benchmark
  scenario that prints p50/p95.
*Acceptance:* p95 CPU frame ≤ 8 ms in the browser benchmark; no per-frame JS allocation; idle frame
≤ 1 ms (dirty-rect no-op).

#### [ ] Step 9 — Sim hot-path budget (Rust side)
*Why:* D6/D7 — O(n²) merge, per-frame hashing, per-pointer-move radial rebuild, per-frame arrival Vec.
*Tasks*
- [ ] Spatial hash for packets (cell 64 px) → merge/collision/fort-targeting become O(n·k).
- [ ] Bucket packets by `dst_id` and by `faction` once per frame and reuse the buckets.
- [ ] Cache `radial_buttons_for()` keyed by (generator id, level, units, lab state) — invalidate on
  action only.
- [ ] Replace `bake_key` generation walk with an explicit `scene_dirty: bool` flag set by loaders and
  by level-editor style mutations only.
- [ ] `Vec::with_capacity` / reuse scratch buffers for `arrivals`, `spawned_bubbles`, `spawned_tags`.
- [ ] Add a criterion-style micro-benchmark in `slime-app --bench-sim` (headless, prints µs/step for
  L1/L45/L75 with 200 packets).
*Acceptance:* L75 worst-case step ≤ 2 ms on CI; merge is O(n·k) verified by a test with 500 packets;
zero allocations in steady-state `step()` (measured by a counting allocator in the bench).

#### [ ] Step 10 — Bundle & asset diet
*Why:* 1.65 MB wasm of which 1.27 MB is data; 692 KB font; 5 full-res JPEGs embedded.
*Tasks*
- [ ] Subset font (step 7) → −630 KB.
- [ ] Downscale/subsample the 5 chapter JPEGs to 512×320 and let the renderer upscale smoothly for the
  *background only*; keep full-res on the web menu (loaded over HTTP, not embedded) → −200 KB in wasm.
- [ ] Move all `assets/` out of `include_bytes!` except small sprites; load audio/bg via HTTP on web
  (already the case) and via `std::fs` on desktop (so the desktop binary shrinks too).
- [ ] `wasm-opt -Oz` + `--strip-debug`, `panic=abort` (already), remove `fmt` machinery where possible
  (custom integer formatter for counts) → target ≤ 700 KB total wasm.
- [ ] CI prints size delta vs. the previous commit and fails on +10 % regressions.
*Acceptance:* wasm ≤ 700 KB; first paint ≤ 1.5 s on CI cold cache; desktop binary smaller than the
wasm *before* this step (2.1 MB).

---

### Phase D — Juice & feel (steps 11–12): the moment-to-moment loop

#### [ ] Step 11 — The launch → flight → splat → capture pipeline
*Why:* the core interaction should be physically satisfying; today it's a dot trail + a ring.
*Tasks*
- [ ] Launch: 90 ms wind-up (creature inflates, target-facing lean), then a **slime stretch**
  (squash-stretch along velocity, volume-preserving), droplet arc built from a quadratic bezier.
- [ ] Flight: trail of 3 fading droplets, wobble perpendicular to velocity, subtle size pulse.
  Bigger waves travel as one blob with visible sub-bubbles inside (already partially there).
- [ ] Impact: splat burst (6–10 droplets in faction colour), brief squash of the target creature,
  floating `-N` / `+N` number with easing (today only "Captured!").
- [ ] Capture: 220 ms **wobble** of the whole creature + colour flood wipe from the impact point,
  then the ring. Ownership change must be readable in peripheral vision.
- [ ] Fort hit: bolt impact flash + packet flash white, small splat.
- [ ] Reduced-motion mode: keep information (numbers, rings) but no wobble/stretch.
*Acceptance:* a recorded 10 s clip of L1 shows continuous motion (no static gap > 400 ms) and every
event is readable at 1× zoom.

#### [ ] Step 12 — Camera, feedback and pacing
*Why:* desktop games can be *more* immersive than Flash; this is where we win.
*Tasks*
- [ ] Optional subtle camera: 1.00 base zoom, +1.5 % zoom punch on capture, ±3 px shake on boss hit
  (toggle in settings, off by default for clarity).
- [ ] Hit-stop: 40 ms freeze on a capture/boss kill (gameplay continues after).
- [ ] Sound design pass: 3 layers (slime, impact, ui) with **pitch jitter per packet size**, and a
  **duck** of the music bed during captures. (Audio files already exist and are CC0 — reuse.)
- [ ] Time controls: 0.25× / 0.5× / 1× / 2× / 4× with **honest fixed-step** simulation (step 4).
- [ ] Visual metronome: a thin "production tick" pulse in the ring so growth feels predictable.
*Acceptance:* a "feel survey" of 3 testers: every tester can predict capture outcome *before* the
packet lands (because the count badge + capacity ring are legible), and reports the game as
"smooth" or better.

---

### Phase E — Desktop-native fun & polish (steps 13–15)

#### [ ] Step 13 — Controls: mouse parity + desktop ergonomics
*Why:* match Jelly Go exactly (mouse-only must still work), then add what Flash couldn't.
*Tasks*
- [ ] Verify mouse parity: click-select, click-send 50 %, double-click-send 100 %, box-select, Space
  select all, click empty to deselect — all from the canvas, no HUD needed.
- [ ] Add: **right-click** cancel / deselect, **middle-click** ping the board, **Shift** multi-select
  (exists), **1–4** send 25/50/75/100 % from selection to hovered target, **Q/E** cycle your
  buildings, **Tab** cycle fronts, **F** hold-to-focus a building (slow-mo while held), **Esc** cancel.
- [ ] Touch/tablet: long-press = right-click, two-finger tap = pause; keep one-hand play possible.
- [ ] Gamepad (desktop): left stick cursor, A select/send, B cancel, triggers speed.
*Acceptance:* a 3-minute session is playable with *only* the mouse, and a 3-minute session with *only*
the keyboard (accessibility).

#### [ ] Step 14 — Shell & progression parity
*Why:* the level-select/menus are DOM and the game is canvas — two products. Also a few gaps vs the
original (high-score table, star upgrades requested by players).
*Tasks*
- [ ] Unify the shell: same dark-glass + rounded style tokens in CSS as the canvas HUD; render the
  menu background with the same procedural backdrop as the game (or a blurred game frame).
- [ ] Add a **high-score table** per level (local), with date & stars, and a "personal best" ghost
  time in the level card.
- [ ] Add **star shop**: spend stars on cosmetic shells/pedestals and *optional* difficulty modifiers
  (no pay-to-win; original players explicitly asked for star upgrades — keep them cosmetic + QoL).
- [ ] Level cards: bigger thumbnails, "why you lost" replay hint, and an accessibility palette picker.
*Acceptance:* menu → level → result → menu has no visual style break; save file survives reload.

#### [ ] Step 15 — New modes (the "more fun" part) + release quality
*Why:* community asked for skirmish/custom maps; we also have a deterministic sim, so replays are
nearly free.
*Tasks*
- [ ] **Skirmish generator**: pick map size, factions, AI personalities, starting units, walls on/off →
  procedural level (seeded, shareable seed string).
- [ ] **Replay**: record input events + seed at fixed step; export `.slime` (JSON) file; playback
  with scrub. (Depends on step 4.)
- [ ] **Daily challenge**: one seeded skirmish per day, best score stored locally.
- [ ] **Accessibility & settings**: colour-blind palettes, reduced motion, HUD scale 80–140 %,
  volume sliders, keybinding remap.
- [ ] Performance guardrails in CI: wasm size budget, sim bench budget, render bench budget, golden
  hashes; screenshots regenerated and diffed (pixel-diff report, thresholded) so visual regressions
  are visible.
*Acceptance:* a new player can play 3 different modes without reading docs; CI fails on perf or
visual regressions.

---

### Backlog (not scheduled — park ideas here instead of scope-creeping the phases)

* Multiplayer (lockstep over WebRTC) — a deterministic fixed-step sim makes this feasible later.
* Level editor with shareable codes (the original never had one).
* Steam packaging (desktop binary is already a plain Rust app; needs windowing/rendering backend).
* Cosmetics marketplace / free extension levels (community levels).

### Definition of done for the whole roadmap

1. Every step ticked with an `OBSERVATIONS.md` entry containing numbers.
2. `cargo test` covers simulation rules; golden hashes cover visuals/behaviour parity.
3. wasm ≤ 700 KB, sim step ≤ 2 ms worst case, browser p95 frame ≤ 8 ms.
4. Clean-room: `git grep -i "jelly go"` only in `docs/audit/`.
5. A first-time player beats level 1 without instructions, and says it "feels like Jelly Go" while
   screenshots are visibly our own.