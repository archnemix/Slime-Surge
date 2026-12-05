## AI_AND_MODEL — from "six scripts" to "feels human", with a 20–50 MB local model that runs on CPU

The request, restated precisely:

> keep the simple 1:1 opponents for the base game, then **in the same build** add a featured tier
> where opponents are driven by a **tiny local model (20–50 MB, CPU-only)** so the AI **feels like a
> human** — plus other AI/feature/optimisation enhancements.

That is not one feature. It is a ladder of six rungs. Each rung has its own engineering, data and
risk. Rungs 1–3 are the *base game parity*; 4–6 are the *featured tier*. All six ship behind a
single "Opponent: Classic / Adaptive / Human-like" setting.

---

### Rung 0 — What exists today (the baseline to preserve)

`crates/slime-core/src/ai.rs` (746 lines): six hand-written archetypes — **Expand, Balanced, Siege,
Tactical, Defensive, Rush** — plus per-faction colour biases (Red hunts Blue & spawners, Green turtles
and locks a rival, Amber swarms neutrals, Obsidian hunts labs/bosses). AI ticks every 4.2–5.6 s
(×0.88–1.06 colour tempo), predicts the outcome of in-flight waves (`predict_building_outcome`),
scores every candidate target (`score_target_ax`), and re-locks to the strongest rival when its
locked rival dies.

Strengths: deterministic, fast (a tick is sub-millisecond), readable, tunable, and it already
"feels smart" because of wave prediction.
Weaknesses (why it still feels like a script):
1. **Fixed cadence** — it acts on a metronome; humans are bursty (fast when a window opens, slow
   when thinking).
2. **No feints / no patience** — it never pretends to attack A to pull your garrison, then takes B.
3. **No read of the player** — it doesn't notice you always over-extend, or that you're turtling.
4. **No economy-level planning** (e.g., "save 30 to upgrade the front-line lab") beyond a few
   heuristics; `slow_cycles`/`stall_ticks` are the only "give up" logic.
5. **No difficulty knobs** other than level data: it doesn't scale itself when you're a beginner
   or want a nightmare.
6. **No personality variety in *pacing*** — you can learn its tempo in 40 seconds.

Rung 0 must remain selectable forever ("Classic"), because it is the *reference behaviour* the
parity tests pin (P0-3) and the base game is defined against it.

---

### Rung 1 — "Human tempo" (pure heuristics, no model, ships before any ML)

Add a **tempo layer** around the archetypes:
* **Burst scheduling**: replace the constant `tick_dt` with a Poisson-ish process: after each action,
  next action in `base × U(0.6, 1.6)` s, with a **cooldown floor** and a **"window" acceleration**:
  if the predicted capture cost of a target drops below 60 % of the AI's mobile units, it acts fast
  (0.4–0.9 s) — like a human pouncing.
* **Thinking pauses**: 0.5–2 s pauses after a big decision (upgrade, lab fire) — humans don't chain
  four actions in one frame.
* **Feints**: with 15–25 % probability, fire 30 % of a wave at A and 100 % at B (or send to a neutral
  near A first). Configurable per archetype (Red feints more, Green less).
* **Hold-back**: never send its last 20 % of a building's units unless the target is guaranteed —
  humans rarely leave home empty.
* **Anti-metronome**: randomize which building initiates first; shuffle simultaneous sends by
  0–150 ms.
* **Readable "intent"**: show a tiny AI mood indicator in the HUD (aggressive/economic/turtling) —
  this alone makes it feel alive (and is a *design* win: the player can counter-play).
* Cost: ~150 lines + tests; zero runtime cost (< 0.05 ms/tick).
* Acceptance: a blind A/B (20 games) where testers rate "feels like a human opponent" 1–5; Rung 1
  must beat Rung 0 by ≥ 0.7 points and keep win-rates within ±10 %.

### Rung 2 — Difficulty that scales itself (still no ML)

* **Five difficulty tiers** (Recreational / Normal / Hard / Brutal / Insane) implemented as a
  *profile* on the AI: reaction delay, feint probability, prediction look-ahead (0.5 s → 2.0 s),
  number of fronts it watches (1 → all), lab usage rate, upgrade greed, and "mercy" (will it exploit
  a complete player wipeout or back off?).
* **Adaptive difficulty (optional, off by default)**: a running estimate of player skill
  (units produced per second, idle-building time, reaction to threats) nudges one parameter ±20 % to
  keep the match close. This is what many modern games do and players *report* as "the AI is smart";
  it is a difficulty slider wearing a costume. Keep it transparent in settings ("Adaptive: on/off").
* **Personality library expands from 6 → 10**: add **Opportunist** (hunts undefended buildings),
  **Economist** (turtle + out-produce), **Guerilla** (constant small feints, never commits),
  **Mirror** (starts with the player's own opening patterns — see Rung 3 data).
* Acceptance: same blind A/B; each difficulty tier must have a measurable win-rate band.

### Rung 3 — Learned behaviour cloning (data, still tiny)

Goal: an opponent that *imitates how humans actually play*, without a neural net yet.

* **Data**: replays. The game will already record input logs (OPTIMIZATION P0-4). Add an opt-in
  **telemetry export** ("share this match" button → local JSON, not uploaded anywhere automatically)
  and a public **"submit a replay"** path for those who want to help. Also synthesize 5–20k matches
  by running Rung 1/2 bots against each other at all difficulties + variations.
* **Feature extraction** per action (from sim state): own/neutral/enemy unit totals per front,
  building kinds/levels in radius, prediction of incoming waves, time remaining, player's last 5
  actions, aggression index. Label = the human's chosen (source(s), target, ratio) + whether it
  upgraded/lab'd.
* **Model**: gradient-boosted trees or logistic regression over ~40 features (this fits in **< 1 MB**
  and is honestly the right tool for tabular decisions). Output: probability ranking over candidate
  targets + a ratio bucket (25/50/75/100 %). This is a *policy* model, not a neural net.
* **Integration**: replace `score_target_ax`'s arithmetic with `score = w·features` where `w` is
  fitted; keep the existing fallbacks (reachability, prediction) as hard constraints. Same tick
  architecture, same determinism (fitted weights are `f32` constants compiled in).
* Acceptance: in a blind A/B vs Rung 2 at equal difficulty, Rung 3 wins/loses within 45–55 % and
  testers rate it significantly more "human" (the classic imitation-vs-strength trade-off — humans
  are *less* optimal, which is exactly what we want for immersion).
* Determinism: feature vector is computed from sim state only; weights are static; no RNG. Replays
  reproduce.

### Rung 4 — The "tiny local model" (20–50 MB, CPU, feels human) — the featured tier

This is the rung the user explicitly asked for. It must be engineered to be **small, CPU-fast, and
explainable**, and it must never be required for the base game.

#### 4.1 Model choice (pick one, in this order of preference)

| Option | Params | Quantised size | CPU cost/decision | Verdict |
| --- | --- | --- | --- | --- |
| **Distilled transformer policy**, 2–4 layers, d=128–192, 4 heads, vocab from a discrete action encoder | 3–8 M | 8–20 MB (int8) | 1–4 ms | **Primary candidate**: expressive, architecture known, easy to quantise, easy to ship as `candle` weights. |
| Small GRU/LSTM policy (1–2 layers, 256 hidden) + MLP | 0.7–2 M | 3–8 MB | < 1 ms | Cheaper, slightly less expressive; good fallback. |
| Tiny CNN over a rasterised board (e.g., 32×20 grid × 8 channels) | 0.5–2 M | 2–8 MB | < 1 ms | Natural fit: the board *is* a grid of buildings; good generalisation to new maps. |
| Rule-mixture ("mixture of experts" of Rung 1–3 scripts, gated by a tiny classifier) | < 0.1 M | < 1 MB | µs | Cheapest "feels adaptive" option; great as a safety fallback and for low-end devices. |

Recommendation: **rasterised-board tiny CNN or distilled transformer**, int8-quantised, shipped as a
**weights file** (`assets/ai/human-v1.safetensors`, 8–20 MB) *not* compiled into the binary/wasm —
loaded only when "Human-like" is selected. This keeps the wasm ≤ 700 KB rule intact (the model is an
optional desktop download; the harness can lazy-load it over HTTP for testing).

Runtime: `candle-core` (CPU, no CUDA) or a hand-rolled `gemm` for a 3-layer net — for d=192 the
matmuls are ~1–3 M FLOPs per decision, i.e. microseconds-to-low-milliseconds. Decisions happen every
0.5–2 s, so **the model can be 50 MB and still be free** in frame terms. This is the key insight:
opponent AI is not in the frame budget; it's in the *decision* budget.

#### 4.2 What "feels human" means operationally (so we can test it)

Define and instrument five behavioural metrics from replays:
1. **Tempo variance** (inter-action time std/mean): humans ~0.6–1.0; scripts ~0.0–0.2.
2. **Hold-back rate**: fraction of sends leaving ≥ 25 % at home.
3. **Feint rate**: attacks that are abandoned/partial.
4. **Recovery**: how it behaves after losing a big building (humans rebuild economy first).
5. **Exploitability**: how often it walks into an obviously bad capture (humans do it ~5–12 %).

The acceptance test for Rung 4 is: **blind human evaluation** (≥ 10 testers, 3 matches each, mixing
Classic/Adaptive/Human-like) where "human-like" wins the "this feels like a person" question with
p < 0.05, *and* the behavioural metrics land in the human band. Strength is tuned separately (the
model should play a *plausible* human, not a perfect one).

#### 4.3 Training pipeline (repeatable, documented)

1. **Data**: Rung 3 corpus + human replays (opt-in) + self-play from Rung 1/2.
2. **Preprocessing**: at each decision point, encode the board into a fixed tensor:
   * 12 channels × 32×20 grid (own units, enemy units, neutral units, building kind (one-hot 5),
     level, defence, production, incoming friendly/enemy waves, wall mask, hovered/selected, time).
   * plus a 32-d global vector (faction totals, time, difficulty, player aggression index).
3. **Labels**: the human action as (target cell, ratio bucket, optional upgrade/lab action).
   Behaviour cloning first; optionally a light RL fine-tune against Rung 2 bots for strength.
4. **Distillation**: teacher = ensemble of Rung 1–3 bots + human replay re-weighting; student = tiny
   net; this keeps the net's style close to the data while staying small.
5. **Quantisation**: int8 weights, per-channel scales; validate win-rate & metric drift < 3 %.
6. **Export**: `safetensors` + a versioned manifest (`{version, arch, checksum, min_runtime}`).
7. **Eval**: automated metric suite (4.2) + Elo vs Rung 0/1/2 + blind human test protocol.

#### 4.4 Safety, determinism & fairness

* **Deterministic inference**: int8 GEMMs are integer-exact; the only float ops are final softmax /
  argmax — make them integer-friendly (compare logits) so replays stay bit-identical. If a target
  cannot be bit-exact (some SIMD int8 paths differ), then **hash the chosen action only**, not the
  logits: determinism at the decision level is enough.
* **No cheating**: the model sees the same information the player sees (fog of war doesn't exist in
  this genre, so "same info" = the full board, which is fine and equal for both sides).
* **No runtime internet**: weights are a local file; no telemetry leaves the machine unless the user
  exports a replay.
* **Graceful degradation**: if the model file is missing/corrupt/too slow (> 5 ms p95 on the user's
  CPU), fall back to Rung 2 and say so in settings ("Human-like unavailable — using Adaptive").
* **Licensing**: weights trained on *our own* bot self-play + opt-in human replays; document data
  provenance in `docs/audit/AI_AND_MODEL.md` and never ship third-party model weights.

#### 4.5 Size budget (why 20–50 MB is generous)

| Component | Budget |
| --- | --- |
| 3-layer transformer, d=192, vocab 256, int8 | ~14 MB |
| CNN alternative (8 blocks, 64 ch) int8 | ~6 MB |
| Behaviour-cloning booster (Rung 3) | < 1 MB |
| Manifest + runtime shim | < 1 MB |
Total: **6–15 MB typical**, 50 MB is the ceiling for an ensemble (e.g., 3 personalities + a difficulty
head). Running on CPU: < 5 ms per decision, decisions ~0.5–2 s apart → 0.25–1 % of one core.

#### 4.6 Rollout

* Phase F1: infrastructure (weights loader, `Opponent` trait, settings UI, fallback).
* F2: Rung 3 booster as the first "Adaptive" tier (no NN needed — proves the pipeline end to end).
* F3: net inference + int8 + determinism tests.
* F4: data collection (opt-in replays), training scripts in `tools/ai/` + CI job that trains a
  "smoke" model on synthetic data to keep the scripts alive.
* F5: blind human eval + tuning; ship as "Human-like (experimental)".
* F6: personalities (3 checkpoints with different reward/style heads) — "The Gambler", "The Wall",
  "The Surgeon".

---

### Rung 5 — Beyond one opponent: the board as a "human lobby"

* **Coalition AI**: two low-difficulty AIs that occasionally coordinate (shared target focus) vs you.
* **Rival personalities with memory**: an AI that remembers last match ("this player turtles — rush
  them"), stored in save. Cheap, huge perceived intelligence.
* **Duel mode**: 1v1 on symmetric skirmish maps, best-of-3, AI picking a *strategy* at match start
  and revealing it through behaviour (not a HUD label).
* **Commentary**: a tiny template-based "coach" that narrates what the AI is doing ("Green is
  turtling — punish the neutral line") — fills the immersion gap and teaches players.

### Rung 6 — Evaluation & guardrails (continuous)

* `tools/ai/eval.py`: runs N matches bot-vs-bot across levels/difficulties, prints win-rate matrix,
  behavioural metrics, and a per-metric human-band check.
* CI smoke: 50 matches Rung 2 vs Rung 3 must finish < 60 s (fast because headless sim).
* Regression rule: any AI change must attach an eval table to its PR; no "feels better" merges.

---

### Non-negotiables

1. **Classic (Rung 0) always available and pinned by tests** — the base game must remain the exact
   1:1 experience.
2. **The model is optional content**, loaded lazily, never in the wasm/critical path, never required
   to start a match.
3. **Determinism at the action level** for replays.
4. **Data consent**: replays leave the machine only when the player exports them.