## BACKLOG — the exhaustive idea register (everything, not just what we'll do)

Status tags: `ship` = planned in ROADMAP_V2 · `later` = after v1 · `park` = kept for reference ·
`no` = explicitly rejected (with reason). IDs are stable so observations can reference them.

### A. Visual / art (see VISUAL_SPEC for the ones marked ship)

| ID | Idea | Status |
| --- | --- | --- |
| A01 | Count badges + capacity rings | ship V01/V02 |
| A02 | Tier motifs in silhouette | ship V03 |
| A03 | Faction glyph + pattern channels | ship V04 |
| A04 | Targeted "result chip" at the target | ship V05 |
| A05 | Slime-material walls with contact shadows | ship V06 |
| A06 | Global light rig + contact shadows | ship V07 |
| A07 | Painterly background + contrast plate | ship V08 |
| A08 | Full juice pipeline (launch→splat→capture) | ship V09–V10 |
| A09 | Building state animations (frozen/infected/buffed) | ship V11 |
| A10 | Idle life (blinks, leans, hops) | ship V12 |
| A11 | Attract-mode demo behind menu | ship V18 |
| A12 | Animated 2D slime "splash" title logo | later |
| A13 | Weather/ambience layers per chapter (particles, caustics) | later |
| A14 | Creature skins per chapter (cosmetic variants) | later (shop) |
| A15 | 3D-rendered (pre-rendered sprite) bosses with more frames | later |
| A16 | Parallax layers on the board | park (games are top-down; parallax confuses hit-testing) |
| A17 | Full GPU shader renderer | park (P4-3) |
| A18 | Day/night cycle | no (readability) |
| A19 | Screen-space bloom | no in software raster; later with GPU only |
| A20 | Colour grading LUTs per chapter | later, cheap with a LUT table |

### B. Mechanics / features (see GAME_FEATURES)

| ID | Idea | Status |
| --- | --- | --- |
| B01 | Fix G01–G12 correctness items | ship |
| B02 | Replays + share | ship E01 |
| B03 | Skirmish generator | ship E02 |
| B04 | Daily challenge | ship E03 |
| B05 | Local leaderboards | ship E04 |
| B06 | Speed 0.25–4× honest | ship E05 |
| B07 | Star shop (cosmetic + QoL) | ship E06 |
| B08 | Accessibility pack | ship E07 |
| B09 | Guided onboarding with Dr. Bloop | ship E08 |
| B10 | Threat overlay + capture forecast | ship E09 |
| B11 | Remix campaign (25 variants) | later E10 |
| B12 | Modifiers system | later E11 |
| B13 | Endless/survival | later E12 |
| B14 | Boss phases/mechanics | later E13 |
| B15 | Ghost racing vs replays | later E14 |
| B16 | Human-like AI tier | ship (AI_AND_MODEL, Rung 4) |
| B17 | Lab tier-3 variants | park (ruleset risk) |
| B18 | Level editor | later E17 |
| B19 | Multiplayer lockstep | park E18 |
| B20 | Co-op vs AI | park |
| B21 | Tower "hero units" (a named unit with a special) | no (breaks tug-of-war purity) |
| B22 | Random events mid-match (meteors) | no (noise over strategy) |
| B23 | Card/deck drafting between levels | park (different genre) |
| B24 | Persistent meta-progression that affects balance | no (pay-to-win smell; stars only buy cosmetic/QoL) |
| B25 | Fog of war | no (this genre is fully visible; would break AI parity) |
| B26 | Tap-to-send on mobile with big targets | ship (U09) |
| B27 | Tutorial "sandbox" level with free morphing | later |
| B28 | In-game encyclopedia (building stats) | later (the unit-matrix sandbox is the seed) |
| B29 | Achievement expansion (18 → 40) | later |
| B30 | Weekly seed challenge with fixed ruleset | later |

### C. AI (see AI_AND_MODEL)

| ID | Idea | Status |
| --- | --- | --- |
| C01 | Human tempo layer (Poisson bursts, feints, hold-back) | ship Rung 1 |
| C02 | 10 personalities | ship Rung 2 |
| C03 | Adaptive difficulty (transparent) | ship Rung 2 |
| C04 | Behaviour cloning booster | ship Rung 3 |
| C05 | Tiny local neural policy (20–50 MB int8) | ship Rung 4 |
| C06 | Rival memory across matches | ship Rung 5 |
| C07 | Coalition/pair AI | later |
| C08 | AI commentary/coach | later |
| C09 | Self-play league with Elo | later |
| C10 | Online opponent ghosts | park |

### D. Platform / engineering (see OPTIMIZATION / DESKTOP_ARCHITECTURE)

| ID | Idea | Status |
| --- | --- | --- |
| D01 | P0-1…P0-6 (clock, dirty, referee, replays, instruments, guards) | ship |
| D02 | P1-1…P1-7 (bundle, atlas, present, packet grid, allocs, prebake, UI cache) | ship |
| D03 | P2-1…P2-10 micro-optimisations | ship |
| D04 | P3-1…P3-7 desktop/advanced | later |
| D05 | Native window (winit/softbuffer) | ship Phase D |
| D06 | Native audio (kira) | ship Phase D |
| D07 | Native saves/migration | ship Phase D |
| D08 | Packaging (zip/installer/AppImage) | ship Phase D |
| D09 | Harness build stamp + auto-reload + F3 | ship Phase D |
| D10 | `ci-out/` → artifacts | ship Phase A |
| D11 | Multithreaded software raster | later |
| D12 | GPU presenter | later |
| D13 | WebGPU harness | no |
| D14 | Fixed-point determinism | conditional (P4-1) |
| D15 | no_std core | later |
| D16 | Save compression / replay zstd | later |
| D17 | Crash reporter (local, opt-in) | later |
| D18 | Steam integration | later |
| D19 | Cloud saves | later |
| D20 | Localisation (i18n) | later — but **make strings extractable now** (no hardcoded UI text in Rust) |
| D21 | Mod API | park |
| D22 | Unit-matrix "debug" screen kept but hidden behind F12 | ship |
| D23 | Telemetry (opt-in only, local JSON export) | ship (needed for AI data) |
| D24 | A/B ruleset flags for tuning experiments | ship (balance.toml) |

### E. Audio (see AUDIO_AND_UX)

| ID | Idea | Status |
| --- | --- | --- |
| E-A01 | Shared SFX manifest for desktop+web | ship |
| E-A02 | 5 chapter tracks + menu track | ship (later in phase) |
| E-A03 | Ducking + voice limiter + priority | ship |
| E-A04 | Lab brew loop + tension cue | ship |
| E-A05 | Audio device select + mono mode | ship (desktop) |
| E-A06 | Adaptive music layers (tension) | later |
| E-A07 | Voice acting for Dr. Bloop | park (cost) |
| E-A08 | 3D positional audio | no (2D board) |

### F. Content

| ID | Idea | Status |
| --- | --- | --- |
| F01 | Levels as TOML + validator | ship |
| F02 | Re-author level data clean-room | ship (Phase A) |
| F03 | 25 remix levels | later |
| F04 | Skirmish presets (10 curated maps) | later |
| F05 | Chapter intro vignettes (1 art + 2 lines) | later |
| F06 | Daily/weekly curated skirmishes | later |
| F07 | Community level codes | park |

### G. Docs / process

| ID | Idea | Status |
| --- | --- | --- |
| G01 | This audit set | done |
| G02 | CONTRIBUTING.md + code map | ship Phase A |
| G03 | ADR log (this DECISIONS file) | ship ongoing |
| G04 | Per-step observation entries | ship ongoing |
| G05 | Auto-generated changelog from commits | later |
| G06 | Design review notes per phase | ship |

### Explicit "no" list (so nobody re-litigates)

Fog of war · hero units · random mid-match events · balance-affecting meta-progression · gameplay
JS · web as the product · GPU rewrite before measurement · committing build artifacts forever ·
shipping original-derived assets · online multiplayer before the single-player loop is excellent.

---

## Decision 2026-12-05 — levels out, mechanics in

Owner's call: *"the level design is the main thing I can be flagged for."*

**Keep (mechanics = the thinking):** production/capacity ladder and its 25 s fill
invariant, fort defence/fire-rate ladder, lab brew 15 s and spell costs 25/30/50,
boss 10/s & cap 300, packet merge/capture/decay rules, scoring formula, dispatch
rate, troop speed, all ratios and escalation levers.

**Rebuild (design = the exposure):** 939 building placements, 305 wall segments,
192 waypoints, 106 AI bindings, and the 150 par/three-star values (which are a
*function of the layout* and cannot be carried across).

Full plan and the measured escalation grammar in `LEVEL_REBUILD_LIST.md`.

