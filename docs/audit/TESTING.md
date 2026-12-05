## TESTING — the referee system: determinism, golden frames, replays, perf, balance, visual diff

Today: 17 core tests, all green, plus 9 CI screenshots. That is a good start but it cannot catch
"the game *feels* different", can't prove web==native, and can't catch a perf regression. This
document defines the full verification system.

### 1. Layers of testing

```
L0 compile/lint:   cargo fmt --check, cargo clippy -D warnings (workspace), wasm32 target builds
L1 unit:           rules (existing 17) + new: clock, input, save migration, font coverage
L2 property:       random seeds/inputs → invariants (no panic, units conserved, no wall tunnel)
L3 golden sim:     scripted scenarios → SimState::hash() equal across native/wasm/CI
L4 replay:         recorded input logs replay to the same hash & score
L5 render:         golden frames (PNG hash) for reference scenarios; pixel-diff threshold
L6 perf:           budgets enforced in CI (sim ms, render ms, wasm bytes, allocs)
L7 balance:        headless bot ladder; par times reachable; no unwinnable levels
L8 visual a11y:    colour-blind simulation filters on screenshots; contrast checks
L9 soak/fuzz:      10-minute matches at 4× speed; random input fuzz; malicious wasm inputs
```

### 2. L3 — Golden simulation scenarios

Keep as data: `crates/slime-core/tests/scenarios/*.json`

```json
{ "name":"L14_walls_first_capture", "level":14, "seed":1234,
  "events":[ {"t":0.0,"ev":{"Select":1}}, {"t":0.5,"ev":{"Click":3}}, ... ] }
```

Run: `SimState::run_script(&scenario) -> (hash, score, stars, time)`.
The same script runs (a) in unit tests, (b) in `slime-app --replay --verify`, (c) in Node through
the wasm ABI. All three must print identical hashes. **This is the referee for every later change.**

Reference set (10, one per rule family): tutorial send, box select + multi-send, upgrade chain,
morph chain, fort volley, freeze, infect, capture-lab, orb drop + pickup, boss kill + scoring.

### 3. L5 — Golden frames

The 9 showcase screenshots become *approved baselines* (`tests/golden/frames/*.png`). CI renders the
same scenarios and computes:
* per-pixel diff ratio; fail if > 2 % of pixels differ by > 8/255 (tolerates AA noise, catches
  layout/colour regressions),
* a perceptual hash (dHash 64-bit) distance ≤ 4.
Approval flow: a failing diff posts an image pair as CI artifacts; a maintainer updates baselines
with `tools/approve_frames.sh` in the same PR as the visual change.

### 4. L4 — Replays

Format: `{version:1, level, seed, events:[{step, ev}], meta:{build, hash, score}}`.
* Recorder writes on match end (auto-save last 3) + manual "save replay".
* Player: scrub (re-sim from start or nearest keyframe; sims are fast so start is fine for < 3 min
  matches; add keyframe snapshots later).
* Verification: `--replay --verify` prints hash; CI checks 5 golden replays.
* Anti-cheat isn't a concern (single player) but a replay must never execute arbitrary code — JSON
  schema validated, unknown event types rejected.

### 5. L6 — Perf budgets (CI)

| Metric | Budget | Where measured |
| --- | --- | --- |
| sim step, L45 avg | ≤ 0.8 ms | `--bench-sim` |
| sim step, L75 worst | ≤ 2.0 ms | `--bench-sim` |
| sim allocations, steady state | 0 | counting allocator in bench |
| render p95 @1024×640 | ≤ 8 ms | CI bench (native) |
| first frame (cold) | ≤ 40 ms | showcase log |
| wasm size | ≤ 700 KB | CI (after P1-1) |
| JS present cost (harness) | ≤ 4 ms p95 | browser bench scenario (Node + headless where available; otherwise a documented manual run) |
| memory steady | ≤ 40 MB native / ≤ 25 MB wasm | OS metrics / `wasm memory` pages |

### 6. L7 — Balance & content validation

* `--validate-content`: every level: blue start exists, all buildings reachable, min spacing,
  par time within 3× of bot completion, 3-star achievable by bot (score ≥ threshold).
* Bot ladder: 6 archetypes × 3 difficulty × all levels headless; report win rate per level; flag
  levels where the *strongest* bot loses > 60 % (too hard) or wins < 5 % (too easy).
* Skirmish generator fuzz: 1000 seeds; assert connected graph & solvable.

### 7. L9 — Soak & fuzz

* `--soak 600 --speed 4`: 10 min simulated in seconds; asserts no NaN/hash divergence/panic and
  memory stable.
* Input fuzz: random pointer/key sequences (seeded) — no panics, state stays valid (units ≥ 0, no
  packet with dst out of range).
* WASM fuzz: invalid enum/hat/level values from JS (the current `%` reads) must clamp, not panic.
  **Important today:** a panic inside `thread_local` bricks the harness page (D4).

### 8. Test infrastructure tasks (ordered)

| # | Task | Notes |
| --- | --- | --- |
| T1 | `SimState::hash()` + scenario runner + 10 scenario JSONs | foundation for L3 |
| T2 | Native `--replay --verify` | uses T1 |
| T3 | Node harness replay script (`tools/verify_wasm.mjs`) | parses wasm exports, runs scenarios |
| T4 | CI job matrix: native + wasm parity | fail loud |
| T5 | Golden frames + approval script | L5 |
| T6 | Perf guard job + `--bench-sim` | L6 |
| T7 | Content validator + CI | L7 |
| T8 | Soak/fuzz job (nightly) | L9 |
| T9 | Colour-blind screenshot filter job | L8 |
| T10 | Browser perf bench (Playwright when available; fallback: documented manual) | L6 |

### 9. What "done" looks like

* Any rules change breaks at least one of L1–L4 before it lands (tests are the spec).
* Any visual change produces a reviewable image diff.
* Any perf change has a ledger row with before/after.
* Replays from any version replay exactly on that version (version field pins behaviour).