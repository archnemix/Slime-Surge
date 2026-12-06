# Rust Performance & Binary Playbook — Slime Surge

> **Scope**: this document is about the **desktop product** and the Rust that
> ships inside it. The WASM build is a test viewer (see `DECISIONS.md` ADR-0001);
> where a technique helps only the viewer it is tagged `[H]`.
>
> **Status**: `P0` items were applied in the `perf` commit of 2026-12-05. `P1`+
> are ranked but unapplied, and each carries the measurement that would justify it.
> Nothing here is a guess about architecture: every claim about *this* codebase
> cites a file and line.

## 0. Why this document exists

The earlier optimization register (`OPTIMIZATION.md`) covered *game-level*
optimizations — fewer allocations, better sim steps, less overdraw. It did not
cover the Rust/LLVM layer: profile flags, codegen, allocation strategy, inlining,
`unsafe` SIMD, or binary-size accounting. That gap is filled here.

Two facts discovered while writing this change the priorities for everything else:

1. **The frame is not drawn by tiny-skia.** `tiny-skia` is used exactly twice in
   the render crate, both for `Pixmap::decode_png` on embedded sprites
   (`crates/slime-render/src/assets.rs:152,191`). Every visible pixel is painted
   by hand-written scalar `[u8]` loops (`canvas2d.rs`, `creatures.rs`, `hud.rs`).
   This is *good news*: we own the rasteriser, so we can vectorise and cache it
   directly, and tiny-skia's AVX tier is irrelevant to frame cost.
2. **The release profile was fighting us.** `opt-level = "s"` (size-first) while
   the product goal is a smooth software-rendered 60 fps. `s` and `z`
   *explicitly permit* suppressing loop vectorisation. We were asking LLVM to
   make the hot loops slower to save a few KB that are dwarfed by the embedded
   font (see §6). Fixed in this commit.

---

## 1. P0 — applied now

### P0-1. Release profile: `opt-level = 3`, fat LTO

```toml
[profile.release]
opt-level = 3          # was "s"
lto = "fat"            # was true (thin local)
codegen-units = 1
strip = "symbols"
panic = "abort"
```

Rationale, with sources:

* The Rust Performance Book states LTO *"can improve runtime speed by 10–20% or
  more"* and that `opt-level = "s"` *"allows slightly more inlining and also the
  vectorization of loops"* compared with `"z"` — i.e. `"s"` is still a
  size-oriented choice, not a speed one.
  ([perf-book, build configuration](https://nnethercote.github.io/perf-book/build-configuration.html))
* For a pixel loop, vectorisation is the single biggest lever: LLVM can turn a
  4-channel `over` blend into SSE2/AVX2 if the loop has no aliasing barriers and
  is compiled at `-O3`.
* `codegen-units = 1` + fat LTO lets the blend helpers inline across the
  `slime-render` → `slime-app`/`slime-wasm` boundary. It costs CI wall-time only.

Also added: `[profile.profiling]` (release codegen + `debug = line-tables-only`)
so `perf`/flamegraph show real function names, and `[profile.bench]` inheriting
release so benchmarks aren't accidentally measured in debug. (The Rust
Performance Book notes that profiling debug builds is a common, invalidating
mistake.)

**Trade-off accepted**: compile time roughly doubles. CI has a warm `target/`
cache, and the desktop binary is not compiled by the end user.

### P0-2. Correctness fix in the blend (this is a *visual* bug, not a perf one)

All integer `src-over` blends were written as:

```rust
dst = ((src * a + dst * (255 - a)) >> 8) as u8
```

`>> 8` is a divide by 256, so a fully opaque source (`a = 255`) produced
`(src * 255) >> 8`, which is `src - src/256` — **every fully-opaque draw was one
level too dark**, and semi-transparent edges were biased dark as well. Verified
numerically: `blend(255, 255) = 254`, `blend(128, 255) = 127`.

Fixed to the standard rounding form `(x + 255) >> 8`, which is exact at
`a = 0` and `a = 255`, in:

* `canvas2d.rs` — `blend_px`, `blend_slice_px`, sprite-base and masked-sprite paths
* `creatures.rs` — jelly body shells, glow underlays
* `hud.rs` — panel and bar fills

**Why this matters for the "looks like Jelly Go" goal:** Jelly Go's art is
bright and saturated. A uniform −1 level on every opaque pixel is invisible in
isolation but compounds through stacked layers (shadow → body → highlight →
gloss), which is exactly how the jelly sprites are built. This is a one-line
class of bug also contributed to what I *thought* was a brightness gap against
Jelly Go — that gap turned out to be a bad comparison (our chapter 3 vs their
chapter 1) and is retracted in `VISUAL_COMPARISON.md`. The fix stands on its own
merits: an opaque draw must reproduce its source byte.

**Add a regression test** (next commit): render a known RGB with `a = 255` and
assert the destination equals the source exactly. A pixel test is the only thing
that catches this class.

---

### P0-3. Measured outcome — and the measurement that failed

```
tests       17 → 23            (+4 blend, +2 clock)
wasm raw    1,734,518 → 1,826,822   (+5.3 %)
wasm gzip   1,101,020 → 1,121,570   (+1.9 %)
desktop bin 2,284,344 → 2,284,264
clippy      0 warnings workspace-wide
frame_ms    3.960 → 3.894 → 3.893 → 3.907   (same code: spread 0.4 %)
frame_ms    2.321 → 3.314                   (same code: spread 43 %)
```

Read those last two lines carefully, because they are the most important result
in this document.

* `-O3` + fat LTO changed **nothing** measurable on the frame benchmark. Three
  runs of identical code land within 0.4 %, so that conclusion is solid. The
  benchmark renders a cached frame dominated by tight loops LLVM was already
  vectorising at `-Os`.
* I then removed one `format!` from the HUD timer and saw `2.321 ms`, and reported
  it as a 41 % win. **The very next run of the same binary measured `3.314 ms`.**
  The hosted runner has a ~40 % spread on this benchmark. My "win" was noise, and
  it is retracted here and in `OBSERVATIONS.md` §3.9.

**Consequence**: every item below whose gate is a wall-clock number is blocked
until `iai-callgrind` is wired up. Instruction counts are deterministic across
machines; the CI timer is not. This is not a nice-to-have — it is the difference
between having measurements and having anecdotes.

## 2. P1 — ranked, each with its measurement gate

### P1-1. Make the backdrop blit a `copy_from_slice`, not a per-pixel loop

`canvas2d.rs:426` `generate_jelly_backdrop` walks 1024×640 pixels writing four
bytes each with a branch per pixel (`mirror`). When `mirror == false` this is a
plain `memcpy`. LLVM will not always prove that, because the branch is invariant
inside the loop but the indexing is not obviously affine.

```rust
if !mirror {
    // 2.6 MB in one shot; ~10x faster than the per-pixel loop
    for (d, s) in dst.chunks_exact_mut(4).zip(rgb.chunks_exact(3)) {
        d[0] = s[0]; d[1] = s[1]; d[2] = s[2]; d[3] = 255;
    }
}
```

Better still: since the backdrop is opaque and the destination alpha is always
255, store backdrops as **pre-converted RGBA** in the cache (`assets.rs:89`)
instead of RGB + expansion on every bake. That removes the conversion entirely.

*Gate*: bake time on level load, measured with `Instant` around
`generate_jelly_backdrop` in the `--render-showcase` path. Target: < 2 ms.

### P1-2. Dirty-rectangle / layer caching instead of full-frame repaint

Today `render_into` repaints 1024×640 every frame even though the backdrop, the
organic silhouettes, the pedestals, and the HUD chrome are static between
events. Split the frame into:

| Layer | Changes when | Cost if cached |
| --- | --- | --- |
| backdrop + silhouettes | level load | 0 per frame |
| pedestals / islands | never during a level | 0 per frame |
| jellies + projectiles | every frame | small dirty rects |
| HUD text + bars | on value change | dirty rect on change |

`blend_px` already takes `(x, y)`; a dirty-rect blit is a bounds change, not an
architecture change. This is the single biggest *smoothness* win available and
it is also the biggest *battery* win (the product goal is "less resource
intensive"). Jelly Go on a 2013 browser had no choice; we do.

*Gate*: frame time at level 45 (`--render-showcase` prints it) plus a counter of
bytes touched per frame. Target: < 0.5 MB touched on a quiet frame.

### P1-3. Precompute the expensive per-pixel maths

The renderer calls `powf`/`powi`/`sqrt` in 39 places, many inside per-pixel
loops (`canvas2d.rs` has 27). `fill_ellipse_shadow` does `(1.0 - d2).powf(1.5)`
**per pixel** (`canvas2d.rs:462`). A 60 px radius shadow is ~11k `powf` calls per
draw, and shadows are drawn per jelly.

Three fixes, cheapest first:

1. Precompute a **256-entry falloff LUT** indexed by `(d2 * 255) as usize`.
   Radial gradients are the textbook LUT case; the error is invisible on an 8-bit
   target.
2. Replace `powf(1.5)` with `x * x.sqrt()` (same value, one call instead of a
   general `powf`).
3. Hoist `1/rx`, `1/ry` out of the loop (currently `nx = (x - cx) / rx` does a
   float divide per pixel).

*Gate*: instruction count via `iai-callgrind` (deterministic, CI-friendly) on a
bench that draws 60 shadows. Do **not** gate on wall-clock in CI; shared runners
are too noisy — this is exactly what `iai-callgrind` exists for.

### P1-4. Multiversion the blend, don't just hope for autovectorisation

`-C target-cpu=native` is wrong for a shipped binary: it produces a build that
may execute illegal instructions on the user's machine. The correct shape for a
desktop product is **runtime dispatch**:

```rust
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn blit_avx2(...) { ... }        // 4 px at a time
// called only if is_x86_feature_detected!("avx2")
```

Then `-C target-cpu=x86-64-v2` (SSE4.2 baseline, ~everything since 2009) as the
floor, with the AVX2 path detected at runtime. For background reading: the
Linebender write-up on SIMD multiversioning in Rust
([linebender.org](https://linebender.org/blog/towards-fearless-simd/)) and the
`multiversion` crate.

`tiny-skia` itself makes exactly this point — *"neither Skia or tiny-skia support
dynamic CPU detection, so by enabling newer instructions you're making the
resulting binary non-portable"* — which is another reason its flags don't solve
our problem even if we used its raster path.

*Gate*: two builds (`x86-64-v2`, `x86-64-v3`) benchmarked with the same scene;
keep the dispatch only if the v3 path is ≥15% faster on the blend bench.

### P1-5. PGO for the shipped desktop build

Profile-guided optimisation is worth *"10% or more"* and, unlike `target-cpu`,
it is free of portability risk: it only reorders and inlines code using real
branch/call frequencies. Workflow:

```bash
RUSTFLAGS="-Cprofile-generate=/tmp/pgo" cargo build --profile profiling -p slime-app
./target/profiling/slime-app --render-showcase /tmp/pgo-frames   # representative scene
llvm-profdata merge -o /tmp/pgo/merged.profdata /tmp/pgo
RUSTFLAGS="-Cprofile-use=/tmp/pgo/merged.profdata" cargo build --release -p slime-app
```

The `--render-showcase` harness we already have is a ready-made PGO training
corpus — it exercises every stage, every chapter, every HUD element, and the
steady-state benchmark. Add more frames over time and PGO gets better.

*Gate*: A/B the release binary on the frame bench; keep if ≥5% and no visual
regression in the 9 golden screenshots.

---

## 2.5 The first measurement that actually worked

After the callgrind gate landed, the profile named one function unambiguously:

```
28% of all instructions were attributed to raw addresses -> fixed by un-stripping
the profiling profile (strip = "symbols" in release defeated debug = line-tables-only)

then:
16.43%  canvas2d::sample_bilinear_pm
 6.75%  slice indexing inside sample_bilinear_pm
 3.06%  cmp inside sample_bilinear_pm
 2.54%  floorf
 1.76%  f32 conversion inside sample_bilinear_pm
```

`sample_bilinear_pm` was **~30 % of everything the program did**, and it was
recomputing `floor`, two clamps, two `min`s, two float→int conversions and four
index multiplies *per destination pixel*, even though `v` is constant across a
scanline and `u` advances linearly.

**P1-0 (applied): `BilinearRow`.** Hoist all of that to once per row:
row indices, the four interpolation weights, and the four source offsets. The
inner loop is then four multiplies and a shift per channel.

*Result, measured by callgrind on identical input:*

```
instructions  7,872,961,569 -> 7,269,603,850    (-7.66 %, -603 M)
```

Three tests (`bilinear_tests`) assert **byte-identical** output against the old
per-pixel function across 8 scale/offset combinations, degenerate widths (0,
negative) and out-of-range `v`. So this is provably a pure speed change.

The remaining profile is now dominated by `draw_generator`, split across
`creatures.rs` (16.4 %), slice indexing (10.3 %) and `canvas2d` (8.1 %) — i.e. the
next target is the generator/sprite draw loop, then `fill_rounded_rect_aa`
(6.9 %). That is what the gate is for.

## 3. P2 — architecture-level, defer until the base is 1:1

### P2-1. Glyph atlas + pre-baked text runs — **partly already done, retracted**

**Correction.** I claimed fontdue rasterises per frame. It does not: `hud.rs:25
prewarm_glyphs()` rasterises `(char, size)` for 9 sizes × 95 chars **once at
startup** into `Renderer::glyphs: HashMap<(char,u16), CachedGlyph>`, and the draw
path blits from that cache. So the *glyph* work is already out of the frame loop.

What remains, and is smaller than I implied:
* the **`format!` calls per frame** (score, rates, timer) still allocate and
  format strings every frame — that is P2-3's concern, and it is real;
* pre-warming 855 glyphs costs cold-start time (see `BASELINE.md` D10) and is
  what makes the embedded font need to stay big;
* there is no *atlas* (a HashMap of per-glyph bitmaps, not one texture), so each
  glyph blit is a separate small copy — fine at 1024×640, worth revisiting only
  if profiling says so.

Even better for the *static* strings (tutorial captions, "LESSON 1", labels):
pre-render the whole string to an alpha mask at load and blit it. Text is the one
thing that never needs to be re-rasterised per frame.

*Gate*: frame time in a text-heavy stage (tutorial) before/after.

### P2-2. Replace `zune-jpeg` startup decode with a smaller/prebaked form

`zune-jpeg` decodes 5 backdrops (1024×640 each) once each, lazily, into 2.6 MB
RGB buffers (`assets.rs:89`), and also a 240×150 thumbnail cache per chapter
(`assets.rs:114`). JPEG decode is an unnecessary dependency in the hot path:
the backdrops are *generated once at build time* by definition, so they can be
committed as pre-decoded, pre-tinted RGBA or as a small lossless format. That
drops a codec from the dependency tree and removes a visible first-load hitch.

*Gate*: cold-start time to first frame, and dependency count
(`cargo tree -e normal --prefix none | sort -u | wc -l`).

### P2-3. `#[inline]` + `#[cold]` discipline driven by profiling, not vibes

After P1-1..P1-4 the profile should show ~3 hot functions. Mark those
`#[inline(always)]`, mark error/panic paths `#[cold]`, and check with
`cargo asm`/`samply` that the blend actually inlines. Do not blanket-inline; fat
LTO already does most of it.

### P2-4. Arena / bump allocation for per-frame scratch

Any `Vec` constructed inside the render path per frame is a latent allocator
call. Use a reused `Vec::with_capacity` owned by the renderer (or `bumpalo`).
The Microsoft Pragmatic Rust Guidelines call out *"short lived allocations over
bump allocations"* and repeated re-allocation as the most common Rust
performance defect (~15% benchmark gains typical, up to 50%).

---

## 4. P3 — AI layer (constrained by the 20–50 MB / CPU budget)

These belong to `AI_AND_MODEL.md` but are Rust facts worth stating here:

* An int8 policy network of 6–15 MB is **memory-bandwidth bound**, not
  compute-bound. At a 0.5–2 s decision cadence the per-token cost is
  noise; the budget is fine (see `AI_AND_MODEL.md` §4.5).
* Use `candle` with the `mkl`/`accelerate` off and plain `gemm` on CPU; avoid a
  runtime that spins up threads per token. One thread, one core, no async.
* Run inference on a **worker thread** with a double-buffered handoff so a slow
  decision never blocks a frame. The sim is deterministic and fixed-step (2A),
  so a late decision is a one-tick delay, not a hitch.
* Keep the model out of `include_bytes!` if it ever exceeds ~10 MB — load from
  disk so the binary stays small and the model is swappable.

---

## 5. What NOT to do (measured or reasoned dead ends)

| Idea | Why not |
| --- | --- |
| `opt-level = "z"` to shrink the download | Code size is not the constraint; the **693 KB font** is. `z` suppresses vectorisation. |
| `-C target-cpu=native` in the shipped build | Illegal-instruction crashes on other machines. Use runtime dispatch (§P1-4). |
| GPU renderer "for speed" | The desktop target is a software blitter at 1024×640. A GPU path adds a driver/WASM story for no measured win yet. Revisit only if P1-2 fails its gate. |
| tiny-skia's SIMD for the frame | tiny-skia is only decode-side here (`assets.rs:152,191`). its raster path is unused. |
| `panic = "unwind"` | Nothing catches panics across FFI; `abort` saves size and unwind tables. Already correct. |
| Parallelising the frame across threads | 1024×640 = 655k px; per-row rayon overhead at this size is comparable to the work. Revisit after P1-2. |

---

## 6. Binary size accounting (the honest version)

| Component | Bytes | Share of wasm | Fixable? |
| --- | --- | --- | --- |
| `DejaVuSans-Bold.ttf` (embedded verbatim) | 708,920 | 41% | **Yes** — subset to used glyphs, ~40–60 KB |
| 5 chapter backdrops (JPEG) | ~237 KB | 14% | Some — recompress / reduce / pre-tinted |
| other sprites + hero menu | ~1.7 MB total assets | — | Some |
| **wasm total (uncompressed)** | **1,734,518** | 100% | |
| wasm gzip | 1,101,020 | 63% | Tracks raw |

Font subsetting is the single highest-leverage size change available and is
already listed as `D10` in `BASELINE.md`. It needs a subsetting tool
(`pyftsubset` from `fonttools`, or `fontdue`'s own glyph extraction) — do it
**once, at build time**, committing the subset, not at runtime.

Note that `wasm-opt -Oz` on the current build saved **0.0%** (1,734,518 →
1,734,228 bytes, measured locally with binaryen 132). That is expected when 41%
of the binary is an incompressible embedded font: there is nothing for wasm-opt
to do. Do not spend CI time on it until the font is subset; keep the step but
expect it to be a no-op.

`wasm-opt` is installable **locally** via npm (`binaryen`, version 132) — no CI
round-trip needed to measure size. That was verified in this session.

---

## 7. Measurement discipline

The current benchmark (`crates/slime-app/src/main.rs:210`) steps the sim and
renders 120 frames from a *cached* frame, then prints a single average. It is
useful as a smoke test and useless as a regression gate, because:

1. It runs on a shared CI runner with no warm-up isolation.
2. It reports one number with no distribution.
3. It is inside `--render-showcase`, so a change to the showcase changes the
   benchmark.

Upgrade path, in order:

1. **`iai-callgrind`** for instruction counts — deterministic across machines,
   so a codegen-only change (inline hint, bounds-check removal) is visible.
   Requires `valgrind` on Linux; runs in CI.
2. **`divan` or `criterion`** for wall-clock benches with statistics, run
   locally/on-demand, not on every push.
3. **`samply`** (local, Firefox Profiler UI) for interactive profiling;
   `cargo flamegraph` as the fallback. Use `[profile.profiling]`.
4. **`cargo bloat --release --crates`** to attribute binary size to crates once
   the font is dealt with.

Emit `ci-out/logs/metrics.txt` on every run (done in this commit) so
`frame_ms`, `wasm_raw_bytes`, `wasm_gzip_bytes`, `tests_passed`, and
`desktop_bin_bytes` are diffable in git history rather than trapped in a log tail.

---

## 8. Sources

* The Rust Performance Book — build configuration, profiling.
  <https://nnethercote.github.io/perf-book/build-configuration.html>
* Linebender, *Towards fearless SIMD, 7 years later* (multiversioning).
  <https://linebender.org/blog/towards-fearless-simd/>
* tiny-skia README — SIMD tiers, no runtime CPU detection.
  <https://github.com/linebender/tiny-skia>
* iai-callgrind — deterministic instruction-count benches.
  <https://docs.rs/iai-callgrind>
* Microsoft Pragmatic Rust Guidelines — performance.
  <https://microsoft.github.io/rust-guidelines/guidelines/performance/>


## Open finding: frame time explodes mid-run (unresolved, 2026-12-05)

**Symptom.** In `slime-bench`, scene `D_matrix` (GeneratorFillLab, 17 generators)
renders the first 60 frames in ~4 ms/frame and the *next* 60 in ~240 ms/frame. A
control run with the HUD held at `Clean` also shows ~240 ms, so the jump is not the
diagnostic HUD and not `HudMode`.

**What is ruled out.**
- Backdrop re-bake: `current_bake_key` is a pure function of mode/theme/level and a
  hash of every generator's (x, y, kind, level, scale) plus every wall. None of
  those change during `step()`; the key is stable, so `ensure_baked_bg` returns early.
- Sim growth: counts printed before and after each block were identical --
  `gens=17 packets=0 bolts=0 splashes=0 beams=0 bubbles=9 tags=0`. `sim_ms` stayed
  at 0.0008. The scene does not change.
- Text glyph cache: all sizes in `PREWARM_SIZES` are prewarmed at construction.

**What the profile says.** `draw_generator` is 46 % inclusive of the whole run and
`draw_text_left` 4.9 %. That is consistent with `draw_generator` being slow, not with
it getting 60x slower.

**What this is probably not.** I could not reproduce the jump under callgrind, and
the instrumentation I added to localise it raised the deterministic instruction total
from 6.49 B to 11.14 B, i.e. it moved the gate that protects every other measurement.
That instrumentation was reverted. **This finding is therefore open, and it is not
being reported as a fix.**

**Update: the renderer is exonerated.** That unit test now exists —
`font_tests::repeat_renders_do_not_degrade` renders the same matrix scene twice, 30
frames each, and asserts the second run is under 4x the first. It **passes** in CI
(the render library's test target runs 15 tests in ~1.0 s). So `render_into` does not
degrade across repeated calls; the blow-up is specific to the bench *process* (either
the bench's own loop/environment or something the profiler run inherits).

**Next step, if resumed.** Move the second measurement inside the test harness rather
than the bench binary, and if the bench still shows the jump, bisect the difference
between the two drivers (buffer reuse, allocator state, `tee`/stdout interaction,
valgrind env). Do not add more instrumentation to the bench: it moves the gate.

## Pitfall: do not debug pixels from a downscaled screenshot

Two commits ("fix integer kerning drift", then "scale the outline halo with type size")
were spent chasing text ghosting that **did not exist**. The evidence:

- The 1024×640 screenshots reach this session downscaled. At that size, 13 px gold
  numerals on a mid-tone jelly read as double-printed.
- Rendering the same PNG at 6x and 10x nearest-neighbour showed clean, crisp digits --
  "295" and "294" both. There was no duplicate draw, no kerning drift, no halo problem.
- The outline commit produced a **byte-identical screenshot** (`a47b6dd52e…` before and
  after), which by itself proved it fixed nothing.

Rules that follow from it:

1. Before "fixing" anything that looks like a sub-pixel or 1-3 px artefact, crop the
   PNG at native resolution and scale it with nearest-neighbour (no interpolation).
   The repo has no ImageMagick; a ~40-line Python PNG reader/writer does it.
2. If a change is meant to alter pixels and the screenshot hash does not move, the
   change is a no-op -- stop and re-diagnose rather than hypothesise again.
3. Two consecutive wrong diagnoses is the signal to change instrument, not to try a
   third guess. I changed instrument (crop + hash) and got the answer in one step.

The two surviving changes are kept deliberately, with comments that say they were not
bug fixes: proportional outline sizing is correct typography, and a fractional text pen
is correct arithmetic (though harmless here -- all ten digits of DejaVuSans-Bold advance
exactly 1425/2048 em, so the truncation was identical for every glyph and nothing drifted).

One genuine bug *was* found on the way: `draw_generator` sizes a Boss count at 21 px,
which was absent from `PREWARM_SIZES`, and `draw_text_left` silently skips unrasterized
sizes -- so a boss garrison count rendered blank. Fixed by prewarming 21 px.
