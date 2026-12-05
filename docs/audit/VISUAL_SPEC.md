## VISUAL_SPEC — the exhaustive visual audit and the target art direction

Status: **target spec**. Phase B/C implement it. Every item has an ID (`V##`) so roadmap steps and
observations can reference it. "Today" refers to `ci-out/screenshots/01..09` (Dec 5, 2026 build).

---

### 0. Design thesis

Jelly Go (2013) still reads beautifully because of **information design**, not fidelity: huge counts,
unmistakable tiers, one toy language, instant feedback. Our build has *more* rendering power and
*less* legibility. So the target art direction is:

> **"Painted toy diorama, read at a glance."**
> Soft painterly world (we have it), but every gameplay-relevant number, tier and ownership must be
> legible from 1 m away at 25 % zoom. Decoration never competes with information.

Palette rule: **saturated cool world, warm/gold UI accents, dark glass HUD.** Faction colours are the
loudest saturated thing on screen.

---

### 1. Board & readability (the core problem)

#### V01 — Unit count legibility (critical)
*Today:* count is 13–15 px white text on the belly, outlined 8× (that's 9 text passes per number!),
lost against busy backgrounds; hover cards carry the real info.
*Target:* count in a **badge** attached to every building — dark glass pill (radius 8), 20–22 px
extra-bold tabular digits, white; pill sits just under the creature so 15+ buildings don't collide.
Always on (toggle to hide at 40 % zoom). Capacity shown by a **ring** around the creature
(see V02). Hover card becomes secondary detail, not primary.
*Perf note:* an always-on badge per building × 15 buildings × 9 outline passes is ~400 text
draws/frame → **fix the text renderer first** (V21/P1-6: pre-baked glyph atlas, one pass with
outline baked into the glyph). Budget: badge text ≤ 0.4 ms for a full board.

#### V02 — Capacity & growth ring
*Today:* fill level inside the creature body (liquid mask) — nice, but ambiguous (is it HP? fill?).
*Target:* keep the liquid fill (it's the identity), add a thin **ring** outside the creature:
* arc = `units / cap` (clamped 1.0), clockwise from top;
* turns **amber** at ≥ 90 % (visual "about to cap — upgrade now!");
* pulses once when a unit is produced (subtle, ≤ 2 px);
* when over cap / infected (decay), the ring turns red and drains counter-clockwise.
*Reduced-motion:* ring static, only colour changes.

#### V03 — Tier identity (critical)
*Today:* tiers 0–4 differ by sprite scale (0.84→1.16), 1–4 gold pips under pedestal, and a tiny stat
pill. At a glance Pod ≈ Spawner L0 ≈ Spawner L1.
*Target:*
* **Silhouette ramp**: each tier changes shape, not just size — L1 gains a shoulder ridge, L2 a
  crown stub, L3 battle spikes, L4 a full helm/crown. (The AI hat system already proves this reads
  well; reuse the vocabulary for tier.)
* **Accent stripe**: a faction-tinted band around the pedestal that grows thicker with tier.
* **Pips stay** but move onto the pedestal lip, larger (4 px), and unify forts/labs/spawners.
* Sci-fi alternative (pick one in a concept review): numeric `L2` stamped on the pedestal.

#### V04 — Faction identity & colour-blind safety
*Today:* Blue/Red/Green/Amber/Obsidian/Neutral, all distinguished by hue only; neutral grey is
close to Obsidian under deuteranopia.
*Target:* every faction gets **(a)** hue, **(b)** a **glyph** on the badge/count pill (●, ▲, ◆, ✚,
✖), **(c)** a **pattern** on the pedestal rim (dots/stripes/chevrons). Three redundant channels.
Ship a settings toggle: `Palette: Default | High-contrast | CB-safe | Mono+glyphs`. (Original 2013
game had zero accessibility options; this is a free win.)

#### V05 — Selection & targeting clarity
*Today:* selected = two concentric rings + "aim" dotted line with arrowhead. Works, but selection
also *is* the radial menu trigger, so the screen gets busy when selected.
*Target:* selected = **ring + corner brackets** (like RTS unit frames) in faction colour; targeting
line = dotted "slime drips" (keep), with an **impact preview** at the target: exact result
("you have 5 → they have 10 → **CANNOT CAPTURE**") in a compact chip that appears *at the target*,
not in a HUD corner. Hover card merges into this chip (one visual element, not two).

#### V06 — Walls belong to the world
*Today:* flat charcoal sausages with a highlight; no contact shadow, no thickness, caps are rounded
but they read as stickers.
*Target:* bevel + inner shadow + contact shadow; **slime drip** texture at the bottom edge; cap
ends get the same glossy highlight language as creatures; optional slow shimmer on the top edge.
Walls should look like the **same material** as the creatures (they're slime barriers).

#### V07 — Lighting rig
*Today:* no shared light; creatures have a bottom shadow ellipse baked in the background bake.
*Target:* single global light from the top (matching the background sun column).
* contact shadow under every creature, offset ~(0, +4) px, softness scaled by creature size;
* occlusion contact line where creature meets pedestal;
* highlight on the top-left of shells (already in sprite art — keep consistent);
* background grade: slight vignette behind clusters so creatures always have local contrast.
Implementation: shadow is drawn in the *dynamic* layer (it must react to bob/squash), not baked.

#### V08 — Background: keep, but grade for gameplay
*Today:* painterly, lovely, sometimes too busy exactly where units are (L14's bright wash).
*Target:* keep the procedural painterly look; add a **contrast plate** behind the playfield:
a very soft radial darkening at 8–12 % toward the edges and a subtle desaturation band under
each cluster of buildings. Never a hard panel.
Also fix **D1** (scrambled theme→backdrop mapping) so each chapter shows its own art.

---

### 2. Motion & juice (see also OPTIMIZATION §P2 for the pipeline code plan)

#### V09 — Packet lifecycle
*Target states:* wind-up (90 ms, creature inflates & leans) → launch (squash-stretch along velocity,
volume-preserving) → flight (3 fading droplets, perpendicular wobble, size pulse, bigger blobs show
inner bubbles) → impact (splat 6–10 droplets, target squash, floating ±N) → settle.
*Today:* straight-line travel, one trail triple-circle, small highlight. Add the missing ends.

#### V10 — Ownership change
*Target:* 220 ms **colour flood wipe** from the impact point across the creature mask + full-body
wobble + ring. Peripheral-vision-readable. Today: instant swap + ring + "Captured!" tag.

#### V11 — Building states
Frozen: ice shell + frost specks (exists, keep, add cracking on thaw).
Infected: green veins crawling (today: circle + 4 dots — upgrade to a mask animation).
Boosted: existing dashed ring; add a subtle upward particle for Production, shield shimmer for
Defense, speed streaks for Speed (distinct per buff).
Upgrading/morphing: golden ring (exists) + a brief sparkle burst at the new tier.

#### V12 — Idle life
*Today:* breathing scale + bob, ambient bubbles.
*Target:* per-creature **blink** (rare, 2–6 s random), eye gaze (exists), occasional squish when
idle, slight lean toward the nearest packet, tiny "happy hop" when reinforced. These are cheap
(≤ 0.3 ms) and carry most of the "alive" feeling.

#### V13 — HUD motion
Bars animate to new values over 180 ms (never jump), power bar segments slide rather than pop,
timers tick with a subtle pulse at 10 s remaining, achievements toasts slide in.

#### V14 — Pause, focus & transitions
Pause: background blur is expensive in software → use a **screen desaturate + vignette + "PAUSED"**
treatment (cheap), not blur. Scene transitions: 150 ms fade + 1.02 scale-in of the board.

---

### 3. UI / shell (canvas + CSS parity)

#### V15 — One style token set
Both the canvas HUD and the web harness CSS must use the same tokens: radius 8/12, rim 1.5 px
white@18 %, panel `#0E1A2A` @ 88 %, accent gold `#F2B72E`, danger `#CE2636`, success `#58EB7A`.
Define them once in `crates/slime-render/src/theme.rs` (Rust) and `web/css/tokens.css` (harness) with
a **comment header pointing at each other** so they can't drift silently. (Long-term: generate the CSS
from Rust at build time.)

#### V16 — Typography
*Today:* DejaVu Sans Bold, 692 KB, 9 rasterised sizes, outlined 8× for numbers.
*Target:* rounded geometric bold (e.g. Baloo 2 / Fredoka One / Nunito ExtraBold — OFL), **subset to
ASCII + the 6 symbols we use**, target ≤ 60 KB. Sizes: 22 (counts), 14 (headers), 12 (body), 10
(captions), 9 (micro). Tabular digits. Numbers get a 1-px baked outline in the atlas, not 8 passes.

#### V17 — HUD layout spec
Top-left: stage badge. Top-centre: inspector pill (hovered/selected unit, or "orb incoming!").
Top-right: timer + speed indicator. Bottom-centre: faction power bar. Bottom-left: active buffs.
Bottom-right: control hints (fades after 8 s of play). Hover chip lives **at the target** (V05).
No element overlaps another at any window size (test at 1024×640 and letterboxed scales).

#### V18 — Menus
Menu: keep hero art; add a live "attract mode" — the game auto-plays a demo match in the background
behind a dark scrim (cheap: it's the same sim + renderer; also a great perf test). Level select:
bigger cards, tier band headers, per-card "your best / par time", no lock confusion (show "beat #N
first" inline). Result modal: stars animate in, show score breakdown (survivors, kills, upgrades,
neutrals, time multiplier) — teaches scoring. No skip-campaign button in normal UI (it's a test
convenience; move it to a debug panel).

#### V19 — Accessibility (ship in the same build)
Colour-blind palettes (V04), reduced motion (no squash/wobble/shake; keep numbers/rings), HUD scale
80/100/120/140 %, high-contrast mode (stronger rims), screen-reader-friendly DOM mirrors for menus
(the canvas board can expose an ARIA grid of buildings with counts/owners — a real differentiator).

#### V20 — Art pipeline & asset budget
* Backgrounds: keep 5 chapter JPEGs but downscale to 512×320 embedded (upscale smooth in renderer);
  full-res stays on disk/web for menus. 
* Sprites: current 30 PNGs = 233 KB. Fine. Add tier motifs as small overlays (reuse the hat system's
  drawing code, no new assets).
* Font: subset (V16).
* Target embedded payload ≤ 450 KB → wasm ≤ 700 KB (see OPTIMIZATION §P1-1).

#### V21 — Text renderer (perf prerequisite for V01)
Today every text draw rasterises from the TTF (fontdue) into a per-glyph bitmap cached in a HashMap
keyed by `(char, size)` — 855 glyphs pre-warmed at startup. Outlining is 8 extra passes. This is
CPU-heavy in WASM and the cause of tiny font sizes being avoided.
*Target:* a single **pre-baked glyph atlas** (one R8 texture, all sizes we use, baked at build time
by a tool in `tools/`), drawn with spans; outline baked into atlas. This makes V01's always-on
badges free and cuts startup time.

---

### 4. Visual acceptance gates (pixel-diffable where possible)

| Gate | Check | Tool |
| --- | --- | --- |
| G1 | At 25 % zoom, ≥ 95 % of buildings' counts are readable (subjective test w/ 3 people) | manual |
| G2 | Pod/Spawner-L0/Spawner-L1 silhouettes distinguishable in 3 s | timed test |
| G3 | Colour-blind palettes: all 6 factions distinguishable by a deuteranope simulation | CI image filter |
| G4 | Rims/panels share tokens: grep both token files, no hardcoded hex in components | lint script |
| G5 | No text drawn below 9 px; ≤ 5 sizes per frame | render stats (add to F3 overlay) |
| G6 | Screenshot regression: max 2 % pixel diff vs approved baselines (perf/PNG noise excluded) | CI pixel-diff job |
| G7 | Reduced-motion mode has no scale/shake animation (render stats: animation count = 0) | unit test on render settings |

---

### 5. Reference furniture (what each screenshot should look like after Phase B/C)

1. **L1 tutorial** — two creatures, big readable counts, one wall-free arena, Prof. banner at the
   bottom, count badges visible from across the room, ring at 100 % amber on the 10-cap unit.
2. **L14 walls** — wall reads as slime barrier with contact shadow; neutral pods clearly "neutral"
   (grey-blue + glyph); hostile Green cluster has its own glyph; wall tips have doorways you can see.
3. **L45 boss** — the boss is unmistakably a boss (size + crest + a health band on the pedestal).
4. **Unit matrix** — a clean tier ladder: Pod → Spawner L0..L4 → Fort L0..L4 → Lab L0..L2 → Boss,
   all with count badges, tiers legible in silhouette alone.
5. **Factions** — six factions with three redundant channels each; still one family.
6. **Fort isolated** — range ring + bolt impact + crystal glow, all readable.
7. **Thumbs grid** — thumbnails retain wall/pod silhouettes at 240×150.
8. **Lab prep/cancel** — brew tube + "Cancel" radial clearly visible; lab count badge visible.
9. **Radial hover** — golden upgrade radial + hover chip showing exact stat delta.