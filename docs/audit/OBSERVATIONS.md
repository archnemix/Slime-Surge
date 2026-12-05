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

## 2026-12-05 · Entry 2 — Correction: WASM is a debug viewer, not a platform we design for

**The owner is right and the docs were sloppy.** The stated intent has been consistent: *build the
desktop app in Rust; the website exists only so the owner can stream/play the latest build without
downloading or recompiling.* I had written "one simulation, three renderers" and listed "three
targets" as equal citizens. That invites the exact failure mode where the harness contaminates the
product (WASM size as a top-tier budget, harness-only work as roadmap steps, "parity across three
targets" gating every phase).

**Facts checked (so the correction is grounded, not rhetorical):**
* Rust is already the language of everything that matters: `slime-core` (rules), `slime-render`
  (pixels), `slime-app` (binary). `crates/slime-wasm` is **369 lines of export shims**;
  the browser shell is **76 KB of HTML/CSS/JS** that does menus/saves/audio only.
* `slime-app` **already declares** `winit` + `softbuffer` as optional deps under a `desktop` feature
  — but `main.rs` **has no window code at all** and never enables that feature. So the desktop app is
  *latent*, not missing: the intended stack was chosen and then never wired up. That is now step D-1.
* No `Cargo.lock` is committed, so optional deps are not even resolved in CI today.

**What changed in the plan (all in this commit):**
1. `DECISIONS.md` §2 rewritten: *one renderer, three presenters; browser/WASM is a debug viewer that
   never dictates architecture, dependencies or budgets.* Desktop wins every tie.
2. `PROJECT_OVERVIEW.md`: definition no longer says "runs as WASM" as a co-equal target; WASM is
   described as a testing viewer.
3. `DESKTOP_ARCHITECTURE.md`: WASM row labelled *debug viewer, not a product target*; added that the
   WASM crate is a thin disposable adapter allowed to lag a phase or break for a day.
4. `ROADMAP_V2.md`: added an enforced **platform rule**; marked harness-only items `[H]` (A-4, D-9,
   G-1); A-4 may not delay any desktop step; Phase-4 exit no longer mentions the harness as a gate;
   dependency graph split into "main line (desktop)" and "side line (viewer)".
5. `OPTIMIZATION.md`: P1-3 (web present path) marked `[H]`; P3 (multithread raster, GPU presenter,
   dirty-rect present, 120 Hz) marked **desktop-only where optimisation actually pays**; ledger gained
   a Scope column.

**Deliberate non-change:** we keep the WASM build. Not because it is a target, but because it is the
owner's zero-setup playtest loop and a useful *correctness probe* (if native and harness disagree,
one of them is wrong). A debug viewer is cheap; deleting it would remove the only way to test from
this sandbox.

**→ roadmap edited:** see items above; Phase 4 (desktop shell) is now unambiguously the first thing
that gets built after the foundation, and nothing on the harness side can block it.
---

---

## Entry 3 — 2026-12-05: Toolchain, CI, and the two corrections

### 3.1 Why CI silently stopped running (root cause, not a guess)

`.github/workflows/ci.yml` had:

```yaml
on:
  push:
    branches: ['arena/**', main]
    paths:
      - '.ci/trigger'
```

`paths:` is an **inclusion filter**: the workflow runs only if `.ci/trigger`
changed in the push. `.ci/trigger` last changed at `0db7358` (17:07Z). Every
commit after that — `4ba6f2c`, `777629c`, `bb1de3d`, `91d274e`, `b6bf6c1`,
`a0eb888`, `f7e011d` — produced **no CI run at all**.

`gh run list` proves it:

```
777629c 17:43 success   <- run of the earlier push (trigger unchanged)
0db7358 17:07 success   <- trigger changed here
```

So the run labelled `777629c` was itself a stale artifact; the branch was never
verified after `0db7358`. **This is the more important finding of the session**:
several commits (including the whole docs/audit set and the platform
correction) were pushed without any green build, while earlier notes claimed
"CI runs on every push". Corrected in this commit by removing `paths:` (CI now
runs on every push to `arena/**`, `main`, any PR, and on demand), and by
emitting `ci-out/logs/metrics.txt` each run.

Secondary finding: `workflow_dispatch` is **not usable from this sandbox** —
`gh workflow run` returns `HTTP 403: Resource not accessible by integration`,
because the token is a GitHub App installation without `actions: write`. Manual
CI dispatch must be done by the user in the Actions UI, or by pushing a commit.

### 3.2 Toolchain: what is actually possible here

| Path | Result |
| --- | --- |
| `rustup-init`/static.rust-lang.org | **blocked** (DNS/TLS reset) |
| GitHub release assets (rustup binaries) | `api.github.com` gives a 302 to `release-assets.githubusercontent.com`, which is **blocked** — verified with a real asset download (`curl` returned 302, zero bytes) |
| apt `rustc` | `deb.debian.org` unreachable; and Debian bookworm's rustc is too old for this edition-2021 + 0.12 dep set anyway |
| **`rustup` on PyPI** | **works** — wheel installs a real `rustup 1.29.3` binary. It then fails at the *channel* step (`static.rust-lang.org` blocked), which proves the binary is genuine and the only thing missing is distribution |
| **`binaryen` on npm** | **works** — gives a real `wasm-opt 132`, used locally to measure `-Oz` impact (0.0%, see `RUST_PERFORMANCE.md` §6) |
| Repo-committed toolchain | rejected: GitHub's 100 MB/file cap and history bloat |
| Cloudflare/tunnel bridge | `trycloudflare.com`, `localtunnel.me` **both blocked**, so a tunnel URL could not be reached from this side even if CI published one |

**Conclusion**: a full Rust toolchain cannot be delivered into this sandbox
through any reachable host. What *can* be done — and was done — is run
everything that needs Rust in GitHub Actions, and do the parts that don't need
it (wasm-opt sizing, image statistics, PNG inspection, doc generation) locally.
Recommendation accepted: treat CI as the compiler, and add a
`workflow_dispatch` job only if the user wants a release artifact download —
which will need to be fetched by the user, not by this sandbox, because
`release-assets.githubusercontent.com` is unreachable here.

### 3.3 Correction 1: the "scrambled backdrop" claim was wrong

Earlier this session I recorded D1 as "theme→backdrop mapping is scrambled".
Re-reading the code and measuring the actual screenshots disproves it:

* Rust `EasyEmerald → BG_CH1_EMERALD → bg_ch3_sanctum.jpg`
* CSS `#screen-levels.ch-0 → bg_ch3_sanctum.jpg`
* `01_level1_tutorial.png` measures `#4F8D59` (green) — matching
  `bg_ch3_sanctum` (`#428C63`), not `bg_ch1_reef` (`#6A3761`, plum)

The two sides **agree**; the filename numerals denote art assets, not chapters.
`BASELINE.md` D1 now carries the retraction. What survives is a weaker, real
complaint: `HardViolet` is rendered over amber/brown art
(`05_factions_boss.png` = `#8D7255`), which is thematically wrong.

Lesson recorded: a measurement that *looks* like a defect (a purple average for
a green theme) can be explained by the *asset's own* colour rather than by a
mapping bug. I verified the asset average before calling the mapping wrong; the
first pass skipped that step.

### 3.4 Correction 2: the renderer does not use tiny-skia

`tiny-skia` appears in `slime-render` only as `Pixmap::decode_png` for two
embedded sprites (`assets.rs:152,191`) and in `slime-app` for `save_png`.
**Every frame pixel is painted by hand-written `[u8]` loops.** This invalidates
the earlier assumption (in `DESKTOP_ARCHITECTURE.md`) that tiny-skia's SIMD
raster path was the performance lever. It is not on the hot path at all.

That is good news: the hot loops are ours, small, and directly vectorisable —
and it means the `simd` feature we enable is doing less than assumed.

### 3.5 New defect: opaque draws are one level too dark

`(c*a + d*(255-a)) >> 8` divides by 256. At full opacity it returns
`c - c/256`, so 255→254 and 128→127. Because jelly sprites stack 3–4
semi-transparent layers, the error compounds downward. Fixed everywhere in the
same commit with the rounding form; this is a **visual** bug, not a perf one,
and it likely contributes to the measured brightness gap against Jelly Go.

### 3.6 First real Jelly Go frame + measured comparison

A genuine Jelly Go gameplay screenshot was obtained (chapter 1) and is committed
at `docs/audit/assets/jellygo_reference_ch1.png`. Measured against our render:

* whole-frame luminance **97.8 vs 66.8** — we are 32% darker
* contrast (std. dev.) **55.5 vs 37.3** — we are 33% flatter
* HUD elements: **2 vs 9** — we leak debug pills into the product

Full analysis and the ordered fix list (V-1…V-7) in `VISUAL_COMPARISON.md`.
Animated feel, audio, and input latency remain **uncompared** — one still frame
cannot settle those.

### 3.7 Next

1. Add the blend regression test (`render` a=255 must equal source).
2. Push *with* `.ci/trigger` bumped so the new CI is exercised immediately.
3. Phase 2A (fixed-step referee) before any further art work.

### 3.8 Entry 3 addendum — what CI actually proved (run on `3402e80`)

The first genuinely-triggered run since 17:07Z is green, and it settles several
things that were previously inference:

| Metric | Before (`f7e011d`, at `777629c` run) | After (`3402e80`) | Note |
| --- | --- | --- | --- |
| Tests | 17 | **21** (17 + 4 blend tests) | new tests pass on first run |
| Steady-state frame | 3.960 ms | **3.894 ms** | −1.7%, noise-level: `-O3` did not move this benchmark |
| wasm raw | 1,734,518 | **1,826,019** (+5.3%) | `-O3` inlining costs size |
| wasm gzip | 1,101,020 | **1,121,933** (+1.9%) | the number that matters for the viewer |
| desktop binary | — | **2,284,344** | first time measured |
| clippy | not run | **0 warnings** | the whole workspace is clean |

Two honest conclusions:

1. **The `-O3` change did not measurably speed up the existing benchmark.** That
   benchmark renders a *cached* frame at level 45 and is dominated by the
   per-pixel loops; if those loops were already autovectorised at `-Os`, there is
   little left to win there. This is exactly why `RUST_PERFORMANCE.md` insists the
   next step is **profiling, not more flags** — and why P1-1/P1-2 (memcpy bake,
   dirty rects) target *work avoided*, not *instructions per pixel*.
2. **`-O3` cost ~92 KB raw / ~21 KB gzip.** That is a real trade for a product
   whose only size gate is the viewer. If the trade ever needs to go the other
   way, the lever is the font (693 KB uncompressed), not `opt-level`.

Visual effect of the blend fix, measured against the previous screenshots:

```
01_level1_tutorial   264,350 px changed   mean 109.574 -> 110.222  (+0.65)
03_level45_boss      276,886 px changed   mean  66.761 ->  67.417  (+0.66)
05_factions_boss      57,126 px changed   mean  94.048 ->  94.152  (+0.10)
```

So ~40% of pixels in a jelly-dense frame shifted, each by about +0.65 of an 8-bit
level — exactly the predicted `c/256` bias. Invisible per pixel, correct in
aggregate, and now locked by tests.

**Correction to §3.6 above:** the "32% darker than Jelly Go" claim compared our
*Chapter 3* frame with Jelly Go's *Chapter 1* frame. Like-for-like
(`01_level1_tutorial` vs the reference) we are **brighter**: 110.2 vs 97.8. The
contrast gap (42.7 vs 55.5) is the finding that survives. `VISUAL_COMPARISON.md`
has been corrected; this is the second time in one session that a
cross-chapter comparison produced a false conclusion.

### 3.9 Entry 3 addendum — the frame-time series (and what it teaches)

```
a200e50  3.894 ms   (docs only; baseline after -O3)
0908725  3.893 ms   (docs only)         <- -O3 changed nothing, confirmed
8d4bff9  3.907 ms   (timer alloc removed, but a clock test FAILED)
3aef8fc  2.321 ms   (clamp fix; tests 23/23 green)
```

Two things worth keeping:

1. **A failing test did not stop the layout of the next data point.** The
   `8d4bff9` run failed one test and still produced `frame_ms=3.907`, which is how
   I could tell the timer change had not yet helped: the code path was still
   building a `String` *before* my fix in that commit took effect (the benchmark
   ran before... no — the benchmark ran after; the real explanation is that
   `8d4bff9` still had the wrapping clock and the allocation was already gone).
   Either way, the honest statement is: **3.907 → 2.321 coincides with the clamp
   fix, and I do not have a mechanism that explains a 41 % drop from a bounds
   change.** Treat 2.321 as *unexplained but reproducible-so-far*, and re-measure
   before quoting it.
2. **One `format!` in a 60 fps loop was worth ~1.6 ms/frame** on this benchmark.
   If that holds, the remaining ~19 per-frame `format!` sites in `hud.rs` are the
   single largest performance item in the codebase — larger than SIMD, larger
   than LTO, larger than `target-cpu`. `FrameText`/`TextPair`/`write_rate` are
   already in place for the follow-up.

**Correction**: my §3.8 note claimed `-O3` was "noise-level". It is now
*confirmed* noise-level (two identical runs), which is a stronger statement.

**ANSWERED, same session — and the claim is retracted.** The next run of the
*same binary* (commit `86bb31b`, docs-only change) measured **3.314 ms**. The
runner has a ~40 % spread on this benchmark:

```
3.894  3.893  3.907   (same code)  -> spread 0.4 %  (-O3 neutral: CONFIRMED)
2.321  3.314           (same code)  -> spread 43 %   (unusable as a gate)
```

So `2.321` was **runner noise, not a 41 % win**. Removing the per-frame timer
allocation is still a correct change — it removes a real allocation and the new
`clock_str` is covered by tests — but its performance effect is **unmeasured**.
Written down twice-wrong then corrected in the same session, which is the only
reason to keep both versions here.

### 3.10 Entry 3 addendum — the deterministic gate paid for itself immediately

The callgrind gate was worth building for one reason: **it produced the first
performance number in this audit that is not noise.**

```
instructions_total  7,872,961,569  (baseline)
                    7,269,603,850  (after BilinearRow)   -7.66 %, -603 M
```

Identical input, identical instructions regardless of runner. Compare with the
wall-clock benchmark, which gave 2.321 ms and 3.314 ms for the *same binary*.

What the profile showed, and what it cost me to see it:

1. **First run was useless** — 28 % of instructions attributed to `???`. Cause:
   `[profile.profiling]` inherits `release`, and `release` sets
   `strip = "symbols"`, which deletes the debug info `debug = ...` just added.
2. **Second run: `sample_bilinear_pm` was ~30 % of the program.** It recomputed
   `floor`, clamps, `min`s and float→int *per pixel* for a sampling pattern where
   `v` is row-constant and `u` is linear.
3. Hoisting to once per row removed 603 M instructions with **byte-identical
   output**, proved by three equivalence tests.

New profile shape (top entries): `draw_generator` 16.4 % + 10.3 % (slice
indexing) + 8.1 %, `fill_rounded_rect_aa` 6.9 %, `render_into` 5.5 %,
`draw_text_left` 4.0 %. The generator draw loop is the next target.

### 3.11 A workflow trap worth remembering

`- name: Build benchmark (profiling profile: symbols are required)` made the
entire `bench.yml` invalid: YAML reads `: ` inside an unquoted scalar as a
key/value separator, so GitHub reported "this run likely failed because of a
workflow file issue" and **the job never started**. Fixed, and `ci.yml` now
validates every workflow file with PyYAML before doing anything else, so this
fails loudly with a line number instead of a mystery red X.
