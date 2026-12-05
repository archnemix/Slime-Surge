## GAME_FEATURES — exhaustive mechanics, parity table, gaps, and enhancements

Legend: **✅ parity** (matches the 2013 game's observable behaviour), **➕ enhancement** (beyond the
original, safe to add), **⚠ gap** (original has it, we don't), **🐞 defect** (we have it wrong).

---

### 1. Core loop (the part that must be 1:1)

| ID | Mechanic | Rule as implemented / required | State |
| --- | --- | --- | --- |
| M01 | Send 50 % | click select → click target sends `round(units × 0.5)` | ✅ |
| M02 | Send 100 % | double-click target sends `units × 1.0` | ✅ (0.50 s window; see M12) |
| M03 | Box select | drag from empty ground selects all own buildings inside | ✅ |
| M04 | Select all | Space / HUD "All" selects own buildings (spawners first) | ✅ |
| M05 | Deselect | click empty ground | ✅ |
| M06 | Combat arithmetic | `eff_atk = N / def`; capture if `eff_atk > units`; leftover `max(1, N - ceil(U·def))`; else defender loses `floor(eff_atk)` | ✅ (tested) |
| M07 | Wave speed | = source building's `speed` (+boost), **not** size-dependent | ✅ (tested) |
| M08 | Production | `prod` units/s per building, capped; over-cap decays 1/1.5 s | ✅ (tested) |
| M09 | Tiers | Spawner 0–4, Fort 0–4, Lab 0–2, Pod morph, Boss fixed | ✅ |
| M10 | Morph costs | Pod→Spawner 5, →Fort 10, →Lab 10; upgrades 5–30 by kind/level | ✅ |
| M11 | Lab weapons | Freeze 25 (L0+), Infect 30 (L1+), Capture 50 (L2+); 15 s brew; lab can't send while brewing/holding | ✅ (tested) |
| M12 | Double-click window | 0.50 s; first click sends 50 %, second sends 100 % of what remains | ✅ |
| M13 | Fort turret | range 159, bolt 200 px/s, 2 dmg, fires at non-own waves; neutral forts fire at everyone | ✅ (tested) |
| M14 | Fort immunity to labs | boss immune; forts NOT immune (they can be frozen) | ✅ |
| M15 | Power orb | once/match, 30–60 s, lands on weaker-than-strongest neutral; capture grants faction buff | ✅ (tested) |
| M16 | Buffs | +50 speed/80 s, +1.5 def/40 s, +1 prod/25 s | ✅ |
| M17 | Decay | over-cap or infected loses 1 unit/1.5 s | ✅ |
| M18 | Win/lose | lose all buildings & packets → defeat; no enemy buildings/packets left → victory | ✅ |
| M19 | Scoring | `(survivors + kills + upgrade spend + 0.5·fort kills + 10·neutrals) × par/time (squared if slow)` | ✅ (tested) |
| M20 | Stars | 3-star threshold per level; 2 stars at 70 % | ✅ |
| M21 | Tutorial gate | levels 1,2,3,5,8,10 are tutorials; upgrades locked on 1,2,8 | ✅ |
| M22 | Boss stages | 45 & 75; boss high HP, immune to labs | ✅ |
| M23 | Level count | 75 internal levels; 69 "playable" + 6 demos | ✅ |
| M24 | AI archetypes | 6 personalities with colour biases + rival locking | ✅ |
| M25 | Progress persistence | unlocked level, stars, scores, skips | ✅ (localStorage) |

### 2. Defects & ambiguities to fix (base game correctness)

| ID | Issue | Impact | Fix |
| --- | --- | --- | --- |
| G01 🐞 | Double-click relies on `last_target/last_send_time` and clears selection after the first send; a *slow* double-click can send 50 % twice instead of 100 % | feels unresponsive | Widen window to 0.55–0.60 s (Jelly Go felt forgiving), or implement true double-click: on second click within window send 100 % of *current* units, not 50 % + 50 % |
| G02 🐞 | `ratio >= 0.99` sends all units including 0-guard (no hold-back) | risky UX | Keep parity, but add a **guard setting** ("leave 1 unit home") for accessibility; default off (1:1) |
| G03 🐞 | Lab send-lock also blocks *incoming* reinforcement? (sending FROM lab blocked — correct; check that receiving is allowed) | confusion | Test + document: lab can receive while brewing |
| G04 🐞 | `apply_lab_weapon` Capture on a *Boss* is blocked with "Boss Immune!" (correct) but Freeze/Infect on Boss also blocked — verify the original blocked all three | parity | Confirm & test all three |
| G05 🐞 | Infected buildings that are *captured* clear `infected`; but infected *neutral*? | edge | test |
| G06 🐞 | `frozen` buildings produce nothing and can't act, but do they still decay? | edge | decide & test (probably frozen = inert) |
| G07 🐞 | `upgrades_locked` on demo levels blocks morph/upgrade — L10 teaches morphing; verify L10 has it unlocked | tutorial break | add test |
| G08 ⚠ | Original had a **high-score table** (per level, global on Kongregate) | missing feature | local leaderboard + per-level best (GAME_FEATURES §8) |
| G09 ⚠ | Original awarded **coins/hats** via achievements; ours has hats but no economy | cosmetic gap | star/coin shop (optional) |
| G10 🐞 | Skip campaign is exposed in the result modal (`Skips: 5`) | design smell | move to debug panel; keep as accessibility option with confirmation |
| G11 🐞 | `wasm_set_hat` uses `% 17`; hat count is 17 including "No Hat" — index 16 valid, 17→0 silently | minor | clamp not modulo, validate in JS |
| G12 🐞 | `Faction::from_u32` `% 6` silently maps invalid input | robustness | clamp/assert |

### 3. Missing controller/UX parity (vs 2013 mouse-only, and vs 2026 desktop expectations)

| ID | Feature | Why | Priority |
| --- | --- | --- | --- |
| U01 | Right-click = cancel/deselect | desktop standard, prevents misclicks | P1 |
| U02 | Shift+click multi-select (exists) + Ctrl+A select all | standard | P1 |
| U03 | 1–4 keys: send 25/50/75/100 % to hovered target | precise control, faster play | P1 |
| U04 | Q/E cycle own buildings; Tab cycle "fronts" (nearest hostile cluster) | keyboard-only playability | P1 |
| U05 | F hold = slow-mo while held (thinking aid) | desktop affordance | P2 |
| U06 | Middle-click ping / focus ping | multiplayer-ready, clarity | P3 |
| U07 | Space pause? (currently P) + Esc menu | standard | P1 |
| U08 | Gamepad: stick cursor + A send + B cancel + triggers speed | accessibility, couch play | P2 |
| U09 | Touch: long-press=right-click, two-finger tap=pause, large hit targets | tablet harness use | P2 |
| U10 | Keybinding remap | accessibility | P2 |
| U11 | HUD scale + colour-blind palettes | accessibility (nonexistent in 2013) | P1 (see V04/V19) |
| U12 | Tooltips that explain every icon on first encounter | onboarding | P2 |
| U13 | "Threat arrows": show incoming hostile waves on the affected building (small red chevrons) | readability, reduces surprise losses | P1 |
| U14 | "Production preview": ghost count after N seconds (hover) | planning aid | P2 |
| U15 | Undo the last *send* within 1 s (costs nothing since packets are data) | misclick forgiveness | P2 |
| U16 | Drag-to-aim with ratio selector (drag distance = %) | precision alternative | P2 |

### 4. Features the original had that we must never lose

* 75 hand-tuned levels in 5 difficulty bands; per-level par time & 3-star score.
* Six AI personalities; fortress/tactical/rush archetypes; AI predicts waves.
* Power orb with three buff kinds.
* Labs with three weapons, brew lock, cancel.
* Forts that shoot, bosses that are immune to labs.
* Hats as cosmetics; achievements (18).
* Skips (limited) and "unlock all" convenience.
* Tutorials with a narrator (Prof. Jelly → we need **our own** character, e.g. "Dr. Bloop"; see the
  clean-room rules — the *character* must be ours, the *function* matches).

### 5. Enhancements (the "more fun" list, prioritized)

#### 5.1 Near-term (low risk, high value)
| ID | Feature | Effort | Notes |
| --- | --- | --- | --- |
| E01 | Replays + share (deterministic sim) | M | needs P0-4 |
| E02 | Skirmish generator (map size, factions, AI count, personalities, walls, seed) | M | the #1 community request for the original |
| E03 | Daily challenge (seeded skirmish, local best) | S | reuses E02 |
| E04 | Per-level leaderboard (local) + "your best" ghost time | S | |
| E05 | Speed toggle 0.25–4× with fixed-step honesty | S | needs P0-1 |
| E06 | Star/coin shop: cosmetic shells/pedestals + QoL (not pay-to-win) | M | |
| E07 | Accessibility pack (palettes, reduced motion, HUD scale, ARIA grid) | M | |
| E08 | Onboarding: 10-step guided tutorial with our own narrator + skip | M | |
| E09 | "Threat overlay" (U13) + "capture forecast chip" (V05) | S | |

#### 5.2 Mid-term (bigger, still single-player)
| ID | Feature | Effort | Notes |
| --- | --- | --- | --- |
| E10 | Campaign "remix" — 25 harder variants of levels 20–75 with modifiers | M | level data is data; cheap to author |
| E11 | Modifiers system (e.g., "no labs", "fast production", "double caps", "walls only") | M | multiplies content |
| E12 | Endless/survival mode vs escalating AI | M | |
| E13 | Boss-level unique mechanics (e.g., boss spawns waves at intervals, phases) | L | original bosses were HP bags |
| E14 | "Ghost" opponent: race a replay of yourself/others on the same level | M | replay system |
| E15 | AI personalities selectable per match (Classic/Adaptive/Human-like, see AI_AND_MODEL) | L | featured tier |
| E16 | Lab weapon tier 3 variants (e.g., Freeze+Shield, Infect+AoE) — optional, off in "Classic" ruleset | L | scope carefully; keep classic mode pure |
| E17 | Level editor with shareable codes | L | backlog |

#### 5.3 Long-term (platform)
| ID | Feature | Effort |
| --- | --- | --- |
| E18 | Multiplayer lockstep (WebRTC/LAN) | XL |
| E19 | Steam/Itch packaging + cloud saves | L |
| E20 | Workshop-style level sharing | XL |

**Ruleset switch rule:** everything in §5.2/§5.3 that changes rules must live behind a
`Ruleset::Classic | Ruleset::Enhanced` flag, default Classic for the campaign, Enhanced for new modes.
Parity tests only ever assert Classic.

### 6. Level data & content pipeline

* Today: `levels.rs` is a 176 KB hand-generated table (75 levels, walls, waypoints, AIs, par times).
* Target: levels authored as small **JSON/TOML** files in `content/levels/*.toml`, compiled to
  `&'static` tables by a build script (`tools/build_levels.rs`) so runtime cost stays zero.
  * JSON is diff-friendly and lets us add metadata (name, biome, modifiers, unlock conditions).
  * Validation in CI: all buildings inside bounds & ≥ 24 px apart, all reachable, every level has a
    blue start, par time sanity (bot must finish within 3× par), 3-star threshold reachable by bot.
* `content/skirmish.toml` describes generator parameters for E02.
* Keep a `--validate-content` CLI that runs the checks locally.

### 7. Balance & tuning levers (expose as data, not code)
Speed, cap, def, production, firerate, costs per kind/tier; fort range/bolt; orb timer window &
buff values; decay tick; AI tempo ranges per difficulty. Put them in `content/balance.toml` with a
`classic` preset (exact 1:1) and `enhanced` preset (tuning experiments). CI test asserts the `classic`
preset matches the hard-coded reference values.

### 8. Save schema (v3 proposal)

```json
{
  "version": 3,
  "profile": { "name": "player", "created": "2026-12-05T00:00:00Z" },
  "progress": {
    "unlockedPlayable": 7, "stars": {"4":3,"6":2}, "scores": {"4":1520},
    "skipped": {}, "skipsLeft": 3, "unlockAll": false
  },
  "cosmetics": { "hat": 3, "owned": [0,1,2,3], "coins": 120 },
  "totals": { "bonuses": 0, "...": 0 },
  "settings": { "sound": true, "music": false, "palette": "default", "reduceMotion": false,
                "hudScale": 1.0, "opponent": "classic", "adaptive": false },
  "rivalMemory": { "red": { "matches": 3, "style": "turtle" } },
  "replays": [ { "file": "replays/45-abc.slime", "score": 4200, "date": "..." } ]
}
```
Migration: `loadSave()` must accept v2 (current) and upgrade in memory; desktop and harness share it.