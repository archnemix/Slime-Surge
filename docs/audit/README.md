## Slime Surge — Jelly Go parity audit & engineering plan

This folder is the **single source of truth** for making Slime Surge the definitive modern
descendant of Jelly Go: identical rules and feel, desktop-native, heavily optimised, and with
features the 2013 original never had.

### Start here

| File | What it is |
| --- | --- |
| **[`ROADMAP_V2.md`](./ROADMAP_V2.md)** | **The plan of record.** Phases 0–9, ~90 concrete steps, dependency graph, exit criteria. |
| **[`LEVEL_REBUILD_LIST.md`](./LEVEL_REBUILD_LIST.md)** | **The rebuild plan.** What is actually copied (939 placements, 305 walls, 150 par/threshold values), the 7-step ordered rebuild R-1…R-7, and the measured escalation grammar (density ×2.33, cadence L3/L5/L8/L14/L45) that the new levels must reproduce. The mechanics are frozen as the contract. |
| **[`JELLY_GO_SOURCE_COMPARISON.md`](./JELLY_GO_SOURCE_COMPARISON.md)** | **Source-to-source comparison against the original's extracted data.** All 75 par times/3★ thresholds (10/10 chapter checks, 8/8 spot values), 90/90 building stat fields, affine transform validated to 0.035 px, and the 3 real mechanic differences (stream dispatch, held orders, missing animation states). |
| **[`VERIFICATION.md`](./VERIFICATION.md)** | **What is actually true:** 4 retracted/wrong claims, claims checked online with sources, exact files read vs. not read (118 files, 53 % of Rust), and every toolchain route tested. Read this before trusting any number elsewhere. |
| [`OBSERVATIONS.md`](./OBSERVATIONS.md) | Append-only logbook. Read the last entries before starting work. Update after every step. |
| [`DECISIONS.md`](./DECISIONS.md) | ADR-0001: desktop app is the product; the website is a CI-built streaming test harness. |
| [`PROJECT_OVERVIEW.md`](./PROJECT_OVERVIEW.md) | Three-layer architecture, invariants, "1:1 first, featured later, same build". |
| [`BASELINE.md`](./BASELINE.md) | Frozen measurements (build, render ms, sizes, CI behaviour) and the D1–D13 defect register (D1 retracted, D13 fixed). |

### Deep dives (the detail behind each phase)

| File | Covers |
| --- | --- |
| [`DESKTOP_ARCHITECTURE.md`](./DESKTOP_ARCHITECTURE.md) | Why `slime-app` has no window today; winit/softbuffer/kira stack; native loop spec; CLI; 12 tasks; harness "streaming" upgrades. |
| **[`VISUAL_COMPARISON.md`](./VISUAL_COMPARISON.md)** | **Measured Jelly Go vs. us**: one real reference frame (`assets/jellygo_reference_ch1.png`), luminance/contrast/HUD-count numbers, and the ordered fix list V-1…V-7. |
| [`VISUAL_SPEC.md`](./VISUAL_SPEC.md) | 21 visual items (V01–V21) with targets and 7 acceptance gates. |
| [`OPTIMIZATION.md`](./OPTIMIZATION.md) | 40+ optimisation items (P0–P4) with root causes, gains, risks, verification, and the measurement ledger. |
| **[`RUST_PERFORMANCE.md`](./RUST_PERFORMANCE.md)** | **The Rust/LLVM layer**: release profile (now `-O3` + fat LTO), the blend-correctness fix, SIMD multiversioning, PGO, glyph atlas, and binary-size accounting (41% of the wasm is one uncompressed font). |
| [`AI_AND_MODEL.md`](./AI_AND_MODEL.md) | Six-rung AI ladder: scripts → human tempo → difficulty/adaptive → behaviour cloning → **tiny 6–15 MB int8 CPU model** → rival memory. How "feels human" is measured. |
| [`GAME_FEATURES.md`](./GAME_FEATURES.md) | 25-mechanic parity table, 12 correctness defects, 16 UX gaps, 30 enhancements, content pipeline, save schema v3, balance levers. |
| [`AUDIO_AND_UX.md`](./AUDIO_AND_UX.md) | 9 audio defects, bus architecture, feedback hierarchy, onboarding, accessibility checklist, clean-room naming table. |
| [`TESTING.md`](./TESTING.md) | Test layers L0–L9, golden scenarios/frames, replay format, perf budgets. |
| [`RISKS.md`](./RISKS.md) | 20 ranked risks with tripwires. |
| [`BACKLOG.md`](./BACKLOG.md) | Exhaustive idea register incl. explicit "no" list. |
| [`JELLY_GO_REFERENCE.md`](./JELLY_GO_REFERENCE.md) | What the original is/does + clean-room rules (what we may and may not copy). |
| [`SOURCES.md`](./SOURCES.md) | Provenance of every claim; how to research the original legally. |

### Working agreement

1. **One step at a time, in phase order.** A step is done only when its exit criteria are met *and*
   an `OBSERVATIONS.md` entry exists with numbers.
2. **Numbers, not vibes.** "Smoother / more optimised" must point at a measured value (frame ms,
   wasm bytes, hash match, test count). The ledger in `OPTIMIZATION.md` must have no empty "after".
3. **Parity first.** `Ruleset::Classic` stays bit-identical; enhancements live behind toggles.
4. **Don't get sued.** Copy rules and feel, never files, names, characters or extracted data.

### Where the code lives

`main` was empty at session start; the game lived on `arena/c262d4ee-slime-surge` (tip `b305e30`).
It is merged into this session's branch `arena/baafb38c-slime-surge` (merge `4ba6f2c`), and this
branch is now the integration branch. To publish to `main`, open a PR from here.