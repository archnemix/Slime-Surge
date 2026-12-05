# Rebuild List — what must be re-authored, what must be kept

> **Decision (2026-12-05)**: level design gets rebuilt later; **mechanics stay**.
> The reasoning, in the user's words: *"the level design is the main thing I can be
> flagged for."* That is correct, and this document is the work list for it —
> ordered by legal risk, not by effort.
>
> **Mechanics are the thinking.** Ratios, escalation curves, the dispatch rate, the
> 25-second heartbeat — those are *rules*, and they are what makes the game work.
> Rebuilding the levels does not require touching them. In fact, as §4 shows, the
> numbers that are legally riskiest are the ones that have to be **re-derived**
> when the layouts change anyway.

---

## 0. The split, measured

`levels.rs` is 176,779 characters over 452 lines. It contains two completely
different kinds of thing:

| | Count | Kind | Risk | Action |
|---|---|---|---|---|
| Building placements (x, y, faction, tier, start units) | **939** | design | **high** | rebuild |
| Wall segments | **305** | design | **high** | rebuild |
| Waypoints | **192** | design | **high** | rebuild |
| AI-per-level assignments | **106** | design bindings | medium | re-bind |
| Par time + three-star threshold per level | **150** | *derived from design* | **high** | re-derive (§4) |
| **Building stat tables** (cost/prod/speed/def/cap/fire) | **90** | mechanics | — | **KEEP** |
| Spell costs, brew time, unlock levels | ~10 | mechanics | — | **KEEP** |
| Dispatch/merge/capture/decay rules | ~20 constants | mechanics | — | **KEEP** |

**~1,500 design tokens to rebuild, ~120 rule values to preserve.** The mechanics
are a rounding error inside that file, which is why this plan is feasible.

---

## 1. What is actually at risk (not all of it is level design)

Ranked by how directly it is a copy:

| Rank | Asset | Status | Why |
|---|---|---|---|
| **1** | **The 75-level campaign layout** (939 placements) + 305 walls + 192 waypoints | **copy** | extracted verbatim from the SWF's `levels.xml`; verified to 0.035 px against a second extraction |
| **2** | **75 par times + 75 three-star thresholds** | **copy** | extracted verbatim; 10/10 chapter checks exact |
| 3 | 5 chapter backdrops (`bg_ch*.jpg`, 1024×640) | **suspected** | same dimensions as the original's stage-derived art, one per chapter, byte-identical across our repo only. *Treat as copied until proven otherwise* |
| 4 | `hero_menu.jpg` (128 KB) | **suspected** | title-screen shaped |
| 5 | Sprite shells/masks | **probably ours** | 32 files as `shell` (RGB) + `mask` (palette) **pairs** — that pairing is a procedural tinting scheme, not an extracted asset dump. Extracted Flash art would be flat PNGs |
| 6 | Audio (20 files) | **checked** | `assets/audio/LICENSE.txt` says CC0 — provenance claimed, verify the signature |
| 7 | Font (DejaVu Sans Bold) | **clean** | DejaVu licence |
| 8 | Names, text, writing | **clean-ish** | already renamed (Dr. Bloop etc.) — but see §6 |

**So "level design" is the top risk but not the only one.** Items 3 and 4 are
cheap to fix (5 images) and would remove a whole category of doubt. Do them at the
same time as the levels.

---

## 2. The rebuild order (highest risk removed first)

Each step is shippable on its own; the game stays playable throughout.

### R-1 · Prove or replace the backdrops **(1 day, removes risk #3/#4)**
Re-author the 5 chapter backdrops + the menu image from the visual grammar in
`VISUAL_COMPARISON.md` (cave/coral silhouettes, warm key light, vignette), or
confirm provenance. Cheapest single de-risking move in the project.

### R-2 · Freeze the mechanics as the fixed contract
Before touching any level, write the rule set down as the thing levels must
satisfy — this is the "thinking" we are keeping:

```
production 0.4/0.8/1.2/1.6/2.0   capacity 10/20/30/40/50   -> fill = 25 s ALWAYS
fort: prod 0, def 2.0→4.0, fire 0.5→2.0, cap 20→100
lab:  brew 15 s ; freeze 25 / infect 30 / capture 50 ; speeds 75/110/150
boss: prod 10/s, cap 300
dispatch: 1 unit per tick @ 35 Hz (once F-1 lands)
scoring: survived + killed + 0.5·upgrade_cost + 0.5·fort_kills + 10·neutrals, ×time
stars: ≥T3 / ≥0.7·T3
```
These are the numbers that make the game feel like it does. **They do not change
when levels change.**

### R-3 · Define the design grammar (not the levels)
Extract the *rules* the original's 75 levels follow, as generative constraints.
Measured from our data, this is what actually escalates:

| Lever | Ch1 | Ch5 | Ratio |
|---|---|---|---|
| buildings per board | 6.7 | 15.7 | **×2.33** |
| neutral buildings (conversion choices) | 4.1 | 10.1 | ×2.5 |
| enemy starting garrison | 26 units | 88 units | ×3.4 |
| par time | 70 s | 233 s | ×3.3 |
| levels containing a Fort | 10/15 | 12/15 | — |
| levels containing a Lab | 3/15 | 6/15 | — |

And the **introduction cadence** (this is the pedagogy, not the layout):

| Feature | First appears | Levels using it |
|---|---|---|
| upgrade unlocks | L3 | 74 |
| zero-garrison enemy (free capture) | L3 | 1 |
| Fort | **L5** | 62 |
| tier-3 unit | L5 | 53 |
| tier-4 unit | L5 | 39 |
| Lab | **L8** | 21 |
| 12+ building board | L13 | 53 |
| walls | **L14** | 36 |
| 3rd faction | L14 | 38 |
| Boss | **L45** | 2 |

**That table is the game's teaching design and it is not a copy of any specific
level.** It is five introduction points and a density ramp. Keep it verbatim as
the target shape for the new 75.

### R-4 · Procedurally generate 75 layouts against R-2 + R-3
Constraints, all derived from the measurements above:

* board budget grows 6→16 buildings across the 5 chapters;
* neutral count = 40–65 % of the board (so every level has conversion choices);
* a Fort-only-when-taught rule: no Fort before L5;
* Lab not before L8;
* walls not before L14;
* a third faction not before L14;
* boss at L45 and at the finale;
* tier ladder: max tier on the board rises with chapter.

Mirror/rotation is already how the original builds symmetric boards — generate a
half-board and mirror it, which also guarantees the fair-start property.

### R-5 · Re-derive par and three-star per generated level
**You cannot copy these** — they are a function of the specific composition, and
the original's are the single most identifying data in the repo. The fit proves it:
regressing `three_star` on `par` leaves residuals with |error| averaging **153 % of
the threshold** (worst 6,295 %), so they encode layout, not time. Re-derive them:

```
par  = simulated_time_of_a_reference_bot_playthrough × 1.15
T3   = score_of_a_reference_bot_playthrough × 1.05
```
Our bot already wins benchmark levels (`headless_campaign_bot_beats_benchmark_levels`),
so this is a measurement, not a guess. Bonus: it guarantees every level is
*beatable* and that 3★ is *achievable*, which the original's numbers don't
guarantee for our tuning.

### R-6 · Re-bind AI archetypes
106 per-level AI assignments are design bindings. Keep the **archetypes**
(Rush/Balanced/Tactical/Defensive/Siege/Expand — rules), re-assign them by rule:
frontier levels get Expand, walled levels get Defensive, boss levels get Siege.

### R-7 · Delete the originals, keep the evidence
When R-4 ships: drop the 75 exported arrays, and replace
`docs/audit/reference/flovef_*` + the report with the *derived summaries only*
(chapter curves, cadence table above). Keep the numbers in
`JELLY_GO_SOURCE_COMPARISON.md` as findings, not as data.

---

## 3. What changes for the player, and what doesn't

| | Changes | Stays identical |
|---|---|---|
| Boards | every layout, wall, waypoint | — |
| Difficulty *shape* | — | 5 chapters, ramp ×2.3 density, introduc at L3/L5/L8/L14/L45 |
| Feel | — | 25 s heartbeat, 15 s brew, stream dispatch, fort defense ladder |
| Score scale | targets re-derived per level | formula and star thresholds |
| Art | 5 backdrops + menu | everything else |

The result should be **the same game with different maps** — which is precisely
the "near-identical, small changes, not suable" target.

---

## 4. Why this is safe to do later

* **Nothing depends on the specific layouts** except the layouts. `levels.rs`
  arrays are consumed by `load_campaign_level`; swapping them is data, not code.
* **The 25-second invariant survives generation** automatically, because it comes
  from the stat tables (R-2), not the boards.
* **Par/threshold re-derivation is mechanical** — the bot measures it.
* **Risk only grows with time**, so the *first* thing to do is R-1 and R-7's
  deletion step; the generation work (R-4/R-5) can wait until the mechanics
  (F-1…F-5) are in, because generated levels must be tuned against final mechanics.

---

## 5. Suggested sequencing against the existing roadmap

```
now        R-1 backdrops      (removes the cheapest risk)
now        R-2 freeze mechanics  (do this before any tuning work)
next       F-1..F-5            (mechanics from JELLY_GO_SOURCE_COMPARISON §2)
then       2A determinism      (needed for R-5's bot measurement to be reproducible)
then       R-3 grammar + R-4 generator + R-5 derive
finally    R-6 re-bind, R-7 delete
```

**Do not generate levels before 2A.** Par/threshold derivation depends on a
deterministic bot, and F-1 (stream dispatch) changes every level's timing.

---

## 6. One more thing that is not level design

The report lists the original's UI font as **Komika Display** and its numbers as
white/gold. We use DejaVu Sans Bold (clean licence) and our own palette, so that is
fine. But two other things worth renaming before anyone looks:

* **`Prof. Jelly` / `PROF. JELLY`** appears in our HUD string constants — the
  original's tutorial character is a purple wizard called Professor. Our clean-room
  name list says **Dr. Bloop**, so the string just hasn't been migrated. Free fix.
* **`bg_ch*` filename numbering** (ch3 art on chapter 0) confuses every reader; rename
  to chapter numbers when R-1 replaces the files.
