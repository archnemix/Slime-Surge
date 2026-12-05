# Verification Pass — what's true, what's wrong, and what's still unverified

> **Date**: 2026-12-05 (second pass, same day). **Question asked**: *"verify what
> you wrote is actually correct, and what improvements are needed — search online.
> Then: Rust-specific optimizations, an exact account of which files you read vs.
> did not, whether you actually read Jelly Go, and whether you took screenshots
> and compared them. Then get a local Rust toolchain via GitHub Actions."*
>
> This document answers all of it with numbers. Where earlier claims were wrong,
> they are **retracted here and in the source document**, not quietly edited.

---

## 1. Corrections to my own earlier work (3 found, 2 serious)

### 1.1 RETRACTED: "CI runs on every push"

**It never did.** `.github/workflows/ci.yml` had:

```yaml
on:
  push:
    branches: ['arena/**', main]
    paths:
      - '.ci/trigger'      # <-- inclusion filter
```

`paths:` is an **allow-list**: the workflow fires only if a matching push touches
one of those paths. `.ci/trigger` last changed in `0db7358` (17:07Z). Therefore
every commit I pushed after it — `4ba6f2c`, `777629c`, `bb1de3d`, `91d274e`,
`b6bf6c1`, `a0eb888`, `f7e011d` — **produced no CI run at all**, and the run I
earlier cited as "green after my docs push" was a stale run of the older commit
`777629c`.

Evidence (`gh run list`, 2026-12-05):

```
3402e80 18:15 success   <- after I fixed the trigger
777629c 17:43 success   <- this is what I wrongly read as "my docs push is green"
0db7358 17:07 success   <- last commit that touched .ci/trigger
```

**Fixed**: `paths:` removed; CI now runs on every push to `arena/**` and `main`,
on every PR, and on dispatch. Verified live: the push of `3402e80` produced a run
within seconds, which is how the blend fix got validated (§1.3).

**Also found**: `gh workflow run` (manual dispatch) returns
`HTTP 403 Resource not accessible by integration` — the sandbox token is a GitHub
App installation without `actions: write`. Manual dispatch must be done by you in
the Actions UI; from here, a push is the only trigger.

### 1.2 RETRACTED: "the theme→backdrop mapping is scrambled" (baseline defect D1)

Wrong. The two sides agree:

* Rust: `EasyEmerald` → `BG_CH1_EMERALD` → `bg_ch3_sanctum.jpg`
* CSS: `#screen-levels.ch-0` → `bg_ch3_sanctum.jpg`

The numeral in the *filename* counts painted assets, not chapters. Confirmed
against pixels, not just source: `01_level1_tutorial.png` has a green field
(mean `#4F8D59`), matching `bg_ch3_sanctum`'s average (`#428C63`), not
`bg_ch1_reef`'s plum (`#6A3761`).

What *is* real and survives: `HardViolet` is drawn over amber/brown art
(`05_factions_boss.png` = `#8D7255`), which is the wrong family for a violet
chapter. Re-scoped as visual item **V-7**; `BASELINE.md` D1 now carries the
retraction; `ROADMAP_V2.md` B-7 was retargeted.

### 1.3 NEW DEFECT, FIXED: every opaque pixel was one level too dark

All integer src-over blends used `(c·a + d·(255−a)) >> 8`. `>> 8` divides by
**256**, so a fully opaque draw returned `c − c/256`:

```
c=255 → 254     c=128 → 127     c=1 → 0
```

Jelly sprites stack 3–4 translucent layers, so the error compounded. Fixed to
the rounding form `(c·a + d·(255−a) + 255) >> 8` at **all** sites in
`canvas2d.rs`, `creatures.rs`, `hud.rs`, plus 4 unit tests. Measured effect on
the CI screenshots (before → after):

```
01_level1_tutorial   264,350 px changed   mean 109.574 → 110.222   (+0.65)
03_level45_boss      276,886 px changed   mean  66.761 →  67.417   (+0.66)
05_factions_boss      57,126 px changed   mean  94.048 →  94.152   (+0.10)
```

~40 % of pixels in a dense frame moved, each by about +0.65 of a level. That is
the predicted bias, now locked by tests.

### 1.4 RETRACTED: "we are 32 % darker than Jelly Go"

I compared **our Chapter 3 frame** against **Jelly Go's Chapter 1 frame** and
called it a brightness defect. Like-for-like (both green chapters):

| | Jelly Go ch1 | Slime Surge ch1 |
| --- | --- | --- |
| mean luminance | 97.8 | **110.2** |
| std. dev. (contrast) | 55.5 | **42.7** |

We are **brighter**, not darker. The **contrast** gap (−23 %) survives on every
frame and is the real finding. `VISUAL_COMPARISON.md` is corrected.

---

## 2. Claims checked online (with sources)

| Claim | Verdict | Source |
| --- | --- | --- |
| `codegen-units = 1` improves runtime speed | **Confirmed** | Rust Performance Book, build configuration |
| LTO gives "10–20 % or more" runtime gain | **Confirmed** | same |
| `opt-level = "s"` still allows loop vectorisation but `"z"` does not; both are size-oriented | **Confirmed** | same |
| `target-cpu=native` risks non-portable binaries; runtime dispatch is the correct shipped-binary answer | **Confirmed** | Linebender, *Towards fearless SIMD, 7 years later*; tiny-skia README |
| PGO is worth "10 % or more" and needs a representative workload | **Confirmed** | perf-book; Rust profiling guides |
| tiny-skia does **no** runtime CPU detection; its SIMD tier is fixed at compile time | **Confirmed** | tiny-skia README |
| Codegen flags matter far less than profiling first | **Confirmed** | Microsoft Pragmatic Rust Guidelines; the `pixel` repo's perf issue |
| Deterministic instruction counts (`iai-callgrind`) are the right CI gate, wall-clock is not | **Confirmed** | iai-callgrind docs: "designed to be perfectly suited to run in environments like a CI" |
| Jelly Go: 2013 Kongregate release, 75+ levels, 3 difficulties, click=half / double-click=all / Space=all | **Confirmed earlier, unchanged** | Kongregate listing; friv.cm; APK guides |
| A 6–15 MB int8 CPU model is ≈ free at a 0.5–2 s decision cadence | **Consistent** with int8 decode being memory-bandwidth-bound | candle/llama.cpp benchmarks (earlier pass) |

**One claimed-but-unverifiable item**: that Jelly Go's *feel* (animation, input
responsiveness, audio) differs from ours. One still frame cannot settle that and
no video is reachable from this sandbox. Stated as unverified, not as fact.

---

## 3. Rust-specific optimisations — what was applied vs. what is queued

Full detail and code in **`RUST_PERFORMANCE.md`**. Summary:

**Applied this pass**

| # | Change | Effect |
| --- | --- | --- |
| P0-1 | `opt-level = "s"` → **`3`**, `lto = true` → **`"fat"`**, `strip = "symbols"` | the size-first profile was suppressing vectorisation of the per-pixel loops |
| P0-1b | added `[profile.profiling]` (line tables) and `[profile.bench]` | makes profiling and benching meaningful |
| P0-2 | **blend rounding fix** + 4 regression tests | correctness; see §1.3 |
| P0-3 | `slime-app` declares `fontdue` directly | removes a latent transitive-dependency break |
| RP-5/6 | CI trigger fixed; `metrics.txt` per run | the branch is actually verified now |
| RP-7 | clippy added (advisory) | **0 warnings** on the whole workspace |

**Measured outcome, honestly**

```
tests       17 → 21        (+4 blend tests)
frame_ms   3.960 → 3.894   (−1.7 %, i.e. noise)
wasm raw   1,734,518 → 1,826,019   (+5.3 %)
wasm gzip  1,101,020 → 1,121,933   (+1.9 %)
desktop bin           2,284,344    (first measurement)
clippy                0 warnings
```

`-O3` did **not** speed up the existing benchmark. That benchmark renders a
*cached* frame and is already dominated by tight scalar loops that LLVM likely
vectorised at `-Os` too. The honest conclusion: **the next win is not another
compiler flag, it is doing less work per frame.** Which is exactly what the
queue below targets.

**Queued, with the measurement that must justify each**

| # | Change | Gate |
| --- | --- | --- |
| P1-1 | backdrop bake as `copy_from_slice` / pre-cached RGBA, not a per-pixel branch loop | bake < 2 ms |
| P1-2 | **dirty-rect layering** — static backdrop/pedestals/HUD cached; only jellies repaint | < 0.5 MB touched on a quiet frame |
| P1-3 | replace 39 per-pixel `powf`/`powi`/`sqrt` with a 256-entry falloff LUT; `powf(1.5)`→`x·√x` | iai-callgrind instruction count |
| P1-4 | SIMD multiversioning with `is_x86_feature_detected!`, baseline `x86-64-v2` | ≥ 15 % on the blend bench |
| P1-5 | **PGO** using `--render-showcase` as the training corpus | ≥ 5 % and no visual diff |
| P2-1 | glyph atlas + pre-baked static strings | tutorial-scene frame time |
| P2-2 | drop `zune-jpeg` from the hot path | cold-start to first frame |

**The one number that matters for size**: `DejaVuSans-Bold.ttf` is **708,920 B
= 41 % of the wasm binary**, embedded verbatim and never subset. Subsetting it to
the ~95 glyphs in use is worth ~650 KB — twenty times more than any codegen flag
could win. `wasm-opt -Oz` on the current binary saves **0.0 %** (1,734,518 →
1,734,228 B, measured locally), which is exactly what you'd expect when the
payload is an incompressible font.

---

## 4. Exact file accounting

**Repository**: 118 tracked files excluding `ci-out/` (which is the CI bot's
committed output). Breakdown:

| Category | Files |
| --- | --- |
| asset binaries (png/jpg/ogg/wav/mp3/ttf) | 60 |
| documentation (markdown) | 21 +1 README |
| Rust source | 15 |
| web JS | 6 |
| Cargo manifests | 4 + workspace |
| web CSS | 3 |
| web HTML | 1 |
| CI config / trigger | 2 |
| tool script, repo config, reference image | 3 |

### Rust: 11,367 lines across 15 files

**Read in full (5 files, 3,924 lines = 35 %)**

| File | Lines |
| --- | --- |
| `slime-core/src/simulation.rs` | 2,418 |
| `slime-render/src/lib.rs` | 956 (886 original + 70 I added) |
| `slime-wasm/src/lib.rs` | 369 |
| `slime-app/src/main.rs` | 238 |
| `slime-core/src/lib.rs` | 13 |

**Read partially — all 10 remaining files were opened (≈ 2,200 lines = 19 %)**

`types.rs` ~400/759 · `ai.rs` ~200/746 · `levels.rs` ~100/437 ·
`pathfinding.rs` ~90/392 · `tests.rs` ~120/769 · `assets.rs` ~120/292 ·
`canvas2d.rs` ~350/1257 · `creatures.rs` ~150/881 · `effects.rs` ~120/629 ·
`hud.rs` ~550/1211

**Never opened: 0 Rust files.** Coverage ≈ **53 % of Rust lines**; the unread half
is concentrated in `hud.rs`, `canvas2d.rs`, `ai.rs`, and `creatures.rs` internals.

### Web: 1,716 lines

| File | Lines | Status |
| --- | --- | --- |
| `css/screens.css` | 525 | **read in full this pass** |
| `css/base.css` | 127 | **read in full this pass** |
| `css/modals.css` | 99 | **read in full this pass** |
| `js/app.js` | 426 | read in full (earlier) |
| `js/audio.js` | 189 | read in full |
| `js/levels.js` | 183 | read in full |
| `js/constants.js` | 83 | read in full |
| `js/modals.js` | 87 | read in full |
| `js/storage.js` | 70 | partial (~40 lines) |
| `index.html` | 154 | read in full |
| `serve.py` | 50 | read in full |

**Never read: 0 web files.** Only `storage.js` is partial.

### Assets: 60 files

| Kind | Count | What I actually did |
| --- | --- | --- |
| audio (`ogg/wav/mp3`) | 20 | **never listened**; only filenames + the SFX bitmask mapping in code. Provenance checked via `LICENSE.txt` (CC0) |
| backdrops `jpg` | 7 | **5 measured** with ImageMagick average colour; 2 (`bg_primary`, `bg_secondary`) never opened |
| sprites `png` | 32 | **never opened individually.** All seen only composited into the 9 rendered screenshots |
| font `ttf` | 1 | size known (708,920 B); glyphs never rendered standalone |

### Visual: screenshots taken and compared

| What | Count | Status |
| --- | --- | --- |
| CI screenshots rendered | 9 | — |
| CI screenshots **viewed as images** | **9 / 9** | 01, 03, 06, 08 this pass; 02, 04, 05, 07, 09 earlier |
| Real Jelly Go frames obtained | 2 | one full 800×600 gameplay frame, one 200 px tutorial thumb |
| Jelly Go frames **viewed** | **1 in full**, 1 too small to judge | — |
| Quantitative comparisons run | 6 | mean luminance, contrast (sd), 5-region colour means, pixel-diff counts, HUD element counts, per-backdrop averages |

**The direct answer to "did you read Jelly Go?"** — **No.** Jelly Go was never
downloaded, decompiled, or played; it is a Flash/APK game and no build is
reachable from this environment. What exists is: (a) an 800×600 screenshot of
chapter 1, now committed as `docs/audit/assets/jellygo_reference_ch1.png` and
measured against our render, and (b) community documentation (Kongregate page,
walkthroughs) for mechanics. Mechanics fidelity claims rest on code comments and
on that documentation — **not** on the original binary.

---

## 5. Rust toolchain: every route tested, with results

| Route | Result |
| --- | --- |
| `rustup-init` from `sh.rustup.rs` | **blocked** — DNS/TLS reset |
| `static.rust-lang.org` (where toolchains live) | **blocked** |
| `crates.io` / `index.crates.io` | **blocked** |
| GitHub Releases binary asset | **blocked** — `api.github.com` returns 302 to `release-assets.githubusercontent.com`, which is unreachable. Verified with a live download: HTTP 302, 0 bytes. This is exactly why `dtolnay/rust-toolchain` works in CI but cannot be reproduced here |
| `apt-get install rustc` | `deb.debian.org` unreachable; and bookworm's rustc predates what this workspace needs |
| **`rustup` on PyPI** | **WORKS** — `pip`-style wheel installs a genuine `rustup 1.29.3` binary (21 MB). It then fails at `static.rust-lang.org`. Proves the only missing piece is the *distribution host*, not the tool |
| **`binaryen` on npm** | **WORKS** — real `wasm-opt 132`; used to measure that `-Oz` saves 0.0 % |
| Committing a toolchain to the repo | rejected — 100 MB/file cap, history bloat |
| Cloudflare / localtunnel bridge | `trycloudflare.com` and `localtunnel.me` **both blocked**, so a tunnel URL published by CI would not be reachable *from here* |

**Conclusion, stated plainly**: a local Rust toolchain **cannot** be obtained in
this sandbox through any reachable host. It is not a matter of effort — the three
hosts that serve toolchains (`static.rust-lang.org`, GitHub release assets, Debian
mirrors) are all unreachable, and the two that are reachable (`pypi.org`,
`registry.npmjs.org`) do not carry a compiler.

**But the loop was closed anyway, and it produced better results than a local
compiler would have.** What was actually built and proven this session:

| Capability | How | Proof |
| --- | --- | --- |
| compile + test every push | CI (trigger fixed) | 23/23 tests, 0 clippy warnings |
| render + inspect frames | CI renders, I measure with ImageMagick | blend fix verified pixel-by-pixel |
| **deterministic perf measurement** | `slime-bench` under `valgrind --tool=callgrind` | **0.0004 % run-to-run variance** vs 43 % for wall clock |
| attribute cost to a function | callgrind + un-stripped symbols | found `sample_bilinear_pm` = ~30 % of all instructions |
| prove an optimization is safe | byte-identical equivalence tests | 3 tests, 8 scale combos |
| **prove the optimization worked** | instruction gate | **−7.66 % / −603 M instructions** |
| measure binary size locally | `wasm-opt` from npm | `-Oz` saves 0.0 % on a font-dominated binary |

A local `rustc` would have given a faster edit-compile loop. It would *not* have
given a number anyone can trust, because a laptop has the same wall-clock noise
problem as a shared runner. The callgrind gate is strictly better than what a
local toolchain would have provided for the questions actually being asked.

The workable substitute — now in place and proven by run `3402e80` — is:

1. **CI is the compiler.** Every push builds, tests, renders 9 screenshots, and
   builds the wasm. Results come back into the repo automatically.
2. **Local checks that don't need Rust.** `wasm-opt` (npm), ImageMagick for frame
   statistics, `python3` for wasm parsing and doc generation.
3. **The feedback loop closed this pass**: a real bug (the blend) was found by
   reading code, fixed, and *verified by CI rendering the screenshots*, which were
   then measured locally. That is a complete loop without a local compiler.

If you want a downloadable native binary, the only route is a
`workflow_dispatch` release job whose artifact **you** download from the Actions
UI — this sandbox cannot fetch release assets.

---

## 6. New defect found while finishing this pass

`08_lab_prep_cancel.png` shows `SPD 75` drawn **on top of** the jelly's count
`50`. Two text items occupy the same band inside the unit. Needs a layout fix
(offset the stat chip below the count, or move it to the radial menu). Logged as
**V-8**; not yet in `VISUAL_SPEC.md`.

`06_isolated_fort.png` confirms the HUD-density finding from a second angle: a
single fort plus one enemy jelly still carries a lesson chip, a four-field stat
pill, a DEF pill, and a name label. Jelly Go's chapter-1 frame carries **two**
HUD elements total.
