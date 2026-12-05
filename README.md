# Slime Surge

A desktop-class, Rust + WASM re-imagining of the classic "send your slimes and conquer the map"
tug-of-war strategy game — same rules and feel as the 2013 flash classic, but faster, smoother,
native, and with new modes it never had.

* **Play (web):** `python3 web/serve.py` → http://localhost:8002
* **Play (desktop/headless):** `cargo run --release -p slime-app -- --render-showcase ci-out/screenshots`
* **Project docs:** [`docs/audit/`](docs/audit) — roadmap, baseline measurements, observation log,
  and the Jelly Go parity reference + clean-room rules.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/slime-core` | Pure simulation: 75 levels, packets, walls, forts, labs, AI, scoring. |
| `crates/slime-render` | Software renderer that owns the game's look (no GPU required). |
| `crates/slime-app` | Native binary + headless screenshot showcase used by CI. |
| `crates/slime-wasm` | `wasm_*` ABI used by the browser client. |
| `web/` | HTML/CSS/JS shell: menu, level select, hats, achievements, audio. |
| `assets/` | Project-owned art + CC0 audio (see `assets/audio/LICENSE.txt`). |
| `docs/audit/` | **Start here** — the audit, the 15-step roadmap, and the observation log. |

## Status

The playable code was originally developed on `arena/c262d4ee-slime-surge` and has been merged into
this branch. See [`docs/audit/ROADMAP_V2.md`](docs/audit/ROADMAP_V2.md) for the plan of record and
[`docs/audit/OBSERVATIONS.md`](docs/audit/OBSERVATIONS.md) for the logbook.
