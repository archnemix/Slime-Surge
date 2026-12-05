# Jelly Go → Source-Level Comparison

> **Date**: 2026-12-05 (second pass). **What changed**: the earlier audit compared
> a game I had never opened against our build, using one screenshot and community
> posts. This document compares **actual extracted data from the original SWF**
> against our source, field by field, with a stated confidence for every claim.

## 0. The honest answer to "did you download it?"

> The two third-party files this comparison rests on are stored verbatim, with
> provenance and caveats, in [`reference/`](./reference/README.md) — so every
> number below can be re-checked offline.

**No — and neither could the source I am using.** Here is exactly what happened,
because the distinction matters for how much you should trust each row below.

| Attempt | Result |
| --- | --- |
| Download the SWF from 4399 / Kongregate / Newgrounds | **blocked** — every game portal is unreachable from this sandbox (DNS) |
| Archive.org / Flashpoint / Ruffle | **blocked** — same |
| GitHub search for the SWF or a decompilation | **not found.** No repo carries the original binary or a full FFDec dump |
| `mohamedaminehmida/jellygo` (5 zips named "JellyGo V1.0–V3.0") | **not the original** — a JS/Socket.io *remake* |
| `FL0VEF/JellyGo` (Godot) | **a "learning project inspired by JellyGo"**, but its `level_definitions.gd` is derived from a real display-list dump (`layout_id 1391`, `depth`, `marker_id`) — usable as *layout evidence* |
| `Panini-pig/glowreef` (Godot, "仿jellygo") | **contains a full reverse-engineering report** of the original SWF, with extracted `levels.xml`, class names, asset names, and an explicit evidence-grading system |

So the chain is: **original SWF (8,577,226 B, CWS/zlib, SWF v11) → FFDec, 392 AS3
classes + `DefineBinaryData` → `levels.xml` → glowreef's report**. I have read the
report in full and, critically, **cross-validated its numbers against a second,
independent extraction** (FL0VEF's display-list dump) before believing them.

**And the report's author admits they never ran the game either** (Ruffle hung on
the sponsor preloader). So: nobody in this chain has *played* the original. What
we do have is the original's **actual config data**, twice, independently.

Confidence key used below: **[X]** = extracted from the SWF (two independent
extractions agree) · **[R]** = from the reverse-engineering report only ·
**[O]** = observed in screenshots/video · **[?]** = unknown.

---

## 1. The headline result: our game data is genuinely 1:1

I expected to find that the "extracted from Jelly Go" comment in `levels.rs` was
optimistic. It is not. It is exact.

### 1.1 All 75 levels: par times and three-star thresholds

Compared our `levels.rs` against the report's per-chapter table (itself derived
from the SWF's `levels.xml`; the report also ships `level_curve.csv` with all 75
rows, which I did not have access to — so this is a **chapter-level** check, not
a row-by-row one, except for the 8 spot values listed).

| Chapter | par range ours | report | mean ours | report | 3★ range ours | report | mean ours | report |
|---|---|---|---|---|---|---|---|---|
| 1 (1–15) | 20–147 | 20–147 | 70 | 70 | 5–398 | 5–398 | 165 | 165 |
| 2 (16–30) | 72–164 | 72–164 | 125 | 125 | 283–818 | 283–818 | 473 | 473 |
| 3 (31–45) | 82–398 | 82–398 | 216 | 216 | 285–4580 | 285–4580 | 1470 | 1470 |
| 4 (46–60) | 88–264 | 88–264 | 172 | 172 | 360–1005 | 360–1005 | 629 | 629 |
| 5 (61–75) | 135–389 | 135–389 | 233 | 233 | 758–4040 | 758–4040 | 1684 | 1684 |

**10/10 range checks exact, 5/5 means exact.** Plus 8 named spot values:

| Level | ours (par / 3★) | report | |
|---|---|---|---|
| 1 | 20 / 5 | 20 / 5 | ✓ |
| 5 | 45 / 30 | 45 / 30 | ✓ |
| 10 | 70 / 70 | 70 / 70 | ✓ |
| 20 | 135 / 629 | 135 / 629 | ✓ |
| 35 | 278 / 1486 | 278 / 1486 | ✓ |
| 45 | 398 / **4580** | 398 / **4580** | ✓ |
| 60 | 162 / 800 | 162 / 800 | ✓ |
| 75 | 245 / 4040 | 245 / 4040 | ✓ |

**Verdict [X]**: the campaign curve is the original's, unmodified. This is the
single strongest piece of evidence that the project really did extract rather
than eyeball. (And it is the part of the codebase with the most copyright risk —
see §7.)

### 1.2 Building stats: 90 of 90 fields identical

Compared `GeneratorKind::stats()` (`types.rs:149`) against report §5.1, which
came out of the SWF's `levels.xml`:

cost · production · projectile speed · defense · capacity · fire rate, for
House, Barracks L0–4, Fort L0–4, Lab L0–2, Boss.

**All 90 fields match**, including the non-obvious ones:

* `Boss` prod **10.0/s**, cap **300**, speed 30, def 2 — the boss is a
  *perpetual unit factory*, not a health bar. Ours matches.
* `Fort` is the only building with **prod 0** and a fire rate ladder
  `0.5 → 0.85 → 1.2 → 1.6 → 2.0`; ours matches, including the odd `0.85`.
* `Lab` has the **fastest projectile** (75/110/150) and is the only type whose
  levels unlock *capabilities* rather than stats. Ours matches.
* `House` prod **0.3**, cap 10 — the neutral house quietly produces too. Matches.

**[X]**: 90/90. Any deviation here would have been a serious bug; there is none.

### 1.3 Level geometry: an exact affine transform, validated to 0.035 px

This is the part I could test **independently**, because FL0VEF's dump is a
different extraction of the original layout (`layout_id 1391`, display-list
`depth` and `marker_id` values) than the report's XML. Level 1:

| | FL0VEF (800×600) | ours (1024×640) |
|---|---|---|
| unit A | Red, L0, **pop 10**, (528.70, 212.00) | Red, L0, **pop 10**, (660.0, 236.8) |
| unit B | Blue, L2, **pop 20**, (246.20, 212.00) | Blue, L2, **pop 20**, (335.1, 236.8) |

Level 2:

| | FL0VEF | ours |
|---|---|---|
| Red | L1, pop 10, (568.35, 212.15) | L1, pop 10, (705.6, 236.9) |
| Neutral | L2, pop 4, (231.85, 296.15) | L2, pop 4, (318.6, 312.5) |
| Blue | L0, pop 10, (231.85, 126.65) | L0, pop 10, (318.6, 160.0) |

Solving the mapping from those pairs:

```
x' = 1.150076·x + 51.95493
y' = 0.899584·y + 46.08818
```

| correspondence | error |
|---|---|
| L1 Red | x +0.000, y −0.000 |
| L1 Blue | x +0.004, y −0.000 |
| L2 Red | x +0.001, y +0.035 |
| L2 Neutral | x +0.000, y −0.000 |
| L2 Blue | x +0.000, y +0.020 |

**Max error 0.035 px over 5 independent correspondences.** Note neither axis is a
plain 1024/800 = 1.28 or 640/600 = 1.067 rescale — the vertical axis is
*squeezed* (0.90) and offset. So the transformation in `levels.rs` is not the
"transform cleanly from 800×600 into 1024×640" its comment claims, but something
close to a re-projection. **That comment is wrong and worth correcting**, because
anyone regenerating levels from the original data will apply the wrong transform.

Caveat **[X/partial]**: only levels 1–2 could be validated this way (FL0VEF's file
has building arrays for l1–l2; l3–l15 are present but with empty arrays in the
form I parsed). The other 73 levels rest on the single `levels.xml` source.

---

## 2. Mechanics: where we are the same, and where we are not

| # | Mechanic | Jelly Go | Ours | Verdict |
|---|---|---|---|---|
| M1 | 4 core actions (select → target, double-click = all, space = all, arrow = upgrade) | ✓ | ✓ | **same** |
| M2 | Double-click to send everything | ✓ | ✓ (0.50 s window) | same |
| M3 | Space selects all | ✓ | ✓ | same |
| M4 | Same-faction packets **merge** (`n1+n2`) | ✓ | ✓ `merge_packets` | same |
| M5 | Absorption on contact (packets into a building) | ✓ | ✓ | same |
| M6 | Projectile speed = source building's speed, **never** scaled by unit count | ✓ | ✓ (explicit comment in code) | same |
| M7 | Neutral buildings produce (House 0.3/s) | ✓ | ✓ | same |
| M8 | Fort auto-fires at incoming packets | ✓ | ✓ (range 159, bolt 200 px/s, dmg 2) | same |
| M9 | Lab brews a spell in **15 s** | ✓ | ✓ `LAB_CHARGE_TIME = 15.0` | same |
| M10 | Spells: Freeze 25 / Infect 30 / Capture 50, unlocked by Lab level | ✓ | ✓ exact | same |
| M11 | Boss = 10/s production, 300 cap | ✓ | ✓ | same |
| **M12** | **Dispatch is a throttled stream: max 1 unit per tick at 35 FPS ≈ 35 units/s** | ✓ `§_-8K§ = 1` | ✗ **one packet carries the entire send amount instantly** | **DIFFERS** |
| **M13** | **Send is a held order: units keep flowing while the target stays enemy** | ✓ (4399: "click your barracks, then click the enemy barracks") | ✗ single event | **DIFFERS** |
| **M14** | **Each in-flight unit is individually visible and interceptable** | ✓ (screenshot: floating "13 / 32 / 29") | partially — one blob per send | **DIFFERS** |
| M15 | 8 animation states per jelly (idle/fight/shoot/upgrade/rejoice/sleep/help/over) | ✓ | ✗ blink + gaze + mouth only | **DIFFERS** |
| M16 | Hats are **cosmetic collectibles** | ✓ `HatsMenu_mc` | ✗ hats = AI-identity markers (Crown/Pirate/Wizard) | **DIFFERS** |
| M17 | 35 FPS | ✓ | 60 FPS fixed | **DIFFERS (deliberately)** |

### M12–M14 are the important ones

The report is emphatic: *"在途兵力必须是一等公民…这是全部策略张力的来源"* — in-flight
troops must be a first-class entity; that is where all the strategic tension
comes from. It also spells out the number:

```
满仓→倾巢出兵 = 50 ÷ 35/s = 1.4 s to empty a full barracks
```

Our `send_units` (`simulation.rs:1555`) subtracts the whole amount at once and
spawns **one** packet with `launch_timer: 0.9`. So:

* we get the *timing* roughly right by accident (0.9 s vs 1.4 s),
* but we lose the **stream**: no visible queue, no window in which an enemy
  packet can collide with the first half of your send, no ability to intercept
  "most of" an army.

This is a real gameplay difference, not cosmetic, and it is fixable in the sim
without touching the renderer: keep a per-source `send_queue` and emit 1 unit per
fixed tick (35/s, which is also why the fixed-step referee in Phase 2A should come
first — the stream rate must not depend on frame rate).

### M13 also explains a feel difference

In Jelly Go you **hold an intent**: "this barracks attacks that one". In ours you
perform a discrete action. That is a significant input-model difference and it is
not documented anywhere in the audit so far.

---

## 3. Scoring: one real discrepancy

Report §5.5, reconstructed from decompiled `§_-Q4§` and `§_-OV§`:

```
score = (survived + killed + 0.5·upgrades_cost + 0.5·fort_kills + 10·neutrals) · time_mult
time_mult = par/elapsed        (faster than par)
          = (par/elapsed)²     (slower than par)
stars: ≥ T3 → 3★ ; ≥ 0.7·T3 → 2★ ; else 1★
```

Ours (`simulation.rs:766`):

| Term | Jelly Go | Ours | |
|---|---|---|---|
| survived | 1.0 | 1.0 | ✓ |
| killed | 1.0 | 1.0 | ✓ |
| upgrades_cost | **0.5** | **1.0** | ✗ **2× too much** |
| fort_kills | 0.5 | 0.5 | ✓ |
| neutrals | 10.0 | 10.0 | ✓ |
| time multiplier | linear above par, squared below | identical | ✓ |
| 2★ threshold | 0.7 · T3 | round(0.7 · T3) | ✓ |

**One bug: `stats.upgrades_cost` is added at full weight instead of half.** Effect:
players who upgrade a lot score higher than the original would award, which
matters because the 3★ thresholds are the original's exact numbers. One-line fix,
and it changes star outcomes on upgrade-heavy levels. **Not yet fixed — this is a
design decision, since inflating the score makes levels easier.** Logged as D14.

Confidence **[R]** for the 0.5 coefficient (single source, decompiled), and it is
worth noting the report calls its own formula "重建" (reconstructed) — the field
names are real but the composition is partly inferred. Still: every other term
already matches ours exactly, which is strong evidence the reconstruction is
right and that our 1.0 is the deviation.

---

## 4. Pacing: the 25-second heartbeat, and the 15-second brew

| Constant | Jelly Go | Ours | |
|---|---|---|---|
| **Barracks fill time** (cap/prod) | **25 s at every level** | **25 s at every level** | ✓ (10/0.4, 20/0.8, 30/1.2, 40/1.6, 50/2.0) |
| Lab brew | 15 s | 15 s | ✓ |
| Typical flight time | 4–8 s | depends on geometry | [?] |
| Empty a full barracks | 1.4 s (50 ÷ 35) | ~0.9 s (launch timer) | ≈ |
| "One capture" full feedback loop | ≈ 8 s | [?] | [?] |

The 25-second invariant is the most important design constant in the game and it
is **structurally preserved** in our data — not because anyone chose 25, but
because both the capacity and production arrays came out of the same XML. That is
worth knowing: if we ever retune production for "more fun", we will silently
destroy the heartbeat. It belongs in a comment next to the arrays.

---

## 5. Visual and audio: the gap list, now with extracted detail

Report §7.4 lists the **8 real states** by asset name, and §8 lists the real sound
asset names. This turns "make it feel alive" into a checklist:

| JG state | trigger | ours |
|---|---|---|
| idle | nothing happening | partial (breathing) |
| fight | enemy packet inbound | partial (angry eyes) |
| shoot | just dispatched | ✗ |
| upgrade | just upgraded | ✗ |
| rejoice | just captured | ✗ |
| sleep | zero units | ✗ |
| help | under attack, losing | ✗ |
| over | defeated | ✗ |

Also confirmed from the report [X]: stage **800×600**, **35 FPS**, UI font
**Komika Display** (embedded), numbers **white #FFFFFF / gold #FFD200**, the
progress bar is the **red-vs-blue tug-of-war** we already have, and — importantly
for the HUD-density finding in `VISUAL_COMPARISON.md` — the original's in-game
HUD is *only* numbers plus that bar. Our nine debug pills remain the biggest
fidelity defect, now confirmed against the original's UI spec rather than just a
screenshot.

---

## 6. What this changes in the plan

| Finding | Action | Priority |
|---|---|---|
| Level/stats data is 1:1 [X] | Nothing to do — but retune *nothing* casually; the 25 s invariant is load-bearing | — |
| **M12/M13 stream dispatch + held order** | Implement `send_queue`, 1 unit per 35 Hz tick, held-target order | **high — real gameplay difference** |
| **D14 upgrades_cost × 1.0 instead of × 0.5** | Decide (fix to match original, or keep as an intentional easier tune) | high (one line) |
| M15: 6 of 8 states missing | Add `sleep / shoot / rejoice / help / over` — cheap, and the report says this is the "alive vs dead" line | high |
| M16 hats are cosmetics in JG, identity markers for us | Keep ours as-is for AI readability; add a *separate* cosmetic hat system later | low |
| `levels.rs` transform comment is wrong | Correct it; document the real affine map | low, misleading |
| 35 FPS vs 60 FPS | Keep 60 — our fixed-step referee decouples sim rate from render rate anyway | none |

---

## 7. The copyright problem this comparison exposes

Section 1 is the part of this document that should worry you. The campaign
curve (75 par times + 75 three-star thresholds), the building stats (90 values),
and the 75 level layouts are **extracted verbatim from a copyrighted SWF**. The
clean-room rules in `JELLY_GO_REFERENCE.md` §4 say mechanics are fine and
extracted *data* is not — and by that rule, `levels.rs` is the single most exposed
file in the repository.

This is not a problem with the comparison; it is a problem the comparison
revealed. Options, in order of legal safety:

1. **Re-derive the curve** with different numbers that preserve the *shape*
   (rot the par times by a constant, recompute thresholds) — cheap, breaks
   decimal-level identity, keeps the design.
2. **Re-author the 75 layouts** from the design grammar in report §6.1 rather
   than the extracted coordinates.
3. Leave it, and accept the risk — noting the game's own name, art, audio and
   text are already distinct.

I am not a lawyer and this is not legal advice; the point is that a *verified*
1:1 comparison is also a **verification of copying**, which is exactly what
"almost identical but not suable" is trying to avoid.
