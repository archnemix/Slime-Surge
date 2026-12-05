## ROADMAP_V2 — the plan of record (supersedes ROADMAP.md)

This is the **exhaustive, phased, step-by-step plan**. Design rule: *1:1 first, featured second, in
the same build.* That means every phase ends with a build that is **fully playable and honest**
(Invariant I-2), and enhancements are layered behind toggles/rulesets so the base experience never
regresses.

**How to use it**
* Work top-to-bottom inside a phase. Do not start a later phase while an earlier phase has an
  unmeasured item (empty "after" numbers in the ledger).
* Each step: mark `[x]`, append an entry to `OBSERVATIONS.md` with *numbers*, and if reality changed
  the plan, edit this file **in the same commit**.
* Step IDs are stable (`A-1`, `B-3`, …) so commits, observations and bug reports can reference them.
* **Platform rule (enforced):** the desktop app is the only product target. The browser/WASM build is
  a *debug viewer* the owner streams to test builds — it never blocks a phase, never dictates a
  dependency, and is always allowed to lag by a phase. Anything marked `[H]` is harness-only
  convenience work: do it when it is cheap, skip it when it competes with `[D]` items.

**Phases at a glance**

| Phase | Name | Goal | Exit criteria (non-negotiable) |
| --- | --- | --- | --- |
| 0 | Truth & legal | repo is clean, legal, measured | no `jelly go` in code, baseline doc, CI guards exist |
| 1 | Legibility | the board reads at a glance | G1/G2/G3 gates of VISUAL_SPEC pass |
| 2 | Correctness & performance | smooth, deterministic, small | P0 done, wasm ≤ 1.0 MB, fixed-step, parity green |
| 3 | Juice & feel | the loop is satisfying | 10 s clip has no dead frame; feels survey ≥ good |
| 4 | Desktop app | it *is* a desktop app | a real window on Win/mac/Linux, packaged, CLI parity |
| 5 | Shell parity & progression | menu/board are one product | no style break; save v3; leaderboards |
| 6 | AI tier 1 (human tempo) | opponents feel alive | blind A/B ≥ +0.7 over classic |
| 7 | Modes & content | more game, not more wiggle | replays, skirmish, daily, remix, modifiers |
| 8 | AI tier 2 (tiny local model) | "human-like" optional opponent | blind eval p<0.05; runs CPU-only; falls back |
| 9 | Release hardening | it ships | packaging, a11y audit, soak, budgets locked |
| X | Backlog | parked ideas | BACKLOG.md |

Sub-phases are numbered (e.g. **2A**, **2B**) so estimates are honest: a sub-phase should be ~1–3
focused commits.

---

## PHASE 0 — Truth & legal (A)

#### [x] A-1 · Audit + baseline *(done 2026-12-05)*
Docs: this folder. Exit met.

#### [ ] A-2 · Clean-room rewrite of provenance
*Files:* `crates/slime-core/src/levels.rs` header, every `Jelly Go`/`_-`/`AS3`/`SWF` comment in
`crates/**`, UI strings (AI hat names, "Prof. Jelly"), `README.md`.
*Steps:*
1. `git grep -in "jelly go\|_-.\|as3\|swf\|prof\. jelly\|napoleon\|horns"` → list every hit.
2. Replace with neutral descriptions ("our tuning", "reference behaviour") **without changing any
   numeric behaviour** (golden hashes must be identical after this step — proves it's comments only).
3. Rename AI hats/personalities to our names (AUDIO_AND_UX §6 table).
4. Add `assets/LICENSES.md` (every asset: origin, licence).
5. Add a CI grep guard: fails if `jelly go` appears outside `docs/audit/`.
*Verify:* same golden hashes before/after; guard green.
*Estimate:* 1 commit, ~2 h.

#### [ ] A-3 · One-command dev loop
*Files:* `Makefile` (or `justfile`), `web/serve.py`, `crates/slime-app/src/main.rs` (CLI).
*Steps:* `make run|web|shots|check|bench`; add `--render-level N --after S --out F.png`;
`--bench-sim`; `--bench-load`; document in CONTRIBUTING.md.
*Verify:* from clean clone, each target works on a machine with Rust; sandbox paths documented.

#### [ ] A-4 [H] · CI hygiene: artifacts, not git
*Files:* `.github/workflows/ci.yml`, `.gitignore`.
*Steps:*
1. Stop committing `ci-out/` **after** the harness has a proper host (Pages release asset). Until
   then: keep the current commit-back loop, it is the only thing that lets the owner stream builds.
2. Upload `ci-out/` as workflow artifacts; add a `harness` release job on tags.
3. Add size/perf guards (P0-6) as separate steps so failures are named.
4. Add `build-info.json` (commit, date, wasm sha) used by the harness badge (ADR-0001 §3).
*Verify:* repo size stops growing; preview still serves.
*Constraint:* this step may **not** delay any `[D]` desktop step. It is `[H]`.

#### [ ] A-5 · CONTRIBUTING + code map
*Files:* `CONTRIBUTING.md`.
*Steps:* architecture diagram (PROJECT_OVERVIEW §2), layer rules (I-1/I-2), how to add a rule/test, how
to author a level, how to render a screenshot, naming rules from AUDIO_AND_UX §6.

---

## PHASE 1 — Legibility (the "reads at a glance" phase)

> Why first among visual work: without this, everything else is decoration on a blurry board.

#### [ ] B-1 · Text renderer rebuild (prerequisite for badges)
*Files:* `crates/slime-render/src/hud.rs` (text fns), new `crates/slime-render/src/atlas.rs`,
`tools/gen_atlas.py`, `crates/slime-render/src/assets.rs`.
*Steps:* subset font (P1-1); bake atlas at 5 sizes with baked 1-px outline; draw spans; remove
per-glyph fontdue path from the frame loop (keep fallback); add glyph-coverage test.
*Verify:* text-draws/frame −80 %; no missing glyphs (test); startup glyph prewarm removed.

#### [ ] B-2 · Count badges + capacity rings (V01/V02)
*Files:* `slime-render/lib.rs::draw_generator`, `types.rs` (ring state), new `ui/badges.rs`.
*Steps:* badge component (dark glass, faction tint, tabular bold), always on; ring arc with cap/decay
states; amber at ≥90 %; pulse on production; reduced-motion variant.
*Verify:* VISUAL G1 (readability), G5 (sizes), perf ≤ 0.4 ms for 15 badges.

#### [ ] B-3 · Tier silhouettes + pedestal accents (V03)
*Files:* `creatures.rs` (motif overlays), `lib.rs` (accent stripe), `assets.rs` (no new files: motifs
drawn procedurally, reuse hat-drawing vocabulary).
*Steps:* shape deltas per tier; move pips to pedestal lip (larger); accent band thickness by tier.
*Verify:* G2 timed silhouette test.

#### [ ] B-4 · Faction triple-channel identity (V04)
*Files:* `types.rs::palette` (add glyph + pattern ids), `lib.rs` badges, settings.
*Steps:* glyphs on badges, patterns on pedestal rims, CB-safe palette set, mono+glyph mode.
*Verify:* G3 (deuteranope simulation on screenshots).

#### [ ] B-5 · Target chip: one element for aim + forecast (V05)
*Files:* `hud.rs` (replace hover card + send lines), `simulation.rs` (`forecast()` helper).
*Steps:* single chip anchored at target; shows exact outcome ("WIN by 3" / "SHORT by 5"), and on hover
without selection shows stats; remove the old dual panels.
*Verify:* no duplicate info on screen; chip never overlaps HUD (layout test at 2 window sizes).

#### [ ] B-6 · Walls & light rig (V06/V07)
*Files:* `creatures.rs::bake_slime_barrier`, `canvas2d.rs` (shadow helpers), `lib.rs` (dynamic
contact shadows).
*Steps:* bevel/contact shadow/drip; global light constant; dynamic shadow follows bob/squash.
*Verify:* "anything pasted on?" review; render bench delta ≤ +0.3 ms.

#### [ ] B-7 · Background grade (V08; V-2/V-7 from VISUAL_COMPARISON)
*Files:* `assets.rs` (art selection), `canvas2d.rs` (contrast plate), `web/css/screens.css` (align).
*Steps:* **D1 is retracted — the mapping is consistent (Rust and CSS both give ch-0 the
`bg_ch3_sanctum` art); there is nothing to "fix", only a palette choice to make.** Real work:
give `HardViolet` non-amber art (D1-remainder, V-7); deepen the vignette and add a radial bloom to
close the measured contrast gap (37.3 vs Jelly Go's 55.5 sd, V-2); prebake base variants (P1-6);
plateau desaturation behind clusters; keep CSS and Rust in step.
*Verify:* screenshots show correct biome per chapter; level-load hitch ≤ 1 frame.

#### [ ] B-8 · Idle life & state animations (V09–V12 partial)
*Files:* `creatures.rs` (blink), `lib.rs` (lean/hop), `effects.rs` (state visuals).
*Steps:* blinks, leans toward nearest packet, happy hop on reinforce; frozen crack on thaw; infected
veins; per-buff distinct particles.
*Verify:* 10 s clip: no > 400 ms static gap on a board with production.

**Phase 1 exit:** G1–G5 pass, screenshots re-approved, observations recorded.

---

## PHASE 2 — Correctness & performance ("smooth, deterministic, small")

#### [ ] 2A · Determinism foundation
* C-P1 (was P0-1) fixed-step clock + `step_fixed` + tests (speed vs fps equality).
* C-P3 parity referee: `SimState::hash()`, 10 scenario JSONs, native `--replay --verify`, wasm side
  Node verifier, CI matrix job.
* C-P4 replay record/play/verify + golden replays.
* C-P5 instruments: F3 overlay (both shells), `wasm_perf()`.
* C-P6 CI guards (size, sim ms, render ms, hashes).
*Verify:* native/wasm/CI hashes identical on 10 scenarios; guards fail when artificially broken.

#### [ ] 2B · Hot paths
* C-P2 scene-dirty flag (remove per-frame bake hashing).
* C-P4b packet spatial grid + bucketed merges + scratch buffers (P1-4/P1-5).
* C-P7 UI caches (radial, text measure, HUD strings) (P1-7).
* C-P8 allocation counter in bench → assert zero steady-state allocs.
*Verify:* L75 `--bench-sim` ≤ 2 ms; merge test vs brute force on 500 packets.

#### [ ] 2C · Bundle & text
* C-P9 bundle diet (font subset, bg downscale, PNG re-encode, wasm-opt flags) → ≤ 1.0 MB, then ≤ 700 KB.
* C-P10 glyph atlas runtime (if not already landed in B-1) + no `format!` in frame loop (P2-3).
*Verify:* size guard; first paint.

#### [ ] 2D · Renderer micro
* P2-1 circle/rect batching + coverage LUT; P2-2 integer premultiplied sprite blending; P2-4 trig LUT;
  P2-5 single framebuffer memory; P3-3 optional dirty rects (if cheap).
* **RP-1 blend-correctness regression test** — a=255 must reproduce the source byte exactly
  (the off-by-one from `RUST_PERFORMANCE.md` P0-2; shipped fixed in f7e… 2026-12-05).
* **RP-2 falloff LUTs** — replace per-pixel `powf`/`powi` in `canvas2d.rs` (27 sites) with a
  256-entry table; `powf(1.5)` → `x*x.sqrt()`.
* **RP-3 backdrop bake as `copy_from_slice`** with RGBA pre-cache, not a per-pixel branch loop.
* **RP-4 dirty-rect layering** (V-1 partner: moving HUD pills out of the frame removes work *and*
  improves fidelity). V-1 itself **landed** 2026-12-05 — `HudMode::Clean` is the default, so the
  shipping frame no longer draws the pills this item was going to save work on.
*Verify:* ledger rows filled; render p95 ≤ 5 ms native; instruction counts (iai-callgrind) down,
not just wall-clock.

#### [ ] 2G · De-risk the copied data (new, 2026-12-05 — see LEVEL_REBUILD_LIST.md)
*Ordering matters: risk-removal first, generation last (it needs deterministic bot timing).*
* **R-1 backdrops** — re-author or prove the 5 `bg_ch*` + `hero_menu` images. Cheapest risk removal.
* **R-2 freeze mechanics** — write the rule contract (25 s fill, brew 15 s, fort ladder, stream
  dispatch, scoring) as the invariant new levels must satisfy. Do this before any tuning.
* **R-7a early** — delete `docs/audit/reference/` third-party dumps once the summaries are recorded.
* *Deferred to after 2A + F-1..F-5:* **R-3 grammar**, **R-4 generate 75**, **R-5 re-derive par/3★
  with the bot**, **R-6 re-bind AI**, **R-7b delete the exported arrays**.
*Verify:* `grep -r "level_definitions\|jellygo.swf" docs/` empty; par/3★ in `levels.rs` produced by
the generator script, not typed.

#### [ ] 2F · Fidelity fixes found by source comparison (new, 2026-12-05)
*Sources: `JELLY_GO_SOURCE_COMPARISON.md` §2–§3. These are differences against the
original's extracted config, not opinions.*
* **F-1 dispatch stream** — `send_queue` per source, emit 1 unit per **35 Hz** fixed tick
  (original `§_-8K§ = 1` at 35 FPS). Depends on 2A: the rate must not scale with frame rate.
* **F-2 held order** — sending targets a building and keeps flowing while it stays enemy,
  until the source empties or the target flips. Changes input model, not rendering.
* **F-3 visible in-flight units** — packets render their unit count and are individually
  interceptable; this is the original's main source of strategic tension.
* **F-4 D14 scoring** — `upgrades_cost` must weigh **0.5**, not 1.0 (one line). Decide
  whether to match the original or keep the easier tune.
* **F-5 six missing jelly states** — sleep / shoot / rejoice / help / over (of 8 total).
  The reverse-engineering report calls this the line between "alive" and "dead".
*Verify:* a scripted replay reproduces the original's 1.4 s empty-a-barracks timing at 60 FPS
render, and screenshots show the 6 new states.

#### [x] 2H · UI distance from the original (issue #1) — first pass done, 2026-12-05
* `HudMode::{Clean, Diagnostic}`; Clean is shipping. Level-1 frame: 8 visible HUD chrome
  elements -> 3. Diagnostic HUD still rendered by the showcase, so CI keeps covering it.
* Tutorial band -> speech bubble (charcoal card, speaker line, portrait outside, tail).
* Share bar restyled: inset well, coping strip, 2 px gutters, stepped caps, digits inside.
* Font subset: 708,920 -> 52,876 B; wasm **1,830,254 -> 1,177,579 raw** (−35.7 %),
  gzip 1,123,915 -> 797,816 (−29.0 %), desktop bin −28 %. Two tests guard it.
* Remaining: count badges (deliberately unchanged), and any second element that a
  side-by-side review flags.

#### [ ] 2E · Toolchain, CI & measurement (was invisible in v1 of this plan)
* **RP-5** Fix the CI trigger (done: `paths: ['.ci/trigger']` meant "CI only when that one file
  changes", so every post-`0db7358` push ran nothing). CI now runs on every push + PR + dispatch.
* **RP-6** `ci-out/logs/metrics.txt` per run: `frame_ms`, `wasm_raw_bytes`, `wasm_gzip_bytes`,
  `tests_passed`, `desktop_bin_bytes` — diffable in git.
* **RP-7** `[profile.profiling]` + document `samply`/`cargo flamegraph` as the profiling path;
  `cargo bloat --crates` before any size claim.
* **RP-8** Local tooling that *does* work here: `binaryen` via npm (proved `wasm-opt -Oz` = 0.0%
  on the current binary), ImageMagick for frame statistics. No local `rustc` is obtainable
  (`RUST_PERFORMANCE.md` §6, `OBSERVATIONS.md` 3.2).
*Verify:* two consecutive pushes both produce runs; metrics file changes when size/mtime changes.

**Phase 2 exit:** ledger fully populated, wasm ≤ 700 KB (font subsetting is the whole game — it is
41% of the binary), sim ≤ 2 ms worst, parity green, **and CI actually runs on every push**.

---

## PHASE 3 — Juice & feel

#### [ ] C-1 · Packet lifecycle (V09)
#### [ ] C-2 · Capture flood + wobble (V10)
#### [ ] C-3 · Camera (optional) + hit-stop + shake, all in settings (V12/F)
#### [ ] C-4 · Audio manifest (shared desktop/web) + voice limiter + ducking + lab loop + tension cue (AUDIO §1)
#### [ ] C-5 · Feedback hierarchy pass (AUDIO §2): one loud event/250 ms; threat chevrons (U13)
#### [ ] C-6 · Feel survey + tuning (record results in OBSERVATIONS)

**Exit:** recorded 10 s clips show continuous motion; survey ≥ "good" from 3 testers; reduced-motion
mode respects all of it.

---

## PHASE 4 — The desktop app (the actual product)

#### [ ] D-1 · `slime-platform` crate + window (winit) + softbuffer presenter (DESKTOP D-1..D-3)
#### [ ] D-2 · Fixed-step loop + present pacing + F3 (D-2)
#### [ ] D-3 · Unified `InputEvent` in core; both shells translate into it (D-4)
#### [ ] D-4 · Native audio via kira + shared manifest (D-5/C-4)
#### [ ] D-5 · Saves/settings in platform dirs + migration + atomic writes (D-6)
#### [ ] D-6 · Fullscreen/DPI/aspect/scale settings (D-7)
#### [ ] D-7 · Gamepad (gilrs) + keybind remap (D-8, U08/U10)
#### [ ] D-8 · Packaging scripts + CI artifacts (D-9)
#### [ ] D-9 [H] · Harness upgrades: build stamp, auto-reload pill, save export/import, F3 (D-10/ADR-0001)
#### [ ] D-10 · `--replay --verify` across all targets in CI (D-11)
#### [ ] D-11 · Retire `ci-out/` commits; publish harness (D-12)

**Exit:** downloadable build for Win/mac/Linux **opens a real window**, plays a full level with the
native input/audio/save stack, and replays verify on native + CI. The harness (if it still builds)
shows the same build stamp; if the harness lags, that is acceptable and does not block the phase.

---

## PHASE 5 — Shell parity & progression

#### [ ] E-1 · Style tokens shared Rust↔CSS (V15) + lint guard (G4)
#### [ ] E-2 · Menu: attract mode + unified panels (V18)
#### [ ] E-3 · Level select: chapter bands, best/par, boss tags, a11y palette picker (V18/U11)
#### [ ] E-4 · Result screen with score breakdown + star animation
#### [ ] E-5 · Save v3 + migration + export/import (GAME_FEATURES §8) + leaderboards (E04)
#### [ ] E-6 · Star shop (cosmetics + QoL only) (E06)
#### [ ] E-7 · Settings screen (audio/video/a11y/controls/AI) (AUDIO §1, U10)
#### [ ] E-8 · Onboarding rewrite with Dr. Bloop + spotlight steps (AUDIO §3, E08)

---

## PHASE 6 — AI tier 1: human tempo (no ML)

#### [ ] F-1 · Tempo layer (Poisson bursts, thinking pauses, hold-back, anti-metronome) (Rung 1)
#### [ ] F-2 · Feints + window acceleration (Rung 1)
#### [ ] F-3 · Difficulty profiles ×5 + adaptive (transparent) (Rung 2)
#### [ ] F-4 · 4 new personalities (Opportunist, Economist, Guerilla, Mirror) (Rung 2)
#### [ ] F-5 · AI mood indicator in HUD (readable intent)
#### [ ] F-6 · Blind A/B protocol + results logged; eval script `tools/ai/eval.py` (Rung 6)

---

## PHASE 7 — Modes & content (more game)

#### [ ] G-1 [H] · Replays UI (list, play, scrub, share file) (E01)
#### [ ] G-2 · Skirmish generator + presets + seed sharing (E02)
#### [ ] G-3 · Daily challenge (E03)
#### [ ] G-4 · Modifiers system behind `Ruleset::Enhanced` (E11)
#### [ ] G-5 · Remix campaign 25 levels (E10)
#### [ ] G-6 · Ghost racing vs replays (E14)
#### [ ] G-7 · Level TOML pipeline + validator + `--validate-content` (GAME_FEATURES §6)
#### [ ] G-8 · Endless mode (E12)

---

## PHASE 8 — AI tier 2: the tiny local model (featured, optional)

> Gate: Phase 6 metrics must be in the human band first; the model must *beat the metrics*, not
> replace them.

#### [ ] H-1 · `Opponent` trait + settings + fallback + weights manifest loader (Rung 4.4/4.6 F1)
#### [ ] H-2 · Behaviour-cloning booster (Rung 3 / F2) — the first "Adaptive" tier
#### [ ] H-3 · Data pipeline: replay export (opt-in), corpus tooling, synthetic self-play (Rung 3/4.3)
#### [ ] H-4 · Tiny net inference: int8 CNN/transformer, CPU, ≤ 5 ms/decision, action-level determinism (Rung 4.1–4.4)
#### [ ] H-5 · Quantisation + eval suite: win-rate matrix, behavioural metrics, human-band check (Rung 4.2)
#### [ ] H-6 · Blind human evaluation + tuning + "Human-like (experimental)" label (Rung 4.6 F5)
#### [ ] H-7 · 3 personalities from checkpoints (Gambler/Wall/Surgeon) (F6)
#### [ ] H-8 · Rival memory across matches (Rung 5)

**Exit:** Human-like selected → model lazy-loads (8–20 MB), decisions ≤ 5 ms, blind eval significant,
classic/adaptive untouched, replays deterministic at action level.

---

## PHASE 9 — Release hardening

#### [ ] I-1 · Accessibility audit (AUDIO §5 checklist) + ARIA board mirror
#### [ ] I-2 · Soak/fuzz nightly green (TESTING L9)
#### [ ] I-3 · Perf budgets locked; auto-degrade effects on weak hardware (P3-7)
#### [ ] I-4 · Packaging polish: icons, version metadata, portable+installer, macOS ad-hoc, AppImage
#### [ ] I-5 · Docs: player README, controls card, troubleshooting (unsigned macOS notes)
#### [ ] I-6 · Release checklist + tag + harness release + screenshots gallery

---

## Effort map (rough, for sequencing sanity)

| Phase | Relative effort | Risk |
| --- | --- | --- |
| 0 | S | low |
| 1 | L (art + text renderer) | medium |
| 2 | L | low–medium |
| 3 | M | low |
| 4 | XL (new crate, platform) | medium–high |
| 5 | M | low |
| 6 | M | medium (tuning) |
| 7 | L | low–medium |
| 8 | XL (ML) | medium–high |
| 9 | M | low |

## Dependency graph (why this order)

```
main line (desktop product):
0 ─▶ 1 ─▶ 2 ─▶ 3 ─▶ 4 ─▶ 5 ─┬─▶ 6 ─▶ 8
                             └─▶ 7 ─▶ 9
side line (streamed debug viewer, never blocking):
     [H] A-4 · [H] D-9 · [H] G-1   ← cheap harness conveniences only
```
* 1 before 2C (badges need the atlas) — but 2A (clock/referee) can start in parallel; it touches
  `slime-core` only.
* 4 before 5 (menus need a desktop shell to be judged).
* 6 before 8 (metrics before models).
* 7 after 2A (replays need determinism) and can interleave with 6.
* 9 last.