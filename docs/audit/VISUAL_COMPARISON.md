# Jelly Go vs. Slime Surge — Visual Comparison (measured)

> **Date**: 2026-12-05. **Method**: real Jelly Go gameplay screenshot obtained by
> image search, compared against our own CI render with ImageMagick region
> statistics. This replaces the earlier claim that "no reference frames exist".
>
> **Honesty note**: this is **one** Jelly Go frame (800×600, chapter 1 gameplay
> + HUD), not a frame-by-frame capture. It is enough to settle layout, palette,
> and density questions and *not* enough to claim animation or timing fidelity.
>
> **Provenance / legal**: the reference frame at
> `assets/jellygo_reference_ch1.png` is *AvoX Games' copyrighted screenshot*, kept
> in this repository **solely** as a measured comparison target under the
> clean-room rules in `JELLY_GO_REFERENCE.md` §4. It is **never** shipped in the
> game, never loaded at runtime, and nothing in it may be traced, re-used as
> source art, or included in a build. If the repo is ever made public or
> distributed, move it to a private research branch first.

## 1. The two frames

| | Jelly Go | Slime Surge (L45 boss, `03_level45_boss.png`) |
| --- | --- | --- |
| Resolution | 800×600 (4:3) | 1024×640 (16:10) |
| Chapter shown | 1 — green cave, big organic silhouettes | 3 — plum/aqua |
| Whole-frame mean luminance | **97.8 / 255** | **110.2 / 255** (`01`, same chapter) |
| Whole-frame std. dev. (contrast) | **55.5** | **42.7** |
| Background | painted, layered, heavily vignetted | painted JPEG + procedural silhouettes |
| Jelly sprites | hand-painted, glossy, **eyes**, hats | procedural shell + gloss + eyes |
| Islands | ribbed *conical* pods, painted | rounded pedestals |
| HUD | a bottom **dual bar** (blue vs red, fill = share) + a round settings button | top strip of pills + bottom dual bar |
| Text on screen | **only numbers** inside jellies | many labels: "DEMO · LESSON 1 · Easy Meadow", "Red Spawner L0 · +0.4/s · 10/10 · x1.0", "SEND 5 -> vs 10 (HEAVY DEF)", timer |
| Tutorial | Professor Jelly portrait in a bottom letterbox bar | same shape, blue box with portrait — **this is closely matched** |

## 2. Measured gaps (all in the "fix" direction)

> **Correction, same day.** An earlier draft of this section claimed we were
> "32% darker" by comparing our *Chapter 3* frame against Jelly Go's *Chapter 1*.
> That is not a like-for-like comparison and the claim is withdrawn. Measured
> chapter-1-to-chapter-1 we are **brighter** than the original. The contrast
> finding survives because it holds on every frame we have.

1. ~~Brightness: we are 32% darker~~ — **withdrawn**. Like-for-like (`01`, green
   chapter vs Jelly Go's green chapter) we measure **110.2 vs 97.8**, i.e. we are
   *brighter*. Our Chapter 3 frame is darker (67.4) but that is a palette choice
   for a plum cave, not a defect. The off-by-one blend bug fixed in this commit
   raised every frame by ~0.6–0.7 of a level (`OBSERVATIONS.md` §3.5), which is
   real but small.
2. **Contrast: we are 23% flatter** (42.7 vs 55.5 sd on like-for-like; 37.5 vs
   55.5 if you insist on our Chapter 3 frame). Jelly Go has near-black cave arms
   and a near-white light bloom; we have neither strongly. **This is the single
   biggest "doesn't feel like Jelly Go" factor** and it is cheap to fix: deepen
   the vignette, add a real radial bloom, and widen the tonal range.
3. **Layout: Jelly Go's HUD is 2 elements; ours is 9.** The top pill strip
   (`Red Spawner L0 · +0.4/s · 10/10 · x1.0`, the DEMO/LESSON chip, the `00:00`
   bracket) is *debug UI that leaked into the product*. Jelly Go shows only the
   bottom dual bar and the jellies' own numbers. **Target: move every pill into
   a debug overlay toggled by a key.** This is the largest single fidelity win
   available and costs no new art.
4. **Islands: conical vs rounded.** Jelly Go's pedestals are ribbed cones that
   read as *screws/whirlpools* — a strong, memorable silhouette. Ours are flat
   rounded pads. Redrawing `pedestal.png` as a ribbed cone is a pure art task
   with an outsized effect on "does this look like the game I remember".
5. **Sprite gloss.** Jelly Go jellies have a hard white specular highlight, a
   dark rim, and a coloured inner glow — three distinct bands. Ours are smooth
   gradient + a soft gloss. Adding a **hard-edged** specular and a **dark rim**
   is what makes them read as gelatin rather than as circles.
6. **Two layers of depth.** Jelly Go has foreground cave arms *crossing in front
   of* playable islands (dark, out-of-focus). We have background silhouettes
   only. A foreground layer is what makes the playfield feel like a place.

## 3. What is already close

* The **tutorial letterbox** — portrait + text + blue panel — is a near-exact
  citation of Jelly Go's layout. Keep it.
* **Number-in-orb count badges** with the count centred on the jelly: matched.
* **Bottom dual bar** showing the two factions' shares: matched in structure.
* The overall **top-down field with opposing spawn points and a contested
  centre**: matched.

## 4. What cannot be claimed

* Animation timing, feel, sound, and input responsiveness — **not compared**.
  One static frame cannot show these; they need either the real game or a
  video, and neither is available in this environment.
* Chapter 2–5 art direction in Jelly Go — we only have chapter 1's frame.

## 5. Ordered fix list (feeds `ROADMAP_V2.md` phase 2)

| # | Change | Type | Effort | Impact |
| --- | --- | --- | --- | --- |
| V-1 | Move HUD pills into a debug overlay; keep only dual bar + jelly numbers | code | S | **DONE** |
| V-2 | Deepen vignette + add radial bloom + lift background mid-tone | code | S | high |
| V-3 | Redraw pedestal as ribbed cone | art | M | high |
| V-4 | Hard specular + dark rim on jellies | art/code | M | high |
| V-5 | Foreground cave-arm layer in front of islands | art/code | M | medium |
| V-6 | Warm key light at top centre (matches JG's light source) | code | S | medium |
| V-7 | `HardViolet` currently gets amber/brown art (`#8D7255`); give it violet-family art | data | S | medium |
| V-8 | Text collision: `SPD 75` overlaps the jelly count `50` (`08_lab_prep_cancel.png`) | code | S | medium |

Note V-1 is the rare change that improves fidelity **and** removes code. It
should be done before any new art, because it changes what the screen looks like
more than any other item on this list.

### V-1 result (issue #1)

Done on this branch via `HudMode::{Clean, Diagnostic}`; the diagnostic pill set is
unchanged and still rendered by the showcase. **Correction to the tally above:** the
level-1 frame shows **8** visible HUD chrome elements, not 9 — the ninth was counted
from the code path rather than the picture. After: **3** (narrator bubble, narrator
portrait, share bar), plus the counts on the jellies which are part of the jelly art.

Deliberately **not** done: the count badges. A number in a rounded orb is close to
the original, but it is also close to generic and it is the clearest readout on
screen. Distance here would cost clarity, so it is left alone rather than papered
over. The share bar was restyled in the same pass (inset well, coping, gutters,
stepped caps, digits inside the segments).

A side effect worth recording: the first attempt at the restyle made a `9 px`
text size render as **nothing**, because `draw_text_*` skips characters with no
prewarmed glyph and `prewarm_glyphs` had never rasterised size 9. The font test
was asserting a hand-copied character list, so it stayed green. `PREWARM_SIZES` /
`PREWARM_CHARS` are now one shared constant and `every_literal_text_size_is_prewarmed`
fails the build on any literal size the renderer cannot draw.
