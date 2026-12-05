## AUDIO_AND_UX — sound design, feedback hierarchy, accessibility, onboarding

### 1. Why audio matters more than it looks

Jelly Go's jellies made squishy, non-punishing sounds and a calm loop; players remember it as
"charming". Our current audio (`web/js/audio.js`) is a per-event SFX pool with cooldowns + jitter,
plus one music loop (`bgm_reef.ogg`). It works but has structural problems:

| # | Problem | Effect |
| --- | --- | --- |
| A1 | SFX pool config lives **only** in JS | desktop can't share it → sounds will differ; move to `assets/audio/manifest.json` consumed by both shells |
| A2 | One BGM track for the whole game | chapters feel identical; add 1 track per chapter (5) + a menu track |
| A3 | No music ducking during big events (capture, boss death) | fatigue |
| A4 | Pitch is fixed per event type | 30 identical "slime" sounds per minute → robotic; jitter pitch by packet size and +/- 6 % |
| A5 | No positional/attentional mix (quiet for off-screen/unimportant events) | noise |
| A6 | The lab brew has no continuous sound | the 15 s brew feels silent/dead |
| A7 | Fort bolts are one sound for neutral/own/enemy | ambiguity |
| A8 | No mute-on-focus-loss / pause | etiquette |
| A9 | Victory/defeat stingers exist but no "last building under attack" cue | tension missed |

#### Target audio architecture (desktop `kira`; harness WebAudio mirroring the same manifest)

```
Master ─┬─ Music bus (ducked by gameplay events) ─ chapter tracks
        ├─ SFX bus (voice-limited, per-event caps)
        │    ├─ Slime layer   (launch, travel, splat) – pitch from packet size
        │    ├─ World layer  (fort bolts, lab brew loop, orb landing)
        │    └─ UI layer     (select, upgrade, error, cancel, notifications)
        └─ Ambience bus (bubbles, water, cave rumble per chapter; very low)
```

* **Voice limiter**: max 4 concurrent slime sounds; priority by "importance" (own capture > enemy
  fight > neutral) — prevents mush when 10 packets land at once.
* **Ducking**: music −6 dB for 400 ms on capture/boss death, restored with a 1.2 s curve.
* **Loop-lab scene**: brew = low bubbling loop (loop start/stop aligned with `lab_charge`).
* **Tension cue**: a soft heartbeat when one of your buildings is below 30 % and a hostile wave is
  inbound (only if the player has been hit recently; not spammy).
* Sound settings: master/music/SFX sliders, "silent on focus loss" (default on), "mono audio"
  accessibility, output device picker (desktop).

### 2. Feedback hierarchy (visual + audio together)

Every gameplay event must answer: *what happened, where, how much, why*. Order of importance:

1. **Own building lost / captured** — loudest: colour flood + wobble + snap (audio) + brief camera
   punch (optional) + HUD power bar slide.
2. **Your attack lands** — splat + number + capture ring.
3. **Enemy attack lands on you** — red chevrons *before* impact (U13), splat + shake of the icon.
4. **Production / cap reached** — tiny pop + ring amber.
5. **Upgrade available** — small gold glint on the badge (no text).
6. **Orb falling** — spotlight + slow rise of a "power orb incoming" pill in the HUD (3 s before
   landing), audio riser.
7. **Lab ready** — a distinctly warm chime (once) + the ready badge.
8. **Ambient** — chapter ambience at −24 dB; never competes.

Rule: **no more than one "loud" event per 250 ms.** If two happen, merge into one bigger one (this
is what makes the original feel non-punishing).

### 3. Onboarding (first 10 minutes)

The original's strength: you learn by playing levels 1–10 with a narrator. Keep that, but:
* Our narrator must be **ours** (clean-room): "Dr. Bloop" (a slime scientist with goggles) replaces
  "Prof. Jelly". Same function, different character.
* Step 1: send 50 % (one click -> one click). Step 2: double-click for 100 %. Step 3: neutral
  capture grows economy. Step 4: upgrade a spawner. Step 5: walls & paths. Step 6: forts shoot. Step
  7: labs brew; cancel is visible. Step 8: freeze. Step 9: infect. Step 10: morph pods.
* Each step: highlight the exact UI element, dim the rest (a 40 % scrim + a cut-out), with text in a
  speech bubble anchored to the element (not a fixed banner) — teaches by pointing.
* Allow "skip tutorial" and "replay tutorial" from settings.
* First-run settings prompt: palette, reduce motion, volume — 3 toggles, one screen.

### 4. Menus & flow

```
Boot → (first run? Settings+Name) → Menu (attract-mode board behind) 
     → Campaign (chapters grid) | Tutorials/Demos | Skirmish | Daily | Replays | Settings | Extras
Campaign → Level → Match (HUD) → Result (stars, breakdown, next/replay/map) → Campaign
```

* Back navigation is always Esc, and always remembered (return to the same chapter scroll position).
* No modal-in-modal. One overlay at a time.
* Result screen shows the **score breakdown** so the scoring system is learnable.
* "New" badges for newly unlocked content; no red dot spam.

### 5. Accessibility checklist (ship in the same build)

- [ ] Colour-blind palettes (V04) + a "mono + glyph" mode.
- [ ] Reduced motion: no squash/wobble/shake/hit-stop; keep numbers/rings.
- [ ] HUD scale 80/100/120/140 % with reflow (never overlap).
- [ ] Text contrast ≥ 4.5:1 over all backgrounds (check the hover chip on bright chapter art).
- [ ] Keybinding remap + full keyboard play (U03–U07) + gamepad (U08).
- [ ] Screen reader: menus are native DOM (harness) / accessible (desktop) — the board exposes an
      ARIA grid mirror (`row/col, owner, units, kind, tier`) updated on change; actions are
      keyboard-triggerable ("send X % to cell R,C").
- [ ] Photosensitivity: no flashing > 3 Hz; the capture flash respects reduced motion.
- [ ] Colour is never the only cue (glyphs + patterns + counts).
- [ ] Pause on focus loss (desktop), save on exit.

### 6. Copy & naming (clean-room)

Final naming set (replace every original-derived name):

| Function | Original-derived name in code today | Ship name |
| --- | --- | --- |
| Narrator | "Prof. Jelly" | **Dr. Bloop** |
| AI: expander | "Crown · Red Fast Expander" | **The Prospector** |
| AI: balanced | "Napoleon" | **The Marshal** |
| AI: defensive | "Helmet · Fortress" | **The Warden** |
| AI: tactical | "Wizard · Lab Master" | **The Alchemist** |
| AI: siege | "Pirate · Coordinated Rage" | **The Admiral** |
| AI: rush | "Horns · Boss Rush" | **The Charger** |
| Factions | Blue/Red/Green/Amber/Obsidian | keep colour names (generic) or **Tide/Ember/Verdant/Sun/Basalt** (TBD by art lead) |
| Currency | "coins" (unimplemented) | **stars spent in the Star Shop** |

Rule: generic words (fort, lab, spawner, pod) are fine; **invented proper nouns from the original are
not**.