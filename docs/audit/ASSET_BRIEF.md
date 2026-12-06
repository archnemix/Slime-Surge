# Asset Brief — what to commission, and what NOT to commission

Written after reading the actual renderer. Everything below is a hard constraint
enforced by code, not a style preference. Getting these wrong means the asset loads and
looks broken.

---

## 0. Read this first: what an AI can and cannot give you

| Asset | Can another AI produce it? | Notes |
|---|---|---|
| **Font** | **NO.** | An AI cannot emit a valid `.ttf`. It can only *name* one. Use the download list in §4. |
| **Jelly sprites (`_shell`)** | **Yes, with trouble.** | Image models cannot reliably output a clean alpha channel. They will give you a white background or a soft shadow. Still usable, but expect cleanup. |
| **Jelly masks (`_mask`)** | **NO — don't ask for these.** | They must align to the shell pixel-for-pixel. **Give me shells only and I will generate the masks programmatically.** See §2. |
| **Animations** | **NO, not as frames.** | This renderer has **no spritesheet support at all**. All motion is procedural. See §3. |
| **Sound effects** | **Mostly no.** | Chat AIs rarely produce real audio files. Better to point at specific CC0 packs — see §5. |
| **Backgrounds** | **Yes.** | Plain 1024x640 JPEGs work. Lowest risk item. |

**Bottom line:** ask the other AI for **grayscale jelly shells (§2)**, **backgrounds (§5)**,
and **a list of audio links (§6)**. Do not ask it for fonts, masks, or animations.

---

## 1. The core idea you must pass on

Our sprites are **colourless**. The renderer paints the faction colour and the slime fill
on at runtime. If the other AI gives you coloured jelly art, it will render as a flat
grey-blue lump — the tint and the liquid fill both stop working.

> **The art must be GREYSCALE. The only colour in the file is the transparent
> background. All colour is applied later.**

Look in `assets/sprites/` — every file is white/grey glass. That is correct, not a bug.

**Existing art is already decent** — the spawner tiers are anemone-jellies with tendrils
and skirt lobes, the forts are crystals with crenellations, the labs are coiled alembics.
The bar for a replacement is *better*, not different: more jelly translucency, stronger
specular highlights, more distinct silhouettes per tier.

---

## 2. Jelly sprites — exact spec

### Format
- **PNG, RGBA, 8-bit.**
- Colour channels **greyscale only** (a white→grey→black luminance ramp). No hue.
- Background fully transparent (`alpha = 0`). **No drop shadow, no glow, no halo.**
- Any pixel with `alpha < 14` is treated as empty. Keep edges crisp-ish; hard alpha is
  fine, soft alpha also fine.

### Silhouette: free-form, but the mask must match it

**Correction — an earlier draft of this file was wrong.** It claimed the renderer fills a
solid span from the leftmost to the rightmost opaque pixel of each row, which would have
banned tendrils and holes. It does not: `composite_jelly_creature` skips any pixel whose
alpha is 0, so transparent areas are respected. The existing spawner sprites are
anemone-jellies with separate tendrils and a scalloped skirt, and they render correctly.

What is actually true:

- **Any silhouette works** — tendrils, tentacles, holes, detached fins, gaps between lobes.
  Keep them, they are the charm.
- The one real constraint is about the **mask** (§2b), which defines where slime liquid
  lives. Keep the liquid-bearing area inside the body outline.

### What makes it read as jelly
Follow the existing pod (`/tmp` crop, `assets/sprites/pod_shell.png`): a soft rounded
blob, one or two large soft **specular highlights** near the top-left, a lighter rim along
the upper edge, and a slightly darker belly toward the bottom. The renderer adds the
liquid line, the breathing wobble and the colour — you supply the **glass form and its
shading**.

### Sizes (px, width x height). Stay close; exact match not required, but keep the
### proportions because gameplay hitboxes are derived from the sprite dimensions.

| Sprite | Size | Count | Notes |
|---|---|---|---|
| `pod_shell` | 57x58 | 1 | the basic small jelly; has a small dome/knob on top |
| `spawner_{0..4}_shell` | 61x58, 56x64, 78x72, 87x80, 96x88 | 5 | growing tiers, roughly +8%/tier |
| `fort_{0..4}_shell` | 66x58, 70x66, 60x76, 62x88, 62x96 | 5 | defended building; crystalline / crenellated |
| `lab_{0..2}_shell` | 58x74, 54x86, 104x86 | 3 | alembic / flask with coils; tier 2 is wide |
| `boss_shell` | 150x102 | 1 | deliberately much larger |

Optional (cosmetic, not gameplay): `pedestal.png` 98x55 — the stone/reef base every
jelly sits on. Also greyscale.

**Total: 15 jelly shells + 1 optional pedestal.**

### 2b. The mask (I generate this — you do not need to supply it)

Each sprite pairs with a `_mask.png` of **identical dimensions**. Its **red channel** is
the slime indicator:

- `R = 0` → that pixel is part of the glass shell only (rendered as translucent body)
- `R > 0` → that pixel belongs to the liquid chamber (rendered as coloured slime)

The fill line is a horizontal cut across the mask's opaque rows, so the mask defines the
**shape of the liquid inside the body**. Because it is derived, I will generate masks from
your shells automatically — the existing masks have only ~1–2% of their area outside the
body outline, which is just edge feathering.

The only thing you must ensure: **the body outline in the shell is a closed, solid shape**
so a sensible interior exists to fill. A body made only of thin disconnected strands has
almost no interior, and the slime would have nowhere to sit.

### Naming
Exactly: `pod_shell.png`, `spawner_0_shell.png` … `boss_shell.png`. Lowercase, underscore.

---

## 3. Animations — why frames are the wrong request

There is **no spritesheet or frame-sequence code path** in the renderer. All motion is
computed per frame:

- **breathing** — subtle squash/stretch on a sine, continuously
- **bob** — gentle vertical float over the pedestal
- **squash on send** — the body compresses and springs back (`bounce_t`)
- **swell on fill** — the body grows with its garrison
- **liquid wave** — the slime line undulates inside the mask
- **hover/select** — extra swell on focus
- **frozen / infected** — overlay rings, tint, particles

So: **do not commission walk cycles or frame strips.** You cannot use them without me
first writing a whole animation system.

If you want richer animation, the right request is **more states as static art**, e.g. a
separate `boss_shell_frozen.png`. That is cheap and I can wire it. Say so explicitly if
you want that.

---

## 4. Font — the single biggest UI win

The original game uses **Komika Display** (round, chunky comic lettering). Ours uses
**DejaVu Sans Bold**, which is why the UI reads as generic. This is the highest-impact
one-file change available.

**Do not ask an AI to generate a font.** Download one of these instead (all OFL — safe to
ship):

- **Lilita One** — closest to Komika Display's weight and roundness. *Recommended.*
- **Bungee** — very chunky, good for titles, too heavy for numbers.
- **Fredoka** (SemiBold/Bold) — softer, friendlier, excellent at small sizes.
- **Baloo 2** (Bold) — round and legible, good all-rounder.

Needs: `.ttf`, downloadable, and the licence text. I subset it down to the glyphs used
(current font is 52,876 bytes after subsetting). Give me the **unsubsetted** `.ttf`.

---

## 5. Backgrounds — low risk, decent payoff

- **1024x640**, JPEG, quality ~85, **3-channel, no alpha.**
- Five of them, one per chapter. Current themes and palettes:
  1. `bg_ch1_reef` — Emerald Reef (deep green, god rays, kelp)
  2. `bg_ch2_lagoon` — Seafoam Lagoon (teal)
  3. `bg_ch3_sanctum` — Cobalt Trench (deep blue)
  4. `bg_ch4_cavern` — Mystic Plum (violet cave)
  5. `bg_ch5_fortress` — Crimson Abyss (dark red)
- **Keep the centre of the frame visually quiet.** Jellies and the gold numbers sit on top
  of it; a busy centre makes counts unreadable.
- The renderer already applies a per-level tint to whatever you give it, so don't
  over-saturate — it gets pushed further.

---

## 6. Sound — "not slime related" is fair, here is the fix

Current sounds are generic CC0 placeholders (a laser for the fort shot, a trumpet for
defeat). Twelve slots are wired. Ask for these *by description* — an AI that can search
CC0 libraries is more useful than one that tries to synthesise audio.

| Slot key | Used for | Want |
|---|---|---|
| `select` | picking a jelly | soft wet click / bubble pop |
| `launch` | sending units | **squelch + upward blorp**, slime leaving a body |
| `fight` | packet hitting a building | wet splat, impact with body |
| `capture` | taking a building | **big satisfying gulp/glorp** + chime |
| `upgrade` | level up | rising muggy swell, not a magic sparkle |
| `bolt` | fort firing | dull wet thump, not a laser |
| `weapon` | lab cast (bio) | bubbling / gurgling whoosh |
| `freeze` | lab cast (ice) | icy crackle with a wet layer |
| `cancel` | cancelling | small deflating squelch |
| `bonus` | bonus orb | bright watery plink |
| `victory` | win | short gooey fanfare |
| `defeat` | lose | deflating gurgle, not a trumpet |

**Format:** `.wav` **16-bit PCM mono, 22050–48000 Hz**, or `.ogg`. Under ~1 s for effects.
No reverb tails longer than the sound. Keep the peak normalised around −3 dBFS.

**Where to look instead of an AI:** OpenGameArt and Freesound, filtered to **CC0**.
Search terms that actually work: *slime, goo, squelch, blorp, squish, wet splat, gurgle,
bubble pop, gelatinous*. Current assets are already CC0 from those sources; the licences
are listed in `assets/audio/LICENSE.txt` and **any replacement must add its licence to
that file** — otherwise it cannot ship.

---

## 7. How to hand it to me

Drop files anywhere under `assets/` and tell me the filenames. I will:

1. validate every sprite with `tools/check_shells.py` (alpha present, greyscale-only,
   decodable, correctly sized)
2. **generate the `_mask` files from the shells** so they align exactly
3. embed, rebuild, and render before/after screenshots so you can judge it
4. keep the instruction-count gate and the 39 tests green

If a sprite fails a check, the validator names the file and the reason.
