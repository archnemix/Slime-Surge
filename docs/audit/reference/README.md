# Third-party reference material (not ours, not shipped)

These files are **evidence for claims made in `../JELLY_GO_SOURCE_COMPARISON.md`**.
They are stored verbatim so the comparison can be re-checked without network access.
**None of this is built into the game or shipped to players.**

| File | Source | What it is | Licence / status |
|---|---|---|---|
| `jellygo_reverse_engineering_report.md` | [`Panini-pig/glowreef`](https://github.com/Panini-pig/glowreef), file `果冻勇士(JellyGo)复刻设计基线报告.md` | A 2026-10-29 reverse-engineering study of the original SWF: extracted `levels.xml`, 392 FFDec class names, asset names, evidence grading (实证/观察/推断) | Not stated upstream. **Research use only.** |
| `flovef_display_list_levels_l1_l2.gd` | [`FL0VEF/JellyGo`](https://github.com/FL0VEF/JellyGo), file `src/shared/level_definitions.gd` (trimmed to l1–l2) | Display-list-extracted level layouts (`layout_id 1391`, `depth`, `marker_id`) used as an **independent** check of the report's numbers | "A Godot learning project inspired by JellyGo". Not stated upstream. |

## What these DO and DO NOT establish

* **DO**: the original's numbers (par times, three-star thresholds, 90 building
  stat fields, level coordinates) — two independent extractions agree, and our
  `levels.rs` reproduces them.
* **DO NOT**: the original's *feel*. The report's author could not run the SWF
  (Ruffle hung on the sponsor preloader). Nobody in this chain has played it.

## Removal

If these files ever become a problem, they are safe to delete: the conclusions in
`../JELLY_GO_SOURCE_COMPARISON.md` are stated as numbers and can be re-derived
from the summaries recorded there. Nothing in `crates/` depends on them.
