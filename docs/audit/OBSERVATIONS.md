# OBSERVATIONS — append-only logbook

Rules: never edit an old entry (except to fix a typo you caused). New entry at the bottom. One entry
per roadmap step, plus one for each surprise/defect discovered. Each entry ends with either
**→ roadmap unchanged** or **→ roadmap edited** + what changed and why.

---

## 2026-12-05 · Entry 0 — Where the code lives & what was audited

**Situation found at session start.** `main` = one-line README. The actual game (106 files,
~13.3k lines Rust/JS, 10.6 MB including committed `ci-out/`) was on `origin/arena/c262d4ee-slime-surge`
tip `b305e30`. That branch descends from `main`, so it merged cleanly into this session branch
(`arena/baafb38c-slime-surge`, merge commit `4ba6f2c`).

**What was inspected** (read in full or headlined): `slime-core` (`simulation.rs` 2 418 lines,
`ai.rs` 746, `pathfinding.rs` 392, `levels.rs` 437 — 176 KB generated tables, `types.rs` 759,
`tests.rs` 769), `slime-render` (`lib.rs` 886, `hud.rs` 1 211, `canvas2d.rs` 1 243,
`creatures.rs` 881, `effects.rs` 629, `assets.rs` 292), `slime-app` (238), `slime-wasm` (369),
the whole `web/` shell, `.github/workflows/ci.yml`, `.ci/trigger`, the CI log and all 9 PNGs.

**Findings that shaped the roadmap** (details in `BASELINE.md` §5/§6/§7):
* Simulation parity is *already excellent* — rules, formulas, AI archetypes, fort/lab semantics,
  power orb, decay and scoring are present and covered by 20 green tests. The gap is **feel**.
* The biggest visual defects are: murky silhouettes, tiny count text, identical-looking pods,
  flat lighting, generic font, walls that float, and a canvas/CSS style split.
* The biggest technical defects: full-framebuffer `putImageData` per frame, non-fixed simulation
  step (speed-dependent drift), O(n²) packet merge, per-frame work that should be event-driven,
  1.65 MB wasm that is 77 % embedded assets, and **no referee** to prove native/web parity.
* Legal risk: the repo *states* it extracted data from Jelly Go (levels header, "Exact AS3 …"
  comments, original symbol names). Mechanics are safe to mirror; the provenance trail is not.

**→ roadmap created** (this commit): `README.md`, `BASELINE.md`, `JELLY_GO_REFERENCE.md`,
`ROADMAP.md` (15 steps, phases A–E), `OBSERVATIONS.md`.

---
