## Jelly Go — reference notes & clean-room rules

Sources: Kongregate game page & player discussion (2013–2021), the developer's own patch notes
("no auto pause", "level 45 became much easier", "high score table"), and mechanics mirrors from
multiple portal descriptions of the game. No decompiled SWF was used: the previous work on this repo
*describes* itself as "extracted from Jelly Go", which is a **legal risk to be removed**, see §4.

### 1. What the game is, mechanically

* 2013 Flash real-time strategy / "tug-of-war" by **AvoxGames**, 800×600 stage, mouse only.
* You are the **blue** jelly kingdom. Buildings are jelly creatures sitting on plates. Each building
  holds a number of jellies, and produces more over time.
* **Send**: click your building (select), click another building → send **half** your jellies.
  **Double-click** target → send **100 %**. **Drag a box** → multi-select. **Space** → select all.
* **Combat is arithmetic**: a wave of `N` jellies arriving at a building with `U` units and defence
  multiplier `d` wins if `N / d > U`; the owners become `N - ceil(U * d)` (min 1), otherwise the
  defender is reduced by `floor(N / d)`. **Speed of a wave is the source building's speed**, not the
  size of the wave.
* **Buildings**: pod/house (produces), spawner/barracks (produces, 5 tiers), fort (high defence,
  shoots incoming waves in range), lab (3 tiers, brews Freeze / Infect / Capture), boss (huge HP pool,
  immune to lab weapons).
* **Lab weapons** cost units from the lab itself, need a lab of sufficient tier, take ~15 s to brew,
  and the lab cannot send while brewing or holding a charge. Freeze turns the target neutral and
  stops it firing; infect drains units over time; capture instantly converts.
* **Fort**: range ≈ 159 px, bolt speed ≈ 200 px/s, 2 damage per bolt; neutral forts shoot at
  everyone; owned forts shoot every colour *except their own*.
* **Power orb** ("giving powers"): once per match, 30–60 s in, a relic drops from the top of the
  screen onto a **neutral, weaker-than-the-strongest neutral** building. Capturing that building
  grants a faction-wide buff for a while: **+50 speed / 80 s**, **+1.5 armour / 40 s**,
  **+1 production/s / 25 s**.
* **Overcap decay**: a building above its cap (or infected) loses **1 unit every 1.5 s**.
* **Scoring**: `(surviving jellies + killed + spent-on-upgrades + 0.5 × fort kills + 10 × neutrals
  captured) × time multiplier`, where the multiplier is `par_time / match_time`, squared if you were
  slower than par. 3 stars above a per-level threshold.
* **Progression**: 75 levels, 5 difficulty bands (Easy/Normal/Hard/Crazy/Insane), coins/hats are
  cosmetic, achievements, and (post-patch) a high-score table. Tutorials are levels 1,2,3,5,8,10.
* **AI personalities**: distinct behaviours — expander, balanced, defensive (fort-turtle, locks onto
  a rival), tactical (lab + feed), siege (coordinated waves), rush (boss surge). The AI *predicts*
  incoming waves before spending units, which is why it feels smart.

### 2. Why it felt immersive in 2013 (from player comments)

* "Actual strategy, several routes to victory" — the three building kinds are genuinely different
  plans, not flavour.
* "Varied gameplay + difficulty" — 75 levels with visible difficulty bands.
* Complaints/upgrades players asked for, verbatim: *upgrade menu using stars*, *multiplayer*,
  **"custom maps made by a player base (so a level editor)"**, **"skirmish mode … select difficulty
  of AI and possibly personality types"**, hats with bonuses.
  → Community requests tell us exactly what "more fun additions" should be.

### 3. Feature checklist we must match (or deliberately improve)

| Feature | Jelly Go | Slime Surge today | Verdict |
| --- | --- | --- | --- |
| 75 levels, 5 bands | yes | yes | parity |
| Send 50 % / 100 % | yes | yes | parity |
| Multi-select box | yes | yes | parity |
| Space = select all | yes | yes (HUD button + key) | parity |
| Pod → Spawner/Fort/Lab morph | yes | yes (radial) | parity (cooldown 0.8 s) |
| Spawner tiers 0–4 | yes | yes | parity |
| Fort turret rules | yes | yes | parity + tests |
| Lab freeze/infect/capture + brew lock | yes | yes | parity + tests |
| Power orb once per match | yes | yes | parity |
| Overcap decay | 1 per 1.5 s | same constant | parity |
| Scoring formula (par multiplier) | yes | yes | parity (has a unit test) |
| AI archetypes + rival lock | yes | yes | parity (enhanced) |
| Hats | cosmetic | cosmetic (16 + none) | parity |
| Achievements | yes (18) | yes (18) | parity |
| High-score table | yes (patch) | only per-level best in localStorage | **gap** |
| Level editor / skirmish | no (requested) | no | **opportunity** |
| Replays | no | no (but sim is deterministic) | **opportunity** |

### 4. Clean-room rules (how we avoid being sued / DMCA'd)

The mechanics above are **rules and ideas** — game rules are not protected by copyright. What *is*
protected and must never be shipped:

1. **Jelly Go's art files** (SWF shapes, JPEG backgrounds, sprite sheets), **audio files**, **fonts**
   and **the game's name/logo**. The current assets are the project's own, that is the correct path —
   keep it that way.
2. **Decompiled code / extracted data.** This repo's `levels.rs` header says
   *"Auto-generated campaign level definitions extracted from Jelly Go"* and the code comments claim
   "Exact Jelly Go …" formulas and internal symbol names (`_-Dj`, `_-MF`, `_-AX`, `_-Ev`). Those
   comments and any extracted data are evidence of derivation. **Action (roadmap step 2):** rewrite
   level data from *observable behaviour* (screenshots + play), strip all SWF symbol names, and
   replace "Exact Jelly Go" comments with neutral descriptions of our own tuning.
3. **Names & characters.** "Jelly Go", "AvoxGames", "Professor Jelly" and the original's character
   names must not appear in the shipped game or its marketing. Use "Slime Surge" equivalents.
4. **Look-alike trade dress.** Being "almost identical" is fine at the *rule* level; it is not fine
   if a screenshot could be mistaken for the original. Our art direction must be visibly its own
   (different creature shapes, different palette family, different HUD structure) while keeping the
   *information design* identical (big numbers, clear tiers, clean arenas). That is the sweet spot:
   identical to play, different to look at.
5. Keep this file and the observation log — a documented clean-room process is the best defence if
   anyone asks.

---

## §5 — Source-level evidence (added 2026-12-05)

This file's earlier content was built from store pages and community posts. It has
been superseded for all **numbers** by [`JELLY_GO_SOURCE_COMPARISON.md`](./JELLY_GO_SOURCE_COMPARISON.md),
which compares our source against the original's extracted `levels.xml` and a
second, independent display-list extraction. Summary of what is now *verified*
rather than assumed:

* All 75 par times and three-star thresholds match the original exactly.
* All 90 building stat fields (cost/production/speed/defense/capacity/fire rate) match.
* Level geometry follows an affine map validated to 0.035 px.
* Three mechanics genuinely differ: stream dispatch, held send orders, and 6 of
  the 8 animation states.

The original SWF itself is **still not in our possession** — it is 8.58 MB, lives
on 4399/Kongregate, and those hosts are unreachable from CI and from the sandbox.
The chain by which its data reached us is documented in the comparison doc §0,
including the fact that the reverse-engineering author never managed to run it.
