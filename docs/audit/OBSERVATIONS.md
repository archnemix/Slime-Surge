## OBSERVATIONS — append-only logbook

Rules: never edit an old entry (except to fix a typo you caused). New entry at the bottom. One entry
per roadmap step, plus one for each surprise/defect discovered. Each entry ends with either
**→ roadmap unchanged** or **→ roadmap edited** + what changed and why.

---

### 2026-12-05 · Entry 0 — Where the code lives & what was audited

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

### 2026-12-05 · Entry 1 — Deep-dive expansion + product decision (desktop-first)

**Trigger:** user asked for a much deeper, no-limit, step-by-step breakdown, and clarified that the
**desktop app is the product** while the **website is only a streaming test harness** (so testing
never requires downloading/recompiling/gitting).

**What was produced (this commit)**
* `DECISIONS.md` — ADR-0001: web = CI-built streaming harness of the *same* binary; desktop = product;
  no gameplay in JS; `ci-out/` stops being a git mailbox.
* `PROJECT_OVERVIEW.md` — three-layer model (L1 sim / L2 render / L3 shell), invariants I-1..I-3,
  the "1:1 first, featured later, same build" rule.
* `DESKTOP_ARCHITECTURE.md` — the finding that `slime-app` has **no window at all**, plus the
  recommended stack (winit + softbuffer + kira + platform dirs), the native loop spec, CLI surface,
  and a 12-task checklist.
* `VISUAL_SPEC.md` — 21 visual items (V01–V21) with targets, 7 acceptance gates (G1–G7), and what
  each reference screenshot must look like after the work.
* `OPTIMIZATION.md` — 40+ items (P0–P4) with root causes, fixes, expected gains, risks, verification;
  includes the measured basis: 3.79 ms/frame, 1.65 MB wasm (1.27 MB data), 9 text passes per outlined
  number, full-frame `putImageData`, O(n²) merge.
* `AI_AND_MODEL.md` — six-rung ladder from the existing 6 scripts → human tempo → difficulty/adaptive
  → behaviour cloning (booster) → **tiny int8 local model (6–15 MB typical, ≤ 50 MB ceiling) that
  runs on CPU and only makes decisions every 0.5–2 s** → rival memory. Includes how "feels human" is
  *measured* (5 behavioural metrics + blind evaluation), determinism rules, and data consent.
* `GAME_FEATURES.md` — 25-row parity table (all ✅), 12 correctness defects (G01–G12), 16 UX gaps,
  30 enhancement candidates, content pipeline, save schema v3, balance levers.
* `AUDIO_AND_UX.md` — 9 audio defects (A1–A9), target bus architecture, feedback hierarchy, onboarding
  design, accessibility checklist, final clean-room naming table.
* `TESTING.md` — L0–L9 test layers, golden scenarios, golden frames, replay format, perf budgets.
* `RISKS.md` — 20 ranked risks with tripwires (legal, desktop-never-lands, native/wasm drift, etc.).
* `BACKLOG.md` — the exhaustive idea register (A/B/C/D/E/F/G) including explicit "no" list.
* `SOURCES.md` — what we consulted for the original (behaviour only), engineering references, and
  which facts were measured locally.
* `ROADMAP_V2.md` — **the plan of record**: phases 0–9 with ~90 concrete steps, dependency graph,
  effort map, and per-phase exit criteria.

**Key judgement calls**
* Ordering chosen: legibility (Phase 1) and determinism/perf (Phase 2) before juice and before the
  desktop shell; the shell is XL so it gets its own phase (4) rather than being mixed with gameplay.
* The single cheapest *product* decision is the desktop shell (Phase 4); the single cheapest *quality*
  decision is the count badge + capacity ring (Phase 1, B-2).
* The AI model is deliberately **Phase 8**, not Phase 1, because (a) heuristics already get 80 % of
  "feels human", (b) the model only becomes meaningful once behavioural metrics exist, (c) it is
  optional content and must never block the base game.

**→ roadmap edited:** `ROADMAP_V2.md` now supersedes the first `ROADMAP.md` sketch (kept for history).

---

### 2026-12-05 · Entry 1b — CI continuity check (no surprise from the path filter)

**Observed:** the previous assumption ("CI only runs when `.ci/trigger` changes") is **wrong** — the
workflow has `on.push.branches: ['arena/**', main]` *and* a `paths` filter; for a branch push the
branch filter matches, so **every push to this branch triggers CI**. The docs-only commit `777629c`
produced green run 47549534790 (58 s) and the bot committed fresh artifacts (`e4ac516`): 17/17 tests,
9 screenshots, bench **3.960 ms** (vs 3.793 ms on the earlier run — runner noise), wasm rebuilt.

**Consequence:** the observation loop for every later step is: push → CI (~1 min) → pull → read
`ci-out/logs/build-and-test.log` + look at the new PNGs. No `.ci/trigger` bump needed. Also, the
"publish `ci-out/` as artifacts" item (A-4) is still worth doing for size, but it is *not* needed to
make previews refresh.

**New fact for the budget ledger:** wasm transfers as **1.05 MB gzipped** (1.65 MB raw). The size
guard in OPTIMIZATION should measure *both* raw and gzip, with separate budgets (raw ≤ 700 KB /
transfer ≤ 500 KB after the font subset).

**→ roadmap edited:** A-4 keeps "artifacts, not git" but without the (incorrect) claim that previews
depend on it; BASELINE §9 records the CI behaviour and the raw-vs-gzip split.
---
## 2026-12-05 · Entry 1c — Readability packaging

Readers complained (rightly) that 18 files is a maze. Added `tools/build_audit_book.sh` which regenerates
`docs/audit/SLIME_SURGE_FULL_AUDIT.md` (2.7k lines, all sections, TOC) so the whole audit reads as one
document. Headings demoted one level so the book has a real outline. Split files remain canonical.

→ roadmap unchanged.
---
