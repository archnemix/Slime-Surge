## Status after the first implementation pass

Branch `arena/baafb38c-slime-surge`, CI green at 31 tests, wasm 1,177,579 B raw.

### Done

**Tutorial presentation — no longer a transposition.** The full-width `680x66` blue letterbox with the portrait inside it is gone. It is now a speech bubble: a `300–430 px` charcoal card with a gold rule and a tapered tail, the speaker line as small left-aligned text instead of a badge chip, the lesson number as a corner stamp, and the narrator drawn **outside** the card below the tail. Position moved off bottom-centre. Two-line wrapping added because the longest hint is 505 px at 12 px and overflowed the card.

**Diagnostic chrome is off by default.** Added `HudMode::{Clean, Diagnostic}`. `Clean` is the shipping presentation: share bar, narrator bubble, and the counts on the jellies. The 9-pill diagnostic HUD (lesson chip, 4-field stat pill, DEF pill, name label, timer, boost badges) is still there under `Diagnostic`, which the showcase renders so CI keeps covering it.

Measured on the level-1 frame: **8 visible HUD chrome elements before, 3 after** (bubble, portrait, share bar) plus the per-jelly counts.

**Share bar restyled.** Was a flat full-bleed two-tone strip with the counts at each end — the original's silhouette. Now: centred at 488x16 inside a 24 px recessed well with a top inner shadow, thin lighter coping inset at the top of each segment, 2 px gutters between factions, square inner joins with rounded outer ends, and small digits centred *inside* each segment. Position, proportion, silhouette and colour treatment all differ.

Evidence: `docs/audit/ui_issue1_before_after.png`.

### Not done / deliberately deferred

- **Count badges** are untouched. A number in a rounded orb on each jelly is close to the original but is also close to generic; changing it trades clarity for distance. Leaving it for now rather than pretending it is resolved.
- The `< 4` element criterion is met on count, but the *bubble itself* is still a bottom-left rounded card. I believe the four axes (position, proportion, colour, wording) are all now different, but that is a judgement call, not a measurement.

### A bug this pass exposed

The 9 px narrator header rendered as **nothing** in the shipping build. Root cause: `draw_text_*` silently skips characters with no cached glyph for that `(char, size)`, `prewarm_glyphs` never rasterised size 9, and the font test asserted coverage of a hand-copied character list that never looked at sizes. Fixed by making `PREWARM_SIZES`/`PREWARM_CHARS` one shared constant and adding `every_literal_text_size_is_prewarmed`, which scans the crate's own source and fails on any literal `draw_text_*` size that is not prewarmed.

The same class of failure applies anywhere text is drawn: a missing size is invisible, not an error.
