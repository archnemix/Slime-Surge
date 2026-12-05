## PROJECT_OVERVIEW — what Slime Surge is, and the three layers that must be true

### 1. Definition (one paragraph)

Slime Surge is a **desktop, native, deterministic real-time tug-of-war strategy game** in the lineage
of Jelly Go (AvoxGames, 2013): you own jelly buildings on a board, each produces units over time, you
send half or all of them to neutral/enemy buildings, combat is arithmetic, forts shoot waves, labs
brew superweapons, one power orb drops per match, and 75 hand-tuned levels plus an AI with six
personalities give it legs. What makes it *ours* is that the engine is a 13k-line Rust workspace
that runs bit-identically as a **native desktop app**, as a headless CI renderer, and (for testing
only) as WASM in a browser harness. The desktop app is the product; the browser build is a streamed
debug viewer that exists so the latest build can be played without downloading or recompiling.

### 2. The three layers (every roadmap item belongs to exactly one)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ L3  SHELL & PRESENTATION            web/ (harness)  ·  native window (§DESKTOP)│
│     menu, level select, HUD, hats, settings, updater, audio device, input      │
│     MUST NOT change match outcomes. Owned by UX + renderer.                    │
├─────────────────────────────────────────────────────────────────────────────┤
│ L2  PRESENTATION ENGINE             slime-render                              │
│     software rasteriser + sprite compositor + effects + text.                 │
│     Reads SimState read-only. Pixel-identical on native/WASM/CI.               │
├─────────────────────────────────────────────────────────────────────────────┤
│ L1  RULES & SIMULATION              slime-core                                │
│     fixed-step deterministic sim, AI, pathfinding, scoring, levels.           │
│     Pure data in/data out. No floats-in-time, no wall clock, no I/O.           │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Invariant I-1 (parity):** same seed + same input log ⇒ same `SimState::hash()` on all three
targets. *Today this is unverified — see OPTIMIZATION P0-3.*

**Invariant I-2 (rules first):** the game must be *fully playable and understandable* with plain
1×-speed, no effects, no hats, no sound. Everything after that is enhancement layered on top, never
a prerequisite. This is the "exact 1:1 first, featured later, same build" requirement.

**Invariant I-3 (budget):** each frame has a hard budget — sim ≤ 2 ms worst case, render ≤ 8 ms p95
at 1024×640, total ≤ 16.6 ms at 60 fps (≤ 8.3 ms if we chase 120 fps on desktop). Every feature
declares its cost before it lands (`OPTIMIZATION.md` has the ledger).

### 3. Current reality in one table

| Layer | State today | Honest assessment |
| --- | --- | --- |
| L1 rules | 75 levels, 6 AI archetypes, forts/labs/orb/decay/scoring — all implemented, 17 tests green | **Parity ≈ done.** Weaknesses: non-deterministic clock handling, O(n²) hot paths, AI is good but not "human-feeling", no replays (despite determinism), no difficulty knobs. |
| L2 render | Software rasteriser, custom slime creatures with fill-mask + eye tracking, painterly procedural backgrounds, painterly-themed chapter art | **Charming but illegible**: murky silhouettes, tiny counts, flat lighting, generic font, walls float. 3.79 ms/frame on CI — fine, but far from the 1 ms it could be. |
| L3 shell | Web-only DOM UI + canvas; native app is headless screenshots only | **The desktop app does not exist yet as a window.** The web harness is a test tool that grew into the only UI. This is the biggest structural gap. |
| Tooling | CI builds/tests/renders, commits artifacts back to git | Works, but slow (~40 s/iteration), bloats git, no parity referee, no perf guards. |

### 4. The quality bar we are aiming at (the "10 years later" test)

The 2013 original is *still* pleasant because its information design is perfect: huge numbers, obvious
tiers, one toy aesthetic, instant physical feedback. We must keep all of that and add what a native
2026 build can give:

* **identical feel at 1× speed, no optional features** (Invariant I-2),
* 60–120 fps with frame-time smoothing on a laptop iGPU *and* in a 5 MB binary,
* native input (hotkeys, gamepad, drag precision), native saves, native audio with device selection,
* **"human-like" opponents** — a tiny local model (20–50 MB, CPU-only, quantised) that predicts what
  a human would do next, plus hand-written personalities as the baseline (see `AI_AND_MODEL.md`),
* replays, skirmish generator, daily challenge, accessibility, all from the deterministic core.

### 5. Reading order for a new contributor (or an AI agent)

1. `DECISIONS.md` — why desktop is the product, web is a harness.
2. `ROADMAP_V2.md` — **the phased plan of record** (this supersedes the first 15-step sketch).
3. Then whichever deep-dive the phase needs:
   `DESKTOP_ARCHITECTURE.md`, `VISUAL_SPEC.md`, `OPTIMIZATION.md`, `AI_AND_MODEL.md`,
   `GAME_FEATURES.md`, `AUDIO_AND_UX.md`, `TESTING.md`, `RISKS.md`, `BACKLOG.md`, `SOURCES.md`.
4. `OBSERVATIONS.md` — the log; read the last 3 entries before starting work.