## SOURCES — where each claim comes from, and how to research the original legitimately

Rule: **do not decompile, re-host, or ship anything from the original game.** Research is about
observable behaviour (rules, numbers, feel) and about *our own* engineering. This file records what
was consulted and what was deliberately avoided.

### 1. The original game (Jelly Go, AvoxGames, 2013)

| Kind | Source | What it gave us |
| --- | --- | --- |
| Primary | Kongregate game page + developer patch notes mirrored in the page description ("no auto pause", "level 45 became much easier", "high score table") | release timeline, control scheme (click/drag/double-click/Space), feature history |
| Primary-ish | Player comments on the Kongregate page (2013–2021) | what players found immersive ("several routes to victory", "actual strategy"), and the **community roadmap** (star-upgrade shop, multiplayer, skirmish vs personalities, level editor, high-score table) |
| Secondary | Descriptions of the mechanics on game portals (send half/all, capture arithmetic, fort/lab descriptions, ~75 levels, 3 difficulty modes reported variously as 3–5 bands) | independent confirmation of the rule set; note discrepancies are recorded rather than averaged |
| Avoided | The SWF/AS3 itself, any decompiler output, ripped art/audio | legal risk; mechanics are not copyrightable but derived *files/symbols* are evidence of derivation |

**Confidence notes**
* The 5 difficulty bands (Easy/Normal/Hard/Crazy/Insane) come from our own level metadata (75 levels
  ÷ bands), not from a single authoritative source; treat band names as *ours*.
* The exact scoring multiplier (par/time, squared when slow) matches the in-repo implementation;
  portal descriptions don't document it, so it's classified as "our reconstruction that produces
  plausible star thresholds" and must stay tunable via `content/balance.toml`.
* Level layouts: the current `levels.rs` claims extraction. Phase A step A-2 re-authors them from
  *play observation* (video/screenshots/feel), not coordinate dumps. See RISKS R20.

### 2. Engineering references used for the plan

| Topic | Reference | Use |
| --- | --- | --- |
| Fixed timestep | Glenn Fiedler, "Fix Your Timestep!" (gafferongames.com) | P0-1 design (accumulator, max steps, render interpolation) |
| Deterministic lockstep | "1500 Archers on a 28.8" (GDC 2001, Age of Empires) | replay/determinism philosophy, hashing, input logs |
| Dirty rectangles / present path | classic 2D compositor practice; HTML5 `putImageData` dirty-rect overload docs | P1-3 |
| Software rasterisation in Rust | `tiny-skia`, `softbuffer` crate docs | presenter choice, D-3 |
| Audio mixing | `kira` docs (tracks, effects, clock-synced tweens) | ducking, bus structure |
| Font subsetting | `fonttools` / `pyftsubset` docs | P1-1 font budget |
| Quantised CPU inference | candle quantisation notes; community benchmarks showing int8 GEMV is memory-bandwidth-bound | AI_AND_MODEL §4.1–4.5: a 14 MB int8 model is ≈ 0.5–1 ms per decision on a laptop (reading 14 MB at ~20–40 GB/s), i.e. free at our decision cadence |
| Behaviour cloning / tiny policy nets | standard imitation-learning practice; distillation (teacher ensemble → student) | Rung 3/4 |
| Accessibility | WCAG 2.2 contrast, colour-blind simulation practice | V04, V19, AUDIO_AND_UX §5 |

### 3. Facts measured in *this* repo (not external)

| Fact | Where it was measured |
| --- | --- |
| 3.79 ms/frame cached render, 6.6–26.6 ms first render per showcase scene | `ci-out/logs/build-and-test.log` (2026-12-05 run) |
| wasm 1.65 MB, data section 1.27 MB (1 332 112 bytes) | section parser on `ci-out/web/slime_surge.wasm` |
| 37 embedded files / 1 205 KB, font 692 KB, backgrounds 279 KB, sprites 233 KB | `include_bytes!` scan + `assets/` walk |
| 17 core tests green; 20 total workspace test binaries | CI log |
| `step()` clamps dt after `sim_speed` multiply | `crates/slime-core/src/simulation.rs` |
| `merge_packets` O(n²) with wall LOS per pair | same file |
| per-frame bake hash over all gens/walls | `crates/slime-render/src/lib.rs::current_bake_key` |
| full-frame `putImageData` per frame | `web/js/app.js` frame loop |
| theme→background mapping mismatch | `crates/slime-render/src/assets.rs` vs `web/css/screens.css` |

### 4. How to research more of the original *safely*

1. Play it (if a working mirror exists) and **record only behaviour**: numbers on screen, timing,
   control responses, difficulty curve. Write them into `JELLY_GO_REFERENCE.md` as prose, not as
   asset dumps.
2. Do not extract files, do not read decompiled source, do not copy layout coordinates.
3. If a mechanic is ambiguous (e.g., does freezing a lab cancel its brew?), test it in the original
   and record the expected behaviour as a **scenario** in `tests/scenarios/` (our own representation).
4. Anything from a mirror site is untrusted input: no downloads, no executable content; portal text
   is fine.